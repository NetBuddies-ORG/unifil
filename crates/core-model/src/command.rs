//! Every mutation of the document is a command. The UI never edits the document itself.

use serde::{Deserialize, Serialize};

use crate::catalog;
use crate::model::*;
use crate::plan;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Command {
    SetNetwork { network: Network },
    /// `parent == None`: a new head differential of `board` (the main board when `None`), right after the meter
    /// or the sub-board's feed. Under a `parent`, the new one sits in the parent's board.
    AddDifferential {
        parent: Option<Id>,
        #[serde(default)]
        board: Option<Id>,
    },
    SetDifferential { differential: Id, sensitivity_ma: u32, kind: DifferentialType, rating_a: u32 },
    /// Only an empty differential can go, and one must remain.
    RemoveDifferential { differential: Id },
    /// `differential`: a differential, or a sub-board to hang the circuit right on its feed.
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
    /// The cable from the meter to the main board, and the rating of the operator's breaker if known.
    SetSupply { cable: String, section_x10: u32, laying: String, meter_a: Option<u32> },
    /// Makes an empty circuit the feed of a new sub-board named `name`.
    AddBoard { circuit: Id, name: String },
    RenameBoard { board: Id, name: String },
    /// Only an empty sub-board can go; its feed stays, as an empty circuit.
    RemoveBoard { board: Id },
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
    UnknownBoard,
    /// The board still holds differentials or circuits, the circuit feeds a board, or a feed would get points.
    BoardInUse,
    /// As many boards, or boards fed one from another, as the document can hold.
    TooManyBoards,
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
/// Up to 100 A for the feed of a sub-board (table 4.11 goes to 125 A for 35 mm²).
pub const BREAKERS_A: [u32; 10] = [10, 16, 20, 25, 32, 40, 50, 63, 80, 100];
pub const SECTIONS_X10: [u32; 8] = [15, 25, 40, 60, 100, 160, 250, 350];
/// Cross-sections of the cable from the meter to the main board.
pub const SUPPLY_SECTIONS_X10: [u32; 5] = [60, 100, 160, 250, 350];
/// Ratings of the operator's breaker at the meter.
pub const METER_A: [u32; 5] = [25, 32, 40, 50, 63];
pub const MAX_BOARDS: usize = 10;
/// Boards fed one from another below the main board: three levels of sub-boards.
pub const MAX_BOARD_DEPTH: usize = 3;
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
        Command::AddDifferential { parent, board } => {
            let main = doc.main_board();
            let board = match parent {
                Some(p) => {
                    let parent = doc.differential(*p).ok_or(CoreError::UnknownDifferential)?;
                    if parent.parent.is_some() {
                        return Err(CoreError::DifferentialTooDeep);
                    }
                    parent.board
                }
                None => {
                    let b = board.unwrap_or(main);
                    doc.board(b).ok_or(CoreError::UnknownBoard)?;
                    b
                }
            };
            // The head of the main board is the general one (300 mA) unless there is one already; anything
            // else protects final circuits (30 mA).
            let has_300 = doc.differentials.iter().any(|d| d.parent.is_none() && d.board == main && d.sensitivity_ma > 30);
            let sensitivity_ma = if parent.is_some() || has_300 || board != main { 30 } else { 300 };
            let id = doc.fresh_id();
            doc.differentials.push(Differential { id, sensitivity_ma, kind: DifferentialType::A, rating_a: 40, parent: *parent, board });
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
            let main = doc.main_board();
            let used = doc.circuits.iter().any(|c| c.differential == *differential) || doc.differentials.iter().any(|d| d.parent == Some(*differential));
            // The main board keeps a differential: nothing may come before the general one (4.2.4.3 b).
            let last_of_main = doc.differentials.iter().filter(|d| d.board == main).count() < 2 && doc.differential(*differential).is_some_and(|d| d.board == main);
            if used || last_of_main {
                return Err(CoreError::DifferentialInUse);
            }
            doc.differentials.retain(|d| d.id != *differential);
        }
        Command::AddCircuit { differential } => {
            doc.holder(*differential).ok_or(CoreError::UnknownDifferential)?;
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
            if doc.fed_board(*circuit).is_some() {
                return Err(CoreError::BoardInUse);
            }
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
        Command::SetSupply { cable, section_x10, laying, meter_a } => {
            let ok = catalog::CABLES.contains(&cable.as_str())
                && SUPPLY_SECTIONS_X10.contains(section_x10)
                && catalog::laying(laying).is_some()
                && meter_a.is_none_or(|a| METER_A.contains(&a));
            if !ok {
                return Err(CoreError::InvalidValue);
            }
            doc.supply = Supply { cable: cable.clone(), section_x10: *section_x10, laying: laying.clone(), meter_a: *meter_a };
        }
        Command::AddBoard { circuit, name } => {
            let name = board_name(name)?;
            let c = doc.circuit(*circuit).ok_or(CoreError::UnknownCircuit)?;
            if !c.points.is_empty() || doc.fed_board(*circuit).is_some() {
                return Err(CoreError::BoardInUse);
            }
            let from = doc.board_of(c).ok_or(CoreError::UnknownBoard)?;
            if doc.boards.len() >= MAX_BOARDS || doc.board_depth(from) + 1 > MAX_BOARD_DEPTH {
                return Err(CoreError::TooManyBoards);
            }
            if doc.boards.iter().any(|b| b.name.eq_ignore_ascii_case(&name)) {
                return Err(CoreError::InvalidValue);
            }
            let id = doc.fresh_id();
            doc.boards.push(Board { id, name, feed: Some(*circuit) });
        }
        Command::RenameBoard { board, name } => {
            let name: String = name.chars().filter(|c| !c.is_control()).collect::<String>().trim().chars().take(MAX_BOARD_NAME).collect();
            let main = doc.main_board();
            // A sub-board needs a name to be told apart; the main board's may be emptied back to its default.
            if (name.is_empty() && *board != main) || doc.boards.iter().any(|b| b.id != *board && !name.is_empty() && b.name.eq_ignore_ascii_case(&name)) {
                return Err(CoreError::InvalidValue);
            }
            doc.boards.iter_mut().find(|b| b.id == *board).ok_or(CoreError::UnknownBoard)?.name = name;
        }
        Command::RemoveBoard { board } => {
            let b = doc.board(*board).ok_or(CoreError::UnknownBoard)?;
            let used = doc.differentials.iter().any(|d| d.board == *board) || doc.circuits.iter().any(|c| c.differential == *board);
            if b.feed.is_none() || used {
                return Err(CoreError::BoardInUse);
            }
            doc.boards.retain(|b| b.id != *board);
        }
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

/// A board name as typed: without control characters, trimmed, at most `MAX_BOARD_NAME` characters, not empty.
fn board_name(name: &str) -> Result<String, CoreError> {
    let name: String = name.chars().filter(|c| !c.is_control()).collect::<String>().trim().chars().take(MAX_BOARD_NAME).collect();
    if name.is_empty() {
        return Err(CoreError::InvalidValue);
    }
    Ok(name)
}

/// A new point of `kind` at position `at` of the circuit (`at` already checked).
fn add_point(doc: &mut Document, circuit: Id, kind: &str, at: usize) -> Result<(), CoreError> {
    let k = catalog::kind(kind).ok_or(CoreError::UnknownKind)?;
    // The feed of a sub-board carries the board, nothing else.
    if doc.fed_board(circuit).is_some() {
        return Err(CoreError::BoardInUse);
    }
    let id = doc.fresh_id();
    let c = doc.circuit_mut(circuit).ok_or(CoreError::UnknownCircuit)?;
    let mut p = Point::new(id, kind);
    if k.light {
        p.control = Some(String::from("switch")); // a new light comes with its switch
    }
    c.points.insert(at, p);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{file, labels, layout, rules};

    fn run(doc: &mut Document, cmd: Command) {
        apply(doc, &cmd).unwrap_or_else(|e| panic!("{cmd:?}: {e:?}"));
    }

    /// The 30 mA differential of the main board of a new document.
    fn child(doc: &Document) -> Id {
        doc.differentials[1].id
    }

    fn child_of_new() -> Id {
        child(&Document::new())
    }

    fn circuit(doc: &mut Document, holder: Id, kind: Option<&str>) -> Id {
        run(doc, Command::AddCircuit { differential: holder });
        let id = doc.circuits.last().unwrap().id;
        if let Some(kind) = kind {
            run(doc, Command::AddPoint { circuit: id, kind: kind.into() });
        }
        id
    }

    /// A feed on `holder` and the sub-board it feeds.
    fn sub_board(doc: &mut Document, holder: Id, name: &str) -> (Id, Id) {
        let feed = circuit(doc, holder, None);
        run(doc, Command::SetSection { circuit: feed, section_x10: 100 });
        run(doc, Command::SetBreaker { circuit: feed, amps: 40 });
        run(doc, Command::AddBoard { circuit: feed, name: name.into() });
        (feed, doc.boards.last().unwrap().id)
    }

    fn codes(doc: &Document) -> Vec<&'static str> {
        rules::check(doc).into_iter().filter(|f| !rules::of_the_dossier(f.code)).map(|f| f.code).collect()
    }

    #[test]
    fn a_feed_carries_its_board_and_nothing_else() {
        let mut doc = Document::new();
        let d = child(&doc);
        let busy = circuit(&mut doc, d, Some("socket"));
        assert_eq!(apply(&mut doc, &Command::AddBoard { circuit: busy, name: "Garage".into() }), Err(CoreError::BoardInUse));
        let (feed, board) = sub_board(&mut doc, d, "Garage");
        assert_eq!(apply(&mut doc, &Command::AddPoint { circuit: feed, kind: "socket".into() }), Err(CoreError::BoardInUse));
        assert_eq!(apply(&mut doc, &Command::AddBoard { circuit: feed, name: "Atelier".into() }), Err(CoreError::BoardInUse));
        assert_eq!(apply(&mut doc, &Command::RemoveCircuit { circuit: feed }), Err(CoreError::BoardInUse));
        let other = circuit(&mut doc, d, None);
        assert_eq!(apply(&mut doc, &Command::AddBoard { circuit: other, name: "garage".into() }), Err(CoreError::InvalidValue), "names are told apart");
        // A circuit hangs right on the sub-board's feed; the sub-board can only go once empty.
        let c = circuit(&mut doc, board, Some("socket"));
        assert_eq!(doc.board_of(doc.circuit(c).unwrap()), Some(board));
        assert_eq!(apply(&mut doc, &Command::RemoveBoard { board }), Err(CoreError::BoardInUse));
        run(&mut doc, Command::RemoveCircuit { circuit: c });
        run(&mut doc, Command::RemoveBoard { board });
        assert!(doc.fed_board(feed).is_none());
        let main = doc.main_board();
        assert_eq!(apply(&mut doc, &Command::RemoveBoard { board: main }), Err(CoreError::BoardInUse));
        assert_eq!(apply(&mut doc, &Command::AddCircuit { differential: main }), Err(CoreError::UnknownDifferential), "nothing before the general differential");
    }

    #[test]
    fn boards_nest_three_levels_deep_at_most() {
        let mut doc = Document::new();
        let (_, b1) = sub_board(&mut doc, child_of_new(), "TD1");
        let (_, b2) = sub_board(&mut doc, b1, "TD2");
        let (_, b3) = sub_board(&mut doc, b2, "TD3");
        let feed = circuit(&mut doc, b3, None);
        assert_eq!(apply(&mut doc, &Command::AddBoard { circuit: feed, name: "TD4".into() }), Err(CoreError::TooManyBoards));
        assert_eq!(doc.board_depth(b3), 3);
    }

    #[test]
    fn one_sequence_of_letters_for_the_whole_installation() {
        let mut doc = Document::new();
        let d = child(&doc);
        let a = circuit(&mut doc, d, Some("socket"));
        let (feed, board) = sub_board(&mut doc, d, "Garage");
        let c = circuit(&mut doc, d, Some("light"));
        let in_sub = circuit(&mut doc, board, Some("socket"));
        let l = labels::compute(&doc);
        // Main board first, in drawing order (the feed takes a letter), then the sub-board.
        let letters: Vec<&str> = [a, feed, c, in_sub].iter().map(|id| l.circuits[id].as_str()).collect();
        assert_eq!(letters, ["A", "B", "C", "D"]);
        assert_eq!(l.boards[&board], "Garage");
    }

    #[test]
    fn a_reference_house_with_four_sub_boards_on_three_levels() {
        // The structure of the real plan studied in docs/07-releve-trikker.md, section 8.
        let mut doc = Document::new();
        run(&mut doc, Command::SetNetwork { network: Network::Tri230 });
        let d = child(&doc);
        circuit(&mut doc, d, Some("socket"));
        let (_, garage) = sub_board(&mut doc, d, "Garage");
        let (_, attic) = sub_board(&mut doc, d, "Grenier");
        let (_, workshop) = sub_board(&mut doc, garage, "Atelier");
        let (_, pool) = sub_board(&mut doc, workshop, "Piscine");
        for b in [garage, attic, workshop, pool] {
            circuit(&mut doc, b, Some("socket"));
        }
        let order: Vec<&str> = doc.ordered_boards().iter().map(|b| b.name.as_str()).collect();
        assert_eq!(order, ["", "Garage", "Atelier", "Piscine", "Grenier"], "depth first, in the order of the feeds");
        file::validate(&doc).unwrap();
        assert_eq!(file::read(&file::write(&doc)).unwrap(), doc);
        assert!(codes(&doc).is_empty(), "{:?}", codes(&doc));
        // Each board on a sheet of its own.
        assert_eq!(layout::sheets(&doc).len(), 5);
    }

    #[test]
    fn a_sub_board_is_covered_by_the_differentials_upstream() {
        let mut doc = Document::new();
        let (head, d) = (doc.differentials[0].id, child(&doc));
        let (_, behind_30) = sub_board(&mut doc, d, "Garage");
        circuit(&mut doc, behind_30, Some("socket"));
        assert!(codes(&doc).is_empty(), "{:?}", codes(&doc));
        // Behind the 300 mA alone, sockets need a 30 mA in the sub-board.
        let (_, behind_300) = sub_board(&mut doc, head, "Grenier");
        let bare = circuit(&mut doc, behind_300, Some("socket"));
        assert!(rules::check(&doc).iter().any(|f| f.code == "needs_30ma" && f.circuit == Some(bare)));
        run(&mut doc, Command::RemoveCircuit { circuit: bare });
        run(&mut doc, Command::AddDifferential { parent: None, board: Some(behind_300) });
        let sub_30 = doc.differentials.last().unwrap();
        assert_eq!((sub_30.sensitivity_ma, sub_30.board), (30, behind_300));
        let sub_30 = sub_30.id;
        // A low rating at the head of a sub-board is not the head of the installation (5.3.5.3 a).
        run(&mut doc, Command::SetDifferential { differential: sub_30, sensitivity_ma: 30, kind: DifferentialType::A, rating_a: 25 });
        circuit(&mut doc, sub_30, Some("socket"));
        assert!(codes(&doc).is_empty(), "{:?}", codes(&doc));
    }

    #[test]
    fn eight_final_circuits_per_30ma_count_those_of_sub_boards() {
        let build = |in_sub: usize, own_30: bool| {
            let mut doc = Document::new();
            let d = child(&doc);
            for _ in 0..5 {
                circuit(&mut doc, d, Some("socket"));
            }
            let (_, board) = sub_board(&mut doc, d, "Garage");
            let holder = if own_30 {
                run(&mut doc, Command::AddDifferential { parent: None, board: Some(board) });
                doc.differentials.last().unwrap().id
            } else {
                board
            };
            for _ in 0..in_sub {
                circuit(&mut doc, holder, Some("socket"));
            }
            rules::check(&doc).into_iter().filter(|f| f.differential == Some(d)).map(|f| (f.code, f.value)).collect::<Vec<_>>()
        };
        assert_eq!(build(3, false), [], "5 + 3: the feed is not a final circuit");
        assert_eq!(build(4, false), [("too_many_circuits", 9)]);
        assert_eq!(build(6, true), [("too_many_circuits_downstream", 11)], "an open question: a warning");
    }

    #[test]
    fn a_feed_is_checked_against_its_cable_and_the_board_against_its_feed() {
        let mut doc = Document::new();
        let (feed, board) = sub_board(&mut doc, child_of_new(), "Garage");
        run(&mut doc, Command::SetSection { circuit: feed, section_x10: 60 });
        run(&mut doc, Command::SetBreaker { circuit: feed, amps: 50 });
        assert!(rules::check(&doc).iter().any(|f| f.code == "breaker_too_high" && f.circuit == Some(feed) && f.limit == 40));
        run(&mut doc, Command::SetSection { circuit: feed, section_x10: 160 });
        run(&mut doc, Command::SetBreaker { circuit: feed, amps: 80 });
        assert!(!codes(&doc).contains(&"breaker_too_high"), "16 mm², 80 A: the limit");
        run(&mut doc, Command::SetBreaker { circuit: feed, amps: 25 });
        let c = circuit(&mut doc, board, Some("socket"));
        run(&mut doc, Command::SetSection { circuit: c, section_x10: 60 });
        run(&mut doc, Command::SetBreaker { circuit: c, amps: 32 });
        let advice = rules::check(&doc).into_iter().find(|f| f.code == "breaker_above_feed").unwrap();
        assert_eq!((advice.severity, advice.value, advice.limit, advice.verified), (rules::Severity::Warning, 32, 25, false));
        run(&mut doc, Command::SetBreaker { circuit: c, amps: 25 });
        assert!(!codes(&doc).contains(&"breaker_above_feed"), "equal ratings: nothing to say");
    }

    #[test]
    fn a_charging_point_keeps_its_30ma_to_itself_across_boards() {
        let mut doc = Document::new();
        let d = child(&doc);
        let (_, board) = sub_board(&mut doc, d, "Garage");
        run(&mut doc, Command::AddDifferential { parent: None, board: Some(board) });
        let own = doc.differentials.last().unwrap().id;
        run(&mut doc, Command::SetDifferential { differential: own, sensitivity_ma: 30, kind: DifferentialType::B, rating_a: 40 });
        let charger = circuit(&mut doc, own, Some("charger"));
        circuit(&mut doc, d, Some("socket"));
        assert!(!codes(&doc).contains(&"charger_own_differential"), "its own 30 mA in the sub-board");
        // Right on the feed, its nearest 30 mA is the main board's, which protects another circuit.
        run(&mut doc, Command::RemoveCircuit { circuit: charger });
        circuit(&mut doc, board, Some("charger"));
        assert!(codes(&doc).contains(&"charger_own_differential"));
    }

    #[test]
    fn printed_sheets_send_from_the_feed_to_its_board_and_back() {
        let mut doc = Document::new();
        let d = child(&doc);
        circuit(&mut doc, d, Some("socket"));
        let (feed, board) = sub_board(&mut doc, d, "Garage");
        circuit(&mut doc, board, Some("socket"));
        let l = labels::compute(&doc);
        let pages = layout::printed(&doc, &l);
        assert_eq!(pages.len(), 2);
        let refs = |p: &layout::Scene| p.texts.iter().filter_map(|t| t.page_ref.clone()).collect::<Vec<_>>();
        assert!(refs(&pages[0]).iter().any(|r| r.key == Some("ref.board") && r.page == 2 && r.detail == "Garage"));
        assert!(refs(&pages[1]).iter().any(|r| r.key == Some("ref.feed") && r.page == 1 && r.detail == l.circuits[&feed]));
        assert!(pages[1].symbols.iter().all(|s| s.kind != "meter"), "the meter is on the main board's sheet");
        // While editing, both boards follow each other, each with its "+" on its supply line.
        let scene = layout::unifilaire(&doc, &l);
        assert!(scene.plus.iter().any(|p| p.target.t == "board" && p.target.id == board && p.y == 30.0));
        assert!(scene.plus.iter().any(|p| p.target.t == "meter"));
    }

    #[test]
    fn the_supply_cable_is_written_and_checked() {
        let mut doc = Document::new();
        assert_eq!(layout::supply_text(&doc), "XVB 4X10");
        run(&mut doc, Command::SetSupply { cable: "EXVB".into(), section_x10: 160, laying: "surface".into(), meter_a: Some(40) });
        let scene = layout::unifilaire(&doc, &labels::compute(&doc));
        assert!(scene.texts.iter().any(|t| t.text == "EXVB 4X16") && scene.texts.iter().any(|t| t.text == "In=40A"));
        assert_eq!(apply(&mut doc, &Command::SetSupply { cable: "EXVB".into(), section_x10: 15, laying: "surface".into(), meter_a: None }), Err(CoreError::InvalidValue));
    }

    #[test]
    fn a_board_tree_no_command_would_produce_is_a_damaged_file() {
        let mut doc = Document::new();
        let (feed, board) = sub_board(&mut doc, child_of_new(), "Garage");
        let in_sub = circuit(&mut doc, board, Some("socket"));
        let main = doc.main_board();
        let broken: Vec<Box<dyn Fn(&mut Document)>> = vec![
            // A feed with points.
            Box::new(move |d| d.circuit_mut(feed).unwrap().points.push(Point::new(900, "socket"))),
            // The sub-board fed by one of its own circuits.
            Box::new(move |d| d.boards[1].feed = Some(in_sub)),
            // A second main board.
            Box::new(|d| d.boards[1].feed = None),
            // A circuit right on the main board, before the general differential.
            Box::new(move |d| d.circuit_mut(in_sub).unwrap().differential = main),
            // A differential under a parent of another board.
            Box::new(move |d| {
                let parent = d.differentials[0].id;
                d.differentials.push(Differential { id: 901, sensitivity_ma: 30, kind: DifferentialType::A, rating_a: 40, parent: Some(parent), board });
            }),
            // Two boards with the same name.
            Box::new(|d| {
                let mut twin = d.boards[1].clone();
                twin.id = 902;
                twin.feed = d.circuits.first().map(|c| c.id);
                d.boards.push(twin);
            }),
        ];
        for (i, edit) in broken.iter().enumerate() {
            let mut bad = doc.clone();
            bad.next_id = 1_000;
            edit(&mut bad);
            assert_eq!(file::validate(&bad), Err(CoreError::FileDamaged), "case {i}");
        }
    }
}
