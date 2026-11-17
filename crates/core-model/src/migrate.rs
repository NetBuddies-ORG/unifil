//! Format 16 (`docs/adr/0024-interrupteurs-sur-le-fil.md`): a circuit becomes a list of branches, and the switch of
//! a light becomes an element of its own, before it on its branch. Done on the document as read, before it is
//! parsed, so that the model keeps none of the former fields (`Point::control`, `switched_with`, `segment`, `device`,
//! `Placed::Control`).
//!
//! What a format 15 document becomes:
//! - each point is a branch of its own, with the cable and board device it had;
//! - a light with a switch gets that switch before it ("intermediate" with n intermediates and "two_way" both become
//!   `control_two_way`, with n or 0 intermediates);
//! - a light switched with another one (`switched_with`) joins the branch of that light, after it: it keeps its own
//!   number, which changes when the two were not next to each other. Its own cable and board device, when they
//!   differ from those of the other light, are lost: the branch keeps those of the other light. A light that cannot
//!   join (branch already full) keeps a branch of its own, without a switch;
//! - each symbol of a switch on the plan (`control`) becomes a symbol of the new switch element: the first two of a
//!   two-way chain are its two-way switches (`point`), the others its intermediates (`intermediate`), with the same
//!   identifier, place and angle;
//! - a light without a switch stays alone on its branch, without a switch.
//!
//! Numbers do not change otherwise: a switch takes none.

use std::collections::{HashMap, HashSet};

use serde::Deserialize;
use serde_json::Value;

use crate::catalog;
use crate::command::CoreError;
use crate::model::{Branch, Id, Point, Segment, MAX_ITEMS};

fn yes() -> bool {
    true
}

fn one() -> u8 {
    1
}

/// A point as formats 4 to 15 wrote it: only what the migration needs, with the defaults those formats had.
#[derive(Deserialize)]
struct LegacyPoint {
    id: Id,
    kind: String,
    quantity: u32,
    #[serde(default)]
    side_by_side: bool,
    #[serde(default = "one")]
    per_box: u8,
    #[serde(default)]
    control: Option<String>,
    #[serde(default = "one")]
    buttons: u8,
    #[serde(default = "one")]
    intermediates: u8,
    #[serde(default)]
    switched_with: Option<Id>,
    #[serde(default)]
    device: Option<String>,
    #[serde(default = "yes")]
    earth: bool,
    #[serde(default = "yes")]
    child_safe: bool,
    #[serde(default)]
    waterproof: bool,
    #[serde(default)]
    switched: bool,
    #[serde(default)]
    segment: Option<Segment>,
}

impl LegacyPoint {
    fn point(&self) -> Point {
        Point {
            per_box: self.per_box,
            quantity: self.quantity,
            side_by_side: self.side_by_side,
            earth: self.earth,
            child_safe: self.child_safe,
            waterproof: self.waterproof,
            switched: self.switched,
            ..Point::new(self.id, &self.kind)
        }
    }

    /// The switch element this light had, under `id`; `None` without one. A key that no format knew is damage.
    fn switch(&self, id: Id) -> Result<Option<Point>, CoreError> {
        let Some(key) = self.control.as_deref() else { return Ok(None) };
        let mut p = match key {
            "two_way" => Point::new(id, "control_two_way"),
            "intermediate" => Point { intermediates: self.intermediates.clamp(1, 4), ..Point::new(id, "control_two_way") },
            "switch" | "double" | "dimmer" | "pushbutton" | "detector" | "bipolar" => Point::new(id, &format!("control_{key}")),
            _ => return Err(CoreError::FileDamaged),
        };
        if key == "pushbutton" {
            p.buttons = self.buttons;
        }
        Ok(Some(p))
    }
}

/// Brings a document of formats 4 to 15, as read, to format 16. The other upgrades (`file::upgrade`) follow on the
/// parsed document.
pub fn to_16(doc: &mut Value, max_points: usize) -> Result<(), CoreError> {
    let bad = CoreError::FileDamaged;
    let mut next_id = doc.get("next_id").and_then(Value::as_u64).and_then(|n| u32::try_from(n).ok()).ok_or(bad.clone())?;
    let circuits = doc.get_mut("circuits").and_then(Value::as_array_mut).ok_or(bad.clone())?;

    // Read every point first, and bound what the migration adds before allocating it: one switch per light at most.
    // A circuit already written with branches (a document of this version marked with an older number) is left as
    // it is.
    let mut legacy: Vec<Option<Vec<LegacyPoint>>> = Vec::with_capacity(circuits.len());
    for c in circuits.iter_mut() {
        let points = c.as_object_mut().and_then(|o| o.remove("points"));
        let points: Option<Vec<LegacyPoint>> = points.map(serde_json::from_value).transpose().map_err(|_| bad.clone())?;
        legacy.push(points);
    }
    let count: usize = legacy.iter().flatten().map(Vec::len).sum();
    let switches = legacy.iter().flatten().flatten().filter(|p| p.control.is_some()).count();
    if count + switches > max_points {
        return Err(bad);
    }

    let mut fresh = || {
        let id = next_id;
        next_id = next_id.checked_add(1).ok_or(CoreError::FileDamaged)?;
        Ok::<Id, CoreError>(id)
    };
    // The switch element made for each light that had one.
    let mut switch_of: HashMap<Id, (Id, String)> = HashMap::new();
    for (c, points) in circuits.iter_mut().zip(&legacy) {
        let Some(points) = points else { continue };
        let ids: HashSet<Id> = points.iter().map(|p| p.id).collect();
        let leaders: HashSet<Id> = points.iter().filter(|p| p.switched_with.is_none()).map(|p| p.id).collect();
        // A light switched with another light of its circuit, itself switched by no other one: it joins its branch.
        let follows = |p: &LegacyPoint| p.switched_with.filter(|m| ids.contains(m) && leaders.contains(m) && *m != p.id);
        let mut branches: Vec<Branch> = Vec::with_capacity(points.len());
        for p in points.iter().filter(|p| follows(p).is_none()) {
            let light = catalog::kind(&p.kind).is_some_and(|k| k.light);
            let mut items = Vec::with_capacity(2);
            if p.control.is_some() {
                if !light {
                    return Err(CoreError::FileDamaged);
                }
                let sw = p.switch(fresh()?)?.ok_or(CoreError::FileDamaged)?;
                switch_of.insert(p.id, (sw.id, sw.kind.clone()));
                items.push(sw);
            }
            items.push(p.point());
            branches.push(Branch { id: fresh()?, items, segment: p.segment.clone(), device: p.device.clone() });
        }
        for p in points.iter() {
            let Some(m) = follows(p) else { continue };
            match branches.iter_mut().find(|b| b.items.iter().any(|q| q.id == m)).filter(|b| b.items.len() < MAX_ITEMS) {
                Some(b) => b.items.push(p.point()),
                None => {
                    let id = fresh()?;
                    branches.push(Branch { id, items: vec![p.point()], segment: p.segment.clone(), device: p.device.clone() });
                }
            }
        }
        // Branches in the order of their first point, as the points were.
        let rank: HashMap<Id, usize> = points.iter().enumerate().map(|(i, p)| (p.id, i)).collect();
        branches.sort_by_key(|b| b.items.iter().filter_map(|p| rank.get(&p.id)).min().copied().unwrap_or(usize::MAX));
        let o = c.as_object_mut().ok_or(CoreError::FileDamaged)?;
        o.insert(String::from("branches"), serde_json::to_value(&branches).map_err(|_| CoreError::FileDamaged)?);
    }

    // Symbols of switches on the plan: they now stand for the switch element.
    let mut seen: HashMap<Id, usize> = HashMap::new();
    if let Some(floors) = doc.get_mut("floors").and_then(Value::as_array_mut) {
        for f in floors.iter_mut() {
            let Some(placements) = f.get_mut("placements").and_then(Value::as_array_mut) else { continue };
            let mut kept = Vec::with_capacity(placements.len());
            for mut p in placements.drain(..) {
                let what = p.get("what").ok_or(CoreError::FileDamaged)?;
                if what.get("t").and_then(Value::as_str) != Some("control") {
                    kept.push(p);
                    continue;
                }
                let light = what.get("point").and_then(Value::as_u64).and_then(|n| u32::try_from(n).ok()).ok_or(CoreError::FileDamaged)?;
                // A light without a switch had no symbol to keep: format 15 took it off at once.
                let Some((sw, kind)) = switch_of.get(&light) else { return Err(CoreError::FileDamaged) };
                let n = seen.entry(light).or_insert(0);
                let t = if kind == "control_two_way" && *n >= 2 { "intermediate" } else { "point" };
                *n += 1;
                p["what"] = serde_json::json!({ "t": t, "point": sw });
                kept.push(p);
            }
            *placements = kept;
        }
    }
    doc["next_id"] = Value::from(next_id);
    Ok(())
}
