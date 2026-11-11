//! The position plan: the second view of the single model (docs/adr/0009-plan-de-position.md).
//! A point exists once; the plan shows it through placements. Walls and room names only describe the
//! dwelling. Everything is in centimetres, as integers: the plan is proportioned, and printed at a round scale
//! (the RGIE defines a plan as drawn "à l'échelle", chapter 2.12, and fixes no scale).
//!
//! What has to be placed is derived, never stored: each board, each identical item of a point (a light "x3"
//! is placed three times), and each switch symbol of a light. Board devices stay in the board.

use std::collections::HashMap;

use serde::Serialize;

use crate::catalog;
use crate::labels::Labels;
use crate::model::{Document, Floor, Id, Placed, Room, PLAN_MAX_CM};
use crate::symbols;

/// Size of a symbol's box on the plan. Symbols are not to scale: they stay readable whatever the dwelling.
pub const SYMBOL_CM: i32 = 60;
/// Thickness of a wall as drawn.
pub const WALL_CM: i32 = 15;
pub const MIN_WALL_CM: i32 = 10;
pub const MAX_FLOORS: usize = 20;
pub const MAX_WALLS: usize = 2_000;
pub const MAX_ROOMS: usize = 200;
/// Area shown while the plan is empty, in the middle of the space: the dwelling can then grow on every side.
const EMPTY: Bounds = Bounds { x: 4_400, y: 4_600, w: 1_200, h: 800 };
/// Margin kept around a drawn plan.
const MARGIN: i32 = 100;

pub fn in_plan(x: i32, y: i32) -> bool {
    (0..=PLAN_MAX_CM).contains(&x) && (0..=PLAN_MAX_CM).contains(&y)
}

/// Length of a wall, rounded to the centimetre.
pub fn length_cm(x1: i32, y1: i32, x2: i32, y2: i32) -> u32 {
    (((x2 - x1) as f64).hypot((y2 - y1) as f64)).round() as u32
}

/// How many symbols `what` puts on the plan; 0 when it is not (or no longer) something to place.
pub fn wanted(doc: &Document, what: Placed) -> u32 {
    match what {
        Placed::Board { board } => u32::from(doc.board(board).is_some()),
        Placed::Point { point } => doc.point(point).filter(|p| catalog::kind(&p.kind).is_some()).map_or(0, |p| p.quantity),
        Placed::Control { point } => doc
            .point(point)
            .filter(|p| catalog::kind(&p.kind).is_some_and(|k| k.light))
            .and_then(|p| p.control.as_deref().and_then(catalog::control).map(|c| control_symbols(c, p)))
            .unwrap_or(0),
    }
}

/// Switches a light's control puts on the plan: a two-way chain has its two two-way switches and its intermediates.
pub fn control_symbols(c: &catalog::Control, p: &crate::model::Point) -> u32 {
    if c.key == "intermediate" { 2 + p.intermediates as u32 } else { c.symbols as u32 }
}

/// How many symbols of `what` are on the plan, all levels together.
pub fn placed(doc: &Document, what: Placed) -> u32 {
    doc.floors.iter().flat_map(|f| f.placements.iter()).filter(|p| p.what == what).count() as u32
}

/// Removes the placements that have nothing left to show: their point is gone, its quantity went down, its
/// switch was removed. Called after every command, so that it is undone with the command that caused it.
pub fn prune(doc: &mut Document) {
    let mut seen: HashMap<Placed, u32> = HashMap::new();
    let mut keep: Vec<Vec<bool>> = Vec::with_capacity(doc.floors.len());
    for floor in &doc.floors {
        let mut flags = Vec::with_capacity(floor.placements.len());
        for p in &floor.placements {
            let n = seen.entry(p.what).or_insert(0);
            *n += 1;
            flags.push(*n <= wanted(doc, p.what));
        }
        keep.push(flags);
    }
    if keep.iter().flatten().all(|k| *k) {
        return;
    }
    for (floor, flags) in doc.floors.iter_mut().zip(keep) {
        let mut it = flags.into_iter();
        floor.placements.retain(|_| it.next().unwrap_or(false));
    }
}

/// True when the plan of a document coming from outside respects what the commands guarantee.
pub fn valid(doc: &Document) -> bool {
    if doc.floors.is_empty() || doc.floors.len() > MAX_FLOORS {
        return false;
    }
    let geometry = doc.floors.iter().all(|f| {
        f.name.chars().count() <= 60
            && f.walls.len() <= MAX_WALLS
            && f.rooms.len() <= MAX_ROOMS
            && f.walls.iter().all(|w| in_plan(w.x1, w.y1) && in_plan(w.x2, w.y2) && length_cm(w.x1, w.y1, w.x2, w.y2) >= MIN_WALL_CM as u32)
            && f.rooms.iter().all(|r| in_plan(r.x, r.y) && !r.name.is_empty() && r.name.chars().count() <= 60)
            && f.placements.iter().all(|p| in_plan(p.x, p.y))
    });
    // Never more symbols on the plan than the installation has.
    let mut counts: HashMap<Placed, u32> = HashMap::new();
    for p in doc.floors.iter().flat_map(|f| f.placements.iter()) {
        *counts.entry(p.what).or_insert(0) += 1;
    }
    geometry && counts.iter().all(|(what, n)| *n <= wanted(doc, *what))
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct WallView {
    pub id: Id,
    pub x1: i32,
    pub y1: i32,
    pub x2: i32,
    pub y2: i32,
    pub length_cm: u32,
}

/// A symbol on the plan. `x`, `y` is its centre; `drawing` names its drawing in `View::symbols`.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ItemView {
    pub id: Id,
    pub what: Placed,
    pub x: i32,
    pub y: i32,
    pub drawing: String,
    /// Same label as on the single-line diagram; a switch carries the label of what it controls.
    pub label: String,
    /// Text key of its name: `kind.<key>`, or `plan.board`.
    pub name: String,
}

/// Something of the installation that is not entirely on the plan yet.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ToPlace {
    pub what: Placed,
    pub drawing: String,
    pub label: String,
    /// Text key of its name: `kind.<key>`, or `plan.board`.
    pub name: String,
    pub remaining: u32,
    pub total: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Bounds {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

/// One level, ready to draw: the screen and the printed sheet use the same data.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PlanScene {
    pub floor: Id,
    pub walls: Vec<WallView>,
    pub rooms: Vec<Room>,
    pub items: Vec<ItemView>,
    pub to_place: Vec<ToPlace>,
    /// Symbols still to place, all entries together.
    pub remaining: u32,
    /// What the drawing occupies, with a margin; a default area while the plan is empty.
    pub bounds: Bounds,
    pub symbol_cm: i32,
    pub wall_cm: i32,
}

fn drawing(doc: &Document, what: Placed) -> (String, String) {
    match what {
        Placed::Board { .. } => (String::from("board"), String::from("plan.board")),
        Placed::Point { point } => match doc.point(point) {
            Some(p) => {
                let flags = p.socket_flags();
                let opts = if p.kind == "socket" { flags.as_str() } else { symbols::DEFAULT_SOCKET };
                (symbols::name(&p.kind, false, p.per_box, opts), format!("kind.{}", p.kind))
            }
            None => (String::from("appliance"), String::from("kind.appliance")),
        },
        Placed::Control { point } => {
            let key = doc.point(point).and_then(|p| p.control.clone()).unwrap_or_else(|| String::from("switch"));
            (format!("control_{key}"), format!("kind.control_{key}"))
        }
    }
}

fn label(labels: &Labels, what: Placed) -> String {
    match what {
        Placed::Board { board } => labels.boards.get(&board).cloned().unwrap_or_default(),
        Placed::Point { point } => labels.points.get(&point).cloned().unwrap_or_default(),
        Placed::Control { point } => labels.controls.get(&point).or_else(|| labels.points.get(&point)).cloned().unwrap_or_default(),
    }
}

/// Everything the installation puts on the plan, in the order of the single-line diagram, the boards first.
pub fn everything(doc: &Document) -> Vec<Placed> {
    let mut out: Vec<Placed> = doc.ordered_boards().iter().map(|b| Placed::Board { board: b.id }).collect();
    for c in doc.ordered_circuits() {
        for p in &c.points {
            out.push(Placed::Point { point: p.id });
            if wanted(doc, Placed::Control { point: p.id }) > 0 {
                out.push(Placed::Control { point: p.id });
            }
        }
    }
    out
}

/// Symbols still to place in the whole document.
pub fn remaining(doc: &Document) -> u32 {
    everything(doc).into_iter().map(|w| wanted(doc, w).saturating_sub(placed(doc, w))).sum()
}

pub fn bounds(floor: &Floor) -> Bounds {
    bounds_with(floor, MARGIN)
}

/// What the drawing occupies with `margin` centimetres around it; a default area while the plan is empty.
pub fn bounds_with(floor: &Floor, margin: i32) -> Bounds {
    let half = SYMBOL_CM / 2;
    let xs = floor.walls.iter().flat_map(|w| [w.x1, w.x2]).chain(floor.rooms.iter().map(|r| r.x)).chain(floor.placements.iter().flat_map(|p| [p.x - half, p.x + half]));
    let ys = floor.walls.iter().flat_map(|w| [w.y1, w.y2]).chain(floor.rooms.iter().map(|r| r.y)).chain(floor.placements.iter().flat_map(|p| [p.y - half, p.y + half]));
    let (xs, ys): (Vec<i32>, Vec<i32>) = (xs.collect(), ys.collect());
    match (xs.iter().min(), xs.iter().max(), ys.iter().min(), ys.iter().max()) {
        (Some(x0), Some(x1), Some(y0), Some(y1)) => Bounds { x: x0 - margin, y: y0 - margin, w: x1 - x0 + 2 * margin, h: y1 - y0 + 2 * margin },
        _ => EMPTY,
    }
}

/// Symbols of this level that are not in table 2.23, in the order they were placed: the printed sheet
/// explains them in its legend (3.1.2.1 a), like the single-line diagram does.
pub fn legend(doc: &Document, floor: &Floor) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for p in &floor.placements {
        let Placed::Point { point } = p.what else { continue };
        let Some(point) = doc.point(point) else { continue };
        let Some(kind) = catalog::kind(&point.kind) else { continue };
        let key = if kind.socket && !symbols::official_socket(&point.socket_flags()) {
            symbols::socket_legend_key(&point.socket_flags())
        } else if kind.official.is_none() {
            point.kind.clone()
        } else {
            continue;
        };
        if !out.contains(&key) {
            out.push(key);
        }
    }
    out
}

/// One scene per level.
pub fn scenes(doc: &Document, labels: &Labels) -> Vec<PlanScene> {
    doc.floors.iter().map(|f| scene(doc, labels, f)).collect()
}

pub fn scene(doc: &Document, labels: &Labels, floor: &Floor) -> PlanScene {
    let items = floor
        .placements
        .iter()
        .map(|p| {
            let (drawing, name) = drawing(doc, p.what);
            ItemView { id: p.id, what: p.what, x: p.x, y: p.y, drawing, label: label(labels, p.what), name }
        })
        .collect();
    let to_place: Vec<ToPlace> = everything(doc)
        .into_iter()
        .filter_map(|what| {
            let total = wanted(doc, what);
            let remaining = total.saturating_sub(placed(doc, what));
            let (drawing, name) = drawing(doc, what);
            (remaining > 0).then(|| ToPlace { what, drawing, label: label(labels, what), name, remaining, total })
        })
        .collect();
    PlanScene {
        floor: floor.id,
        walls: floor.walls.iter().map(|w| WallView { id: w.id, x1: w.x1, y1: w.y1, x2: w.x2, y2: w.y2, length_cm: length_cm(w.x1, w.y1, w.x2, w.y2) }).collect(),
        rooms: floor.rooms.clone(),
        items,
        remaining: to_place.iter().map(|t| t.remaining).sum(),
        to_place,
        bounds: bounds(floor),
        symbol_cm: SYMBOL_CM,
        wall_cm: WALL_CM,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::{apply, Command, CoreError};

    fn doc_with_light() -> (Document, Id, Id) {
        let mut doc = Document::new();
        let child = doc.differentials[1].id;
        apply(&mut doc, &Command::AddCircuit { differential: child }).unwrap();
        let c = doc.circuits[0].id;
        apply(&mut doc, &Command::AddPoint { circuit: c, kind: "light".into() }).unwrap();
        let p = doc.circuits[0].points[0].id;
        let floor = doc.floors[0].id;
        (doc, p, floor)
    }

    #[test]
    fn a_light_x3_is_placed_three_times_and_no_more() {
        let (mut doc, p, floor) = doc_with_light();
        apply(&mut doc, &Command::SetQuantity { point: p, quantity: 3 }).unwrap();
        let what = Placed::Point { point: p };
        assert_eq!((wanted(&doc, what), wanted(&doc, Placed::Control { point: p })), (3, 1));
        // Board, three lights, one switch.
        assert_eq!(remaining(&doc), 5);
        for i in 0..3 {
            apply(&mut doc, &Command::Place { floor, what, x: 100 + i * 100, y: 100 }).unwrap();
        }
        assert_eq!(apply(&mut doc, &Command::Place { floor, what, x: 500, y: 100 }).unwrap_err(), CoreError::AlreadyPlaced);
        assert_eq!(remaining(&doc), 2);
        let labels = crate::labels::compute(&doc);
        let scene = scene(&doc, &labels, &doc.floors[0]);
        assert_eq!(scene.items.len(), 3);
        assert!(scene.items.iter().all(|i| i.label == "A" && i.drawing == "light"));
        assert_eq!(scene.to_place.iter().map(|t| (t.name.as_str(), t.remaining)).collect::<Vec<_>>(), vec![("plan.board", 1), ("kind.control_switch", 1)]);
    }

    #[test]
    fn lowering_the_quantity_or_removing_the_switch_takes_the_extra_symbols_off() {
        let (mut doc, p, floor) = doc_with_light();
        apply(&mut doc, &Command::SetQuantity { point: p, quantity: 2 }).unwrap();
        for x in [100, 200] {
            apply(&mut doc, &Command::Place { floor, what: Placed::Point { point: p }, x, y: 100 }).unwrap();
        }
        apply(&mut doc, &Command::Place { floor, what: Placed::Control { point: p }, x: 300, y: 100 }).unwrap();
        apply(&mut doc, &Command::SetQuantity { point: p, quantity: 1 }).unwrap();
        assert_eq!(doc.floors[0].placements.len(), 2, "the second light is gone, the first one keeps its place");
        assert_eq!(doc.floors[0].placements[0].x, 100);
        apply(&mut doc, &Command::SetControl { point: p, control: None }).unwrap();
        assert_eq!(doc.floors[0].placements.len(), 1);
        apply(&mut doc, &Command::RemovePoint { point: p }).unwrap();
        assert!(doc.floors[0].placements.is_empty());
    }

    #[test]
    fn the_switch_carries_the_label_of_the_light_and_follows_the_diagram() {
        let (mut doc, p, floor) = doc_with_light();
        let c = doc.circuits[0].id;
        apply(&mut doc, &Command::AddPoint { circuit: c, kind: "socket".into() }).unwrap();
        apply(&mut doc, &Command::Place { floor, what: Placed::Control { point: p }, x: 300, y: 100 }).unwrap();
        let labels = crate::labels::compute(&doc);
        let s = scene(&doc, &labels, &doc.floors[0]);
        assert_eq!((s.items[0].label.as_str(), s.items[0].drawing.as_str()), ("A1", "control_switch"));
    }

    #[test]
    fn walls_are_measured_and_bounded() {
        let (mut doc, _, floor) = doc_with_light();
        apply(&mut doc, &Command::AddWall { floor, x1: 0, y1: 0, x2: 300, y2: 400 }).unwrap();
        let wall = doc.floors[0].walls[0].id;
        assert_eq!(length_cm(0, 0, 300, 400), 500);
        // Correcting the measure keeps the start and the direction.
        apply(&mut doc, &Command::SetWallLength { wall, length_cm: 250 }).unwrap();
        assert_eq!((doc.floors[0].walls[0].x2, doc.floors[0].walls[0].y2), (150, 200));
        for bad in [Command::AddWall { floor, x1: 0, y1: 0, x2: 5, y2: 0 }, Command::AddWall { floor, x1: -1, y1: 0, x2: 100, y2: 0 }, Command::AddWall { floor, x1: 0, y1: 0, x2: PLAN_MAX_CM + 1, y2: 0 }, Command::SetWallLength { wall, length_cm: 5 }] {
            assert_eq!(apply(&mut doc, &bad).unwrap_err(), CoreError::InvalidValue, "{bad:?}");
        }
        assert_eq!(apply(&mut doc, &Command::RemoveWall { wall: 9999 }).unwrap_err(), CoreError::UnknownPlanItem);
        let b = bounds(&doc.floors[0]);
        assert_eq!((b.x, b.y, b.w, b.h), (-100, -100, 350, 400));
    }

    #[test]
    fn correcting_a_measure_keeps_a_rectangular_room_rectangular() {
        let (mut doc, _, floor) = doc_with_light();
        // A room of 5.80 m by 4.50 m, drawn in one go, and a wall that ends in the middle of its top wall.
        for (x1, y1, x2, y2) in [(1000, 1000, 1580, 1000), (1580, 1000, 1580, 1450), (1580, 1450, 1000, 1450), (1000, 1450, 1000, 1000), (1300, 1000, 1300, 800)] {
            apply(&mut doc, &Command::AddWall { floor, x1, y1, x2, y2 }).unwrap();
        }
        let ends = |d: &Document| d.floors[0].walls.iter().map(|w| (w.x1, w.y1, w.x2, w.y2)).collect::<Vec<_>>();
        let top = doc.floors[0].walls[0].id;
        // The top wall measures 5 m: the right wall is carried whole, the bottom wall shortens with it.
        apply(&mut doc, &Command::SetWallLength { wall: top, length_cm: 500 }).unwrap();
        assert_eq!(ends(&doc), vec![(1000, 1000, 1500, 1000), (1500, 1000, 1500, 1450), (1500, 1450, 1000, 1450), (1000, 1450, 1000, 1000), (1300, 1000, 1300, 800)]);
        // The left wall, drawn upwards, measures 4 m: its end is the start of the top wall, which is carried too.
        let left = doc.floors[0].walls[3].id;
        apply(&mut doc, &Command::SetWallLength { wall: left, length_cm: 400 }).unwrap();
        assert_eq!(ends(&doc)[..4], [(1000, 1050, 1500, 1050), (1500, 1050, 1500, 1450), (1500, 1450, 1000, 1450), (1000, 1450, 1000, 1050)]);
        // Too far: the room would leave the plan. Nothing is kept of a refused command (the engine works on a copy).
        let mut copy = doc.clone();
        assert_eq!(apply(&mut copy, &Command::SetWallLength { wall: top, length_cm: 9_500 }).unwrap_err(), CoreError::InvalidValue);
    }

    #[test]
    fn dragging_a_corner_moves_the_walls_that_meet_there() {
        let (mut doc, _, floor) = doc_with_light();
        for (x1, y1, x2, y2) in [(1000, 1000, 1400, 1000), (1400, 1000, 1400, 1300), (1400, 1300, 1000, 1300)] {
            apply(&mut doc, &Command::AddWall { floor, x1, y1, x2, y2 }).unwrap();
        }
        let ends = |d: &Document| d.floors[0].walls.iter().map(|w| (w.x1, w.y1, w.x2, w.y2)).collect::<Vec<_>>();
        apply(&mut doc, &Command::MoveCorner { floor, x: 1400, y: 1300, to_x: 1360, to_y: 1300 }).unwrap();
        assert_eq!(ends(&doc), vec![(1000, 1000, 1400, 1000), (1400, 1000, 1360, 1300), (1360, 1300, 1000, 1300)]);
        assert_eq!(apply(&mut doc, &Command::MoveCorner { floor, x: 5, y: 5, to_x: 50, to_y: 50 }).unwrap_err(), CoreError::UnknownPlanItem);
        // Onto the other end of a wall: it would have no length left.
        assert_eq!(apply(&mut doc.clone(), &Command::MoveCorner { floor, x: 1360, y: 1300, to_x: 1400, to_y: 1000 }).unwrap_err(), CoreError::InvalidValue);
        assert_eq!(apply(&mut doc.clone(), &Command::MoveCorner { floor, x: 1360, y: 1300, to_x: -10, to_y: 0 }).unwrap_err(), CoreError::InvalidValue);
    }

    #[test]
    fn an_empty_plan_shows_a_default_area() {
        let doc = Document::new();
        assert_eq!(bounds(&doc.floors[0]), Bounds { x: 4400, y: 4600, w: 1200, h: 800 });
        assert!(valid(&doc));
    }
}
