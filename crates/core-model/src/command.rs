//! Every mutation of the document is a command. The UI never edits the document itself.

use serde::{Deserialize, Serialize};

use crate::catalog;
use crate::model::*;
use crate::plan;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Command {
    SetNetwork { network: Network },
    /// `parent == None`: a new head differential, right after the meter.
    AddDifferential { parent: Option<Id> },
    SetDifferential { differential: Id, sensitivity_ma: u32, kind: DifferentialType, rating_a: u32 },
    /// Only an empty differential can go, and one must remain.
    RemoveDifferential { differential: Id },
    AddCircuit { differential: Id },
    RenameCircuit { circuit: Id, name: String },
    SetBreaker { circuit: Id, amps: u32 },
    SetSection { circuit: Id, section_x10: u32 },
    SetThreePhase { circuit: Id, on: bool },
    SetCable { circuit: Id, cable: String },
    SetLaying { circuit: Id, laying: String },
    RemoveCircuit { circuit: Id },
    AddPoint { circuit: Id, kind: String },
    /// Like `AddPoint`, but the new point takes position `at` in the circuit (0 = first; `at` = number of points = last).
    InsertPoint { circuit: Id, kind: String, at: u32 },
    SetQuantity { point: Id, quantity: u32 },
    SetSideBySide { point: Id, on: bool },
    SetPerBox { point: Id, per_box: u8 },
    /// `option` is one of `SOCKET_OPTIONS`. Only sockets have options.
    SetSocketOption { point: Id, option: String, on: bool },
    /// `None` removes the switch. Only lights are switched.
    SetControl { point: Id, control: Option<String> },
    SetButtons { point: Id, buttons: u8 },
    /// `None` removes the board device.
    SetDevice { point: Id, device: Option<String> },
    SetSurge { on: bool },
    /// `field` is one of `META_FIELDS`.
    SetMeta { field: String, value: String },
    SetPaper { a3: bool },
    RemovePoint { point: Id },
    // Position plan. Coordinates are whole centimetres, from 0 to `PLAN_MAX_CM`.
    AddWall { floor: Id, x1: i32, y1: i32, x2: i32, y2: i32 },
    /// Corrects the measure of a wall: its start and its direction stay, and what is built beyond its end is
    /// pushed along (`push_walls`), so that a rectangular room stays rectangular.
    SetWallLength { wall: Id, length_cm: u32 },
    /// Moves every wall end of the level that sits at (`x`, `y`): walls meeting at a corner stay joined.
    MoveCorner { floor: Id, x: i32, y: i32, to_x: i32, to_y: i32 },
    RemoveWall { wall: Id },
    AddRoom { floor: Id, name: String, x: i32, y: i32 },
    RenameRoom { room: Id, name: String },
    MoveRoom { room: Id, x: i32, y: i32 },
    RemoveRoom { room: Id },
    /// Puts one symbol of `what` on the plan. Refused once everything of `what` is placed.
    Place { floor: Id, what: Placed, x: i32, y: i32 },
    MovePlacement { placement: Id, x: i32, y: i32 },
    /// Takes the symbol off the plan; the point stays in the installation.
    RemovePlacement { placement: Id },
}

/// Errors carry a stable code; the UI turns it into a translated sentence.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "code", rename_all = "snake_case")]
pub enum CoreError {
    UnknownDifferential,
    UnknownCircuit,
    UnknownPoint,
    UnknownKind,
    /// A differential can only hang under a head differential (two levels at most).
    DifferentialTooDeep,
    /// The differential still protects circuits or other differentials, or it is the last one.
    DifferentialInUse,
    InvalidValue,
    BadRequest,
    /// The file is not a Unifil project (another JSON file, a picture…).
    NotAProject,
    /// The file was written by a newer version of Unifil.
    FileTooNew,
    /// The file is a Unifil project but its content is invalid or truncated.
    FileDamaged,
    /// The file is larger than `file::MAX_FILE_BYTES`.
    FileTooLarge,
    /// A personal template needs at least one circuit.
    EmptyTemplate,
    /// The installation is larger than `file::MAX_TEMPLATE_BYTES` once written as a template.
    TemplateTooLarge,
    /// A level, a wall, a room name or a symbol of the plan that does not exist (any more).
    UnknownPlanItem,
    /// Everything this point has is already on the plan.
    AlreadyPlaced,
    /// The plan holds as many walls or room names as it can.
    PlanFull,
}

pub const SOCKET_OPTIONS: [&str; 4] = ["earth", "child_safe", "waterproof", "switched"];
pub const BREAKERS_A: [u32; 6] = [10, 16, 20, 25, 32, 40];
pub const SECTIONS_X10: [u32; 5] = [15, 25, 40, 60, 100];
pub const SENSITIVITIES_MA: [u32; 3] = [30, 100, 300];
pub const DIFF_RATINGS_A: [u32; 3] = [25, 40, 63];

/// Applies `cmd` to `doc`. On error the caller must discard `doc` (the engine works on a copy).
pub fn apply(doc: &mut Document, cmd: &Command) -> Result<(), CoreError> {
    match cmd {
        Command::SetNetwork { network } => {
            doc.network = *network;
            if !network.is_three_phase() {
                doc.circuits.iter_mut().for_each(|c| c.three_phase = false);
            }
        }
        Command::AddDifferential { parent } => {
            if let Some(p) = parent {
                let parent = doc.differential(*p).ok_or(CoreError::UnknownDifferential)?;
                if parent.parent.is_some() {
                    return Err(CoreError::DifferentialTooDeep);
                }
            }
            let has_300 = doc.differentials.iter().any(|d| d.parent.is_none() && d.sensitivity_ma > 30);
            let sensitivity_ma = if parent.is_some() || has_300 { 30 } else { 300 };
            let id = doc.fresh_id();
            doc.differentials.push(Differential { id, sensitivity_ma, kind: DifferentialType::A, rating_a: 40, parent: *parent });
        }
        Command::SetDifferential { differential, sensitivity_ma, kind, rating_a } => {
            if !SENSITIVITIES_MA.contains(sensitivity_ma) || !DIFF_RATINGS_A.contains(rating_a) {
                return Err(CoreError::InvalidValue);
            }
            let d = doc.differentials.iter_mut().find(|d| d.id == *differential).ok_or(CoreError::UnknownDifferential)?;
            d.sensitivity_ma = *sensitivity_ma;
            d.kind = *kind;
            d.rating_a = *rating_a;
        }
        Command::RemoveDifferential { differential } => {
            doc.differential(*differential).ok_or(CoreError::UnknownDifferential)?;
            let used = doc.circuits.iter().any(|c| c.differential == *differential) || doc.differentials.iter().any(|d| d.parent == Some(*differential));
            if used || doc.differentials.len() < 2 {
                return Err(CoreError::DifferentialInUse);
            }
            doc.differentials.retain(|d| d.id != *differential);
        }
        Command::AddCircuit { differential } => {
            doc.differential(*differential).ok_or(CoreError::UnknownDifferential)?;
            let id = doc.fresh_id();
            doc.circuits.push(Circuit::new(id, *differential));
        }
        Command::RenameCircuit { circuit, name } => {
            doc.circuit_mut(*circuit).ok_or(CoreError::UnknownCircuit)?.name = name.trim().chars().take(60).collect();
        }
        Command::SetBreaker { circuit, amps } => {
            if !BREAKERS_A.contains(amps) {
                return Err(CoreError::InvalidValue);
            }
            doc.circuit_mut(*circuit).ok_or(CoreError::UnknownCircuit)?.breaker_a = *amps;
        }
        Command::SetSection { circuit, section_x10 } => {
            if !SECTIONS_X10.contains(section_x10) {
                return Err(CoreError::InvalidValue);
            }
            doc.circuit_mut(*circuit).ok_or(CoreError::UnknownCircuit)?.section_x10 = *section_x10;
        }
        Command::SetThreePhase { circuit, on } => {
            if *on && !doc.network.is_three_phase() {
                return Err(CoreError::InvalidValue);
            }
            doc.circuit_mut(*circuit).ok_or(CoreError::UnknownCircuit)?.three_phase = *on;
        }
        Command::SetCable { circuit, cable } => {
            if !catalog::CABLES.contains(&cable.as_str()) {
                return Err(CoreError::InvalidValue);
            }
            doc.circuit_mut(*circuit).ok_or(CoreError::UnknownCircuit)?.cable = cable.clone();
        }
        Command::SetLaying { circuit, laying } => {
            catalog::laying(laying).ok_or(CoreError::InvalidValue)?;
            doc.circuit_mut(*circuit).ok_or(CoreError::UnknownCircuit)?.laying = laying.clone();
        }
        Command::RemoveCircuit { circuit } => {
            let before = doc.circuits.len();
            doc.circuits.retain(|c| c.id != *circuit);
            if doc.circuits.len() == before {
                return Err(CoreError::UnknownCircuit);
            }
        }
        Command::AddPoint { circuit, kind } => {
            let at = doc.circuit_mut(*circuit).ok_or(CoreError::UnknownCircuit)?.points.len();
            add_point(doc, *circuit, kind, at)?;
        }
        Command::InsertPoint { circuit, kind, at } => {
            if *at as usize > doc.circuit_mut(*circuit).ok_or(CoreError::UnknownCircuit)?.points.len() {
                return Err(CoreError::InvalidValue);
            }
            add_point(doc, *circuit, kind, *at as usize)?;
        }
        Command::SetQuantity { point, quantity } => {
            if !(1..=8).contains(quantity) {
                return Err(CoreError::InvalidValue);
            }
            doc.point_mut(*point).ok_or(CoreError::UnknownPoint)?.quantity = *quantity;
        }
        Command::SetSideBySide { point, on } => {
            doc.point_mut(*point).ok_or(CoreError::UnknownPoint)?.side_by_side = *on;
        }
        Command::SetSocketOption { point, option, on } => {
            let p = doc.point_mut(*point).ok_or(CoreError::UnknownPoint)?;
            if !catalog::kind(&p.kind).is_some_and(|k| k.socket) {
                return Err(CoreError::InvalidValue);
            }
            let slot = match option.as_str() {
                "earth" => &mut p.earth,
                "child_safe" => &mut p.child_safe,
                "waterproof" => &mut p.waterproof,
                "switched" => &mut p.switched,
                _ => return Err(CoreError::InvalidValue),
            };
            *slot = *on;
        }
        Command::SetPerBox { point, per_box } => {
            let p = doc.point_mut(*point).ok_or(CoreError::UnknownPoint)?;
            let is_socket = catalog::kind(&p.kind).is_some_and(|k| k.socket);
            if !is_socket || !(1..=4).contains(per_box) {
                return Err(CoreError::InvalidValue);
            }
            p.per_box = *per_box;
        }
        Command::SetControl { point, control } => {
            if let Some(key) = control {
                catalog::control(key).ok_or(CoreError::InvalidValue)?;
            }
            let p = doc.point_mut(*point).ok_or(CoreError::UnknownPoint)?;
            if control.is_some() && !catalog::kind(&p.kind).is_some_and(|k| k.light) {
                return Err(CoreError::InvalidValue);
            }
            p.control = control.clone();
        }
        Command::SetButtons { point, buttons } => {
            if !(1..=6).contains(buttons) {
                return Err(CoreError::InvalidValue);
            }
            doc.point_mut(*point).ok_or(CoreError::UnknownPoint)?.buttons = *buttons;
        }
        Command::SetDevice { point, device } => {
            let dev = match device {
                Some(key) => Some(catalog::device(key).ok_or(CoreError::InvalidValue)?),
                None => None,
            };
            let p = doc.point_mut(*point).ok_or(CoreError::UnknownPoint)?;
            let light = catalog::kind(&p.kind).is_some_and(|k| k.light);
            if dev.is_some_and(|d| d.light_only) {
                if !light {
                    return Err(CoreError::InvalidValue);
                }
                // A teleswitch or a timer is driven by push-buttons.
                if p.control.as_deref() != Some("pushbutton") {
                    p.control = Some(String::from("pushbutton"));
                    p.buttons = p.buttons.max(2);
                }
            }
            p.device = device.clone();
        }
        Command::SetSurge { on } => doc.surge = *on,
        Command::SetMeta { field, value } => {
            let slot = doc.meta.field_mut(field).ok_or(CoreError::InvalidValue)?;
            *slot = value.trim().chars().take(120).collect();
        }
        Command::SetPaper { a3 } => doc.meta.a3 = *a3,
        Command::RemovePoint { point } => {
            let c = doc.circuits.iter_mut().find(|c| c.points.iter().any(|p| p.id == *point)).ok_or(CoreError::UnknownPoint)?;
            c.points.retain(|p| p.id != *point);
        }
        Command::AddWall { floor, x1, y1, x2, y2 } => {
            if !plan::in_plan(*x1, *y1) || !plan::in_plan(*x2, *y2) || plan::length_cm(*x1, *y1, *x2, *y2) < plan::MIN_WALL_CM as u32 {
                return Err(CoreError::InvalidValue);
            }
            let id = doc.fresh_id();
            let f = floor_mut(doc, *floor)?;
            if f.walls.len() >= plan::MAX_WALLS {
                return Err(CoreError::PlanFull);
            }
            f.walls.push(Wall { id, x1: *x1, y1: *y1, x2: *x2, y2: *y2 });
        }
        Command::SetWallLength { wall, length_cm } => {
            let f = doc.floors.iter_mut().find(|f| f.walls.iter().any(|w| w.id == *wall)).ok_or(CoreError::UnknownPlanItem)?;
            let w = f.walls.iter().find(|w| w.id == *wall).ok_or(CoreError::UnknownPlanItem)?;
            let now = ((w.x2 - w.x1) as f64).hypot((w.y2 - w.y1) as f64);
            if *length_cm < plan::MIN_WALL_CM as u32 || *length_cm > 2 * PLAN_MAX_CM as u32 || now <= 0.0 {
                return Err(CoreError::InvalidValue);
            }
            let k = *length_cm as f64 / now;
            let to = (w.x1 + ((w.x2 - w.x1) as f64 * k).round() as i32, w.y1 + ((w.y2 - w.y1) as f64 * k).round() as i32);
            let (start, from) = ((w.x1, w.y1), (w.x2, w.y2));
            if to != from {
                push_walls(f, *wall, start, from, to)?;
            }
        }
        Command::MoveCorner { floor, x, y, to_x, to_y } => move_corner(floor_mut(doc, *floor)?, (*x, *y), (*to_x, *to_y))?,
        Command::RemoveWall { wall } => {
            let f = doc.floors.iter_mut().find(|f| f.walls.iter().any(|w| w.id == *wall)).ok_or(CoreError::UnknownPlanItem)?;
            f.walls.retain(|w| w.id != *wall);
        }
        Command::AddRoom { floor, name, x, y } => {
            let name = room_name(name)?;
            if !plan::in_plan(*x, *y) {
                return Err(CoreError::InvalidValue);
            }
            let id = doc.fresh_id();
            let f = floor_mut(doc, *floor)?;
            if f.rooms.len() >= plan::MAX_ROOMS {
                return Err(CoreError::PlanFull);
            }
            f.rooms.push(Room { id, name, x: *x, y: *y });
        }
        Command::RenameRoom { room, name } => {
            let name = room_name(name)?;
            room_mut(doc, *room)?.name = name;
        }
        Command::MoveRoom { room, x, y } => {
            if !plan::in_plan(*x, *y) {
                return Err(CoreError::InvalidValue);
            }
            let r = room_mut(doc, *room)?;
            (r.x, r.y) = (*x, *y);
        }
        Command::RemoveRoom { room } => {
            let f = doc.floors.iter_mut().find(|f| f.rooms.iter().any(|r| r.id == *room)).ok_or(CoreError::UnknownPlanItem)?;
            f.rooms.retain(|r| r.id != *room);
        }
        Command::Place { floor, what, x, y } => {
            if !plan::in_plan(*x, *y) {
                return Err(CoreError::InvalidValue);
            }
            let wanted = plan::wanted(doc, *what);
            if wanted == 0 {
                return Err(CoreError::UnknownPoint);
            }
            if plan::placed(doc, *what) >= wanted {
                return Err(CoreError::AlreadyPlaced);
            }
            let id = doc.fresh_id();
            floor_mut(doc, *floor)?.placements.push(Placement { id, what: *what, x: *x, y: *y });
        }
        Command::MovePlacement { placement, x, y } => {
            if !plan::in_plan(*x, *y) {
                return Err(CoreError::InvalidValue);
            }
            let p = doc.floors.iter_mut().flat_map(|f| f.placements.iter_mut()).find(|p| p.id == *placement).ok_or(CoreError::UnknownPlanItem)?;
            (p.x, p.y) = (*x, *y);
        }
        Command::RemovePlacement { placement } => {
            let f = doc.floors.iter_mut().find(|f| f.placements.iter().any(|p| p.id == *placement)).ok_or(CoreError::UnknownPlanItem)?;
            f.placements.retain(|p| p.id != *placement);
        }
    }
    // A point that goes, or that has fewer items, takes its symbols off the plan in the same step.
    plan::prune(doc);
    Ok(())
}

/// Moves every wall end sitting at `from` to `to`. Refused when no wall ends there, when `to` is outside the
/// plan or when a wall would become shorter than the minimum.
fn move_corner(f: &mut Floor, from: (i32, i32), to: (i32, i32)) -> Result<(), CoreError> {
    if !plan::in_plan(to.0, to.1) {
        return Err(CoreError::InvalidValue);
    }
    let mut moved = false;
    for w in &mut f.walls {
        if (w.x1, w.y1) == from {
            (w.x1, w.y1) = to;
            moved = true;
        }
        if (w.x2, w.y2) == from {
            (w.x2, w.y2) = to;
            moved = true;
        }
    }
    if !moved {
        return Err(CoreError::UnknownPlanItem);
    }
    if f.walls.iter().any(|w| plan::length_cm(w.x1, w.y1, w.x2, w.y2) < plan::MIN_WALL_CM as u32) {
        return Err(CoreError::InvalidValue);
    }
    Ok(())
}

/// Moves the end `from` of `wall` to `to` and carries along what is joined beyond it: a wall that leaves a moved
/// corner in another direction than the move is carried whole (its far corner moves too, and so on); a wall that
/// runs along the move only stretches, and stops the push. The start of the corrected wall never moves.
/// Only walls joined end to end follow: a wall that ends in the middle of another one stays where it is.
fn push_walls(f: &mut Floor, wall: Id, start: (i32, i32), from: (i32, i32), to: (i32, i32)) -> Result<(), CoreError> {
    let d = ((to.0 - from.0) as i64, (to.1 - from.1) as i64);
    let mut moving = vec![from];
    let mut next = 0;
    while next < moving.len() {
        let p = moving[next];
        next += 1;
        for w in f.walls.iter().filter(|w| w.id != wall) {
            let other = if (w.x1, w.y1) == p {
                (w.x2, w.y2)
            } else if (w.x2, w.y2) == p {
                (w.x1, w.y1)
            } else {
                continue;
            };
            let dir = ((other.0 - p.0) as i64, (other.1 - p.1) as i64);
            // Along the move, within about three degrees: the wall stretches.
            let cross = (dir.0 * d.1 - dir.1 * d.0).abs() as f64;
            let along = cross <= 0.05 * (dir.0 as f64).hypot(dir.1 as f64) * (d.0 as f64).hypot(d.1 as f64);
            if !along && other != start && !moving.contains(&other) {
                moving.push(other);
            }
        }
    }
    let shift = |x: &mut i32, y: &mut i32| {
        if moving.contains(&(*x, *y)) {
            *x += d.0 as i32;
            *y += d.1 as i32;
        }
    };
    for w in &mut f.walls {
        shift(&mut w.x1, &mut w.y1);
        shift(&mut w.x2, &mut w.y2);
    }
    let ok = f.walls.iter().all(|w| plan::in_plan(w.x1, w.y1) && plan::in_plan(w.x2, w.y2) && plan::length_cm(w.x1, w.y1, w.x2, w.y2) >= plan::MIN_WALL_CM as u32);
    if ok { Ok(()) } else { Err(CoreError::InvalidValue) }
}

fn floor_mut(doc: &mut Document, id: Id) -> Result<&mut Floor, CoreError> {
    doc.floors.iter_mut().find(|f| f.id == id).ok_or(CoreError::UnknownPlanItem)
}

fn room_mut(doc: &mut Document, id: Id) -> Result<&mut Room, CoreError> {
    doc.floors.iter_mut().flat_map(|f| f.rooms.iter_mut()).find(|r| r.id == id).ok_or(CoreError::UnknownPlanItem)
}

fn room_name(name: &str) -> Result<String, CoreError> {
    let name: String = name.trim().chars().take(60).collect();
    if name.is_empty() {
        return Err(CoreError::InvalidValue);
    }
    Ok(name)
}

/// A new point of `kind` at position `at` of the circuit (`at` already checked).
fn add_point(doc: &mut Document, circuit: Id, kind: &str, at: usize) -> Result<(), CoreError> {
    let k = catalog::kind(kind).ok_or(CoreError::UnknownKind)?;
    let id = doc.fresh_id();
    let c = doc.circuit_mut(circuit).ok_or(CoreError::UnknownCircuit)?;
    let mut p = Point::new(id, kind);
    if k.light {
        p.control = Some(String::from("switch")); // a new light comes with its switch
    }
    c.points.insert(at, p);
    Ok(())
}
