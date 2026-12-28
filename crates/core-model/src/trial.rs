//! Trying out the installation (`docs/adr/0052-essai-de-l-installation.md`): arm and cut the differentials and the
//! breakers, press a test button, flip the switches, and see what gets power. The state of a trial is not the
//! document: it is kept beside it by the engine, never saved, never undone. What gets power is computed here, from
//! the document as drawn: the chain of boards, differentials and breakers, the groups of controls
//! (`Branch::groups`) and what a board device drives (`Branch::driven`). It follows the drawing, not the real
//! wiring, and checks no rule.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::catalog;
use crate::command::CoreError;
use crate::fault::{self, Fault, Leak, Reading};
use crate::load::{self, Flow, Strain};
use crate::model::{Branch, Circuit, Document, Id, Point, Role};
use crate::situation::{self, Situation};

/// Where a trial stands. A new one has every differential and breaker armed, every switch open and every board
/// device at rest. Ids no longer in the document are ignored.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct State {
    /// Differentials and circuits (their breaker) that are off, and what tripped them; `None` when cut by hand.
    open: BTreeMap<Id, Option<Trip>>,
    /// Contacts of a control that were flipped, by point; a control left out has all its contacts at rest.
    ways: BTreeMap<Id, Vec<bool>>,
    /// Board devices moved away from their rest position, by branch.
    devices: BTreeMap<Id, bool>,
    /// Where a dimmer is set, in percent; one left out is at 100.
    levels: BTreeMap<Id, u8>,
    /// Appliances switched on or off, by point; one left out follows `runs`.
    loads: BTreeMap<Id, bool>,
    /// Circuits with the extra appliance of `load::PLUGGED_W` on one of their free sockets.
    plugged: BTreeSet<Id>,
    /// Faults simulated, by circuit.
    faults: BTreeMap<Id, Fault>,
    /// The circuit whose fault is to be found, and whether it was.
    hunt: Option<(Id, bool)>,
}

/// What a click of the trial acts on.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum Part {
    /// Arm or cut a differential, or the breaker of a circuit (`id` is a differential or a circuit).
    Protection { id: Id },
    /// The test button of a differential, or of the residual current function of a circuit's breaker: it trips.
    Test { id: Id },
    /// Flip the contact `way` of a control (`ways`).
    Way { point: Id, way: u8 },
    /// Work the board device of a branch: a push-button of its teleswitch or of its timer, or the device itself.
    Device { branch: Id },
    /// Set a dimmer to `percent` (1 to 100): it also closes, as turning its knob does.
    Level { point: Id, percent: u8 },
    /// Switch an appliance on or off. A light has no such switch: its controls do it.
    Load { point: Id },
    /// Plug the extra appliance into a free socket of the circuit, or unplug it.
    Plug { circuit: Id },
    /// The delay of an overload is over: the breaker of the circuit opens, if it still draws that much.
    Overload { circuit: Id },
    /// Simulate a fault on a circuit, or take it away.
    Fault { circuit: Id, fault: Option<Fault> },
    /// Start over with a ready-made situation; `pick` is any number, to choose the circuit of a hunt.
    Situation { key: Situation, pick: u32 },
}

/// What tripped a protection.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum Trip {
    /// Its test button.
    Test,
    /// The breaker of a circuit that drew too much.
    Overload,
    /// A leak to earth of `ma` behind it, all its circuits together.
    Leak { ma: u32 },
    /// A short circuit on its circuit.
    Short,
}

/// A protection that tripped, and through what.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Tripped {
    pub id: Id,
    pub by: Trip,
}

/// Why an element gets no power: the first thing that cuts it, from the meter down.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum Cause {
    /// A differential is cut.
    Differential { id: Id },
    /// A differential, or the residual current function of a circuit's breaker (`id` is then the circuit), tripped
    /// through its test button.
    Tested { id: Id },
    /// The breaker of a circuit is cut: the circuit itself, or the feed of the sub-board it sits in.
    Breaker { circuit: Id },
    /// The breaker of a circuit opened on an overload.
    Overload { circuit: Id },
    /// A differential, or the breaker of a circuit with a residual current function (`id` is then the circuit),
    /// tripped on a leak to earth.
    Leak { id: Id },
    /// The breaker of a circuit opened on a short circuit.
    Short { circuit: Id },
    /// The board device of the branch is open.
    Device { branch: Id },
    /// A control of its group is open.
    Control { point: Id },
}

/// An element that gets no power, and why.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Off {
    pub point: Id,
    pub cause: Cause,
}

impl Cause {
    /// The protection it names, if it is one: a differential, or the circuit of a breaker.
    fn protection(self) -> Option<Id> {
        match self {
            Cause::Differential { id } | Cause::Tested { id } | Cause::Leak { id } => Some(id),
            Cause::Breaker { circuit } | Cause::Overload { circuit } | Cause::Short { circuit } => {
                Some(circuit)
            }
            Cause::Device { .. } | Cause::Control { .. } => None,
        }
    }
}

/// A differential or a circuit (`id`) with no power behind it, and the first protection that cuts it, from the meter
/// down: itself, or one above it.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Cut {
    pub id: Id,
    pub cause: Cause,
}

/// The contacts of a control: `true` when flipped away from rest (`ways`).
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Contacts {
    pub point: Id,
    pub flipped: Vec<bool>,
}

/// Whether the board device of a branch is closed.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct DeviceState {
    pub branch: Id,
    pub on: bool,
}

/// How bright a dimmer lets its lamps be, or how bright a lamp is, in percent.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Level {
    pub point: Id,
    pub percent: u8,
}

/// Something that draws power on a circuit, or could.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Load {
    pub circuit: Id,
    /// The element, or `null` for the extra appliance one can plug in.
    pub point: Option<Id>,
    /// Its usual power, all its identical items together (`load::watts`).
    pub watts: u32,
    /// Its own switch, whether or not power reaches it.
    pub on: bool,
    /// What it draws now, in watts.
    pub draws: u32,
}

/// What a trial shows (`View.trial`), every list in the order of the document.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Power {
    /// Differentials and circuits (their breaker) that are off.
    pub open: Vec<Id>,
    /// Those of `open` that opened by themselves; the others were cut by hand.
    pub tripped: Vec<Tripped>,
    /// Every differential, then every circuit, with no power behind it.
    pub cut: Vec<Cut>,
    /// Boards that get power.
    pub boards: Vec<Id>,
    /// Circuits that get power.
    pub circuits: Vec<Id>,
    /// Elements of the branches that get power: lights lit, sockets live, appliances running. Controls are never in
    /// it: their state is in `controls`.
    pub on: Vec<Id>,
    /// Every other element, with the first thing that cuts it.
    pub off: Vec<Off>,
    pub controls: Vec<Contacts>,
    pub devices: Vec<DeviceState>,
    /// Every dimmer, and where it is set.
    pub dimmers: Vec<Level>,
    /// Elements of `on` that a dimmer holds below 100 %.
    pub dimmed: Vec<Level>,
    /// Everything that draws power, or could, circuit after circuit.
    pub loads: Vec<Load>,
    /// The current through every differential, then every breaker.
    pub flows: Vec<Flow>,
    /// The current from the meter.
    pub supply: Option<Flow>,
    /// The circuits with a simulated fault, whether or not they have power.
    pub faults: Vec<Faulty>,
    /// What leaks through each protection that sees it.
    pub leaks: Vec<Leak>,
    /// What a measure shows on each circuit.
    pub readings: Vec<Reading>,
    /// The situations this project allows.
    pub situations: Vec<Offer>,
    /// The fault to find, when one is hidden: it is then left out of `faults`.
    pub hunt: Option<Hunt>,
}

/// A situation the project allows, and the circuit to look at once it is set up.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Offer {
    pub key: Situation,
    pub target: Option<Id>,
}

/// A search for the circuit that leaks.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Hunt {
    /// The differential it opens.
    pub differential: Id,
    /// The circuit, once every other one behind that differential has power again.
    pub found: Option<Id>,
}

/// A circuit with a simulated fault.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Faulty {
    pub circuit: Id,
    pub fault: Fault,
}

/// How many contacts a control has: two ends and its intermediates for a two-way switch, one per output for a
/// double switch, one for anything else.
pub fn ways(p: &Point) -> usize {
    match p.kind.as_str() {
        "control_two_way" => 2 + p.intermediates as usize,
        "control_double" => 2,
        _ => 1,
    }
}

fn is_dimmer(p: &Point) -> bool {
    matches!(p.kind.as_str(), "control_dimmer" | "control_dimmer_bipolar")
}

/// Where a board device stands at the start of a trial: a load shedder is closed at rest, every other one open.
fn rest(device: &str) -> bool {
    device == "load_shedder"
}

/// The trip-free residual current function: a differential, or a circuit whose breaker has one.
fn testable(doc: &Document, id: Id) -> bool {
    doc.differential(id).is_some() || doc.circuit(id).is_some_and(|c| c.rcd.is_some())
}

impl State {
    /// Applies one click of the trial. Refuses a part the document does not have.
    pub fn flip(&mut self, doc: &Document, part: Part) -> Result<(), CoreError> {
        match part {
            Part::Protection { id } => {
                if doc.differential(id).is_none() && doc.circuit(id).is_none() {
                    return Err(CoreError::InvalidValue);
                }
                if self.open.remove(&id).is_none() {
                    self.open.insert(id, None);
                }
            }
            Part::Test { id } => {
                if !testable(doc, id) {
                    return Err(CoreError::InvalidValue);
                }
                // Pressing the test button of a device that is already off, or that gets no power, does nothing.
                if self.above(doc, id).is_none() {
                    self.open.entry(id).or_insert(Some(Trip::Test));
                }
            }
            Part::Way { point, way } => {
                let p = doc.point(point).ok_or(CoreError::UnknownPoint)?;
                let n = ways(p);
                if !p.is_control() || way as usize >= n {
                    return Err(CoreError::InvalidValue);
                }
                let flipped = self.ways.entry(point).or_insert_with(|| vec![false; n]);
                flipped.resize(n, false);
                flipped[way as usize] = !flipped[way as usize];
            }
            Part::Device { branch } => {
                let b = doc.branch(branch).ok_or(CoreError::UnknownBranch)?;
                let Some(device) = b.device.as_deref() else {
                    return Err(CoreError::InvalidValue);
                };
                let on = self.device_on(branch, device);
                self.devices.insert(branch, !on);
            }
            Part::Level { point, percent } => {
                let p = doc.point(point).ok_or(CoreError::UnknownPoint)?;
                if !is_dimmer(p) || !(1..=100).contains(&percent) {
                    return Err(CoreError::InvalidValue);
                }
                self.levels.insert(point, percent);
                self.ways.insert(point, vec![true]);
            }
            Part::Load { point } => {
                let (c, b, i) = place(doc, point).ok_or(CoreError::UnknownPoint)?;
                let p = &b.items[i];
                let light = catalog::kind(&p.kind).is_some_and(|k| k.light);
                if light || load::watts(&p.kind, c.three_phase) == 0 {
                    return Err(CoreError::InvalidValue);
                }
                let on = self.runs(b, p);
                self.loads.insert(point, !on);
            }
            Part::Plug { circuit } => {
                let c = doc.circuit(circuit).ok_or(CoreError::UnknownCircuit)?;
                if free_sockets(c).is_empty() {
                    return Err(CoreError::InvalidValue);
                }
                if !self.plugged.remove(&circuit) {
                    self.plugged.insert(circuit);
                }
            }
            Part::Overload { circuit } => {
                doc.circuit(circuit).ok_or(CoreError::UnknownCircuit)?;
                // Unplugged in the meantime, or already off: nothing to open.
                let trips = power(doc, self)
                    .flows
                    .iter()
                    .any(|f| f.id == circuit && f.strain == Strain::Trips);
                if trips {
                    self.open.entry(circuit).or_insert(Some(Trip::Overload));
                }
            }
            Part::Fault { circuit, fault } => {
                doc.circuit(circuit).ok_or(CoreError::UnknownCircuit)?;
                if matches!(self.hunt, Some((_, false))) {
                    return Err(CoreError::InvalidValue);
                }
                match fault {
                    Some(f) if f.known() => self.faults.insert(circuit, f),
                    Some(_) => return Err(CoreError::InvalidValue),
                    None => self.faults.remove(&circuit),
                };
            }
            Part::Situation { key, pick } => {
                let set = situation::setup(doc, key, pick).ok_or(CoreError::InvalidValue)?;
                *self = State {
                    loads: set.loads.into_iter().map(|id| (id, true)).collect(),
                    plugged: set.plugged.into_iter().collect(),
                    faults: set.fault.into_iter().collect(),
                    hunt: set.fault.filter(|_| set.hidden).map(|(c, _)| (c, false)),
                    ..State::default()
                };
            }
        }
        self.settle(doc);
        self.search(doc);
        Ok(())
    }

    /// The faults of the circuits that have power, in the order of the letters.
    fn live_faults(&self, doc: &Document) -> Vec<(Id, Fault)> {
        if self.faults.is_empty() {
            return Vec::new();
        }
        doc.ordered_circuits()
            .into_iter()
            .filter(|c| self.circuit_cause(doc, c, 0).is_none())
            .filter_map(|c| Some((c.id, *self.faults.get(&c.id)?)))
            .collect()
    }

    /// A hunt is over when every circuit behind the differential has power, but the one that leaks.
    fn search(&mut self, doc: &Document) {
        let Some((leaking, false)) = self.hunt else {
            return;
        };
        let Some(holder) = doc.circuit(leaking).map(|c| c.differential) else {
            self.hunt = None;
            return;
        };
        let found = doc
            .circuits
            .iter()
            .filter(|c| c.differential == holder)
            .all(|c| self.circuit_cause(doc, c, 0).is_none() != (c.id == leaking));
        self.hunt = Some((leaking, found));
    }

    /// Opens what the faults open, one protection after the other, until nothing more moves. Arming again with the
    /// fault still there trips again.
    fn settle(&mut self, doc: &Document) {
        for _ in 0..=doc.circuits.len() + doc.differentials.len() {
            let Some((id, fault)) = fault::next_trip(doc, &self.live_faults(doc)) else {
                return;
            };
            let by = match fault {
                Fault::Leak { ma } => Trip::Leak { ma },
                Fault::Short => Trip::Short,
            };
            self.open.insert(id, Some(by));
        }
    }

    /// Whether the appliance `p` of `b` is switched on: as set, else on when it runs all day (`load::always`) or when a
    /// control or a board device works it.
    fn runs(&self, b: &Branch, p: &Point) -> bool {
        self.loads.get(&p.id).copied().unwrap_or_else(|| {
            load::always(&p.kind)
                || b.device.is_some() && b.driven().contains(&p.id)
                || b.groups().iter().any(|g| g.served().any(|x| *x == p.id))
        })
    }

    fn device_on(&self, branch: Id, device: &str) -> bool {
        self.devices.get(&branch).copied().unwrap_or(rest(device))
    }

    fn flipped(&self, p: &Point) -> Vec<bool> {
        let mut out = self.ways.get(&p.id).cloned().unwrap_or_default();
        out.resize(ways(p), false);
        out
    }

    /// Whether the control `p` lets power through to `output` (1 or 2, the outputs of a double switch). A two-way
    /// switch with its intermediates closes when an odd number of its contacts were flipped, as a real one does.
    fn passes(&self, p: &Point, output: u8) -> bool {
        let f = self.flipped(p);
        match p.kind.as_str() {
            "control_two_way" => f.iter().filter(|x| **x).count() % 2 == 1,
            "control_double" => f[if output == 2 { 1 } else { 0 }],
            _ => f[0],
        }
    }

    fn level(&self, p: &Point) -> u8 {
        self.levels.get(&p.id).copied().unwrap_or(100)
    }

    /// How bright the dimmers of its group let `point` be; two in a row multiply.
    fn brightness(&self, b: &Branch, point: Id) -> u8 {
        let share = b
            .groups()
            .iter()
            .filter(|g| g.served().any(|x| *x == point))
            .flat_map(|g| g.controls.clone())
            .filter_map(|id| b.items.iter().find(|x| x.id == id))
            .filter(|c| is_dimmer(c))
            .fold(100, |k, c| k * u32::from(self.level(c)) / 100);
        share.max(1) as u8
    }

    /// Why a circuit gets no power, if it gets none: the feed of its board first, then its differentials from the
    /// head down, then its own breaker. `depth` bounds the climb through the boards of a damaged document.
    fn circuit_cause(&self, doc: &Document, c: &Circuit, depth: usize) -> Option<Cause> {
        self.holder_cause(doc, doc.board_of(c), c.differential, depth)
            .or_else(|| self.own_cause(doc, c.id))
    }

    /// What cuts a protection itself, whatever is above it.
    fn own_cause(&self, doc: &Document, id: Id) -> Option<Cause> {
        self.open.get(&id).map(|by| match by {
            Some(Trip::Test) => Cause::Tested { id },
            Some(Trip::Overload) => Cause::Overload { circuit: id },
            Some(Trip::Leak { .. }) => Cause::Leak { id },
            Some(Trip::Short) => Cause::Short { circuit: id },
            None if doc.circuit(id).is_some() => Cause::Breaker { circuit: id },
            None => Cause::Differential { id },
        })
    }

    /// Why nothing comes out of `holder`, a differential of `board` or the board itself.
    fn holder_cause(
        &self,
        doc: &Document,
        board: Option<Id>,
        holder: Id,
        depth: usize,
    ) -> Option<Cause> {
        if depth > doc.boards.len() + 1 {
            return None;
        }
        let feed = board
            .and_then(|b| doc.board(b))
            .and_then(|b| b.feed)
            .and_then(|f| doc.circuit(f));
        if let Some(cause) = feed.and_then(|f| self.circuit_cause(doc, f, depth + 1)) {
            return Some(cause);
        }
        let mut chain = Vec::new();
        let mut at = doc.differential(holder);
        while let Some(d) = at {
            if chain.len() > doc.differentials.len() {
                break;
            }
            chain.push(d.id);
            at = d.parent.and_then(|p| doc.differential(p));
        }
        chain
            .into_iter()
            .rev()
            .find_map(|id| self.own_cause(doc, id))
    }

    /// What cuts a protection from above, its own lever left out.
    fn above(&self, doc: &Document, id: Id) -> Option<Cause> {
        let cause = match (doc.differential(id), doc.circuit(id)) {
            (Some(d), _) => self.holder_cause(doc, Some(d.board), d.parent.unwrap_or(d.board), 0),
            (_, Some(c)) => self.holder_cause(doc, doc.board_of(c), c.differential, 0),
            _ => None,
        };
        cause.filter(|c| c.protection() != Some(id))
    }

    /// Why each element of a branch (controls left out) gets no power, in order, given that of its circuit.
    fn branch_causes(&self, b: &Branch, circuit: Option<Cause>) -> Vec<(Id, Option<Cause>)> {
        let roles = b.roles();
        let groups = b.groups();
        let driven = b.driven();
        let device_off = b
            .device
            .as_deref()
            .is_some_and(|d| !self.device_on(b.id, d));
        let mut out: Vec<(Id, Option<Cause>)> = Vec::with_capacity(b.items.len());
        let cause_of = |out: &[(Id, Option<Cause>)], id: Id| {
            out.iter().find(|(p, _)| *p == id).and_then(|(_, c)| *c)
        };
        let mut transformer: Option<Id> = None;
        for (p, role) in b.items.iter().zip(roles) {
            if role == Role::Control {
                continue;
            }
            let mut cause = circuit;
            if cause.is_none() && device_off && driven.contains(&p.id) {
                cause = Some(Cause::Device { branch: b.id });
            }
            if cause.is_none() {
                cause = match role {
                    Role::Plugged { socket } => cause_of(&out, socket),
                    Role::Behind => transformer.and_then(|t| cause_of(&out, t)),
                    _ => None,
                };
            }
            if cause.is_none() {
                if let Some(g) = groups.iter().find(|g| g.served().any(|x| *x == p.id)) {
                    let output = if g.out2.contains(&p.id) { 2 } else { 1 };
                    cause = g
                        .controls
                        .iter()
                        .filter_map(|id| b.items.iter().find(|x| x.id == *id))
                        .find(|c| !self.passes(c, output))
                        .map(|c| Cause::Control { point: c.id });
                }
            }
            out.push((p.id, cause));
            if p.is_transformer() {
                transformer = Some(p.id);
            }
        }
        out
    }
}

/// Where a point stands: its circuit, its branch and its place on it.
fn place(doc: &Document, point: Id) -> Option<(&Circuit, &Branch, usize)> {
    doc.circuits.iter().find_map(|c| {
        c.branches.iter().find_map(|b| {
            let i = b.items.iter().position(|p| p.id == point)?;
            Some((c, b, i))
        })
    })
}

/// The sockets of a circuit with nothing plugged into them on the drawing, those behind a transformer left out.
pub(crate) fn free_sockets(c: &Circuit) -> Vec<Id> {
    let mut out = Vec::new();
    for b in &c.branches {
        let roles = b.roles();
        let taken = |id: Id| {
            roles
                .iter()
                .any(|r| matches!(r, Role::Plugged { socket } if *socket == id))
        };
        for (p, role) in b.items.iter().zip(&roles) {
            if p.kind == "socket" && *role == Role::Load && !taken(p.id) {
                out.push(p.id);
            }
        }
    }
    out
}

/// What gets power in the document under the trial `state`.
pub fn power(doc: &Document, state: &State) -> Power {
    let mut out = Power::default();
    for d in &doc.differentials {
        if let Some(cause) = state.holder_cause(doc, Some(d.board), d.id, 0) {
            out.cut.push(Cut { id: d.id, cause });
        }
    }
    let circuits = doc.ordered_circuits();
    let protections = doc.differentials.iter().map(|d| d.id);
    for id in protections.chain(circuits.iter().map(|c| c.id)) {
        if let Some(by) = state.open.get(&id) {
            out.open.push(id);
            if let Some(by) = *by {
                out.tripped.push(Tripped { id, by });
            }
        }
    }
    for b in &doc.boards {
        let fed = match b.feed {
            None => true,
            Some(f) => doc
                .circuit(f)
                .is_some_and(|f| state.circuit_cause(doc, f, 0).is_none()),
        };
        if fed {
            out.boards.push(b.id);
        }
    }
    let mut drawn = BTreeMap::new();
    for c in circuits {
        let cause = state.circuit_cause(doc, c, 0);
        let fault = state.faults.get(&c.id).copied();
        let hidden = state.hunt == Some((c.id, false));
        if let Some(fault) = fault.filter(|_| !hidden) {
            out.faults.push(Faulty {
                circuit: c.id,
                fault,
            });
        }
        let powered = cause.is_none();
        out.readings.push(fault::reading(doc, c.id, powered, fault));
        let first = out.loads.len();
        match cause {
            None => out.circuits.push(c.id),
            Some(cause) => out.cut.push(Cut { id: c.id, cause }),
        }
        for b in &c.branches {
            for (point, why) in state.branch_causes(b, cause) {
                match why {
                    None => {
                        out.on.push(point);
                        let percent = state.brightness(b, point);
                        if percent < 100 {
                            out.dimmed.push(Level { point, percent });
                        }
                    }
                    Some(cause) => out.off.push(Off { point, cause }),
                }
            }
            for p in b.items.iter().filter(|p| p.is_control()) {
                out.controls.push(Contacts {
                    point: p.id,
                    flipped: state.flipped(p),
                });
                if is_dimmer(p) {
                    out.dimmers.push(Level {
                        point: p.id,
                        percent: state.level(p),
                    });
                }
            }
            if let Some(d) = b.device.as_deref() {
                out.devices.push(DeviceState {
                    branch: b.id,
                    on: state.device_on(b.id, d),
                });
            }
            for p in &b.items {
                let watts = load::watts(&p.kind, c.three_phase) * p.quantity;
                if watts == 0 {
                    continue;
                }
                let on = state.runs(b, p);
                let share = u32::from(state.brightness(b, p.id));
                out.loads.push(Load {
                    circuit: c.id,
                    point: Some(p.id),
                    watts,
                    on,
                    draws: if on && out.on.contains(&p.id) {
                        watts * share / 100
                    } else {
                        0
                    },
                });
            }
        }
        let free = free_sockets(c);
        if !free.is_empty() {
            let on = state.plugged.contains(&c.id);
            out.loads.push(Load {
                circuit: c.id,
                point: None,
                watts: load::PLUGGED_W,
                on,
                draws: if on && free.iter().any(|id| out.on.contains(id)) {
                    load::PLUGGED_W
                } else {
                    0
                },
            });
        }
        let draws: u32 = out.loads[first..].iter().map(|l| l.draws).sum();
        drawn.insert(c.id, f64::from(draws));
    }
    let (flows, supply) = load::flows(doc, &drawn);
    out.flows = flows;
    out.supply = Some(supply);
    out.situations = situation::ALL
        .into_iter()
        .filter_map(|key| {
            let target = situation::setup(doc, key, 0)?.target;
            Some(Offer { key, target })
        })
        .collect();
    out.hunt = state.hunt.and_then(|(c, found)| {
        Some(Hunt {
            differential: doc.circuit(c)?.differential,
            found: found.then_some(c),
        })
    });
    out.leaks = fault::leaks(doc, &state.live_faults(doc));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Board, DifferentialType, Rcd};

    /// A new document (a 300 mA head, a 30 mA under it) with one circuit under the 30 mA holding `items` on one
    /// branch. Answers the document and the ids of the items, in order.
    fn one_branch(kinds: &[&str]) -> (Document, Vec<Id>) {
        let mut doc = Document::new();
        let under = doc.differentials[1].id;
        let c = doc.fresh_id();
        let b = doc.fresh_id();
        let mut items = Vec::new();
        for k in kinds {
            let id = doc.fresh_id();
            items.push(Point::new(id, k));
        }
        let ids = items.iter().map(|p| p.id).collect();
        let mut circuit = Circuit::new(c, under);
        circuit.branches.push(Branch::new(b, items));
        doc.circuits.push(circuit);
        (doc, ids)
    }

    fn lit(doc: &Document, s: &State, id: Id) -> bool {
        power(doc, s).on.contains(&id)
    }

    fn cause(doc: &Document, s: &State, id: Id) -> Option<Cause> {
        power(doc, s)
            .off
            .iter()
            .find(|o| o.point == id)
            .map(|o| o.cause)
    }

    #[test]
    fn a_fresh_trial_lights_nothing_but_powers_sockets_and_plain_appliances() {
        let (doc, ids) = one_branch(&["control_switch", "light", "socket", "fridge"]);
        let s = State::default();
        let p = power(&doc, &s);
        assert!(!p.on.contains(&ids[1]), "the light waits for its switch");
        assert_eq!(
            cause(&doc, &s, ids[1]),
            Some(Cause::Control { point: ids[0] })
        );
        assert!(p.on.contains(&ids[2]), "the socket is live");
        assert!(p.on.contains(&ids[3]), "the fridge is plugged into it");
        assert!(p.open.is_empty() && p.tripped.is_empty());
        assert_eq!(p.circuits, vec![doc.circuits[0].id]);
        assert_eq!(p.boards, vec![doc.main_board()]);
        assert!(
            !p.on.contains(&ids[0]),
            "a control is never listed as powered"
        );
    }

    #[test]
    fn a_switch_lights_its_lamp_and_puts_it_out_again() {
        let (doc, ids) = one_branch(&["control_switch", "light"]);
        let mut s = State::default();
        let flip = Part::Way {
            point: ids[0],
            way: 0,
        };
        s.flip(&doc, flip).unwrap();
        assert!(lit(&doc, &s, ids[1]));
        s.flip(&doc, flip).unwrap();
        assert!(!lit(&doc, &s, ids[1]));
    }

    #[test]
    fn a_dimmer_sets_how_bright_its_lamp_is_and_keeps_its_place_when_switched_off() {
        let (doc, ids) = one_branch(&["control_dimmer", "light", "socket"]);
        let mut s = State::default();
        let set = |percent| Part::Level {
            point: ids[0],
            percent,
        };
        let level = |percent| Level {
            point: ids[1],
            percent,
        };
        assert_eq!(power(&doc, &s).dimmers[0].percent, 100);
        s.flip(&doc, set(30)).unwrap();
        let p = power(&doc, &s);
        assert!(p.on.contains(&ids[1]), "setting it lights the lamp");
        assert_eq!(p.dimmed, vec![level(30)], "the socket is not dimmed");
        let way = Part::Way {
            point: ids[0],
            way: 0,
        };
        s.flip(&doc, way).unwrap();
        let p = power(&doc, &s);
        assert!(!p.on.contains(&ids[1]) && p.dimmed.is_empty());
        s.flip(&doc, way).unwrap();
        assert_eq!(power(&doc, &s).dimmed, vec![level(30)]);
        for bad in [set(0), set(101)] {
            assert_eq!(s.flip(&doc, bad), Err(CoreError::InvalidValue));
        }
        let lamp = Part::Level {
            point: ids[1],
            percent: 50,
        };
        assert_eq!(s.flip(&doc, lamp), Err(CoreError::InvalidValue));
        s.flip(&doc, set(100)).unwrap();
        assert!(power(&doc, &s).dimmed.is_empty());
    }

    #[test]
    fn cutting_a_differential_cuts_what_hangs_under_it_and_the_head_comes_first() {
        let (doc, ids) = one_branch(&["socket"]);
        let head = doc.differentials[0].id;
        let under = doc.differentials[1].id;
        let mut s = State::default();
        s.flip(&doc, Part::Protection { id: under }).unwrap();
        assert_eq!(
            cause(&doc, &s, ids[0]),
            Some(Cause::Differential { id: under })
        );
        assert!(power(&doc, &s).circuits.is_empty());
        s.flip(&doc, Part::Protection { id: head }).unwrap();
        assert_eq!(
            cause(&doc, &s, ids[0]),
            Some(Cause::Differential { id: head }),
            "the first cut from the meter down"
        );
        s.flip(&doc, Part::Protection { id: head }).unwrap();
        s.flip(&doc, Part::Protection { id: under }).unwrap();
        assert!(lit(&doc, &s, ids[0]), "both armed again");
    }

    #[test]
    fn a_cut_breaker_cuts_its_circuit_only() {
        let (mut doc, ids) = one_branch(&["socket"]);
        let other = doc.fresh_id();
        let b = doc.fresh_id();
        let p = doc.fresh_id();
        let mut c = Circuit::new(other, doc.differentials[1].id);
        c.branches
            .push(Branch::new(b, vec![Point::new(p, "socket")]));
        doc.circuits.push(c);
        let mut s = State::default();
        s.flip(
            &doc,
            Part::Protection {
                id: doc.circuits[0].id,
            },
        )
        .unwrap();
        assert_eq!(
            cause(&doc, &s, ids[0]),
            Some(Cause::Breaker {
                circuit: doc.circuits[0].id
            })
        );
        assert!(lit(&doc, &s, p));
        assert_eq!(power(&doc, &s).open, vec![doc.circuits[0].id]);
    }

    #[test]
    fn the_test_button_trips_a_differential_and_arming_it_clears_the_test() {
        let (mut doc, ids) = one_branch(&["socket"]);
        let under = doc.differentials[1].id;
        let mut s = State::default();
        s.flip(&doc, Part::Test { id: under }).unwrap();
        assert_eq!(cause(&doc, &s, ids[0]), Some(Cause::Tested { id: under }));
        assert_eq!(
            power(&doc, &s).tripped,
            vec![Tripped {
                id: under,
                by: Trip::Test
            }]
        );
        s.flip(&doc, Part::Test { id: under }).unwrap();
        assert_eq!(
            power(&doc, &s).open,
            vec![under],
            "a tripped device stays off"
        );
        s.flip(&doc, Part::Protection { id: under }).unwrap();
        assert!(lit(&doc, &s, ids[0]));
        assert!(power(&doc, &s).tripped.is_empty());
        // A plain breaker has no test button; one with a residual current function has.
        let c = doc.circuits[0].id;
        assert_eq!(
            s.flip(&doc, Part::Test { id: c }),
            Err(CoreError::InvalidValue)
        );
        doc.circuits[0].rcd = Some(Rcd {
            sensitivity_ma: 30,
            kind: DifferentialType::A,
        });
        s.flip(&doc, Part::Test { id: c }).unwrap();
        assert_eq!(cause(&doc, &s, ids[0]), Some(Cause::Tested { id: c }));
    }

    #[test]
    fn a_sub_board_follows_its_feed() {
        let (mut doc, ids) = one_branch(&["socket"]);
        let feed = doc.fresh_id();
        doc.circuits
            .insert(0, Circuit::new(feed, doc.differentials[1].id));
        let board = doc.fresh_id();
        doc.boards.push(Board {
            id: board,
            name: String::new(),
            feed: Some(feed),
            row_modules: 13,
        });
        // The circuit of the socket now sits right on the sub-board's feed.
        doc.circuits[1].differential = board;
        let mut s = State::default();
        assert!(lit(&doc, &s, ids[0]));
        assert!(power(&doc, &s).boards.contains(&board));
        s.flip(&doc, Part::Protection { id: feed }).unwrap();
        assert_eq!(
            cause(&doc, &s, ids[0]),
            Some(Cause::Breaker { circuit: feed })
        );
        assert!(!power(&doc, &s).boards.contains(&board));
        s.flip(&doc, Part::Protection { id: feed }).unwrap();
        s.flip(
            &doc,
            Part::Protection {
                id: doc.differentials[0].id,
            },
        )
        .unwrap();
        assert_eq!(
            cause(&doc, &s, ids[0]),
            Some(Cause::Differential {
                id: doc.differentials[0].id
            }),
            "the differential above the feed"
        );
    }

    #[test]
    fn every_protection_without_power_says_what_cuts_it_and_its_test_button_is_dead() {
        let (mut doc, _) = one_branch(&["socket"]);
        let (head, under) = (doc.differentials[0].id, doc.differentials[1].id);
        let (feed, board) = (doc.fresh_id(), doc.fresh_id());
        doc.circuits.push(Circuit::new(feed, head));
        doc.boards.push(Board {
            id: board,
            name: String::new(),
            feed: Some(feed),
            row_modules: 13,
        });
        let mut inner = doc.differentials[1].clone();
        inner.id = doc.fresh_id();
        inner.board = board;
        inner.parent = None;
        let inner_id = inner.id;
        doc.differentials.push(inner);
        let socket = doc.circuits[0].id;
        let mut s = State::default();
        assert!(power(&doc, &s).cut.is_empty());

        s.flip(&doc, Part::Protection { id: feed }).unwrap();
        let cause = Cause::Breaker { circuit: feed };
        let cut = |id| Cut { id, cause };
        assert_eq!(power(&doc, &s).cut, vec![cut(inner_id), cut(feed)]);
        s.flip(&doc, Part::Test { id: inner_id }).unwrap();
        assert!(power(&doc, &s).tripped.is_empty(), "no power, no test");

        s.flip(&doc, Part::Protection { id: feed }).unwrap();
        s.flip(&doc, Part::Protection { id: socket }).unwrap();
        s.flip(&doc, Part::Test { id: head }).unwrap();
        let cause = Cause::Tested { id: head };
        let ids: Vec<Id> = power(&doc, &s).cut.iter().map(|c| c.id).collect();
        assert_eq!(ids.len(), 5);
        assert!([head, under, inner_id, socket, feed]
            .iter()
            .all(|id| ids.contains(id)));
        assert!(
            power(&doc, &s).cut.iter().all(|c| c.cause == cause),
            "the first cut from the meter down, even for a breaker that is off itself"
        );
        s.flip(&doc, Part::Test { id: under }).unwrap();
        assert_eq!(
            power(&doc, &s).tripped,
            vec![Tripped {
                id: head,
                by: Trip::Test
            }]
        );
    }

    #[test]
    fn an_appliance_draws_when_it_runs_and_power_reaches_it() {
        let (mut doc, ids) = one_branch(&["socket", "oven"]);
        let b2 = doc.fresh_id();
        let (fridge, sw, lamp) = (doc.fresh_id(), doc.fresh_id(), doc.fresh_id());
        doc.circuits[0]
            .branches
            .push(Branch::new(b2, vec![Point::new(fridge, "fridge")]));
        let b3 = doc.fresh_id();
        let mut lamps = Point::new(lamp, "light");
        lamps.quantity = 3;
        doc.circuits[0].branches.push(Branch::new(
            b3,
            vec![Point::new(sw, "control_dimmer"), lamps],
        ));
        let draws = |s: &State, id: Id| {
            let p = power(&doc, s);
            let l = *p.loads.iter().find(|l| l.point == Some(id)).unwrap();
            (l.on, l.draws)
        };
        let mut s = State::default();
        assert_eq!(draws(&s, ids[1]), (false, 0), "an oven waits");
        assert_eq!(draws(&s, fridge), (true, 100), "a fridge does not");
        assert_eq!(draws(&s, lamp), (true, 0), "a lamp waits for its control");
        s.flip(
            &doc,
            Part::Level {
                point: sw,
                percent: 50,
            },
        )
        .unwrap();
        assert_eq!(draws(&s, lamp), (true, 15), "three lamps, half as bright");
        s.flip(&doc, Part::Load { point: ids[1] }).unwrap();
        assert_eq!(draws(&s, ids[1]), (true, 3000));
        let c = doc.circuits[0].id;
        s.flip(&doc, Part::Protection { id: c }).unwrap();
        assert_eq!(draws(&s, ids[1]), (true, 0), "still on, but no power");
        // Neither a light, a socket nor a stranger has such a switch, and no free socket is left here.
        for bad in [lamp, ids[0]] {
            assert_eq!(
                s.flip(&doc, Part::Load { point: bad }),
                Err(CoreError::InvalidValue)
            );
        }
        assert_eq!(
            s.flip(&doc, Part::Plug { circuit: c }),
            Err(CoreError::InvalidValue)
        );
    }

    #[test]
    fn a_breaker_opens_on_an_overload_only_while_it_lasts() {
        let (mut doc, ids) = one_branch(&["socket", "oven"]);
        let b = doc.fresh_id();
        let socket = doc.fresh_id();
        doc.circuits[0]
            .branches
            .push(Branch::new(b, vec![Point::new(socket, "socket")]));
        doc.circuits[0].breaker_a = 16;
        let c = doc.circuits[0].id;
        let strain = |s: &State| {
            let p = power(&doc, s);
            p.flows.iter().find(|f| f.id == c).unwrap().strain
        };
        let mut s = State::default();
        s.flip(&doc, Part::Plug { circuit: c }).unwrap();
        assert_eq!(strain(&s), Strain::Fine);
        let open = Part::Overload { circuit: c };
        s.flip(&doc, open).unwrap();
        assert!(power(&doc, &s).open.is_empty(), "nothing to open");
        s.flip(&doc, Part::Load { point: ids[1] }).unwrap();
        assert_eq!(strain(&s), Strain::Over, "5 000 W: 21.7 A for 16 A");
        s.flip(&doc, open).unwrap();
        assert!(power(&doc, &s).open.is_empty(), "it may hold");

        let second = doc.fresh_id();
        let b = doc.fresh_id();
        doc.circuits[0]
            .branches
            .push(Branch::new(b, vec![Point::new(second, "oven")]));
        s.flip(&doc, Part::Load { point: second }).unwrap();
        s.flip(&doc, open).unwrap();
        let p = power(&doc, &s);
        let by = Trip::Overload;
        assert_eq!((p.open, p.tripped), (vec![c], vec![Tripped { id: c, by }]));
        assert_eq!(
            cause(&doc, &s, ids[1]),
            Some(Cause::Overload { circuit: c })
        );
        assert_eq!(p.supply.unwrap().lines[0].amps_x10, 0);
        s.flip(&doc, Part::Protection { id: c }).unwrap();
        assert!(power(&doc, &s).tripped.is_empty());
    }

    /// A head of 300 mA, two of 30 mA under it (`a`, `b`), two circuits under `a` and one under `b`.
    fn three_circuits() -> (Document, [Id; 3], [Id; 3]) {
        let mut doc = Document::new();
        let (head, a, b) = (
            doc.differentials[0].id,
            doc.differentials[1].id,
            doc.fresh_id(),
        );
        let mut second = doc.differentials[1].clone();
        second.id = b;
        doc.differentials.push(second);
        let circuits = [a, a, b].map(|under| {
            let id = doc.fresh_id();
            doc.circuits.push(Circuit::new(id, under));
            id
        });
        (doc, [head, a, b], circuits)
    }

    fn set(circuit: Id, fault: Fault) -> Part {
        Part::Fault {
            circuit,
            fault: Some(fault),
        }
    }

    #[test]
    fn a_leak_opens_the_nearest_differential_it_is_enough_for() {
        let (doc, [_, a, _], [x, y, _]) = three_circuits();
        let small = Fault::Leak { ma: 15 };
        let mut s = State::default();
        s.flip(&doc, set(x, small)).unwrap();
        let p = power(&doc, &s);
        assert!(p.open.is_empty(), "half its sensitivity: it holds");
        let l = p.leaks.iter().find(|l| l.id == a).unwrap();
        assert_eq!((l.ma, l.circuits, l.may_trip), (15, 1, false));
        // A second one behind the same differential: together they reach 30 mA. The head of 300 mA holds.
        s.flip(&doc, set(y, small)).unwrap();
        let p = power(&doc, &s);
        let by = Trip::Leak { ma: 30 };
        assert_eq!(p.tripped, vec![Tripped { id: a, by }]);
        assert_eq!(p.open, vec![a]);
        assert!(p.leaks.is_empty(), "no power, no leak");
        assert!(p
            .cut
            .iter()
            .any(|c| c.id == x && c.cause == Cause::Leak { id: a }));
        // The search: cut the circuits, arm, close them one by one.
        s.flip(&doc, Part::Protection { id: a }).unwrap();
        assert_eq!(power(&doc, &s).open, vec![a], "trips again");
        s.flip(&doc, Part::Protection { id: y }).unwrap();
        s.flip(&doc, Part::Protection { id: a }).unwrap();
        assert_eq!(power(&doc, &s).open, vec![y]);
        s.flip(
            &doc,
            Part::Fault {
                circuit: y,
                fault: None,
            },
        )
        .unwrap();
        s.flip(&doc, Part::Protection { id: y }).unwrap();
        assert!(power(&doc, &s).open.is_empty());
        assert_eq!(
            s.flip(&doc, set(x, Fault::Leak { ma: 7 })),
            Err(CoreError::InvalidValue)
        );
    }

    #[test]
    fn a_breaker_with_its_own_differential_trips_alone_and_a_head_of_300_ma_ignores_a_small_leak() {
        let (mut doc, [head, a, _], [x, y, _]) = three_circuits();
        doc.circuits[0].rcd = Some(Rcd {
            sensitivity_ma: 30,
            kind: DifferentialType::A,
        });
        doc.circuits[1].differential = head;
        let mut s = State::default();
        s.flip(&doc, set(x, Fault::Leak { ma: 35 })).unwrap();
        assert_eq!(power(&doc, &s).open, vec![x], "not the one above");
        s.flip(&doc, set(y, Fault::Leak { ma: 35 })).unwrap();
        let p = power(&doc, &s);
        assert_eq!(p.open, vec![x], "35 mA is far from 300");
        assert_eq!(p.leaks.len(), 1);
        assert!(p.leaks.iter().all(|l| l.id == head && l.id != a));
    }

    #[test]
    fn a_hunt_hides_its_circuit_until_every_other_one_has_power_again() {
        let (mut doc, [_, a, b], [x, y, _]) = three_circuits();
        let hunt = |pick| Part::Situation {
            key: Situation::Hunt,
            pick,
        };
        let mut s = State::default();
        assert!(s.flip(&doc, hunt(0)).is_err(), "too few circuits to search");
        doc.circuits[2].differential = a;
        let z = doc.circuits[2].id;
        s.flip(&doc, hunt(1)).unwrap();
        let p = power(&doc, &s);
        let looking = Some(Hunt {
            differential: a,
            found: None,
        });
        assert_eq!((p.open, p.hunt), (vec![a], looking));
        assert!(p.faults.is_empty(), "nothing names it");
        assert!(s.flip(&doc, set(x, Fault::Short)).is_err());
        let lever = |s: &mut State, id| s.flip(&doc, Part::Protection { id }).unwrap();
        // All cut but the wrong one: it holds, and proves nothing yet.
        lever(&mut s, y);
        lever(&mut s, z);
        lever(&mut s, a);
        let p = power(&doc, &s);
        assert_eq!((p.open, p.hunt), (vec![y, z], looking));
        lever(&mut s, z);
        let p = power(&doc, &s);
        assert_eq!(p.hunt.unwrap().found, Some(y));
        assert_eq!(p.faults.len(), 1);
        // Another draw, another circuit; `b` has none.
        s.flip(&doc, hunt(2)).unwrap();
        assert_eq!(s.hunt, Some((z, false)));
        assert!(!power(&doc, &s).open.contains(&b));
    }

    #[test]
    fn the_example_offers_the_four_situations_and_an_empty_project_none() {
        assert!(power(&Document::new(), &State::default())
            .situations
            .is_empty());
        let mut doc = Document::new();
        crate::templates::build(&mut doc, "example", &Default::default()).unwrap();
        let offers = power(&doc, &State::default()).situations;
        assert_eq!(offers.len(), 4);
        let run = |key| {
            let mut s = State::default();
            s.flip(&doc, Part::Situation { key, pick: 3 }).unwrap();
            power(&doc, &s)
        };
        let winter = run(Situation::Winter);
        assert_eq!(winter.supply.unwrap().strain, Strain::Over);
        let target = offers[1].target.unwrap();
        let sockets = run(Situation::Sockets);
        let f = sockets.flows.iter().find(|f| f.id == target).unwrap();
        assert!(f.lines[0].amps_x10 > 100);
        for key in [Situation::Leak, Situation::Hunt] {
            let p = run(key);
            assert_eq!(p.tripped.len(), 1, "one differential opens");
            assert_eq!(p.tripped[0].by, Trip::Leak { ma: 35 });
        }
    }

    #[test]
    fn a_short_circuit_opens_the_breaker_of_its_circuit_and_no_differential() {
        let (mut doc, [_, a, _], [x, y, _]) = three_circuits();
        // `y` feeds a sub-board that holds `x`.
        let board = doc.fresh_id();
        doc.boards.push(Board {
            id: board,
            name: String::new(),
            feed: Some(y),
            row_modules: 13,
        });
        doc.circuits[0].differential = board;
        let mut s = State::default();
        // Under a cut breaker, a fault waits.
        s.flip(&doc, Part::Protection { id: x }).unwrap();
        s.flip(&doc, set(x, Fault::Short)).unwrap();
        assert!(power(&doc, &s).tripped.is_empty());
        s.flip(&doc, Part::Protection { id: x }).unwrap();
        let p = power(&doc, &s);
        let by = Trip::Short;
        assert_eq!(p.tripped, vec![Tripped { id: x, by }]);
        assert!(!p.open.contains(&y) && !p.open.contains(&a));
        // A leak behind a sub-board climbs to the differential above its feed.
        s.flip(&doc, set(x, Fault::Leak { ma: 35 })).unwrap();
        s.flip(&doc, Part::Protection { id: x }).unwrap();
        assert_eq!(power(&doc, &s).open, vec![a]);
    }

    #[test]
    fn any_switch_of_a_two_way_with_intermediates_flips_the_light() {
        for intermediates in 0..=4u8 {
            let (mut doc, ids) = one_branch(&["control_two_way", "light"]);
            doc.point_mut(ids[0]).unwrap().intermediates = intermediates;
            let mut s = State::default();
            let mut on = false;
            for way in 0..(2 + intermediates) {
                s.flip(&doc, Part::Way { point: ids[0], way }).unwrap();
                on = !on;
                assert_eq!(
                    lit(&doc, &s, ids[1]),
                    on,
                    "{intermediates} intermediates, way {way}"
                );
            }
            assert_eq!(
                s.flip(
                    &doc,
                    Part::Way {
                        point: ids[0],
                        way: 2 + intermediates
                    }
                ),
                Err(CoreError::InvalidValue)
            );
        }
    }

    #[test]
    fn each_output_of_a_double_switch_lights_its_own_lights() {
        let (mut doc, ids) = one_branch(&["control_double", "light", "light", "light"]);
        doc.point_mut(ids[0]).unwrap().split = 1;
        let mut s = State::default();
        s.flip(
            &doc,
            Part::Way {
                point: ids[0],
                way: 0,
            },
        )
        .unwrap();
        assert!(lit(&doc, &s, ids[1]));
        assert!(!lit(&doc, &s, ids[2]) && !lit(&doc, &s, ids[3]));
        s.flip(
            &doc,
            Part::Way {
                point: ids[0],
                way: 1,
            },
        )
        .unwrap();
        assert!(lit(&doc, &s, ids[2]) && lit(&doc, &s, ids[3]));
    }

    #[test]
    fn controls_in_series_must_all_be_closed() {
        let (doc, ids) = one_branch(&["control_switch", "control_detector", "light"]);
        let mut s = State::default();
        s.flip(
            &doc,
            Part::Way {
                point: ids[0],
                way: 0,
            },
        )
        .unwrap();
        assert_eq!(
            cause(&doc, &s, ids[2]),
            Some(Cause::Control { point: ids[1] })
        );
        s.flip(
            &doc,
            Part::Way {
                point: ids[1],
                way: 0,
            },
        )
        .unwrap();
        assert!(lit(&doc, &s, ids[2]));
    }

    #[test]
    fn a_teleswitch_changes_state_at_each_press_and_a_load_shedder_starts_closed() {
        let (mut doc, ids) = one_branch(&["light", "light"]);
        let branch = doc.circuits[0].branches[0].id;
        doc.branch_mut(branch).unwrap().device = Some("teleswitch".into());
        doc.branch_mut(branch).unwrap().buttons = 2;
        let mut s = State::default();
        assert_eq!(cause(&doc, &s, ids[0]), Some(Cause::Device { branch }));
        s.flip(&doc, Part::Device { branch }).unwrap();
        assert!(lit(&doc, &s, ids[0]) && lit(&doc, &s, ids[1]));
        assert_eq!(
            power(&doc, &s).devices,
            vec![DeviceState { branch, on: true }]
        );
        s.flip(&doc, Part::Device { branch }).unwrap();
        assert!(!lit(&doc, &s, ids[0]));

        let (mut doc, ids) = one_branch(&["boiler"]);
        let branch = doc.circuits[0].branches[0].id;
        doc.branch_mut(branch).unwrap().device = Some("load_shedder".into());
        assert!(lit(&doc, &State::default(), ids[0]));
        let (doc, _) = one_branch(&["light"]);
        let branch = doc.circuits[0].branches[0].id;
        assert_eq!(
            State::default().flip(&doc, Part::Device { branch }),
            Err(CoreError::InvalidValue),
            "no device on that branch"
        );
    }

    #[test]
    fn behind_a_transformer_the_cause_is_the_transformer_s() {
        let (doc, ids) = one_branch(&["control_switch", "transformer", "led_strip"]);
        let mut s = State::default();
        assert_eq!(
            cause(&doc, &s, ids[2]),
            Some(Cause::Control { point: ids[0] })
        );
        s.flip(
            &doc,
            Part::Way {
                point: ids[0],
                way: 0,
            },
        )
        .unwrap();
        assert!(lit(&doc, &s, ids[1]) && lit(&doc, &s, ids[2]));
    }

    #[test]
    fn a_controlled_socket_follows_its_switch() {
        let (mut doc, ids) = one_branch(&["control_bipolar", "socket"]);
        doc.point_mut(ids[1]).unwrap().controlled = true;
        let mut s = State::default();
        assert!(!lit(&doc, &s, ids[1]));
        s.flip(
            &doc,
            Part::Way {
                point: ids[0],
                way: 0,
            },
        )
        .unwrap();
        assert!(lit(&doc, &s, ids[1]));
    }

    #[test]
    fn flipping_refuses_what_the_document_does_not_have() {
        let (doc, ids) = one_branch(&["light"]);
        let mut s = State::default();
        assert_eq!(
            s.flip(&doc, Part::Protection { id: 9999 }),
            Err(CoreError::InvalidValue)
        );
        assert_eq!(
            s.flip(
                &doc,
                Part::Way {
                    point: ids[0],
                    way: 0
                }
            ),
            Err(CoreError::InvalidValue),
            "a light is not a control"
        );
        assert_eq!(s, State::default());
    }
}
