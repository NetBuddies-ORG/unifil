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
//!
//! Format 19 (`docs/adr/0028-minuterie-et-prise-commandee.md`): the 2 x 230 V network, a 10 mA or 16 A residual
//! current device, the pull-cord switch, the hob, the whirlpool bath, the push-buttons of a timer and the socket
//! switched by the controls before it. A document of format 18 or older opens as it was (`to_19`).
//!
//! Format 18 (`docs/adr/0026-transformateur-et-texte-libre.md`): the transformer and a free note on each element.
//! A document of format 17 or older opens as it was, with no note (`to_18`).
//!
//! Format 17 (`docs/adr/0025-telerupteur-et-boutons-poussoirs.md`): the push-buttons of a teleswitch are a number on
//! its branch, no longer an element. What a format 16 document becomes (`to_17`):
//! - every push-button element (`control_pushbutton`) leaves its branch; its buttons are added to those of the
//!   teleswitch of the branch (at most `MAX_BUTTONS`);
//! - a branch with a push-button and without a teleswitch gets one, in place of the board device it had if any (a
//!   timer, a contactor…);
//! - each symbol of a push-button on the plan becomes a symbol of the push-buttons of its branch (`button`), same
//!   identifier, place and angle; when there are more such symbols than buttons, the number of buttons grows to
//!   keep them all;
//! - a branch that held push-buttons only would be left empty: it goes, with its board device and the symbols of
//!   its push-buttons (it switched nothing);
//! - a teleswitch without any push-button element gets the usual `DEFAULT_BUTTONS`, to place;
//! - numbers do not change: a push-button took none.

use std::collections::{HashMap, HashSet};

use serde::Deserialize;
use serde_json::Value;

use crate::catalog;
use crate::command::CoreError;
use crate::model::{Branch, Id, Point, Segment, DEFAULT_BUTTONS, MAX_BUTTONS, MAX_ITEMS};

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
        let Some(key) = self.control.as_deref() else {
            return Ok(None);
        };
        let p = match key {
            "two_way" => Point::new(id, "control_two_way"),
            "intermediate" => Point {
                intermediates: self.intermediates.clamp(1, 4),
                ..Point::new(id, "control_two_way")
            },
            "switch" | "double" | "dimmer" | "pushbutton" | "detector" | "bipolar" => {
                Point::new(id, &format!("control_{key}"))
            }
            _ => return Err(CoreError::FileDamaged),
        };
        Ok(Some(p))
    }
}

/// Brings a document of formats 4 to 15, as read, to format 16. The other upgrades (`file::upgrade`) follow on the
/// parsed document.
pub fn to_16(doc: &mut Value, max_points: usize) -> Result<(), CoreError> {
    let bad = CoreError::FileDamaged;
    let mut next_id = doc
        .get("next_id")
        .and_then(Value::as_u64)
        .and_then(|n| u32::try_from(n).ok())
        .ok_or(bad.clone())?;
    let circuits = doc
        .get_mut("circuits")
        .and_then(Value::as_array_mut)
        .ok_or(bad.clone())?;

    // Read every point first, and bound what the migration adds before allocating it: one switch per light at most.
    // A circuit already written with branches (a document of this version marked with an older number) is left as
    // it is.
    let mut legacy: Vec<Option<Vec<LegacyPoint>>> = Vec::with_capacity(circuits.len());
    for c in circuits.iter_mut() {
        let points = c.as_object_mut().and_then(|o| o.remove("points"));
        let points: Option<Vec<LegacyPoint>> = points
            .map(serde_json::from_value)
            .transpose()
            .map_err(|_| bad.clone())?;
        legacy.push(points);
    }
    let count: usize = legacy.iter().flatten().map(Vec::len).sum();
    let switches = legacy
        .iter()
        .flatten()
        .flatten()
        .filter(|p| p.control.is_some())
        .count();
    if count + switches > max_points {
        return Err(bad);
    }

    let mut fresh = || {
        let id = next_id;
        next_id = next_id.checked_add(1).ok_or(CoreError::FileDamaged)?;
        Ok::<Id, CoreError>(id)
    };
    // The switch element made for each light that had one; the buttons of a push-button, written as format 16 did.
    let mut switch_of: HashMap<Id, (Id, String)> = HashMap::new();
    let mut buttons_of: HashMap<Id, u8> = HashMap::new();
    for (c, points) in circuits.iter_mut().zip(&legacy) {
        let Some(points) = points else { continue };
        let ids: HashSet<Id> = points.iter().map(|p| p.id).collect();
        let leaders: HashSet<Id> = points
            .iter()
            .filter(|p| p.switched_with.is_none())
            .map(|p| p.id)
            .collect();
        // A light switched with another light of its circuit, itself switched by no other one: it joins its branch.
        let follows = |p: &LegacyPoint| {
            p.switched_with
                .filter(|m| ids.contains(m) && leaders.contains(m) && *m != p.id)
        };
        let mut branches: Vec<Branch> = Vec::with_capacity(points.len());
        for p in points.iter().filter(|p| follows(p).is_none()) {
            let light = catalog::kind(&p.kind).is_some_and(|k| k.light);
            let mut items = Vec::with_capacity(2);
            if p.control.is_some() {
                if !light {
                    return Err(CoreError::FileDamaged);
                }
                let sw = p.switch(fresh()?)?.ok_or(CoreError::FileDamaged)?;
                if sw.kind == "control_pushbutton" {
                    buttons_of.insert(sw.id, p.buttons);
                }
                switch_of.insert(p.id, (sw.id, sw.kind.clone()));
                items.push(sw);
            }
            items.push(p.point());
            branches.push(Branch {
                id: fresh()?,
                items,
                segment: p.segment.clone(),
                device: p.device.clone(),
                buttons: 0,
            });
        }
        for p in points.iter() {
            let Some(m) = follows(p) else { continue };
            match branches
                .iter_mut()
                .find(|b| b.items.iter().any(|q| q.id == m))
                .filter(|b| b.items.len() < MAX_ITEMS)
            {
                Some(b) => b.items.push(p.point()),
                None => {
                    let id = fresh()?;
                    branches.push(Branch {
                        id,
                        items: vec![p.point()],
                        segment: p.segment.clone(),
                        device: p.device.clone(),
                        buttons: 0,
                    });
                }
            }
        }
        // Branches in the order of their first point, as the points were.
        let rank: HashMap<Id, usize> = points.iter().enumerate().map(|(i, p)| (p.id, i)).collect();
        branches.sort_by_key(|b| {
            b.items
                .iter()
                .filter_map(|p| rank.get(&p.id))
                .min()
                .copied()
                .unwrap_or(usize::MAX)
        });
        let mut written = serde_json::to_value(&branches).map_err(|_| CoreError::FileDamaged)?;
        // As format 16 wrote them: no `buttons` on a branch, the buttons on the push-button element (`to_17` follows).
        for b in written.as_array_mut().into_iter().flatten() {
            if let Some(o) = b.as_object_mut() {
                o.remove("buttons");
            }
            for item in b
                .get_mut("items")
                .and_then(Value::as_array_mut)
                .into_iter()
                .flatten()
            {
                let id = item
                    .get("id")
                    .and_then(Value::as_u64)
                    .and_then(|n| u32::try_from(n).ok());
                if let Some(n) = id.and_then(|id| buttons_of.get(&id)) {
                    item["buttons"] = Value::from(*n);
                }
            }
        }
        let o = c.as_object_mut().ok_or(CoreError::FileDamaged)?;
        o.insert(String::from("branches"), written);
    }

    // Symbols of switches on the plan: they now stand for the switch element.
    let mut seen: HashMap<Id, usize> = HashMap::new();
    if let Some(floors) = doc.get_mut("floors").and_then(Value::as_array_mut) {
        for f in floors.iter_mut() {
            let Some(placements) = f.get_mut("placements").and_then(Value::as_array_mut) else {
                continue;
            };
            let mut kept = Vec::with_capacity(placements.len());
            for mut p in placements.drain(..) {
                let what = p.get("what").ok_or(CoreError::FileDamaged)?;
                if what.get("t").and_then(Value::as_str) != Some("control") {
                    kept.push(p);
                    continue;
                }
                let light = what
                    .get("point")
                    .and_then(Value::as_u64)
                    .and_then(|n| u32::try_from(n).ok())
                    .ok_or(CoreError::FileDamaged)?;
                // A light without a switch had no symbol to keep: format 15 took it off at once.
                let Some((sw, kind)) = switch_of.get(&light) else {
                    return Err(CoreError::FileDamaged);
                };
                let n = seen.entry(light).or_insert(0);
                let t = if kind == "control_two_way" && *n >= 2 {
                    "intermediate"
                } else {
                    "point"
                };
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

fn id_of(v: &Value) -> Result<Id, CoreError> {
    v.as_u64()
        .and_then(|n| u32::try_from(n).ok())
        .ok_or(CoreError::FileDamaged)
}

/// Brings a document of format 16, as read, to format 17: the push-button elements become the push-buttons of the
/// teleswitch of their branch (module documentation).
pub fn to_17(doc: &mut Value) -> Result<(), CoreError> {
    // Each push-button element and its branch; the buttons each branch gets; the branches left empty.
    let mut owner: HashMap<Id, Id> = HashMap::new();
    let mut buttons: HashMap<Id, u32> = HashMap::new();
    let mut gone: HashSet<Id> = HashSet::new();
    let circuits = doc
        .get_mut("circuits")
        .and_then(Value::as_array_mut)
        .ok_or(CoreError::FileDamaged)?;
    for c in circuits.iter_mut() {
        let Some(branches) = c.get_mut("branches").and_then(Value::as_array_mut) else {
            continue;
        };
        let mut kept = Vec::with_capacity(branches.len());
        for mut b in branches.drain(..) {
            let id = id_of(b.get("id").ok_or(CoreError::FileDamaged)?)?;
            let items = b
                .get_mut("items")
                .and_then(Value::as_array_mut)
                .ok_or(CoreError::FileDamaged)?;
            let mut found: Vec<(Id, u32)> = Vec::new();
            let mut rest = Vec::with_capacity(items.len());
            for item in items.drain(..) {
                if item.get("kind").and_then(Value::as_str) == Some("control_pushbutton") {
                    let n = item
                        .get("buttons")
                        .and_then(Value::as_u64)
                        .unwrap_or(1)
                        .clamp(1, 6) as u32;
                    found.push((id_of(item.get("id").ok_or(CoreError::FileDamaged)?)?, n));
                } else {
                    rest.push(item);
                }
            }
            *items = rest;
            for (p, _) in &found {
                owner.insert(*p, id);
            }
            if found.is_empty() {
                kept.push(b);
                continue;
            }
            if items.is_empty() {
                gone.insert(id);
                continue;
            }
            buttons.insert(id, found.iter().map(|(_, n)| n).sum());
            b["device"] = Value::from("teleswitch");
            kept.push(b);
        }
        *branches = kept;
    }

    // Symbols of push-buttons on the plan: symbols of the buttons of their branch, as many as there were.
    let mut placed: HashMap<Id, u32> = HashMap::new();
    if let Some(floors) = doc.get_mut("floors").and_then(Value::as_array_mut) {
        for f in floors.iter_mut() {
            let Some(placements) = f.get_mut("placements").and_then(Value::as_array_mut) else {
                continue;
            };
            let mut kept = Vec::with_capacity(placements.len());
            for mut p in placements.drain(..) {
                let what = p.get("what").ok_or(CoreError::FileDamaged)?;
                let pushbutton = what.get("t").and_then(Value::as_str) == Some("point")
                    && what
                        .get("point")
                        .map(id_of)
                        .transpose()?
                        .is_some_and(|id| owner.contains_key(&id));
                if !pushbutton {
                    kept.push(p);
                    continue;
                }
                let branch = owner[&what
                    .get("point")
                    .map(id_of)
                    .transpose()?
                    .ok_or(CoreError::FileDamaged)?];
                let n = placed.entry(branch).or_insert(0);
                // A branch that went had nothing to switch; more symbols than a teleswitch may have buttons cannot be.
                if gone.contains(&branch) || *n >= MAX_BUTTONS as u32 {
                    continue;
                }
                *n += 1;
                p["what"] = serde_json::json!({ "t": "button", "branch": branch });
                kept.push(p);
            }
            *placements = kept;
        }
    }
    let circuits = doc
        .get_mut("circuits")
        .and_then(Value::as_array_mut)
        .ok_or(CoreError::FileDamaged)?;
    for b in circuits
        .iter_mut()
        .filter_map(|c| c.get_mut("branches").and_then(Value::as_array_mut))
        .flatten()
    {
        let id = id_of(b.get("id").ok_or(CoreError::FileDamaged)?)?;
        if let Some(n) = buttons.get(&id) {
            let n = (*n)
                .max(placed.get(&id).copied().unwrap_or(0))
                .clamp(1, MAX_BUTTONS as u32);
            b["buttons"] = Value::from(n);
        } else if b.get("device").and_then(Value::as_str) == Some("teleswitch") {
            // A teleswitch without a push-button element (format 16 only said it lacked some): the usual two.
            b["buttons"] = Value::from(DEFAULT_BUTTONS);
        }
    }
    Ok(())
}

/// Format 17 to 18: nothing changes, the new fields are empty (`Point::note`, `volts_in`, `volts_out`, `power_w`).
/// What an older format could not hold is refused, so that no file enters the current format with what no version
/// of its own format ever wrote: a note, a transformer or its values in a document older than format 18 is damage.
pub fn to_18(doc: &Value) -> Result<(), CoreError> {
    let circuits = doc
        .get("circuits")
        .and_then(Value::as_array)
        .ok_or(CoreError::FileDamaged)?;
    for c in circuits {
        let branches = c
            .get("branches")
            .and_then(Value::as_array)
            .into_iter()
            .flatten();
        for item in branches
            .filter_map(|b| b.get("items").and_then(Value::as_array))
            .flatten()
        {
            let new = ["note", "volts_in", "volts_out", "power_w"]
                .iter()
                .any(|k| item.get(*k).is_some());
            if new || item.get("kind").and_then(Value::as_str) == Some("transformer") {
                return Err(CoreError::FileDamaged);
            }
        }
    }
    Ok(())
}

/// Format 18 to 19: nothing changes; a timer keeps no push-button, a socket stays unswitched. As for `to_18`, what only
/// format 19 writes is damage in an older document: the 2 x 230 V network, a residual current device of 10 mA or 16 A,
/// a pull-cord switch, a hob, a whirlpool bath, a socket marked `controlled`, push-buttons on a timer.
pub fn to_19(doc: &Value) -> Result<(), CoreError> {
    if doc.get("network").and_then(Value::as_str) == Some("bi230") {
        return Err(CoreError::FileDamaged);
    }
    let differentials = doc
        .get("differentials")
        .and_then(Value::as_array)
        .into_iter()
        .flatten();
    for d in differentials {
        if d.get("sensitivity_ma").and_then(Value::as_u64) == Some(10)
            || d.get("rating_a").and_then(Value::as_u64) == Some(16)
        {
            return Err(CoreError::FileDamaged);
        }
    }
    let circuits = doc
        .get("circuits")
        .and_then(Value::as_array)
        .ok_or(CoreError::FileDamaged)?;
    for b in circuits
        .iter()
        .filter_map(|c| c.get("branches").and_then(Value::as_array))
        .flatten()
    {
        let timer = b.get("device").and_then(Value::as_str) == Some("timer");
        if timer
            && b.get("buttons")
                .and_then(Value::as_u64)
                .is_some_and(|n| n > 0)
        {
            return Err(CoreError::FileDamaged);
        }
        for item in b
            .get("items")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let new_kind = matches!(
                item.get("kind").and_then(Value::as_str),
                Some("hob" | "whirlpool" | "control_pull")
            );
            if new_kind || item.get("controlled").is_some() {
                return Err(CoreError::FileDamaged);
            }
        }
    }
    Ok(())
}

/// Format 19 to 20: nothing moves. A file that says it is older cannot hold what only format 20 writes (the name of a
/// differential, the material of a conduit, a waterproof light, the bipolar dimmer, the beacon, pictures and zones on
/// the plan): such a file is damaged, not repaired.
pub fn to_20(doc: &Value) -> Result<(), CoreError> {
    let differentials = doc
        .get("differentials")
        .and_then(Value::as_array)
        .into_iter()
        .flatten();
    if differentials.into_iter().any(|d| d.get("name").is_some()) {
        return Err(CoreError::FileDamaged);
    }
    let circuits = doc
        .get("circuits")
        .and_then(Value::as_array)
        .ok_or(CoreError::FileDamaged)?;
    if circuits.iter().any(|c| c.get("conduit").is_some()) {
        return Err(CoreError::FileDamaged);
    }
    for b in circuits
        .iter()
        .filter_map(|c| c.get("branches").and_then(Value::as_array))
        .flatten()
    {
        for item in b
            .get("items")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let kind = item.get("kind").and_then(Value::as_str).unwrap_or_default();
            let wet_light =
                kind != "socket" && item.get("waterproof").and_then(Value::as_bool) == Some(true);
            if wet_light || matches!(kind, "beacon" | "control_dimmer_bipolar") {
                return Err(CoreError::FileDamaged);
            }
        }
    }
    let floors = doc
        .get("floors")
        .and_then(Value::as_array)
        .into_iter()
        .flatten();
    if floors
        .into_iter()
        .any(|f| f.get("images").is_some() || f.get("zones").is_some())
    {
        return Err(CoreError::FileDamaged);
    }
    Ok(())
}

/// Format 20 to 21: a cable in a conduit is no longer a laying of its own. "conduit_embedded" (C8) becomes "embedded"
/// in a conduit, "conduit" (C4) "surface" in a conduit, as the export to Trikker already read them; the material of
/// the conduit stays. On a circuit, a stretch, the supply and the street cable. A file that says it is older cannot
/// hold `in_conduit` nor `Meta::milliamps`: such a file is damaged, not repaired.
pub fn to_21(doc: &mut Value) -> Result<(), CoreError> {
    fn one(cable: &mut Value) -> Result<(), CoreError> {
        let Some(map) = cable.as_object_mut() else {
            return Ok(());
        };
        if map.contains_key("in_conduit") {
            return Err(CoreError::FileDamaged);
        }
        let old = map
            .get("laying")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if let Some((_, laying)) = crate::catalog::OLD_CONDUIT_LAYINGS
            .iter()
            .find(|(from, _)| *from == old)
        {
            map.insert("laying".into(), Value::from(*laying));
            map.insert("in_conduit".into(), Value::Bool(true));
        }
        Ok(())
    }
    if doc.get("meta").and_then(|m| m.get("milliamps")).is_some() {
        return Err(CoreError::FileDamaged);
    }
    if let Some(supply) = doc.get_mut("supply") {
        if let Some(street) = supply.get_mut("street") {
            one(street)?;
        }
        one(supply)?;
    }
    for c in doc
        .get_mut("circuits")
        .and_then(Value::as_array_mut)
        .into_iter()
        .flatten()
    {
        for b in c
            .get_mut("branches")
            .and_then(Value::as_array_mut)
            .into_iter()
            .flatten()
        {
            if let Some(segment) = b.get_mut("segment") {
                one(segment)?;
            }
        }
        one(c)?;
    }
    Ok(())
}
