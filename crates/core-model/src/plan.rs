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
use crate::model::{Document, Floor, Id, Opening, OpeningKind, Placed, Room, Stair, Wall, PLAN_MAX_CM};
use crate::symbols;

/// Size of a symbol's box on the plan. Symbols are not to scale: they stay readable whatever the dwelling.
pub const SYMBOL_CM: i32 = 60;
/// Thickness of a wall as drawn.
pub const WALL_CM: i32 = 15;
pub const MIN_WALL_CM: i32 = 10;
pub const MAX_FLOORS: usize = 20;
pub const MAX_WALLS: usize = 2_000;
pub const MAX_ROOMS: usize = 200;
pub const MAX_OPENINGS: usize = 500;
pub const MAX_STAIRS: usize = 50;
pub const MIN_OPENING_CM: i32 = 30;
pub const MAX_OPENING_CM: i32 = 600;
/// Width and length of a new flight of stairs.
pub const STAIR_CM: (i32, i32) = (90, 300);
/// Depth of a step as drawn; the real one is not asked.
const STEP_CM: f32 = 25.0;

/// Width of a new opening: a usual inside door, a usual window, a garage door for one car.
pub fn default_width(kind: OpeningKind) -> i32 {
    match kind {
        OpeningKind::Door => 80,
        OpeningKind::Window => 120,
        OpeningKind::Garage => 240,
    }
}

pub fn stair_size_ok(width_cm: i32, length_cm: i32) -> bool {
    (50..=300).contains(&width_cm) && (50..=1_000).contains(&length_cm)
}

/// Keeps every opening inside its wall: it goes with a wall that is removed or has become too short, it gets
/// narrower than a wall that has become shorter than it, and it slides back between the two ends. Called after
/// every command, so that it is undone with the command that caused it.
pub fn tidy(doc: &mut Document) {
    for f in doc.floors.iter_mut().filter(|f| !f.openings.is_empty()) {
        let lengths: HashMap<Id, i32> = f.walls.iter().map(|w| (w.id, length_cm(w.x1, w.y1, w.x2, w.y2) as i32)).collect();
        f.openings.retain_mut(|o| {
            let Some(length) = lengths.get(&o.wall).copied().filter(|l| *l >= MIN_OPENING_CM) else { return false };
            o.width_cm = o.width_cm.min(length);
            o.at = o.at.clamp(0, length - o.width_cm);
            true
        });
    }
}

/// How a symbol sets itself against a wall: `turn` degrees bring its wall side to the top of its box, and its
/// centre then sits `offset_cm` from the axis of the wall.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Mount {
    pub turn: u16,
    pub offset_cm: i32,
}

/// `None` for what does not hang on a wall (ceiling lights, appliances): it is placed freely, upright.
pub fn mount(doc: &Document, what: Placed) -> Option<Mount> {
    let (turn, offset_cm) = match what {
        Placed::Board { .. } => (0, 20),
        // Away from the wall by its own size: a switch is read next to the door, not on the wall line.
        Placed::Control { .. } => (0, 38),
        Placed::Point { point } => match doc.point(point)?.kind.as_str() {
            // The stem of the socket ends on the face of the wall.
            "socket" => (0, 24),
            "data_socket" => (90, 28),
            "wall_light" => (270, 26),
            _ => return None,
        },
    };
    Some(Mount { turn, offset_cm })
}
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
            && f.placements.iter().all(|p| in_plan(p.x, p.y) && p.angle < 360)
            && f.openings.len() <= MAX_OPENINGS
            && f.stairs.len() <= MAX_STAIRS
            && f.openings.iter().all(|o| {
                f.walls.iter().find(|w| w.id == o.wall).is_some_and(|w| {
                    o.flip < 4 && (MIN_OPENING_CM..=MAX_OPENING_CM).contains(&o.width_cm) && o.at >= 0 && o.at <= length_cm(w.x1, w.y1, w.x2, w.y2) as i32 - o.width_cm
                })
            })
            && f.stairs.iter().all(|s| in_plan(s.x, s.y) && stair_size_ok(s.width_cm, s.length_cm) && s.angle < 360)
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
    /// Degrees, clockwise, around its centre.
    pub angle: u16,
    pub mount: Option<Mount>,
    /// Where the label is written, from the centre, in symbol sizes, and how it is anchored there
    /// (`start`, `middle`, `end`): away from the wall for what hangs on one.
    pub label_at: [f32; 2],
    pub label_anchor: &'static str,
}

/// The label of a free symbol sits at its lower right; the label of a symbol that hangs on a wall sits on the
/// side opposite to its wall side, so that it is never written on the wall.
fn label_place(mount: Option<Mount>, angle: u16) -> ([f32; 2], &'static str) {
    let Some(m) = mount else { return ([0.45, 0.4], "start") };
    let a = (((angle + 360 - m.turn % 360) % 360) as f32).to_radians();
    let (dx, dy) = (-a.sin(), a.cos());
    ([dx * 0.6, dy * 0.8], if dx > 0.3 { "start" } else if dx < -0.3 { "end" } else { "middle" })
}

/// A line of the drawing, point by point, in centimetres.
pub type Stroke = Vec<[f32; 2]>;

/// A door, a window or a garage door, ready to draw: the wall is erased from (`x1`, `y1`) to (`x2`, `y2`), then
/// `lines` are drawn with a thin pen. The screen and the printed sheet draw the same lines.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct OpeningView {
    pub id: Id,
    pub wall: Id,
    pub kind: OpeningKind,
    pub at: i32,
    pub width_cm: i32,
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
    pub lines: Vec<Stroke>,
}

/// A flight of stairs, ready to draw: `outline` is its four corners, `lines` its edge, its steps and the arrow
/// that goes up.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct StairView {
    pub id: Id,
    pub x: i32,
    pub y: i32,
    pub width_cm: i32,
    pub length_cm: i32,
    pub angle: u16,
    pub outline: Stroke,
    pub lines: Vec<Stroke>,
}

fn opening_view(w: &Wall, o: &Opening) -> OpeningView {
    let (ax, ay) = (w.x1 as f32, w.y1 as f32);
    let (dx, dy) = ((w.x2 - w.x1) as f32, (w.y2 - w.y1) as f32);
    let len = dx.hypot(dy).max(0.001);
    // Along the wall, and across it (to the right of its drawing direction).
    let (ux, uy) = (dx / len, dy / len);
    let (nx, ny) = (-uy, ux);
    let (at, width, half) = (o.at as f32, o.width_cm as f32, WALL_CM as f32 / 2.0);
    let pt = |along: f32, across: f32| [ax + ux * along + nx * across, ay + uy * along + ny * across];
    // The two jambs close the wall on each side of the opening.
    let mut lines = vec![vec![pt(at, -half), pt(at, half)], vec![pt(at + width, -half), pt(at + width, half)]];
    match o.kind {
        // The two faces of the wall and the glass between them.
        OpeningKind::Window => lines.extend([-half, 0.0, half].map(|a| vec![pt(at, a), pt(at + width, a)])),
        // A dashed line: the door lifts, it takes no room on the floor.
        OpeningKind::Garage => {
            let mut s = 0.0;
            while s < width {
                lines.push(vec![pt(at + s, 0.0), pt(at + (s + 15.0).min(width), 0.0)]);
                s += 25.0;
            }
        }
        // The leaf, open at a right angle, and the quarter circle it sweeps.
        OpeningKind::Door => {
            let (hinge, dir) = if o.flip & 1 == 0 { (at, 1.0) } else { (at + width, -1.0) };
            let side = if o.flip & 2 == 0 { 1.0 } else { -1.0 };
            lines.push(vec![pt(hinge, 0.0), pt(hinge, side * width)]);
            lines.push((0..=12).map(|i| {
                let a = i as f32 / 12.0 * std::f32::consts::FRAC_PI_2;
                pt(hinge + dir * width * a.sin(), side * width * a.cos())
            }).collect());
        }
    }
    let ([x1, y1], [x2, y2]) = (pt(at, 0.0), pt(at + width, 0.0));
    OpeningView { id: o.id, wall: o.wall, kind: o.kind, at: o.at, width_cm: o.width_cm, x1, y1, x2, y2, lines }
}

fn stair_view(s: &Stair) -> StairView {
    let (sin, cos) = (s.angle as f32).to_radians().sin_cos();
    let pt = |x: f32, y: f32| [s.x as f32 + x * cos - y * sin, s.y as f32 + x * sin + y * cos];
    let (w, l) = (s.width_cm as f32 / 2.0, s.length_cm as f32 / 2.0);
    let outline = vec![pt(-w, -l), pt(w, -l), pt(w, l), pt(-w, l)];
    let mut lines = vec![outline.iter().copied().chain([outline[0]]).collect::<Stroke>()];
    let steps = (s.length_cm as f32 / STEP_CM).round().max(2.0);
    let step = 2.0 * l / steps;
    lines.extend((1..steps as i32).map(|i| vec![pt(-w, -l + step * i as f32), pt(w, -l + step * i as f32)]));
    // The arrow goes up the stairs, from the middle of the first step to the middle of the last one.
    let (top, head) = (-l + step / 2.0, (w / 2.0).min(15.0));
    lines.push(vec![pt(0.0, l - step / 2.0), pt(0.0, top)]);
    lines.push(vec![pt(-head, top + head), pt(0.0, top), pt(head, top + head)]);
    StairView { id: s.id, x: s.x, y: s.y, width_cm: s.width_cm, length_cm: s.length_cm, angle: s.angle, outline, lines }
}

pub fn opening_views(floor: &Floor) -> Vec<OpeningView> {
    floor.openings.iter().filter_map(|o| floor.walls.iter().find(|w| w.id == o.wall).map(|w| opening_view(w, o))).collect()
}

pub fn stair_views(floor: &Floor) -> Vec<StairView> {
    floor.stairs.iter().map(stair_view).collect()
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
    pub mount: Option<Mount>,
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
    pub openings: Vec<OpeningView>,
    pub stairs: Vec<StairView>,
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
    let (mut xs, mut ys): (Vec<i32>, Vec<i32>) = (xs.collect(), ys.collect());
    // A door swings out of its wall, and stairs have a size: their lines count too.
    let (openings, stairs) = (opening_views(floor), stair_views(floor));
    for [x, y] in openings.iter().flat_map(|o| o.lines.iter()).chain(stairs.iter().flat_map(|s| s.lines.iter())).flatten() {
        xs.extend([x.floor() as i32, x.ceil() as i32]);
        ys.extend([y.floor() as i32, y.ceil() as i32]);
    }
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
            let mount = mount(doc, p.what);
            let (label_at, label_anchor) = label_place(mount, p.angle);
            ItemView { id: p.id, what: p.what, x: p.x, y: p.y, drawing, label: label(labels, p.what), name, angle: p.angle, mount, label_at, label_anchor }
        })
        .collect();
    let to_place: Vec<ToPlace> = everything(doc)
        .into_iter()
        .filter_map(|what| {
            let total = wanted(doc, what);
            let remaining = total.saturating_sub(placed(doc, what));
            let (drawing, name) = drawing(doc, what);
            (remaining > 0).then(|| ToPlace { what, drawing, label: label(labels, what), name, remaining, total, mount: mount(doc, what) })
        })
        .collect();
    PlanScene {
        floor: floor.id,
        walls: floor.walls.iter().map(|w| WallView { id: w.id, x1: w.x1, y1: w.y1, x2: w.x2, y2: w.y2, length_cm: length_cm(w.x1, w.y1, w.x2, w.y2) }).collect(),
        rooms: floor.rooms.clone(),
        openings: opening_views(floor),
        stairs: stair_views(floor),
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
            apply(&mut doc, &Command::Place { floor, what, x: 100 + i * 100, y: 100, angle: 0 }).unwrap();
        }
        assert_eq!(apply(&mut doc, &Command::Place { floor, what, x: 500, y: 100, angle: 0 }).unwrap_err(), CoreError::AlreadyPlaced);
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
            apply(&mut doc, &Command::Place { floor, what: Placed::Point { point: p }, x, y: 100, angle: 0 }).unwrap();
        }
        apply(&mut doc, &Command::Place { floor, what: Placed::Control { point: p }, x: 300, y: 100, angle: 0 }).unwrap();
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
        apply(&mut doc, &Command::Place { floor, what: Placed::Control { point: p }, x: 300, y: 100, angle: 0 }).unwrap();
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
    fn an_opening_lives_in_its_wall() {
        let (mut doc, _, floor) = doc_with_light();
        apply(&mut doc, &Command::AddWall { floor, x1: 1000, y1: 1000, x2: 1400, y2: 1000 }).unwrap();
        let wall = doc.floors[0].walls[0].id;
        // Asked beyond the end of the wall: brought back inside it.
        apply(&mut doc, &Command::AddOpening { wall, kind: OpeningKind::Door, at: 390 }).unwrap();
        apply(&mut doc, &Command::AddOpening { wall, kind: OpeningKind::Window, at: 50 }).unwrap();
        let (door, window) = (doc.floors[0].openings[0].id, doc.floors[0].openings[1].id);
        let at = |d: &Document| d.floors[0].openings.iter().map(|o| (o.at, o.width_cm)).collect::<Vec<_>>();
        assert_eq!(at(&doc), vec![(320, 80), (50, 120)]);
        // A wider window keeps its middle; too wide for the wall is refused.
        apply(&mut doc, &Command::SetOpeningWidth { opening: window, width_cm: 160 }).unwrap();
        assert_eq!(at(&doc)[1], (30, 160));
        for bad in [Command::SetOpeningWidth { opening: window, width_cm: 500 }, Command::SetOpeningWidth { opening: window, width_cm: 10 }] {
            assert_eq!(apply(&mut doc.clone(), &bad).unwrap_err(), CoreError::InvalidValue, "{bad:?}");
        }
        // The wall gets shorter: the door slides back, the window gets narrower, both stay in the wall.
        apply(&mut doc, &Command::SetWallLength { wall, length_cm: 100 }).unwrap();
        assert_eq!(at(&doc), vec![(20, 80), (0, 100)]);
        assert!(valid(&doc));
        // On a wall that does not exist: no document made by the commands says so.
        let mut broken = doc.clone();
        broken.floors[0].openings[0].wall = 9999;
        assert!(!valid(&broken));
        // Onto another wall, then four ways to open and back to the first.
        apply(&mut doc, &Command::AddWall { floor, x1: 1000, y1: 1000, x2: 1000, y2: 1300 }).unwrap();
        let other = doc.floors[0].walls[1].id;
        apply(&mut doc, &Command::MoveOpening { opening: door, wall: other, at: 110 }).unwrap();
        assert_eq!((doc.floors[0].openings[0].wall, doc.floors[0].openings[0].at), (other, 110));
        for expected in [1, 2, 3, 0] {
            apply(&mut doc, &Command::FlipOpening { opening: door }).unwrap();
            assert_eq!(doc.floors[0].openings[0].flip, expected);
        }
        // The wall goes, its openings with it.
        apply(&mut doc, &Command::RemoveWall { wall: other }).unwrap();
        assert_eq!(doc.floors[0].openings.iter().map(|o| o.id).collect::<Vec<_>>(), vec![window]);
        apply(&mut doc, &Command::RemoveOpening { opening: window }).unwrap();
        assert_eq!(apply(&mut doc, &Command::RemoveOpening { opening: window }).unwrap_err(), CoreError::UnknownPlanItem);
        assert_eq!(apply(&mut doc, &Command::AddOpening { wall: 9999, kind: OpeningKind::Garage, at: 0 }).unwrap_err(), CoreError::UnknownPlanItem);
    }

    #[test]
    fn a_door_is_drawn_with_its_leaf_and_its_swing() {
        let (mut doc, _, floor) = doc_with_light();
        apply(&mut doc, &Command::AddWall { floor, x1: 1000, y1: 1000, x2: 1400, y2: 1000 }).unwrap();
        let wall = doc.floors[0].walls[0].id;
        apply(&mut doc, &Command::AddOpening { wall, kind: OpeningKind::Door, at: 100 }).unwrap();
        let round = |v: &OpeningView| v.lines.iter().map(|l| l.iter().map(|p| [p[0].round() as i32, p[1].round() as i32]).collect::<Vec<_>>()).collect::<Vec<_>>();
        let view = &opening_views(&doc.floors[0])[0];
        assert_eq!((view.x1, view.y1, view.x2, view.y2), (1100.0, 1000.0, 1180.0, 1000.0));
        let lines = round(view);
        // Two jambs across the wall, the leaf at a right angle from the hinge, the arc back to the other edge.
        assert_eq!(lines[..3], [vec![[1100, 993], [1100, 1008]], vec![[1180, 993], [1180, 1008]], vec![[1100, 1000], [1100, 1080]]]);
        assert_eq!((lines[3][0], lines[3][12]), ([1100, 1080], [1180, 1000]));
        // The door swing counts in what the drawing occupies: from the far face of the wall to the tip of the leaf.
        assert_eq!(bounds(&doc.floors[0]).h, 8 + 80 + 200);
        // Hinged at the other edge, opening on the other side.
        let opening = doc.floors[0].openings[0].id;
        for _ in 0..3 {
            apply(&mut doc, &Command::FlipOpening { opening }).unwrap();
        }
        let lines = round(&opening_views(&doc.floors[0])[0]);
        assert_eq!((lines[2].clone(), lines[3][12]), (vec![[1180, 1000], [1180, 920]], [1100, 1000]));
        let labels = crate::labels::compute(&doc);
        assert_eq!(scene(&doc, &labels, &doc.floors[0]).openings.len(), 1);
    }

    #[test]
    fn stairs_are_placed_sized_and_turned() {
        let (mut doc, _, floor) = doc_with_light();
        apply(&mut doc, &Command::AddStair { floor, x: 1000, y: 1000 }).unwrap();
        let stair = doc.floors[0].stairs[0].id;
        let view = &stair_views(&doc.floors[0])[0];
        assert_eq!(view.outline, vec![[955.0, 850.0], [1045.0, 850.0], [1045.0, 1150.0], [955.0, 1150.0]]);
        // The edge, eleven lines between twelve steps, the arrow and its head.
        assert_eq!(view.lines.len(), 1 + 11 + 2);
        apply(&mut doc, &Command::SetStair { stair, width_cm: 100, length_cm: 200, angle: 90 }).unwrap();
        apply(&mut doc, &Command::MoveStair { stair, x: 2000, y: 2000 }).unwrap();
        let corners: Vec<[i32; 2]> = stair_views(&doc.floors[0])[0].outline.iter().map(|p| [p[0].round() as i32, p[1].round() as i32]).collect();
        assert_eq!(corners, vec![[2100, 1950], [2100, 2050], [1900, 2050], [1900, 1950]]);
        assert!(valid(&doc));
        for bad in [Command::SetStair { stair, width_cm: 10, length_cm: 200, angle: 0 }, Command::SetStair { stair, width_cm: 100, length_cm: 200, angle: 360 }, Command::MoveStair { stair, x: -1, y: 0 }] {
            assert_eq!(apply(&mut doc.clone(), &bad).unwrap_err(), CoreError::InvalidValue, "{bad:?}");
        }
        apply(&mut doc, &Command::RemoveStair { stair }).unwrap();
        assert!(doc.floors[0].stairs.is_empty());
    }

    #[test]
    fn what_hangs_on_a_wall_says_so_and_keeps_its_angle() {
        let (mut doc, light, floor) = doc_with_light();
        let c = doc.circuits[0].id;
        apply(&mut doc, &Command::AddPoint { circuit: c, kind: "socket".into() }).unwrap();
        let socket = doc.circuits[0].points[1].id;
        assert_eq!(mount(&doc, Placed::Point { point: light }), None);
        assert_eq!(mount(&doc, Placed::Point { point: socket }), Some(Mount { turn: 0, offset_cm: 24 }));
        assert!(mount(&doc, Placed::Control { point: light }).is_some());
        apply(&mut doc, &Command::Place { floor, what: Placed::Point { point: socket }, x: 500, y: 524, angle: 90 }).unwrap();
        let placement = doc.floors[0].placements[0].id;
        let labels = crate::labels::compute(&doc);
        let s = scene(&doc, &labels, &doc.floors[0]);
        assert_eq!((s.items[0].angle, s.items[0].mount), (90, Some(Mount { turn: 0, offset_cm: 24 })));
        // Turned a quarter turn, its wall side is on the right: the label is written on its left.
        assert_eq!((s.items[0].label_at.map(|v| (v * 10.0).round() as i32), s.items[0].label_anchor), ([-6, 0], "end"));
        assert_eq!(label_place(None, 0), ([0.45, 0.4], "start"));
        assert!(s.to_place.iter().all(|t| t.mount.is_some() == !matches!(t.what, Placed::Point { .. })));
        apply(&mut doc, &Command::MovePlacement { placement, x: 600, y: 524, angle: 180 }).unwrap();
        assert_eq!(doc.floors[0].placements[0].angle, 180);
        assert_eq!(apply(&mut doc, &Command::MovePlacement { placement, x: 600, y: 524, angle: 360 }).unwrap_err(), CoreError::InvalidValue);
        // A command written before the angle existed still reads: the symbol is upright.
        let old: Command = serde_json::from_str(r#"{"type":"move_placement","placement":1,"x":1,"y":2}"#).unwrap();
        assert_eq!(old, Command::MovePlacement { placement: 1, x: 1, y: 2, angle: 0 });
    }

    #[test]
    fn an_empty_plan_shows_a_default_area() {
        let doc = Document::new();
        assert_eq!(bounds(&doc.floors[0]), Bounds { x: 4400, y: 4600, w: 1200, h: 800 });
        assert!(valid(&doc));
    }
}
