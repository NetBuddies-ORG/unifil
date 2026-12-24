//! The position plan: the second view of the single model (docs/adr/0009-plan-de-position.md).
//! A point exists once; the plan shows it through placements. Walls and room names only describe the
//! dwelling. Everything is in centimetres, as integers: the plan is proportioned, and printed at a round scale
//! (the RGIE defines a plan as drawn "à l'échelle", chapter 2.12, and fixes no scale).
//!
//! What has to be placed is derived, never stored: each board, each identical item of a point (a light "x3"
//! is placed three times), and each switch symbol of a light. Board devices stay in the board.

use std::collections::{BTreeMap, HashMap};

use serde::Serialize;

use crate::catalog;
use crate::labels::Labels;
use crate::model::{
    Background, Document, Floor, Furniture, Id, Opening, OpeningKind, Placed, PlanImage, Stair,
    StairShape, Wall, WallKind, Zone, PLAN_MAX_CM,
};
use crate::symbols;

/// Size of a symbol's box on the plan at the usual size (`SymbolSize::Normal`). Symbols are not to scale: they stay
/// readable whatever the dwelling; the project may take them smaller or larger (`Meta::symbol_size`, format 23).
pub const SYMBOL_CM: i32 = 60;
/// Thickness of a wall as drawn before format 14, when every wall looked alike. Kept for what has no wall of its
/// own to follow; a wall is drawn at the thickness of its kind (`WallKind::thickness_cm`).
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
/// Second flight of a staircase turned into a quarter-turn one, and diameter of a spiral staircase.
pub const STAIR2_CM: i32 = 150;
pub const SPIRAL_CM: i32 = 140;
pub const MAX_FURNITURE: usize = 300;
/// Bounds of a piece of furniture, both ways.
pub const FURNITURE_CM: (i32, i32) = (20, 1_000);
/// Bounds of a television, thinner than any furniture: its width, then its depth.
const TV_CM: [(i32, i32); 2] = [(40, 300), (5, 40)];
/// Usual height of the centre of a television on a wall, and of the unit it may stand on: habits, like `stand_of`.
const TV_HEIGHT_CM: i32 = 110;
const TV_UNIT_CM: i32 = 50;
/// Pictures and coloured zones of one level (format 20), and their sides (a zone both ways, a picture its width).
pub const MAX_IMAGES: usize = 30;
pub const MAX_ZONES: usize = 200;
pub const IMAGE_CM: (i32, i32) = (20, 3_000);
pub const ZONE_CM: (i32, i32) = (20, 3_000);
/// Width of a picture just laid on the plan, and size of a new zone.
pub const DEFAULT_IMAGE_CM: i32 = 200;
pub const DEFAULT_ZONE_CM: (i32, i32) = (200, 150);

/// The colours a zone may take, light enough for the symbols to stay readable through them, half-transparent.
/// The key is stored; the colour is the same on the screen and on paper.
pub const ZONE_COLORS: &[(&str, &str)] = &[
    ("yellow", "#f2d35c"),
    ("blue", "#7fb0e6"),
    ("green", "#8fcf94"),
    ("red", "#ec8f8f"),
    ("grey", "#b9b9b9"),
];

pub fn zone_color(key: &str) -> Option<&'static str> {
    ZONE_COLORS
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, hex)| *hex)
}

/// A side of a picture or of a zone, within bounds.
pub fn side_ok(cm: i32, bounds: (i32, i32)) -> bool {
    (bounds.0..=bounds.1).contains(&cm)
}

/// The four corners of a rectangle centred on (x, y), turned by `angle` degrees clockwise.
fn corners(x: i32, y: i32, w: i32, h: i32, angle: u16) -> Stroke {
    let at = placed_at(x, y, angle);
    let (hw, hh) = (w as f32 / 2.0, h as f32 / 2.0);
    [[-hw, -hh], [hw, -hh], [hw, hh], [-hw, hh]]
        .into_iter()
        .map(at)
        .collect()
}

/// A picture laid on the level, as drawn: its key (the interface asks for its content once), its corners.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ImageView {
    pub id: Id,
    pub picture: String,
    pub x: i32,
    pub y: i32,
    pub width_cm: i32,
    pub height_cm: i32,
    pub angle: u16,
    pub mirror: bool,
    pub corners: Stroke,
}

/// A coloured zone as drawn: its colour as `#rrggbb` beside its key.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ZoneView {
    pub id: Id,
    pub x: i32,
    pub y: i32,
    pub width_cm: i32,
    pub depth_cm: i32,
    pub angle: u16,
    pub color: String,
    pub fill: &'static str,
    pub corners: Stroke,
}

pub fn image_views(floor: &Floor) -> Vec<ImageView> {
    floor
        .images
        .iter()
        .map(|i: &PlanImage| ImageView {
            id: i.id,
            picture: i.picture.clone(),
            x: i.x,
            y: i.y,
            width_cm: i.width_cm,
            height_cm: i.height_cm(),
            angle: i.angle,
            mirror: i.mirror,
            corners: corners(i.x, i.y, i.width_cm, i.height_cm(), i.angle),
        })
        .collect()
}

pub fn zone_views(floor: &Floor) -> Vec<ZoneView> {
    floor
        .zones
        .iter()
        .map(|z: &Zone| ZoneView {
            id: z.id,
            x: z.x,
            y: z.y,
            width_cm: z.width_cm,
            depth_cm: z.depth_cm,
            angle: z.angle,
            color: z.color.clone(),
            fill: zone_color(&z.color).unwrap_or("#b9b9b9"),
            corners: corners(z.x, z.y, z.width_cm, z.depth_cm, z.angle),
        })
        .collect()
}

/// Depth of a step as drawn; the real one is not asked.
const STEP_CM: f32 = 25.0;

/// Opening angle of a hinged door on the position plan (30°): keeps the leaf readable while leaving room
/// around the doorway for electrical symbols and labels.
const DOOR_ANGLE: f32 = std::f32::consts::FRAC_PI_6;

/// Width of a new opening, in centimetres.
pub fn default_width(kind: OpeningKind) -> i32 {
    match kind {
        OpeningKind::Door => 80,
        OpeningKind::DoubleDoor => 140,
        OpeningKind::SlidingDoor => 80,
        OpeningKind::Window => 120,
        OpeningKind::BayWindow => 240,
        OpeningKind::Garage => 240,
    }
}

/// Whether `flip` only carries bits meaningful for `kind`: bit 0 ("inverser") for door, sliding door and bay
/// window; bit 1 ("retourner") for door, double door and garage door.
pub fn opening_flip_ok(kind: OpeningKind, flip: u8) -> bool {
    flip & !opening_flips(kind) == 0
}

/// The bits of `Opening::flip` that mean something for `kind`.
pub fn opening_flips(kind: OpeningKind) -> u8 {
    match kind {
        OpeningKind::Door => 3,
        OpeningKind::DoubleDoor | OpeningKind::Garage => 2,
        OpeningKind::SlidingDoor | OpeningKind::BayWindow => 1,
        OpeningKind::Window => 0,
    }
}

/// Narrowest flight, and shortest straight one: a staircase follows the drawing, even one no builder would make.
/// A staircase that turns may have a flight of 0 cm: it starts or ends on its turn.
pub const STAIR_MIN_CM: (i32, i32) = (20, 10);
/// Smallest spiral staircase, across.
pub const SPIRAL_MIN_CM: i32 = 50;

/// The sizes a staircase of this shape accepts: a flight 20 cm to 3 m wide and 10 cm to 10 m long, 0 to 10 m for
/// the two flights of a staircase that turns; a spiral staircase 50 cm to 3 m across. A shape without a second
/// flight has none.
pub fn stair_ok(shape: StairShape, width_cm: i32, length_cm: i32, length2_cm: i32) -> bool {
    let flight = |l: i32| (STAIR_MIN_CM.1..=1_000).contains(&l);
    let width = (STAIR_MIN_CM.0..=300).contains(&width_cm);
    match shape {
        StairShape::Straight => width && flight(length_cm) && length2_cm == 0,
        StairShape::Quarter | StairShape::Winder => {
            let turn_flight = |l: i32| (0..=1_000).contains(&l);
            width && turn_flight(length_cm) && turn_flight(length2_cm)
        }
        StairShape::Spiral => {
            (SPIRAL_MIN_CM..=300).contains(&width_cm) && flight(length_cm) && length2_cm == 0
        }
    }
}

/// A piece of furniture or a sanitary fitting that can be put on the plan, with its usual size (width, then
/// depth, in centimetres). Never an electrical appliance: those are points of the installation (`catalog`),
/// placed as symbols, and a second drawing of them would be a copy (rule 1 of AGENTS.md).
pub struct FurnitureKind {
    pub key: &'static str,
    pub size: (i32, i32),
}

pub const FURNITURE: &[FurnitureKind] = &[
    FurnitureKind {
        key: "bed_single",
        size: (90, 200),
    },
    FurnitureKind {
        key: "bed_double",
        size: (160, 200),
    },
    FurnitureKind {
        key: "sofa",
        size: (200, 90),
    },
    FurnitureKind {
        key: "table",
        size: (160, 150),
    },
    FurnitureKind {
        key: "tv_unit",
        size: (160, 40),
    },
    FurnitureKind {
        key: "tv",
        size: (125, 10),
    },
    FurnitureKind {
        key: "wardrobe",
        size: (120, 60),
    },
    FurnitureKind {
        key: "kitchen_unit",
        size: (240, 60),
    },
    FurnitureKind {
        key: "sink",
        size: (120, 60),
    },
    FurnitureKind {
        key: "bathtub",
        size: (170, 75),
    },
    FurnitureKind {
        key: "shower",
        size: (90, 90),
    },
    FurnitureKind {
        key: "wc",
        size: (40, 65),
    },
    FurnitureKind {
        key: "washbasin",
        size: (60, 45),
    },
    FurnitureKind {
        key: "car",
        size: (180, 450),
    },
];

pub fn furniture_kind(key: &str) -> Option<&'static FurnitureKind> {
    FURNITURE.iter().find(|k| k.key == key)
}

/// Centimetres per pixel a picture under the plan may take: from a 1 : 1 scan of a detail to a photo of a site plan.
pub const BACKGROUND_SCALE: (f64, f64) = (0.01, 50.0);

/// A picture under a level stays on the plan, at a sensible scale, turned by at most half a turn.
pub fn background_ok(b: &Background) -> bool {
    [b.x, b.y, b.scale, b.angle].iter().all(|v| v.is_finite())
        && (0.0..=PLAN_MAX_CM as f64).contains(&b.x)
        && (0.0..=PLAN_MAX_CM as f64).contains(&b.y)
        && (BACKGROUND_SCALE.0..=BACKGROUND_SCALE.1).contains(&b.scale)
        && (-180.0..=180.0).contains(&b.angle)
        && (crate::picture::SIDE_PX.0..=crate::picture::SIDE_PX.1).contains(&b.width_px)
        && (crate::picture::SIDE_PX.0..=crate::picture::SIDE_PX.1).contains(&b.height_px)
        && crate::picture::is_key(&b.picture)
}

/// The four corners of the picture of a level, on the plan.
pub fn background_corners(b: &Background) -> [[f64; 2]; 4] {
    let (w, h) = (
        b.width_px as f64 * b.scale / 2.0,
        b.height_px as f64 * b.scale / 2.0,
    );
    let (sin, cos) = b.angle.to_radians().sin_cos();
    [[-w, -h], [w, -h], [w, h], [-w, h]]
        .map(|[x, y]| [b.x + x * cos - y * sin, b.y + x * sin + y * cos])
}

/// The least and the most a piece of furniture may take: its width, then its depth.
pub fn furniture_bounds(key: &str) -> [(i32, i32); 2] {
    if key == "tv" {
        TV_CM
    } else {
        [FURNITURE_CM; 2]
    }
}

pub fn furniture_size_ok(key: &str, width_cm: i32, depth_cm: i32) -> bool {
    let [w, d] = furniture_bounds(key);
    (w.0..=w.1).contains(&width_cm) && (d.0..=d.1).contains(&depth_cm)
}

/// Only a television hangs on a wall.
pub fn furniture_height_allowed(key: &str, cm: i32) -> bool {
    key == "tv" && HEIGHT_CM.contains(&cm)
}

/// Whether (`x`, `y`) is over a piece of furniture.
fn is_over(m: &Furniture, x: i32, y: i32) -> bool {
    let (dx, dy) = ((x - m.x) as f32, (y - m.y) as f32);
    let (sin, cos) = (m.angle as f32).to_radians().sin_cos();
    (dx * cos + dy * sin).abs() <= m.width_cm as f32 / 2.0
        && (dy * cos - dx * sin).abs() <= m.depth_cm as f32 / 2.0
}

/// How high the centre of a television is: over a television unit it stands on it, elsewhere it hangs at the usual
/// height, unless one was set by hand. Its screen is 16 by 9. `None` for what stands on the floor.
pub fn furniture_height(floor: &Floor, m: &Furniture) -> Option<Height> {
    if m.kind != "tv" {
        return None;
    }
    let on_unit = floor
        .furniture
        .iter()
        .any(|u| u.kind == "tv_unit" && is_over(u, m.x, m.y));
    let usual = if on_unit {
        TV_UNIT_CM + (m.width_cm as f32 * 9.0 / 32.0).round() as i32
    } else {
        TV_HEIGHT_CM
    };
    Some(Height {
        cm: m.height_cm.unwrap_or(usual),
        usual,
        set: m.height_cm.is_some(),
    })
}

/// Keeps every opening inside its wall: it goes with a wall that is removed or has become too short, it gets
/// narrower than a wall that has become shorter than it, and it slides back between the two ends. Called after
/// every command, so that it is undone with the command that caused it.
pub fn tidy(doc: &mut Document) {
    for f in doc.floors.iter_mut().filter(|f| !f.openings.is_empty()) {
        let lengths: HashMap<Id, i32> = f
            .walls
            .iter()
            .map(|w| (w.id, length_cm(w.x1, w.y1, w.x2, w.y2) as i32))
            .collect();
        f.openings.retain_mut(|o| {
            let Some(length) = lengths
                .get(&o.wall)
                .copied()
                .filter(|l| *l >= MIN_OPENING_CM)
            else {
                return false;
            };
            o.width_cm = o.width_cm.min(length);
            o.at = o.at.clamp(0, length - o.width_cm);
            true
        });
    }
}

/// How a symbol sets itself against a wall: `turn` degrees bring its wall side to the top of its box, and its
/// centre then sits `offset_cm` from the face of the wall (format 14: walls have two thicknesses), that is
/// half the wall's thickness plus `offset_cm` from its axis.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Mount {
    pub turn: u16,
    pub offset_cm: i32,
}

/// `None` for what does not hang on a wall (ceiling lights, appliances): it is placed freely, upright.
pub fn mount(doc: &Document, what: Placed) -> Option<Mount> {
    mount_sized(doc, what, doc.meta.symbol_size.cm())
}

/// The same, for symbols of `symbol_cm`: `SetSymbolSize` compares the distance to the wall before and after.
pub fn mount_sized(doc: &Document, what: Placed, symbol_cm: i32) -> Option<Mount> {
    let m = match what {
        // From the face of the wall: the distances from the axis of a 15 cm wall, as before format 14, less 7.5 cm.
        Placed::Board { .. } => Mount {
            turn: 0,
            offset_cm: 13,
        },
        Placed::Intermediate { .. } => kind_mount("control_two_way")?,
        // A push-button of a teleswitch hangs on the wall like a switch.
        Placed::Button { .. } => kind_mount("control_switch")?,
        Placed::Point { point } => kind_mount(&doc.point(point)?.kind)?,
    };
    Some(sized(m, symbol_cm))
}

/// A distance to the wall set for a symbol of `SYMBOL_CM` follows the size of the symbol: the stem of a socket
/// still ends on the face of the wall.
pub fn sized(m: Mount, symbol_cm: i32) -> Mount {
    Mount {
        turn: m.turn,
        offset_cm: (m.offset_cm * symbol_cm + SYMBOL_CM / 2) / SYMBOL_CM,
    }
}

/// How a point of `kind` sets itself against a wall, for a symbol of the usual size (`sized` for another one);
/// `None` when it is placed freely. Also used before the point exists, to show where a new point put down on the
/// plan would go (`PlanScene.kind_mounts`).
pub fn kind_mount(kind: &str) -> Option<Mount> {
    let (turn, offset_cm) = match kind {
        // The stem of the socket ends on the face of the wall.
        "socket" => (0, 17),
        "data_socket" => (90, 21),
        "wall_light" => (270, 19),
        // Cone motion detectors: apex at (20, 32), opening upwards; turn 180° sets the apex on the wall, facing into the room.
        "control_detector_wide" | "control_detector_narrow" => (180, 18),
        // Away from the wall by its own size: a switch is read next to the door, not on the wall line.
        // A doorbell push-button hangs by the door like a switch.
        "doorbell_button" => (0, 31),
        k if catalog::kind(k).is_some_and(|k| k.switch) => (0, 31),
        _ => return None,
    };
    Some(Mount { turn, offset_cm })
}
/// Heights a symbol on a wall may take, in centimetres above the finished floor: up to the ceiling of the 3D view.
pub const HEIGHT_CM: std::ops::RangeInclusive<i32> = 0..=250;

/// Where a symbol stands in the room, for the 3D view (`docs/adr/0053-vue-3d.md`).
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Fixing {
    Floor,
    Wall,
    Ceiling,
}

/// How high a symbol hangs on its wall, in centimetres: the usual height, or the one set by hand. Usual heights are
/// an indication for the 3D view, never a rule of the RGIE (which gives no height for a socket since 1 March 2025,
/// `docs/01-domaine-rgie.md`): `rules.rs` ignores them and nothing prints them.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Height {
    pub cm: i32,
    pub usual: i32,
    pub set: bool,
}

/// Height of an outlet or a switch above a worktop.
const WORKTOP_CM: i32 = 110;

/// Where a kind stands, and its usual height on a wall.
fn stand_of(kind: &str) -> (Fixing, i32) {
    let wall = |cm| (Fixing::Wall, cm);
    match kind {
        "light" | "spot" | "fluorescent" | "fluorescent_triple" | "led_strip"
        | "smoke_detector" | "gas_detector" | "fan" => (Fixing::Ceiling, 0),
        "washing_machine" | "dryer" | "dishwasher" | "oven" | "cooker" | "hob" | "fridge"
        | "freezer" | "appliance" | "pump" | "motor" | "heat_pump" | "battery" | "whirlpool" => {
            (Fixing::Floor, 0)
        }
        "socket" | "data_socket" | "tv_socket" | "beacon" => wall(30),
        "heater" | "storage_heater" | "storage_heater_fan" => wall(40),
        "valve" => wall(60),
        "door_strike" => wall(105),
        "alarm_keypad" => wall(140),
        "intercom" | "video_intercom" | "door_panel" => wall(145),
        "boiler" | "water_heater" => wall(150),
        "hood" => wall(175),
        "wall_light" => wall(180),
        "clock" | "master_clock" | "speaker" | "opening_contact" => wall(200),
        "emergency_light" | "emergency_block" => wall(215),
        "control_detector"
        | "control_detector_wide"
        | "control_detector_narrow"
        | "alarm_detector"
        | "bell"
        | "buzzer"
        | "horn"
        | "siren"
        | "junction_box" => wall(220),
        "floodlight" | "floodlight_narrow" | "floodlight_wide" | "camera" => wall(230),
        "doorbell_button" => wall(110),
        k if catalog::kind(k).is_some_and(|k| k.switch) => wall(110),
        _ => wall(120),
    }
}

pub fn stand(doc: &Document, what: Placed) -> (Fixing, i32) {
    match what {
        Placed::Board { .. } => (Fixing::Wall, 150),
        Placed::Intermediate { .. } | Placed::Button { .. } => stand_of("control_switch"),
        Placed::Point { point } => stand_of(doc.point(point).map_or("", |p| p.kind.as_str())),
    }
}

pub fn height_allowed(doc: &Document, what: Placed, cm: i32) -> bool {
    HEIGHT_CM.contains(&cm) && stand(doc, what).0 == Fixing::Wall
}

/// The height of a symbol of `floor`; `None` for what stands on the floor or hangs from the ceiling. An outlet
/// against a kitchen unit or a sink is above the worktop, not behind the cupboard.
pub fn height(doc: &Document, floor: &Floor, p: &crate::model::Placement) -> Option<Height> {
    let (stand, mut usual) = stand(doc, p.what);
    if stand != Fixing::Wall {
        return None;
    }
    let outlet = matches!(p.what, Placed::Point { point }
        if doc.point(point).is_some_and(|p| matches!(p.kind.as_str(), "socket" | "data_socket" | "tv_socket")));
    let over =
        |m: &Furniture| matches!(m.kind.as_str(), "kitchen_unit" | "sink") && is_over(m, p.x, p.y);
    if outlet && floor.furniture.iter().any(over) {
        usual = WORKTOP_CM;
    }
    Some(Height {
        cm: p.height_cm.unwrap_or(usual),
        usual,
        set: p.height_cm.is_some(),
    })
}

/// Area shown while the plan is empty, in the middle of the space: the dwelling can then grow on every side.
const EMPTY: Bounds = Bounds {
    x: 4_400,
    y: 4_600,
    w: 1_200,
    h: 800,
};
/// Margin kept around a drawn plan.
const MARGIN: i32 = 100;

/// How far from its symbol a label may be moved, in centimetres on each axis: far enough to clear a crowded wall,
/// near enough to still be read as that symbol's label.
pub const LABEL_REACH_CM: i32 = 300;

pub fn label_within_reach(at: [i32; 2]) -> bool {
    at.iter().all(|v| v.abs() <= LABEL_REACH_CM)
}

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
        Placed::Point { point } => doc
            .point(point)
            .filter(|p| catalog::kind(&p.kind).is_some())
            .map_or(0, |p| {
                if p.is_control() {
                    catalog::control_symbols(&p.kind)
                } else if p.grouped() {
                    1
                } else {
                    p.quantity
                }
            }),
        Placed::Intermediate { point } => doc
            .point(point)
            .filter(|p| p.kind == "control_two_way")
            .map_or(0, |p| p.intermediates as u32),
        Placed::Button { branch } => doc
            .branch(branch)
            .filter(|b| b.has_buttons())
            .map_or(0, |b| b.buttons as u32),
    }
}

/// How many symbols of `what` are on the plan, all levels together.
pub fn placed(doc: &Document, what: Placed) -> u32 {
    doc.floors
        .iter()
        .flat_map(|f| f.placements.iter())
        .filter(|p| p.what == what)
        .count() as u32
}

/// Brings the plan of an older file to format 30 (`FORMAT_VERSION`): nothing placed is lost, and what hangs on an
/// outside wall, now 20 cm thick instead of 30, still touches it.
pub fn to_30(doc: &mut Document) {
    let mut count: HashMap<Placed, u32> = HashMap::new();
    for p in doc.floors.iter().flat_map(|f| f.placements.iter()) {
        *count.entry(p.what).or_insert(0) += 1;
    }
    for (what, n) in count {
        if let Placed::Point { point } = what {
            if let Some(p) = doc.point_mut(point).filter(|p| n > 1 && p.grouped()) {
                p.side_by_side = false;
            }
        }
    }
    const THINNER: f64 = 5.0;
    let mut moves = Vec::new();
    for (fi, f) in doc.floors.iter().enumerate() {
        for (pi, p) in f.placements.iter().enumerate() {
            let Some(m) = mount(doc, p.what) else {
                continue;
            };
            let a = ((p.angle as i32 - m.turn as i32).rem_euclid(360) as f64).to_radians();
            // Away from the wall, and how far the axis of a 30 cm wall stood.
            let away = (-a.sin(), a.cos());
            let gap = 15.0 + m.offset_cm as f64;
            let (x, y) = (p.x as f64, p.y as f64);
            let hung = f.walls.iter().any(|w| {
                let d = ((w.x2 as f64 - w.x1 as f64), (w.y2 as f64 - w.y1 as f64));
                let len = d.0.hypot(d.1);
                if w.kind != WallKind::Exterior || len < 1.0 {
                    return false;
                }
                let u = (d.0 / len, d.1 / len);
                let foot = (
                    x - away.0 * gap - w.x1 as f64,
                    y - away.1 * gap - w.y1 as f64,
                );
                let along = foot.0 * u.0 + foot.1 * u.1;
                let off = (foot.0 * u.1 - foot.1 * u.0).abs();
                let across = (away.0 * u.0 + away.1 * u.1).abs();
                off <= 2.0 && across < 0.1 && (0.0..=len).contains(&along)
            });
            if hung {
                moves.push((
                    fi,
                    pi,
                    (x - away.0 * THINNER).round() as i32,
                    (y - away.1 * THINNER).round() as i32,
                ));
            }
        }
    }
    for (fi, pi, x, y) in moves {
        let p = &mut doc.floors[fi].placements[pi];
        (p.x, p.y) = (x.clamp(0, PLAN_MAX_CM), y.clamp(0, PLAN_MAX_CM));
    }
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
            && f.walls.iter().all(|w| {
                in_plan(w.x1, w.y1)
                    && in_plan(w.x2, w.y2)
                    && length_cm(w.x1, w.y1, w.x2, w.y2) >= MIN_WALL_CM as u32
            })
            && f.rooms
                .iter()
                .all(|r| in_plan(r.x, r.y) && !r.name.is_empty() && r.name.chars().count() <= 60)
            && f.placements.iter().all(|p| {
                in_plan(p.x, p.y)
                    && p.angle < 360
                    && p.label.is_none_or(label_within_reach)
                    && p.height_cm.is_none_or(|h| height_allowed(doc, p.what, h))
            })
            && f.openings.len() <= MAX_OPENINGS
            && f.stairs.len() <= MAX_STAIRS
            && f.openings.iter().all(|o| {
                f.walls.iter().find(|w| w.id == o.wall).is_some_and(|w| {
                    o.flip < 4
                        && (MIN_OPENING_CM..=MAX_OPENING_CM).contains(&o.width_cm)
                        && o.at >= 0
                        && o.at <= length_cm(w.x1, w.y1, w.x2, w.y2) as i32 - o.width_cm
                })
            })
            && f.stairs.iter().all(|s| {
                in_plan(s.x, s.y)
                    && stair_ok(s.shape, s.width_cm, s.length_cm, s.length2_cm)
                    && s.angle < 360
            })
            && f.furniture.len() <= MAX_FURNITURE
            && f.furniture.iter().all(|m| {
                in_plan(m.x, m.y)
                    && furniture_kind(&m.kind).is_some()
                    && furniture_size_ok(&m.kind, m.width_cm, m.depth_cm)
                    && m.height_cm
                        .is_none_or(|h| furniture_height_allowed(&m.kind, h))
                    && m.angle < 360
            })
            && f.background.as_ref().is_none_or(background_ok)
            && f.images.len() <= MAX_IMAGES
            && f.images.iter().all(|i| {
                in_plan(i.x, i.y)
                    && crate::picture::is_key(&i.picture)
                    && side_ok(i.width_cm, IMAGE_CM)
                    && i.angle < 360
                    && i.width_px > 0
                    && i.height_px > 0
                    && side_ok(i.height_cm(), IMAGE_CM)
            })
            && f.zones.len() <= MAX_ZONES
            && f.zones.iter().all(|z| {
                in_plan(z.x, z.y)
                    && side_ok(z.width_cm, ZONE_CM)
                    && side_ok(z.depth_cm, ZONE_CM)
                    && z.angle < 360
                    && zone_color(&z.color).is_some()
            })
            && f.openings.iter().all(|o| opening_flip_ok(o.kind, o.flip))
    });
    // Never more symbols on the plan than the installation has.
    let mut counts: HashMap<Placed, u32> = HashMap::new();
    for p in doc.floors.iter().flat_map(|f| f.placements.iter()) {
        *counts.entry(p.what).or_insert(0) += 1;
    }
    geometry && counts.iter().all(|(what, n)| *n <= wanted(doc, *what))
}

#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct WallView {
    pub id: Id,
    pub x1: i32,
    pub y1: i32,
    pub x2: i32,
    pub y2: i32,
    pub length_cm: u32,
    pub kind: WallKind,
    /// Thickness as drawn: an outside wall 20 cm, a partition 10 cm.
    pub thickness_cm: i32,
}

/// A symbol on the plan. `x`, `y` is its centre; `drawing` names its drawing in `View::symbols`.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize)]
/// A symbol placed on the level. The plan writes nothing by it but its label, the letter and number of its circuit
/// (demande de l'utilisateur du 13 décembre 2026, `docs/adr/0040-plan-a-l-echelle-du-papier.md`): its note and
/// its mention ("spot") stay on the single-line diagram and in the list to place.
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
    /// Where the symbol is drawn, from (`x`, `y`), in centimetres: what hangs on a wall is drawn at the size
    /// it takes on paper (`PlanSizes::symbol`), so it comes nearer the wall than its place, counted for
    /// `Meta::symbol_size`, and still touches it.
    pub at: [f32; 2],
    /// Where the label is written, from (`x`, `y`), in centimetres, on its baseline, and how it is anchored there
    /// (`start`, `middle`, `end`): away from the wall for what hangs on one, or where it was moved
    /// (`Placement::label`, then `label_moved`).
    pub label_at: [f32; 2],
    pub label_anchor: &'static str,
    pub label_moved: bool,
    /// No free place was found near the symbol: the label stays at its usual place, where it touches something.
    /// The screen marks it, never the sheet (`arrange_labels`).
    pub label_crowded: bool,
    /// Width of the drawing before it is turned, in sides of a symbol: more than 1 for sockets on one base.
    pub wide: f32,
    /// Where it stands in the room, and how high when it hangs on a wall (3D view, `docs/adr/0053-vue-3d.md`).
    pub stand: Fixing,
    pub height: Option<Height>,
    /// Where it touches its wall; absent away from any wall and on the ceiling.
    pub face: Option<crate::reach::Face>,
    /// Behind a wardrobe or an open door: marked on the screen, never on the sheet.
    pub hidden: Option<crate::reach::Hidden>,
}

/// How a level is printed: the largest round scale at which it fits its sheet (`dossier.rs`), the sheet units per
/// centimetre of the plan (`k`), and the part of the plan the sheet shows, in centimetres (`sheet`, x y w h),
/// around what is drawn (`drawing`). The screen shows this frame and the dossier draws in it.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct PrintLayout {
    #[cfg_attr(test, ts(optional = nullable))]
    pub scale: Option<u32>,
    pub paper: &'static str,
    pub k: f32,
    pub sheet: [f32; 4],
    pub drawing: Bounds,
}

/// Sizes on the plan, in centimetres, of what keeps one size on paper: the side of a symbol, and the height of
/// its label and of a room name. The screen draws them as the sheet prints them.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct PlanSizes {
    pub symbol: f32,
    pub label: f32,
    pub room: f32,
    /// From a room's point to the baseline of its name.
    pub room_dy: f32,
}

/// The places of the drawn symbol and of its label, from the place of the symbol, in centimetres.
fn marks(
    mount: Option<Mount>,
    angle: u16,
    moved: Option<[i32; 2]>,
    sizes: &PlanSizes,
    nominal_cm: i32,
) -> ItemMarks {
    let s = sizes.symbol;
    // Away from the wall: the symbol turns its back to it (`label_place`, `Command::SetSymbolSize`).
    let at = match mount {
        Some(m) => {
            let a = (((angle + 360 - m.turn % 360) % 360) as f32).to_radians();
            let pull = m.offset_cm as f32 * (s / nominal_cm as f32 - 1.0);
            [-a.sin() * pull, a.cos() * pull]
        }
        None => [0.0, 0.0],
    };
    let ([lx, ly], anchor) = label_place(mount, angle);
    // The label's baseline sits a third of its height under its line, so that the text stands centred on it.
    let dy = sizes.label * 0.35;
    let (label_at, anchor) = match moved {
        Some([x, y]) => ([x as f32, y as f32 + dy], "middle"),
        None => ([at[0] + s * lx, at[1] + s * ly + dy], anchor),
    };
    ItemMarks {
        at,
        label_at,
        anchor,
    }
}

struct ItemMarks {
    at: [f32; 2],
    label_at: [f32; 2],
    anchor: &'static str,
}

/// The label of a free symbol sits at its lower right; the label of a symbol that hangs on a wall sits on the
/// side opposite to its wall side, so that it is never written on the wall.
fn label_place(mount: Option<Mount>, angle: u16) -> ([f32; 2], &'static str) {
    let Some(m) = mount else {
        return ([0.45, 0.4], "start");
    };
    let a = (((angle + 360 - m.turn % 360) % 360) as f32).to_radians();
    let (dx, dy) = (-a.sin(), a.cos());
    (
        [dx * 0.6, dy * 0.8],
        if dx > 0.3 {
            "start"
        } else if dx < -0.3 {
            "end"
        } else {
            "middle"
        },
    )
}

/// A box, in centimetres: left, top, right, bottom.
type Rect = [f32; 4];

fn overlaps(a: Rect, b: Rect, tol: f32) -> bool {
    a[0] + tol < b[2] && b[0] + tol < a[2] && a[1] + tol < b[3] && b[1] + tol < a[3]
}

/// Whether the segment crosses the box (Liang-Barsky clipping).
fn segment_hits(r: Rect, x1: f32, y1: f32, x2: f32, y2: f32) -> bool {
    let (dx, dy) = (x2 - x1, y2 - y1);
    let (mut t0, mut t1) = (0.0f32, 1.0f32);
    for (p, q) in [
        (-dx, x1 - r[0]),
        (dx, r[2] - x1),
        (-dy, y1 - r[1]),
        (dy, r[3] - y1),
    ] {
        if p == 0.0 {
            if q < 0.0 {
                return false;
            }
        } else {
            let t = q / p;
            if p < 0.0 {
                t0 = t0.max(t);
            } else {
                t1 = t1.min(t);
            }
            if t0 > t1 {
                return false;
            }
        }
    }
    true
}

/// The box of a label written at `at` (its baseline, absolute, in cm), anchored there, `w` wide and `h` high.
fn label_box(at: [f32; 2], anchor: &str, w: f32, h: f32) -> Rect {
    let left = match anchor {
        "start" => at[0],
        "end" => at[0] - w,
        _ => at[0] - w / 2.0,
    };
    [left, at[1] - 0.85 * h, left + w, at[1] + 0.15 * h]
}

/// The box of a room name written `at` from its point.
fn room_box(name: &str, x: i32, y: i32, at: [i32; 2], sizes: &PlanSizes) -> Rect {
    let w = crate::pdf::text_width(name, sizes.room, crate::pdf::Style::Regular);
    let base = [(x + at[0]) as f32, (y + at[1]) as f32 + sizes.room_dy];
    label_box(base, "middle", w, sizes.room)
}

/// The box a symbol takes, once turned.
fn symbol_box(it: &ItemView, s: f32) -> Rect {
    let (sin, cos) = (it.angle as f32).to_radians().sin_cos();
    let long = |a: f32, b: f32| (s / 2.0) * (a.abs() * it.wide + b.abs()).max(1.0);
    let [hw, hh] = if it.wide > 1.0 {
        [long(cos, sin), long(sin, cos)]
    } else {
        [s / 2.0, s / 2.0]
    };
    let [cx, cy] = [it.x as f32 + it.at[0], it.y as f32 + it.at[1]];
    [cx - hw, cy - hh, cx + hw, cy + hh]
}

/// The part of its box a symbol inks: every drawing leaves an empty edge in its 40 x 40 box.
fn symbol_ink(it: &ItemView, s: f32) -> Rect {
    let [x0, y0, x1, y1] = symbol_box(it, s);
    let edge = 0.08 * s;
    [x0 + edge, y0 + edge, x1 - edge, y1 - edge]
}

/// Whether two segments cross.
fn segments_cross(a: [f32; 4], b: [f32; 4]) -> bool {
    let side =
        |s: [f32; 4], x: f32, y: f32| (s[2] - s[0]) * (y - s[1]) - (s[3] - s[1]) * (x - s[0]);
    side(a, b[0], b[1]) * side(a, b[2], b[3]) <= 0.0
        && side(b, a[0], a[1]) * side(b, a[2], a[3]) <= 0.0
}

/// Room names keep clear of the symbols, the walls, one another and the labels moved by hand (demande de
/// l'utilisateur du 24 décembre 2026, `docs/adr/0042-rangement-des-reperes.md`). Calculated with each scene, never
/// recorded, like the labels. A name whose place is free stays on its point. Else it takes the nearest free place,
/// at most four times its height away and with no wall in between, so that it stays in its room; with none free, the
/// place where the least of it is covered. The labels are arranged after the names and avoid them.
fn arrange_rooms(floor: &Floor, items: &[ItemView], sizes: &PlanSizes) -> Vec<RoomView> {
    let tol = 0.06 * sizes.room;
    let step = (sizes.room / 4.0).round().max(1.0) as i32;
    const RINGS: i32 = 16;
    // Nearest first; at the same distance, sideways before up and down.
    let mut around: Vec<[i32; 2]> = (-RINGS..=RINGS)
        .flat_map(|i| (-RINGS..=RINGS).map(move |j| [i, j]))
        .filter(|[i, j]| i * i + j * j <= RINGS * RINGS)
        .collect();
    around.sort_by_key(|[i, j]| (i * i + j * j, j.abs(), -j, -i));
    let mut taken: Vec<Rect> = items
        .iter()
        .map(|it| symbol_ink(it, sizes.symbol))
        .collect();
    for it in items
        .iter()
        .filter(|it| it.label_moved && !it.label.is_empty())
    {
        let at = [it.x as f32 + it.label_at[0], it.y as f32 + it.label_at[1]];
        let w = crate::pdf::text_width(&it.label, sizes.label, crate::pdf::Style::Bold);
        taken.push(label_box(at, it.label_anchor, w, sizes.label));
    }
    let hits_wall = |r: Rect| {
        floor.walls.iter().any(|w| {
            let g = w.kind.thickness_cm() as f32 / 2.0 - tol;
            let r = [r[0] - g, r[1] - g, r[2] + g, r[3] + g];
            segment_hits(r, w.x1 as f32, w.y1 as f32, w.x2 as f32, w.y2 as f32)
        })
    };
    let covered = |r: Rect, taken: &[Rect]| -> f32 {
        taken
            .iter()
            .filter(|b| overlaps(r, **b, tol))
            .map(|b| (r[2].min(b[2]) - r[0].max(b[0])) * (r[3].min(b[3]) - r[1].max(b[1])))
            .sum()
    };
    let mut views: Vec<RoomView> = Vec::with_capacity(floor.rooms.len());
    for room in &floor.rooms {
        let mut at = [0, 0];
        if !room.name.is_empty() {
            let place = |at| room_box(&room.name, room.x, room.y, at, sizes);
            let usual = place(at);
            // Written across a wall, any place that crosses none is better.
            let mut least = if hits_wall(usual) {
                f32::INFINITY
            } else {
                covered(usual, &taken)
            };
            if least > 0.0 {
                for [i, j] in &around {
                    let to = [i * step, j * step];
                    let r = place(to);
                    let cover = covered(r, &taken);
                    if cover >= least || hits_wall(r) {
                        continue;
                    }
                    let (x, y) = (room.x as f32, room.y as f32);
                    let way = [x, y, x + to[0] as f32, y + to[1] as f32];
                    if floor.walls.iter().any(|w| {
                        segments_cross(way, [w.x1 as f32, w.y1 as f32, w.x2 as f32, w.y2 as f32])
                    }) {
                        continue;
                    }
                    (least, at) = (cover, to);
                    if cover == 0.0 {
                        break;
                    }
                }
            }
            taken.push(place(at));
        }
        views.push(RoomView {
            id: room.id,
            name: room.name.clone(),
            x: room.x,
            y: room.y,
            at,
        });
    }
    views
}

/// Places the labels of a level so that they touch no other label, symbol, wall or room name (demande de
/// l'utilisateur du 14 décembre 2026, `docs/adr/0042-rangement-des-reperes.md`). Calculated with each scene, never
/// recorded, so the screen and the sheets show the same places. A label moved by hand stays where it was put, and
/// the others avoid it. The others are taken in the order of the placements; each keeps its usual place when that
/// place is free, so moving one symbol moves only the labels around it. Else the first free place among eight around
/// the symbol, then eight a little further; with none free, it keeps its usual place and is marked `label_crowded`.
fn arrange_labels(floor: &Floor, rooms: &[RoomView], items: &mut [ItemView], sizes: &PlanSizes) {
    let s = sizes.symbol;
    let h = sizes.label;
    let tol = 0.06 * h;
    let width = |t: &str| crate::pdf::text_width(t, h, crate::pdf::Style::Bold);
    let centre = |it: &ItemView| [it.x as f32 + it.at[0], it.y as f32 + it.at[1]];
    let symbols: Vec<Rect> = items.iter().map(|it| symbol_box(it, s)).collect();
    let rooms: Vec<Rect> = rooms
        .iter()
        .filter(|r| !r.name.is_empty())
        .map(|r| room_box(&r.name, r.x, r.y, r.at, sizes))
        .collect();
    let walls: Vec<(f32, [f32; 4])> = floor
        .walls
        .iter()
        .map(|w| {
            (
                w.kind.thickness_cm() as f32 / 2.0,
                [w.x1 as f32, w.y1 as f32, w.x2 as f32, w.y2 as f32],
            )
        })
        .collect();
    let mut placed: Vec<Rect> = Vec::with_capacity(items.len());
    // Labels moved by hand first: they do not move, the others avoid them.
    for it in items
        .iter()
        .filter(|it| it.label_moved && !it.label.is_empty())
    {
        let at = [it.x as f32 + it.label_at[0], it.y as f32 + it.label_at[1]];
        placed.push(label_box(at, it.label_anchor, width(&it.label), h));
    }
    let free = |r: Rect, own: usize, placed: &[Rect]| {
        !placed.iter().any(|b| overlaps(r, *b, tol))
            && !symbols
                .iter()
                .enumerate()
                .any(|(j, b)| j != own && overlaps(r, *b, tol))
            && !rooms.iter().any(|b| overlaps(r, *b, tol))
            && !walls.iter().any(|(half, [x1, y1, x2, y2])| {
                let g = half - tol;
                segment_hits([r[0] - g, r[1] - g, r[2] + g, r[3] + g], *x1, *y1, *x2, *y2)
            })
    };
    const AROUND: [(f32, f32); 8] = [
        (1.0, 0.0),
        (-1.0, 0.0),
        (0.0, 1.0),
        (0.0, -1.0),
        (1.0, 1.0),
        (1.0, -1.0),
        (-1.0, 1.0),
        (-1.0, -1.0),
    ];
    for (i, it) in items.iter_mut().enumerate() {
        if it.label_moved || it.label.is_empty() {
            continue;
        }
        let w = width(&it.label);
        let (x, y) = (it.x as f32, it.y as f32);
        let usual = label_box(
            [x + it.label_at[0], y + it.label_at[1]],
            it.label_anchor,
            w,
            h,
        );
        if free(usual, i, &placed) {
            placed.push(usual);
            continue;
        }
        let [cx, cy] = centre(&*it);
        let own = symbols[i];
        let [hw, hh] = [(own[2] - own[0]) / 2.0, (own[3] - own[1]) / 2.0];
        let gap = 0.12 * s;
        let found = [0.0, 0.6 * s].into_iter().find_map(|far| {
            AROUND.iter().find_map(|&(dx, dy)| {
                let bx = cx + dx * (hw + gap + far + w / 2.0);
                let by = cy + dy * (hh + gap + far + h / 2.0) + 0.35 * h;
                let r = label_box([bx, by], "middle", w, h);
                free(r, i, &placed).then_some(([bx - x, by - y], r))
            })
        });
        match found {
            Some((at, r)) => {
                it.label_at = at;
                it.label_anchor = "middle";
                placed.push(r);
            }
            None => {
                it.label_crowded = true;
                placed.push(usual);
            }
        }
    }
}

/// A line of the drawing, point by point, in centimetres.
pub type Stroke = Vec<[f32; 2]>;

/// An opening along a wall, ready to draw: the wall is erased from (`x1`, `y1`) to (`x2`, `y2`), then `lines`
/// are drawn solid and `dashed` are drawn light and dashed (door swing arcs, lifted garage door, sliding rail).
/// The screen and the printed sheet draw the same strokes.
#[cfg_attr(test, derive(ts_rs::TS))]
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
    /// Thickness of its wall: the screen and the sheet erase the wall that wide.
    pub wall_cm: i32,
    pub lines: Vec<Stroke>,
    pub dashed: Vec<Stroke>,
}

/// A staircase, ready to draw: `outline` is the floor it covers (the place to click), `lines` its edge, its
/// steps and the arrow that goes up.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct StairView {
    pub id: Id,
    pub x: i32,
    pub y: i32,
    pub width_cm: i32,
    pub length_cm: i32,
    pub angle: u16,
    pub shape: StairShape,
    pub length2_cm: i32,
    pub mirror: bool,
    pub outline: Stroke,
    pub lines: Vec<Stroke>,
}

/// A piece of furniture, ready to draw: `outline` is its footprint (the place to click), `lines` what is drawn
/// with a thin pen, on the screen and on the printed sheet.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FurnitureView {
    pub id: Id,
    pub kind: String,
    pub x: i32,
    pub y: i32,
    pub width_cm: i32,
    pub depth_cm: i32,
    pub angle: u16,
    /// Only for what may hang on a wall.
    pub height: Option<Height>,
    pub outline: Stroke,
    pub lines: Vec<Stroke>,
}

/// What the list of the plan offers to put down: its usual size, the least and the most of its width then of its
/// depth, whether it sets itself against a wall, and its drawing in a 40 x 40 box.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FurnitureChoice {
    pub key: &'static str,
    pub width_cm: i32,
    pub depth_cm: i32,
    pub bounds: [(i32, i32); 2],
    pub on_wall: bool,
    pub icon: Vec<Stroke>,
}

fn closed(points: Vec<[f32; 2]>) -> Stroke {
    let first = points[0];
    points.into_iter().chain([first]).collect()
}

fn rect(x0: f32, y0: f32, x1: f32, y1: f32) -> Stroke {
    closed(vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]])
}

fn ellipse(cx: f32, cy: f32, rx: f32, ry: f32) -> Stroke {
    closed(
        (0..24)
            .map(|i| {
                let a = i as f32 / 24.0 * std::f32::consts::TAU;
                [cx + rx * a.cos(), cy + ry * a.sin()]
            })
            .collect(),
    )
}

/// A rectangle with rounded corners of radius `r`.
fn rounded(x0: f32, y0: f32, x1: f32, y1: f32, r: f32) -> Stroke {
    let r = r.min((x1 - x0) / 2.0).min((y1 - y0) / 2.0).max(0.0);
    let corners = [
        (x1 - r, y0 + r, -90.0),
        (x1 - r, y1 - r, 0.0),
        (x0 + r, y1 - r, 90.0),
        (x0 + r, y0 + r, 180.0),
    ];
    closed(
        corners
            .iter()
            .flat_map(|&(cx, cy, from): &(f32, f32, f32)| {
                (0..=4).map(move |i| {
                    let a = (from + i as f32 * 22.5).to_radians();
                    [cx + r * a.cos(), cy + r * a.sin()]
                })
            })
            .collect(),
    )
}

/// The lines of a piece of furniture `w` wide and `d` deep, around its centre, its back towards the top.
fn furniture_lines(key: &str, w: f32, d: f32) -> Vec<Stroke> {
    let (hw, hd) = (w / 2.0, d / 2.0);
    let outline = rect(-hw, -hd, hw, hd);
    match key {
        "bed_single" | "bed_double" => {
            // The pillows against the head, and the fold of the sheet.
            let ph = (d * 0.16).min(35.0);
            let mut out = vec![outline, vec![[-hw, -hd + d * 0.3], [hw, -hd + d * 0.3]]];
            if key == "bed_double" {
                out.push(rounded(-hw + 8.0, -hd + 8.0, -4.0, -hd + 8.0 + ph, 6.0));
                out.push(rounded(4.0, -hd + 8.0, hw - 8.0, -hd + 8.0 + ph, 6.0));
            } else {
                out.push(rounded(-hw + 8.0, -hd + 8.0, hw - 8.0, -hd + 8.0 + ph, 6.0));
            }
            out
        }
        "sofa" => {
            let (back, arm) = ((d * 0.28).min(25.0), (w * 0.12).min(20.0));
            vec![
                outline,
                vec![[-hw + arm, -hd + back], [hw - arm, -hd + back]],
                vec![[-hw + arm, -hd + back], [-hw + arm, hd]],
                vec![[hw - arm, -hd + back], [hw - arm, hd]],
                vec![[0.0, -hd + back], [0.0, hd]],
            ]
        }
        "table" => {
            // The top, and a chair on each side of it, every 60 cm.
            let (cw, ch) = (40.0_f32.min(w / 3.0), (d * 0.2).min(30.0));
            let mut out = vec![rect(-hw + 10.0, -hd + ch, hw - 10.0, hd - ch)];
            let n = ((w - 20.0) / 60.0).floor().max(1.0) as i32;
            for i in 0..n {
                let cx = -hw + 10.0 + (w - 20.0) * (i as f32 + 0.5) / n as f32;
                out.push(rect(cx - cw / 2.0, -hd, cx + cw / 2.0, -hd + ch - 4.0));
                out.push(rect(cx - cw / 2.0, hd - ch + 4.0, cx + cw / 2.0, hd));
            }
            out
        }
        // Two doors and an open niche between them.
        "tv_unit" => vec![
            outline,
            vec![[-hw, hd - 4.0], [hw, hd - 4.0]],
            vec![[-hw / 3.0, -hd], [-hw / 3.0, hd - 4.0]],
            vec![[hw / 3.0, -hd], [hw / 3.0, hd - 4.0]],
        ],
        // The bracket against the wall, the screen in front of it.
        "tv" => vec![
            rect(-hw, 0.0, hw, hd),
            vec![[-hw * 0.3, 0.0], [-hw * 0.3, -hd]],
            vec![[-hw * 0.3, -hd], [hw * 0.3, -hd]],
            vec![[hw * 0.3, -hd], [hw * 0.3, 0.0]],
        ],
        // The usual mark of a cupboard: its diagonals.
        "wardrobe" => vec![
            outline,
            vec![[-hw, -hd], [hw, hd]],
            vec![[hw, -hd], [-hw, hd]],
        ],
        "kitchen_unit" => {
            let mut out = vec![outline, vec![[-hw, hd - 5.0], [hw, hd - 5.0]]];
            let mut x = -hw + 60.0;
            while x < hw - 10.0 {
                out.push(vec![[x, -hd], [x, hd - 5.0]]);
                x += 60.0;
            }
            out
        }
        "sink" => {
            let mut out = vec![outline];
            if w >= 100.0 {
                out.push(rounded(-hw + 8.0, -hd + 8.0, -4.0, hd - 8.0, 6.0));
                out.push(rounded(4.0, -hd + 8.0, hw - 8.0, hd - 8.0, 6.0));
            } else {
                out.push(rounded(-hw + 8.0, -hd + 8.0, hw - 8.0, hd - 8.0, 6.0));
            }
            out
        }
        "bathtub" => vec![
            outline,
            rounded(
                -hw + 7.0,
                -hd + 7.0,
                hw - 7.0,
                hd - 7.0,
                (hd - 7.0).min(25.0),
            ),
            ellipse(-hw + 22.0, 0.0, 3.0, 3.0),
        ],
        "shower" => vec![
            outline,
            vec![[-hw, -hd], [hw, hd]],
            vec![[hw, -hd], [-hw, hd]],
            ellipse(0.0, 0.0, 4.0, 4.0),
        ],
        "wc" => {
            let tank = (d * 0.28).min(20.0);
            vec![
                rect(-hw, -hd, hw, -hd + tank),
                ellipse(0.0, (tank + 2.0) / 2.0, hw - 2.0, hd - tank / 2.0 - 3.0),
            ]
        }
        "washbasin" => vec![outline, ellipse(0.0, 3.0, hw - 7.0, hd - 9.0)],
        "car" => vec![
            rounded(-hw, -hd, hw, hd, (w * 0.18).min(35.0)),
            vec![[-hw + 12.0, -hd + d * 0.3], [hw - 12.0, -hd + d * 0.3]],
            vec![[-hw + 14.0, hd - d * 0.2], [hw - 14.0, hd - d * 0.2]],
            vec![[-hw + 12.0, -hd + d * 0.3], [-hw + 14.0, hd - d * 0.2]],
            vec![[hw - 12.0, -hd + d * 0.3], [hw - 14.0, hd - d * 0.2]],
        ],
        _ => vec![outline],
    }
}

/// Turns `angle` degrees clockwise around the origin, then moves to (`x`, `y`).
fn placed_at(x: i32, y: i32, angle: u16) -> impl Fn([f32; 2]) -> [f32; 2] {
    let (sin, cos) = (angle as f32).to_radians().sin_cos();
    move |[px, py]| {
        [
            x as f32 + px * cos - py * sin,
            y as f32 + px * sin + py * cos,
        ]
    }
}

fn furniture_view(floor: &Floor, m: &Furniture) -> FurnitureView {
    let at = placed_at(m.x, m.y, m.angle);
    let (hw, hd) = (m.width_cm as f32 / 2.0, m.depth_cm as f32 / 2.0);
    let outline = [[-hw, -hd], [hw, -hd], [hw, hd], [-hw, hd]]
        .into_iter()
        .map(&at)
        .collect();
    let lines = furniture_lines(&m.kind, m.width_cm as f32, m.depth_cm as f32)
        .into_iter()
        .map(|l| l.into_iter().map(&at).collect())
        .collect();
    FurnitureView {
        id: m.id,
        kind: m.kind.clone(),
        x: m.x,
        y: m.y,
        width_cm: m.width_cm,
        depth_cm: m.depth_cm,
        angle: m.angle,
        height: furniture_height(floor, m),
        outline,
        lines,
    }
}

pub fn furniture_views(floor: &Floor) -> Vec<FurnitureView> {
    floor
        .furniture
        .iter()
        .map(|m| furniture_view(floor, m))
        .collect()
}

/// The furniture the list offers, each drawn at its usual size in a 40 x 40 box.
pub fn furniture_choices() -> Vec<FurnitureChoice> {
    FURNITURE
        .iter()
        .map(|k| {
            let (w, d) = (k.size.0 as f32, k.size.1 as f32);
            let scale = 34.0 / w.max(d);
            let icon = furniture_lines(k.key, w, d)
                .into_iter()
                .map(|l| {
                    l.into_iter()
                        .map(|[x, y]| [20.0 + x * scale, 20.0 + y * scale])
                        .collect()
                })
                .collect();
            FurnitureChoice {
                key: k.key,
                width_cm: k.size.0,
                depth_cm: k.size.1,
                bounds: furniture_bounds(k.key),
                on_wall: k.key == "tv",
                icon,
            }
        })
        .collect()
}

/// The width of a door jamb and of one leaf.
fn leaf_of(o: &Opening) -> (f32, f32) {
    let width = o.width_cm as f32;
    let frame = (width * 0.05).clamp(2.5, 4.5).min(width * 0.2);
    let leaf = match o.kind {
        OpeningKind::DoubleDoor => ((width - 2.0 * frame) / 2.0).max(width * 0.25),
        _ => (width - 2.0 * frame).max(width * 0.5),
    };
    (frame, leaf)
}

/// The hinges of a door, where `opening_view` draws them; none for what does not turn.
pub fn hinges(w: &Wall, o: &Opening) -> Vec<crate::reach::Hinge> {
    if !crate::reach::is_hinged(o.kind) {
        return vec![];
    }
    let (dx, dy) = ((w.x2 - w.x1) as f32, (w.y2 - w.y1) as f32);
    let len = dx.hypot(dy).max(0.001);
    let (ux, uy) = (dx / len, dy / len);
    let side = if o.flip & 2 == 0 { 1.0 } else { -1.0 };
    let (nx, ny) = (-uy * side, ux * side);
    let half = w.kind.thickness_cm() as f32 / 2.0;
    let (frame, leaf) = leaf_of(o);
    let near = (o.at as f32 + frame, 1.0);
    let far = ((o.at + o.width_cm) as f32 - frame, -1.0);
    let ends = match (o.kind, o.flip & 1) {
        (OpeningKind::DoubleDoor, _) => vec![near, far],
        (_, 0) => vec![near],
        _ => vec![far],
    };
    ends.into_iter()
        .map(|(at, dir)| crate::reach::Hinge {
            x: w.x1 as f32 + ux * at + nx * half,
            y: w.y1 as f32 + uy * at + ny * half,
            ux: ux * dir,
            uy: uy * dir,
            nx,
            ny,
            leaf,
        })
        .collect()
}

fn opening_view(w: &Wall, o: &Opening) -> OpeningView {
    let (ax, ay) = (w.x1 as f32, w.y1 as f32);
    let (dx, dy) = ((w.x2 - w.x1) as f32, (w.y2 - w.y1) as f32);
    let len = dx.hypot(dy).max(0.001);
    // Along the wall, and across it (to the right of its drawing direction).
    let (ux, uy) = (dx / len, dy / len);
    let (nx, ny) = (-uy, ux);
    let (at, width, half) = (
        o.at as f32,
        o.width_cm as f32,
        w.kind.thickness_cm() as f32 / 2.0,
    );
    let pt =
        |along: f32, across: f32| [ax + ux * along + nx * across, ay + uy * along + ny * across];
    let rect_at = |a0: f32, a1: f32, c0: f32, c1: f32| {
        vec![pt(a0, c0), pt(a1, c0), pt(a1, c1), pt(a0, c1), pt(a0, c0)]
    };
    // The two jambs close the wall on each side of the opening.
    let mut lines = vec![
        vec![pt(at, -half), pt(at, half)],
        vec![pt(at + width, -half), pt(at + width, half)],
    ];
    let mut dashed = Vec::new();
    let add_leaf = |hinge: f32,
                    dir: f32,
                    side: f32,
                    leaf: f32,
                    lines: &mut Vec<Stroke>,
                    dashed: &mut Vec<Stroke>| {
        let thick = (leaf * 0.06).clamp(3.0, 5.0);
        let (sin, cos) = DOOR_ANGLE.sin_cos();
        let (ta, tc) = (-dir * thick * sin, side * thick * cos);
        let p0 = pt(hinge, side * half);
        let p1 = pt(hinge + dir * leaf * cos, side * (half + leaf * sin));
        let p2 = pt(
            hinge + dir * leaf * cos + ta,
            side * (half + leaf * sin) + tc,
        );
        let p3 = pt(hinge + ta, side * half + tc);
        lines.push(vec![p0, p1, p2, p3, p0]);
        dashed.push(
            (0..=10)
                .map(|i| {
                    let a = i as f32 / 10.0 * DOOR_ANGLE;
                    pt(hinge + dir * leaf * a.cos(), side * (half + leaf * a.sin()))
                })
                .collect(),
        );
    };
    match o.kind {
        // Wall faces, two frame jambs and double glazing lines between them.
        OpeningKind::Window => {
            lines.push(vec![pt(at, -half), pt(at + width, -half)]);
            lines.push(vec![pt(at, half), pt(at + width, half)]);
            let frame = (width * 0.05).clamp(3.0, 5.0).min(width * 0.25);
            let fh = (half * 0.45).clamp(2.2, 4.5);
            let gg = (fh * 0.38).clamp(1.0, 2.0);
            lines.push(rect_at(at, at + frame, -fh, fh));
            lines.push(rect_at(at + width - frame, at + width, -fh, fh));
            lines.push(vec![pt(at + frame, -gg), pt(at + width - frame, -gg)]);
            lines.push(vec![pt(at + frame, gg), pt(at + width - frame, gg)]);
        }
        // Two sliding glass sashes offset on parallel tracks, overlapping at the centre.
        OpeningKind::BayWindow => {
            lines.push(vec![pt(at, -half), pt(at + width, -half)]);
            lines.push(vec![pt(at, half), pt(at + width, half)]);
            let frame = (width * 0.03).clamp(3.0, 5.0).min(width * 0.2);
            let ro = (half * 0.55).clamp(3.0, 6.0);
            let gap = (ro * 0.12).clamp(0.4, 0.8);
            let inner0 = at + frame;
            let inner1 = at + width - frame;
            let mid = (inner0 + inner1) / 2.0;
            let ov = ((inner1 - inner0) * 0.03).clamp(2.0, 5.0);
            let s = if o.flip & 1 == 0 { 1.0 } else { -1.0 };
            lines.push(rect_at(at, inner0, -ro, ro));
            lines.push(rect_at(inner1, at + width, -ro, ro));
            lines.push(rect_at(inner0, mid + ov, -s * ro, -s * gap));
            lines.push(rect_at(mid - ov, inner1, s * gap, s * ro));
        }
        // The closed door in the wall, and, dashed on the garage side, the door lifted under the ceiling: it
        // takes no room on the floor, but the space under it is not a place for a socket.
        OpeningKind::Garage => {
            let side = if o.flip & 2 == 0 { 1.0 } else { -1.0 };
            let depth = (width * 0.8).clamp(60.0, 220.0);
            lines.push(vec![pt(at, 0.0), pt(at + width, 0.0)]);
            let (a, b) = (side * half, side * (half + depth));
            dashed.push(vec![
                pt(at, a),
                pt(at, b),
                pt(at + width, b),
                pt(at + width, a),
            ]);
        }
        // Frame jambs, rectangular leaf open at 30° and dashed swing arc.
        OpeningKind::Door => {
            let side = if o.flip & 2 == 0 { 1.0 } else { -1.0 };
            let (frame, leaf) = leaf_of(o);
            let jamb_h = (half * 2.0).min(12.0);
            let (ja, jb) = (side * (half - jamb_h), side * half);
            lines.push(rect_at(at, at + frame, ja, jb));
            lines.push(rect_at(at + width - frame, at + width, ja, jb));
            let (hinge, dir) = if o.flip & 1 == 0 {
                (at + frame, 1.0)
            } else {
                (at + width - frame, -1.0)
            };
            add_leaf(hinge, dir, side, leaf, &mut lines, &mut dashed);
        }
        // Two symmetrical leaves open at 30° with dashed arcs meeting at the centre.
        OpeningKind::DoubleDoor => {
            let side = if o.flip & 2 == 0 { 1.0 } else { -1.0 };
            let (frame, leaf) = leaf_of(o);
            let jamb_h = (half * 2.0).min(12.0);
            let (ja, jb) = (side * (half - jamb_h), side * half);
            lines.push(rect_at(at, at + frame, ja, jb));
            lines.push(rect_at(at + width - frame, at + width, ja, jb));
            add_leaf(at + frame, 1.0, side, leaf, &mut lines, &mut dashed);
            add_leaf(
                at + width - frame,
                -1.0,
                side,
                leaf,
                &mut lines,
                &mut dashed,
            );
        }
        // Pocket / sliding interior door: thin leaf partway open in the wall, dashed track and direction chevron.
        OpeningKind::SlidingDoor => {
            let frame = (width * 0.05).clamp(2.5, 4.5).min(width * 0.2);
            let jh = half.min(5.0);
            let inner0 = at + frame;
            let inner1 = at + width - frame;
            let inner = (inner1 - inner0).max(1.0);
            let leaf = inner * 0.62;
            let lh = 2.0_f32.min(half * 0.45);
            lines.push(rect_at(at, inner0, -jh, jh));
            lines.push(rect_at(inner1, at + width, -jh, jh));
            let open_len = inner - leaf;
            let arrow = (open_len * 0.35).clamp(2.5, 5.0);
            let ah = (arrow * 0.7).min(half * 0.7);
            if o.flip & 1 == 0 {
                let end = inner0 + leaf;
                lines.push(rect_at(inner0, end, -lh, lh));
                dashed.push(vec![pt(end, 0.0), pt(inner1, 0.0)]);
                let tip = end + open_len * 0.28;
                lines.push(vec![
                    pt(tip + arrow, -ah),
                    pt(tip, 0.0),
                    pt(tip + arrow, ah),
                ]);
            } else {
                let start = inner1 - leaf;
                lines.push(rect_at(start, inner1, -lh, lh));
                dashed.push(vec![pt(inner0, 0.0), pt(start, 0.0)]);
                let tip = start - open_len * 0.28;
                lines.push(vec![
                    pt(tip - arrow, -ah),
                    pt(tip, 0.0),
                    pt(tip - arrow, ah),
                ]);
            }
        }
    }
    let ([x1, y1], [x2, y2]) = (pt(at, 0.0), pt(at + width, 0.0));
    OpeningView {
        id: o.id,
        wall: o.wall,
        kind: o.kind,
        at: o.at,
        width_cm: o.width_cm,
        x1,
        y1,
        x2,
        y2,
        wall_cm: w.kind.thickness_cm(),
        lines,
        dashed,
    }
}

fn stair_view(s: &Stair) -> StairView {
    let at = placed_at(s.x, s.y, s.angle);
    let (outline, lines) = match s.shape {
        StairShape::Straight => straight_stair(s.width_cm as f32, s.length_cm as f32),
        StairShape::Quarter | StairShape::Winder => quarter_stair(
            s.width_cm as f32,
            s.length_cm as f32,
            s.length2_cm as f32,
            s.mirror,
            s.shape == StairShape::Winder,
        ),
        StairShape::Spiral => spiral_stair(s.width_cm as f32, s.mirror),
    };
    StairView {
        id: s.id,
        x: s.x,
        y: s.y,
        width_cm: s.width_cm,
        length_cm: s.length_cm,
        angle: s.angle,
        shape: s.shape,
        length2_cm: s.length2_cm,
        mirror: s.mirror,
        outline: outline.into_iter().map(&at).collect(),
        lines: lines
            .into_iter()
            .map(|l| l.into_iter().map(&at).collect())
            .collect(),
    }
}

/// An arrow head at `tip`, coming from direction (`dx`, `dy`).
fn head(tip: [f32; 2], dx: f32, dy: f32, size: f32) -> Stroke {
    let (nx, ny) = (-dy, dx);
    vec![
        [
            tip[0] - dx * size + nx * size,
            tip[1] - dy * size + ny * size,
        ],
        tip,
        [
            tip[0] - dx * size - nx * size,
            tip[1] - dy * size - ny * size,
        ],
    ]
}

/// A straight flight `w` wide and `l` long around its centre, going up towards the top.
fn straight_stair(w: f32, l: f32) -> (Stroke, Vec<Stroke>) {
    let (hw, hl) = (w / 2.0, l / 2.0);
    let outline = vec![[-hw, -hl], [hw, -hl], [hw, hl], [-hw, hl]];
    let mut lines = vec![closed(outline.clone())];
    let steps = (l / STEP_CM).round().max(1.0);
    let step = l / steps;
    lines.extend(
        (1..steps as i32).map(|i| vec![[-hw, -hl + step * i as f32], [hw, -hl + step * i as f32]]),
    );
    // The arrow goes up the stairs, from the middle of the first step to the middle of the last one; across
    // the whole flight when it is one step.
    let inset = if steps > 1.0 { step / 2.0 } else { 0.0 };
    let top = -hl + inset;
    lines.push(vec![[0.0, hl - inset], [0.0, top]]);
    lines.push(head([0.0, top], 0.0, -1.0, (hw / 2.0).min(15.0)));
    (outline, lines)
}

/// Two flights at a right angle: up `l1` towards the top, a square landing (three winders when `winders`), then
/// `l2` to the right (to the left when `mirror`). Centred on what they cover. A flight of 0 has no step: the
/// staircase starts or ends on its turn, its outline without a corner of nothing.
fn quarter_stair(w: f32, l1: f32, l2: f32, mirror: bool, winders: bool) -> (Stroke, Vec<Stroke>) {
    let (cw, ch) = (w + l2, l1 + w);
    let sx = if mirror { -1.0 } else { 1.0 };
    // Built with the landing at the top left, then centred and mirrored.
    let p = |x: f32, y: f32| [sx * (x - cw / 2.0), y - ch / 2.0];
    // With a flight of 0, the corners at the end of that flight lie on a straight edge: only the real ones stay.
    let outline = match (l1 > 0.0, l2 > 0.0) {
        (true, true) => vec![
            p(0.0, 0.0),
            p(cw, 0.0),
            p(cw, w),
            p(w, w),
            p(w, ch),
            p(0.0, ch),
        ],
        (false, _) => vec![p(0.0, 0.0), p(cw, 0.0), p(cw, w), p(0.0, w)],
        (true, false) => vec![p(0.0, 0.0), p(w, 0.0), p(w, ch), p(0.0, ch)],
    };
    let mut lines = vec![closed(outline.clone())];
    let steps = |l: f32| {
        if l > 0.0 {
            (l / STEP_CM).round().max(1.0)
        } else {
            0.0
        }
    };
    let steps1 = steps(l1);
    let step1 = if steps1 > 0.0 { l1 / steps1 } else { 0.0 };
    lines.extend(
        (0..steps1 as i32).map(|i| vec![p(0.0, w + step1 * i as f32), p(w, w + step1 * i as f32)]),
    );
    let steps2 = steps(l2);
    let step2 = if steps2 > 0.0 { l2 / steps2 } else { 0.0 };
    lines.extend(
        (0..steps2 as i32).map(|i| vec![p(w + step2 * i as f32, 0.0), p(w + step2 * i as f32, w)]),
    );
    if winders {
        // Three winders fanning from the inner corner, 30 degrees each, instead of the landing.
        let cut = w * (1.0 - (30f32).to_radians().tan());
        lines.push(vec![p(w, w), p(0.0, cut)]);
        lines.push(vec![p(w, w), p(cut, 0.0)]);
    }
    // Up the first flight, across the landing, along the second one.
    let end = p(cw - step2 / 2.0, w / 2.0);
    lines.push(vec![p(w / 2.0, ch - step1 / 2.0), p(w / 2.0, w / 2.0), end]);
    lines.push(head(end, sx, 0.0, (w / 4.0).min(15.0)));
    (outline, lines)
}

/// Steps around a post, in a circle `d` across, turning clockwise (counter-clockwise when `mirror`) from the
/// bottom of the circle, over 300 degrees.
fn spiral_stair(d: f32, mirror: bool) -> (Stroke, Vec<Stroke>) {
    let (r, post) = (d / 2.0, (d * 0.07).max(6.0));
    let dir = if mirror { -1.0 } else { 1.0 };
    let at = |radius: f32, deg: f32| {
        let a = (90.0 + dir * deg).to_radians();
        [radius * a.cos(), radius * a.sin()]
    };
    let outline: Stroke = (0..32).map(|i| at(r, i as f32 * 360.0 / 32.0)).collect();
    let mut lines = vec![closed(outline.clone()), ellipse(0.0, 0.0, post, post)];
    let steps = 12;
    lines.extend((0..=steps).map(|i| {
        let deg = i as f32 * 300.0 / steps as f32;
        vec![at(post, deg), at(r, deg)]
    }));
    // The arrow follows the middle of the steps.
    let mid = (r + post) / 2.0;
    let arc: Stroke = (0..=24)
        .map(|i| at(mid, 12.0 + i as f32 * 276.0 / 24.0))
        .collect();
    let (tip, before) = (arc[arc.len() - 1], arc[arc.len() - 2]);
    let len = (tip[0] - before[0]).hypot(tip[1] - before[1]).max(0.001);
    lines.push(head(
        tip,
        (tip[0] - before[0]) / len,
        (tip[1] - before[1]) / len,
        (r / 6.0).min(15.0),
    ));
    lines.push(arc);
    (outline, lines)
}

pub fn opening_views(floor: &Floor) -> Vec<OpeningView> {
    floor
        .openings
        .iter()
        .filter_map(|o| {
            floor
                .walls
                .iter()
                .find(|w| w.id == o.wall)
                .map(|w| opening_view(w, o))
        })
        .collect()
}

pub fn stair_views(floor: &Floor) -> Vec<StairView> {
    floor.stairs.iter().map(stair_view).collect()
}

/// Something of the installation that is not entirely on the plan yet.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ToPlace {
    pub what: Placed,
    pub drawing: String,
    pub label: String,
    /// Text key of its name: `kind.<key>`, or `plan.board`.
    pub name: String,
    /// Text key of a word written by the symbol (`catalog::mention`): "spot".
    #[cfg_attr(test, ts(optional))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mention: Option<&'static str>,
    /// The free note of the point; absent when empty.
    #[serde(default)]
    #[serde(skip_serializing_if = "String::is_empty")]
    pub note: String,
    pub remaining: u32,
    pub total: u32,
    pub mount: Option<Mount>,
}

#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Bounds {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

/// The name of a room, ready to draw: `x`, `y` is its point, as recorded; it is written `at` from there, whole
/// centimetres, where it touches nothing (`arrange_rooms`).
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RoomView {
    pub id: Id,
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub at: [i32; 2],
}

/// One level, ready to draw: the screen and the printed sheet use the same data.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PlanScene {
    pub floor: Id,
    pub walls: Vec<WallView>,
    pub rooms: Vec<RoomView>,
    pub openings: Vec<OpeningView>,
    pub stairs: Vec<StairView>,
    /// Furniture of this level, drawn thin under the symbols (format 12).
    pub furniture: Vec<FurnitureView>,
    /// Volumes of the baths and showers of this level (7.1.3.2), seen from above: on the screen only, never printed
    /// (`docs/adr/0044-salle-de-bain-deduite-du-plan.md`).
    pub volumes: Vec<crate::bathroom::VolumeView>,
    /// What the list offers to put down (the same for every level).
    pub furniture_choices: Vec<FurnitureChoice>,
    /// The picture under the level, without its content: the interface asks for it once (`Request::Picture`).
    pub background: Option<Background>,
    /// Pictures and coloured zones laid on the level, printed (format 20), and the colours a zone may take.
    pub images: Vec<ImageView>,
    pub zones: Vec<ZoneView>,
    pub zone_colors: Vec<(&'static str, &'static str)>,
    pub items: Vec<ItemView>,
    pub to_place: Vec<ToPlace>,
    /// How a new point of each kind that hangs on a wall sets itself against it, before the point exists: a
    /// point added from the plan (`Command::AddPointOnPlan`). Kinds placed freely are absent.
    pub kind_mounts: BTreeMap<&'static str, Mount>,
    /// Symbols still to place, all entries together.
    pub remaining: u32,
    /// What the drawing occupies, with a margin; a default area while the plan is empty.
    pub bounds: Bounds,
    /// The size by which distances to a wall are counted (`SymbolSize::cm`); symbols are drawn at `sizes.symbol`.
    pub symbol_cm: i32,
    pub print: PrintLayout,
    pub sizes: PlanSizes,
    pub wall_cm: i32,
}

fn drawing(doc: &Document, what: Placed) -> (String, String) {
    match what {
        Placed::Board { .. } => (String::from("board"), String::from("plan.board")),
        Placed::Point { point } => match doc.point(point) {
            Some(p) if p.grouped() => (
                symbols::row_name(p.quantity, p.per_box, &symbols::opts_of(p)),
                format!("kind.{}", p.kind),
            ),
            Some(p) => (
                symbols::name(&p.kind, false, p.per_box, &symbols::opts_of(p)),
                format!("kind.{}", p.kind),
            ),
            None => (String::from("appliance"), String::from("kind.appliance")),
        },
        Placed::Intermediate { .. } => (
            String::from("control_intermediate"),
            String::from("kind.control_intermediate"),
        ),
        Placed::Button { .. } => (
            String::from("control_pushbutton"),
            String::from("kind.control_pushbutton"),
        ),
    }
}

/// Width of the drawing of `what`, in sides of a symbol (`ItemView::wide`).
fn wide(doc: &Document, what: Placed) -> f32 {
    match what {
        Placed::Point { point } => doc
            .point(point)
            .filter(|p| p.grouped())
            .map_or(1.0, |p| symbols::row_wide(p.quantity, p.per_box)),
        _ => 1.0,
    }
}

fn mention(doc: &Document, what: Placed) -> Option<&'static str> {
    match what {
        Placed::Point { point } => doc.point(point).and_then(|p| catalog::mention(&p.kind)),
        _ => None,
    }
}

/// The note of the point a symbol stands for; empty for the board, the intermediates and the push-buttons.
fn note(doc: &Document, what: Placed) -> String {
    match what {
        Placed::Point { point } => doc.point(point).map(|p| p.note.clone()).unwrap_or_default(),
        _ => String::new(),
    }
}

fn label(labels: &Labels, what: Placed) -> String {
    match what {
        Placed::Board { board } => labels.boards.get(&board).cloned().unwrap_or_default(),
        Placed::Point { point } | Placed::Intermediate { point } => {
            labels.points.get(&point).cloned().unwrap_or_default()
        }
        Placed::Button { branch } => labels.branches.get(&branch).cloned().unwrap_or_default(),
    }
}

/// Everything the installation puts on the plan, in the order of the single-line diagram, the boards first.
pub fn everything(doc: &Document) -> Vec<Placed> {
    let mut out: Vec<Placed> = doc
        .ordered_boards()
        .iter()
        .map(|b| Placed::Board { board: b.id })
        .collect();
    for b in doc
        .ordered_circuits()
        .into_iter()
        .flat_map(|c| c.branches.iter())
    {
        // The push-buttons of its teleswitch first: the teleswitch heads the branch.
        if wanted(doc, Placed::Button { branch: b.id }) > 0 {
            out.push(Placed::Button { branch: b.id });
        }
        for p in &b.items {
            out.push(Placed::Point { point: p.id });
            if wanted(doc, Placed::Intermediate { point: p.id }) > 0 {
                out.push(Placed::Intermediate { point: p.id });
            }
        }
    }
    out
}

/// Symbols still to place in the whole document.
pub fn remaining(doc: &Document) -> u32 {
    everything(doc)
        .into_iter()
        .map(|w| wanted(doc, w).saturating_sub(placed(doc, w)))
        .sum()
}

pub fn bounds(floor: &Floor) -> Bounds {
    bounds_with(floor, MARGIN, SYMBOL_CM)
}

/// What the drawing occupies with `margin` centimetres around it, its symbols of `symbol_cm`; a default area while
/// the plan is empty.
pub fn bounds_with(floor: &Floor, margin: i32, symbol_cm: i32) -> Bounds {
    let half = symbol_cm / 2;
    let xs = floor
        .walls
        .iter()
        .flat_map(|w| [w.x1, w.x2])
        .chain(floor.rooms.iter().map(|r| r.x))
        .chain(
            floor
                .placements
                .iter()
                .flat_map(|p| [p.x - half, p.x + half]),
        );
    let ys = floor
        .walls
        .iter()
        .flat_map(|w| [w.y1, w.y2])
        .chain(floor.rooms.iter().map(|r| r.y))
        .chain(
            floor
                .placements
                .iter()
                .flat_map(|p| [p.y - half, p.y + half]),
        );
    let (mut xs, mut ys): (Vec<i32>, Vec<i32>) = (xs.collect(), ys.collect());
    // A door swings out of its wall, and stairs and furniture have a size: their lines count too.
    let (openings, stairs, furniture) = (
        opening_views(floor),
        stair_views(floor),
        furniture_views(floor),
    );
    // Pictures and zones are printed (format 20): the sheet holds them whole.
    let (images, zones) = (image_views(floor), zone_views(floor));
    let lines = openings
        .iter()
        .flat_map(|o| o.lines.iter().chain(o.dashed.iter()))
        .chain(stairs.iter().flat_map(|s| s.lines.iter()))
        .chain(furniture.iter().flat_map(|m| m.lines.iter()))
        .chain(images.iter().map(|i| &i.corners))
        .chain(zones.iter().map(|z| &z.corners));
    for [x, y] in lines.flatten() {
        xs.extend([x.floor() as i32, x.ceil() as i32]);
        ys.extend([y.floor() as i32, y.ceil() as i32]);
    }
    match (
        xs.iter().min(),
        xs.iter().max(),
        ys.iter().min(),
        ys.iter().max(),
    ) {
        (Some(x0), Some(x1), Some(y0), Some(y1)) => Bounds {
            x: x0 - margin,
            y: y0 - margin,
            w: x1 - x0 + 2 * margin,
            h: y1 - y0 + 2 * margin,
        },
        _ => EMPTY,
    }
}

/// The screen shows the whole picture under the level too, so that it can be traced; the printed sheet does not
/// (`dossier.rs` takes `bounds_with`, which leaves the picture out).
fn with_background(b: Bounds, floor: &Floor) -> Bounds {
    let Some(bg) = &floor.background else {
        return b;
    };
    let corners = background_corners(bg);
    let empty = floor.walls.is_empty()
        && floor.rooms.is_empty()
        && floor.placements.is_empty()
        && floor.openings.is_empty()
        && floor.stairs.is_empty()
        && floor.furniture.is_empty()
        && floor.images.is_empty()
        && floor.zones.is_empty();
    let (mut x0, mut y0, mut x1, mut y1) = if empty {
        (f64::MAX, f64::MAX, f64::MIN, f64::MIN)
    } else {
        (
            b.x as f64,
            b.y as f64,
            (b.x + b.w) as f64,
            (b.y + b.h) as f64,
        )
    };
    for [x, y] in corners {
        (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
    }
    let m = MARGIN as f64 / 2.0;
    Bounds {
        x: (x0 - m).floor() as i32,
        y: (y0 - m).floor() as i32,
        w: (x1 - x0 + 2.0 * m).ceil() as i32,
        h: (y1 - y0 + 2.0 * m).ceil() as i32,
    }
}

/// Symbols of this level that are not in table 2.23, in the order they were placed: the printed sheet
/// explains them in its legend (3.1.2.1 a), like the single-line diagram does.
pub fn legend(doc: &Document, floor: &Floor) -> Vec<String> {
    legend_where(doc, floor, |_| true)
}

/// The same, for the symbols that `keep` lets through: the legend of one sheet of a level split by family.
pub fn legend_where(doc: &Document, floor: &Floor, keep: impl Fn(Placed) -> bool) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for p in floor.placements.iter().filter(|p| keep(p.what)) {
        // The board is B1 with its breakers drawn inside: ours, so explained.
        if matches!(p.what, Placed::Board { .. }) && !out.iter().any(|k| k == "board") {
            out.push("board".into());
        }
        let Placed::Point { point } = p.what else {
            continue;
        };
        let Some(point) = doc.point(point) else {
            continue;
        };
        let Some(kind) = catalog::kind(&point.kind) else {
            continue;
        };
        let key = if kind.socket && !symbols::official_socket(&point.socket_flags()) {
            symbols::socket_legend_key(&point.socket_flags())
        } else if point.waterproof && kind.light {
            symbols::name(&point.kind, false, 1, symbols::WATERPROOF)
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

/// The sheets of a level printed apart (`Meta::dossier_split_lights`) that show `what`: (lighting, the rest).
/// A light goes on the lighting sheet, anything else on the other; a control goes on each sheet where something it
/// switches is, with its one label (a switch for a light and a switched socket is on both); a push-button or a
/// two-way intermediate follows the controls of its branch; a board is on both, as a landmark (réponses de
/// l'utilisateur du 14 décembre 2026).
pub fn on_sheets(doc: &Document, what: Placed) -> (bool, bool) {
    let kind_is_light = |p: &crate::model::Point| {
        catalog::kind(&p.kind).is_some_and(|k| k.light || k.category == "lighting")
    };
    // A transformer counts for what stands behind it (`Role::Behind`): lighting when all it feeds on its branch is
    // lighting, as the LED strips of the demo.
    let is_light = |id: Id| {
        let Some(p) = doc.point(id) else {
            return false;
        };
        if !p.is_transformer() {
            return kind_is_light(p);
        }
        let Some(b) = doc.branch_of(id) else {
            return false;
        };
        let mut fed = b
            .items
            .iter()
            .skip_while(|q| q.id != id)
            .skip(1)
            .filter(|q| !catalog::kind(&q.kind).is_some_and(|k| k.switch))
            .peekable();
        fed.peek().is_some() && fed.all(kind_is_light)
    };
    // What the controls of `point` switch, on its branch; all its branch for a push-button.
    let served = |branch: &crate::model::Branch, control: Option<Id>| -> (bool, bool) {
        let ids: Vec<Id> = match control {
            Some(c) => branch
                .groups()
                .into_iter()
                .filter(|g| g.controls.contains(&c))
                .flat_map(|g| g.served().copied().collect::<Vec<_>>())
                .collect(),
            None => branch
                .items
                .iter()
                .filter(|p| !catalog::kind(&p.kind).is_some_and(|k| k.switch))
                .map(|p| p.id)
                .collect(),
        };
        let lights = ids.iter().any(|id| is_light(*id));
        let other = ids.iter().any(|id| !is_light(*id));
        // A control that switches nothing yet is a lighting control, as the screen's filter says.
        if lights || other {
            (lights, other)
        } else {
            (true, false)
        }
    };
    match what {
        Placed::Board { .. } => (true, true),
        Placed::Button { branch } => doc
            .branch(branch)
            .map_or((true, false), |b| served(b, None)),
        Placed::Point { point } | Placed::Intermediate { point } => {
            let Some(p) = doc.point(point) else {
                return (false, true);
            };
            if catalog::kind(&p.kind).is_some_and(|k| k.switch) {
                doc.branch_of(point)
                    .map_or((true, false), |b| served(b, Some(point)))
            } else {
                (is_light(point), !is_light(point))
            }
        }
    }
}

/// One scene per level.
pub fn scenes(doc: &Document, labels: &Labels, texts: &crate::dossier::Texts) -> Vec<PlanScene> {
    doc.floors
        .iter()
        .map(|f| scene(doc, labels, f, texts))
        .collect()
}

/// One level, ready to draw. `texts` are the translations the dossier writes: the legend they make takes room on
/// the sheet, and so sets the scale, hence the size of the symbols.
pub fn scene(
    doc: &Document,
    labels: &Labels,
    floor: &Floor,
    texts: &crate::dossier::Texts,
) -> PlanScene {
    let symbol_cm = doc.meta.symbol_size.cm();
    let (print, sizes) = crate::dossier::plan_print(doc, floor, texts);
    let items = floor
        .placements
        .iter()
        .map(|p| {
            let (drawing, name) = drawing(doc, p.what);
            let mount = mount(doc, p.what);
            let m = marks(mount, p.angle, p.label, &sizes, symbol_cm);
            let stand = stand(doc, p.what).0;
            let face = crate::reach::face(floor, p, stand, mount);
            ItemView {
                id: p.id,
                what: p.what,
                x: p.x,
                y: p.y,
                drawing,
                label: label(labels, p.what),
                name,
                angle: p.angle,
                mount,
                at: m.at,
                label_at: m.label_at,
                label_anchor: m.anchor,
                label_moved: p.label.is_some(),
                label_crowded: false,
                wide: wide(doc, p.what),
                stand,
                height: height(doc, floor, p),
                face,
                hidden: crate::reach::hidden(doc, floor, p, face),
            }
        })
        .collect::<Vec<ItemView>>();
    let mut items = items;
    let rooms = arrange_rooms(floor, &items, &sizes);
    arrange_labels(floor, &rooms, &mut items, &sizes);
    let to_place: Vec<ToPlace> = everything(doc)
        .into_iter()
        .filter_map(|what| {
            let total = wanted(doc, what);
            let remaining = total.saturating_sub(placed(doc, what));
            let (drawing, name) = drawing(doc, what);
            (remaining > 0).then(|| ToPlace {
                what,
                drawing,
                label: label(labels, what),
                name,
                mention: mention(doc, what),
                note: note(doc, what),
                remaining,
                total,
                mount: mount(doc, what),
            })
        })
        .collect();
    PlanScene {
        floor: floor.id,
        walls: floor
            .walls
            .iter()
            .map(|w| WallView {
                id: w.id,
                x1: w.x1,
                y1: w.y1,
                x2: w.x2,
                y2: w.y2,
                length_cm: length_cm(w.x1, w.y1, w.x2, w.y2),
                kind: w.kind,
                thickness_cm: w.kind.thickness_cm(),
            })
            .collect(),
        rooms,
        openings: opening_views(floor),
        stairs: stair_views(floor),
        furniture: furniture_views(floor),
        volumes: crate::bathroom::volume_views(floor),
        furniture_choices: furniture_choices(),
        background: floor.background.clone(),
        images: image_views(floor),
        zones: zone_views(floor),
        zone_colors: ZONE_COLORS.to_vec(),
        items,
        remaining: to_place.iter().map(|t| t.remaining).sum(),
        to_place,
        kind_mounts: catalog::KINDS
            .iter()
            .map(|k| (k.key, k.key))
            .chain(catalog::PRESETS.iter().map(|p| (p.key, p.kind)))
            .filter_map(|(key, kind)| kind_mount(kind).map(|m| (key, sized(m, symbol_cm))))
            .collect(),
        bounds: with_background(bounds_with(floor, MARGIN, symbol_cm), floor),
        symbol_cm,
        print,
        sizes,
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
        apply(
            &mut doc,
            &Command::AddCircuit {
                differential: child,
            },
        )
        .unwrap();
        let c = doc.circuits[0].id;
        apply(
            &mut doc,
            &Command::AddBranch {
                circuit: c,
                kind: "control_switch".into(),
            },
        )
        .unwrap();
        let b = doc.circuits[0].branches[0].id;
        apply(
            &mut doc,
            &Command::AddItem {
                branch: b,
                kind: "light".into(),
            },
        )
        .unwrap();
        let p = doc.circuits[0].points()[1].id;
        let floor = doc.floors[0].id;
        (doc, p, floor)
    }

    /// The switch before the light of `doc_with_light`.
    fn switch(doc: &Document) -> Id {
        doc.circuits[0].points()[0].id
    }

    #[test]
    fn an_older_plan_keeps_its_sockets_and_what_hangs_on_an_outside_wall() {
        let (mut doc, light, floor) = doc_with_light();
        let circuit = doc.circuits[0].id;
        let add = Command::AddBranch {
            circuit,
            kind: "socket".into(),
        };
        apply(&mut doc, &add).unwrap();
        let point = doc.circuits[0].points().last().unwrap().id;
        let wall = Command::AddWall {
            floor,
            x1: 1000,
            y1: 1000,
            x2: 2000,
            y2: 1000,
            kind: WallKind::Exterior,
        };
        apply(&mut doc, &wall).unwrap();
        doc.point_mut(point).unwrap().quantity = 3;
        // As before format 30: two sockets under a 30 cm wall, one turned over above it, a light nearby.
        let below = 1000 + 15 + 17;
        for (what, x, y, angle) in [
            (Placed::Point { point }, 1200, below, 0),
            (Placed::Point { point }, 1300, below, 0),
            (Placed::Point { point }, 1400, 1000 - 15 - 17, 180),
            (Placed::Point { point: light }, 1500, below, 0),
        ] {
            let place = Command::Place {
                floor,
                what,
                x,
                y,
                angle,
            };
            apply(&mut doc, &place).unwrap();
        }
        doc.point_mut(point).unwrap().side_by_side = true;
        doc.format = 29;
        crate::file::upgrade(&mut doc).unwrap();
        let what = Placed::Point { point };
        assert_eq!((wanted(&doc, what), placed(&doc, what)), (3, 3));
        let ys: Vec<i32> = doc.floors[0].placements.iter().map(|p| p.y).collect();
        assert_eq!(ys, vec![below - 5, below - 5, 1000 - 10 - 17, below]);
    }

    #[test]
    fn sockets_side_by_side_are_one_symbol_to_place() {
        let (mut doc, _, floor) = doc_with_light();
        let c = doc.circuits[0].id;
        let add = Command::AddBranch {
            circuit: c,
            kind: "socket".into(),
        };
        apply(&mut doc, &add).unwrap();
        let point = doc.circuits[0].points().last().unwrap().id;
        let what = Placed::Point { point };
        let quantity = |quantity| Command::SetQuantity { point, quantity };
        apply(&mut doc, &quantity(4)).unwrap();
        assert_eq!(wanted(&doc, what), 1);
        assert_eq!(drawing(&doc, what).0, "socket/1x4");
        assert!(
            symbols::for_document(&doc)["socket/1x4"]
                .matches("<path")
                .count()
                == 4
        );
        let place = |x| Command::Place {
            floor,
            what,
            x,
            y: 1000,
            angle: 0,
        };
        apply(&mut doc, &place(1000)).unwrap();
        assert_eq!(
            apply(&mut doc, &place(1100)).unwrap_err(),
            CoreError::AlreadyPlaced
        );
        apply(&mut doc, &quantity(6)).unwrap();
        assert_eq!(drawing(&doc, what).0, "socket/1x6");
        assert!((wide(&doc, what) - 2.4).abs() < 0.01);
        // The PDF draws from the name alone: the same drawing as the screen, whatever the options.
        for (option, on) in [("child_safe", false), ("waterproof", true)] {
            let set = Command::SetSocketOption {
                point,
                option: option.into(),
                on,
            };
            apply(&mut doc, &set).unwrap();
            let key = drawing(&doc, what).0;
            assert_eq!(
                symbols::for_document(&doc)[&key],
                symbols::for_legend(&key),
                "{key}"
            );
        }
        // Drawn "x6" again, they are six sockets to place; the first one stays where it is.
        let apart = Command::SetSideBySide { point, on: false };
        apply(&mut doc, &apart).unwrap();
        assert_eq!((wanted(&doc, what), placed(&doc, what)), (6, 1));
    }

    #[test]
    fn a_light_x3_is_placed_three_times_and_no_more() {
        let (mut doc, p, floor) = doc_with_light();
        apply(
            &mut doc,
            &Command::SetQuantity {
                point: p,
                quantity: 3,
            },
        )
        .unwrap();
        let what = Placed::Point { point: p };
        assert_eq!(
            (
                wanted(&doc, what),
                wanted(
                    &doc,
                    Placed::Point {
                        point: switch(&doc)
                    }
                )
            ),
            (3, 1)
        );
        // Board, three lights, one switch.
        assert_eq!(remaining(&doc), 5);
        for i in 0..3 {
            apply(
                &mut doc,
                &Command::Place {
                    floor,
                    what,
                    x: 100 + i * 100,
                    y: 100,
                    angle: 0,
                },
            )
            .unwrap();
        }
        assert_eq!(
            apply(
                &mut doc,
                &Command::Place {
                    floor,
                    what,
                    x: 500,
                    y: 100,
                    angle: 0
                }
            )
            .unwrap_err(),
            CoreError::AlreadyPlaced
        );
        assert_eq!(remaining(&doc), 2);
        let labels = crate::labels::compute(&doc);
        let scene = scene(&doc, &labels, &doc.floors[0], &Default::default());
        assert_eq!(scene.items.len(), 3);
        assert!(scene
            .items
            .iter()
            .all(|i| i.label == "A" && i.drawing == "light"));
        assert_eq!(
            scene
                .to_place
                .iter()
                .map(|t| (t.name.as_str(), t.remaining))
                .collect::<Vec<_>>(),
            vec![("plan.board", 1), ("kind.control_switch", 1)]
        );
    }

    #[test]
    fn lowering_the_quantity_or_removing_the_switch_takes_the_extra_symbols_off() {
        let (mut doc, p, floor) = doc_with_light();
        apply(
            &mut doc,
            &Command::SetQuantity {
                point: p,
                quantity: 2,
            },
        )
        .unwrap();
        for x in [100, 200] {
            apply(
                &mut doc,
                &Command::Place {
                    floor,
                    what: Placed::Point { point: p },
                    x,
                    y: 100,
                    angle: 0,
                },
            )
            .unwrap();
        }
        let sw = switch(&doc);
        apply(
            &mut doc,
            &Command::Place {
                floor,
                what: Placed::Point { point: sw },
                x: 300,
                y: 100,
                angle: 0,
            },
        )
        .unwrap();
        apply(
            &mut doc,
            &Command::SetQuantity {
                point: p,
                quantity: 1,
            },
        )
        .unwrap();
        assert_eq!(
            doc.floors[0].placements.len(),
            2,
            "the second light is gone, the first one keeps its place"
        );
        assert_eq!(doc.floors[0].placements[0].x, 100);
        apply(&mut doc, &Command::RemoveItem { point: sw }).unwrap();
        assert_eq!(doc.floors[0].placements.len(), 1);
        apply(&mut doc, &Command::RemoveItem { point: p }).unwrap();
        assert!(doc.floors[0].placements.is_empty());
    }

    #[test]
    fn the_switch_carries_the_label_of_the_light_and_follows_the_diagram() {
        let (mut doc, p, floor) = doc_with_light();
        let c = doc.circuits[0].id;
        apply(
            &mut doc,
            &Command::AddBranch {
                circuit: c,
                kind: "socket".into(),
            },
        )
        .unwrap();
        let sw = switch(&doc);
        apply(
            &mut doc,
            &Command::Place {
                floor,
                what: Placed::Point { point: sw },
                x: 300,
                y: 100,
                angle: 0,
            },
        )
        .unwrap();
        let labels = crate::labels::compute(&doc);
        let s = scene(&doc, &labels, &doc.floors[0], &Default::default());
        assert_eq!(
            (
                s.items[0].label.as_str(),
                s.items[0].drawing.as_str(),
                s.items[0].name.as_str()
            ),
            ("A1", "control_switch", "kind.control_switch")
        );
        let _ = p;
    }

    #[test]
    fn a_switch_put_down_alone_on_the_plan_gets_a_branch_of_its_own_and_hangs_on_the_wall() {
        let (mut doc, _, floor) = doc_with_light();
        let c = doc.circuits[0].id;
        apply(
            &mut doc,
            &Command::AddPointOnPlan {
                circuit: c,
                kind: "control_two_way".into(),
                floor,
                x: 400,
                y: 150,
                angle: 90,
            },
        )
        .unwrap();
        let b = doc.circuits[0].branches.last().unwrap();
        assert_eq!(
            b.items.iter().map(|p| p.kind.as_str()).collect::<Vec<_>>(),
            ["control_two_way"],
            "a switch alone, no light"
        );
        let sw = b.items[0].id;
        let placed = doc.floors[0].placements.last().unwrap();
        assert_eq!(
            (placed.what, placed.x, placed.angle),
            (Placed::Point { point: sw }, 400, 90)
        );
        // Against a wall at the distance of a switch, before and once it exists; its second E7 is left to place.
        let s = scene(
            &doc,
            &crate::labels::compute(&doc),
            &doc.floors[0],
            &Default::default(),
        );
        assert_eq!(
            s.kind_mounts.get("control_two_way"),
            Some(&Mount {
                turn: 0,
                offset_cm: 31
            })
        );
        assert_eq!(
            s.items.last().unwrap().mount,
            Some(Mount {
                turn: 0,
                offset_cm: 31
            })
        );
        assert!(s
            .to_place
            .iter()
            .any(|t| t.what == Placed::Point { point: sw } && t.remaining == 1));
        assert!(catalog::KINDS
            .iter()
            .filter(|k| k.switch)
            .all(|k| s.kind_mounts.contains_key(k.key)));
        // Refused on the feed of a sub-board, like any other point.
        assert_eq!(
            apply(
                &mut doc,
                &Command::AddPointOnPlan {
                    circuit: 9_999,
                    kind: "control_switch".into(),
                    floor,
                    x: 400,
                    y: 150,
                    angle: 0
                }
            )
            .unwrap_err(),
            CoreError::UnknownCircuit
        );
    }

    #[test]
    fn the_note_of_a_point_goes_with_each_of_its_symbols_and_with_what_is_left_to_place() {
        let (mut doc, p, floor) = doc_with_light();
        apply(
            &mut doc,
            &Command::SetNote {
                point: p,
                note: "salon".into(),
            },
        )
        .unwrap();
        apply(
            &mut doc,
            &Command::SetQuantity {
                point: p,
                quantity: 2,
            },
        )
        .unwrap();
        apply(
            &mut doc,
            &Command::Place {
                floor,
                what: Placed::Point { point: p },
                x: 100,
                y: 100,
                angle: 0,
            },
        )
        .unwrap();
        let labels = crate::labels::compute(&doc);
        let s = scene(&doc, &labels, &doc.floors[0], &Default::default());
        // The list to place shows the note; the symbol on the plan writes only its label.
        assert_eq!(
            s.to_place
                .iter()
                .find(|t| t.what == Placed::Point { point: p })
                .map(|t| (t.note.as_str(), t.remaining)),
            Some(("salon", 1))
        );
        let item = serde_json::to_value(&s.items[0]).unwrap();
        assert!(item.get("note").is_none() && item.get("mention").is_none());
        // What has no note says nothing, and the board, the buttons and the intermediates have none.
        assert!(s
            .to_place
            .iter()
            .filter(|t| t.what != Placed::Point { point: p })
            .all(|t| t.note.is_empty()));
        let json = serde_json::to_string(
            &s.to_place
                .iter()
                .find(|t| {
                    t.what
                        == Placed::Point {
                            point: switch(&doc),
                        }
                })
                .unwrap(),
        )
        .unwrap();
        assert!(!json.contains("note"), "{json}");
    }

    #[test]
    fn walls_are_measured_and_bounded() {
        let (mut doc, _, floor) = doc_with_light();
        apply(
            &mut doc,
            &Command::AddWall {
                floor,
                x1: 0,
                y1: 0,
                x2: 300,
                y2: 400,
                kind: crate::model::WallKind::Partition,
            },
        )
        .unwrap();
        let wall = doc.floors[0].walls[0].id;
        assert_eq!(length_cm(0, 0, 300, 400), 500);
        // Correcting the measure keeps the start and the direction.
        apply(
            &mut doc,
            &Command::SetWallLength {
                wall,
                length_cm: 250,
            },
        )
        .unwrap();
        assert_eq!(
            (doc.floors[0].walls[0].x2, doc.floors[0].walls[0].y2),
            (150, 200)
        );
        for bad in [
            Command::AddWall {
                floor,
                x1: 0,
                y1: 0,
                x2: 5,
                y2: 0,
                kind: crate::model::WallKind::Partition,
            },
            Command::AddWall {
                floor,
                x1: -1,
                y1: 0,
                x2: 100,
                y2: 0,
                kind: crate::model::WallKind::Partition,
            },
            Command::AddWall {
                floor,
                x1: 0,
                y1: 0,
                x2: PLAN_MAX_CM + 1,
                y2: 0,
                kind: crate::model::WallKind::Partition,
            },
            Command::SetWallLength { wall, length_cm: 5 },
        ] {
            assert_eq!(
                apply(&mut doc, &bad).unwrap_err(),
                CoreError::InvalidValue,
                "{bad:?}"
            );
        }
        assert_eq!(
            apply(&mut doc, &Command::RemoveWall { wall: 9999 }).unwrap_err(),
            CoreError::UnknownPlanItem
        );
        let b = bounds(&doc.floors[0]);
        assert_eq!((b.x, b.y, b.w, b.h), (-100, -100, 350, 400));
    }

    #[test]
    fn correcting_a_measure_keeps_a_rectangular_room_rectangular() {
        let (mut doc, _, floor) = doc_with_light();
        // A room of 5.80 m by 4.50 m, drawn in one go, and a wall that ends in the middle of its top wall.
        for (x1, y1, x2, y2) in [
            (1000, 1000, 1580, 1000),
            (1580, 1000, 1580, 1450),
            (1580, 1450, 1000, 1450),
            (1000, 1450, 1000, 1000),
            (1300, 1000, 1300, 800),
        ] {
            apply(
                &mut doc,
                &Command::AddWall {
                    floor,
                    x1,
                    y1,
                    x2,
                    y2,
                    kind: crate::model::WallKind::Partition,
                },
            )
            .unwrap();
        }
        let ends = |d: &Document| {
            d.floors[0]
                .walls
                .iter()
                .map(|w| (w.x1, w.y1, w.x2, w.y2))
                .collect::<Vec<_>>()
        };
        let top = doc.floors[0].walls[0].id;
        // The top wall measures 5 m: the right wall is carried whole, the bottom wall shortens with it.
        apply(
            &mut doc,
            &Command::SetWallLength {
                wall: top,
                length_cm: 500,
            },
        )
        .unwrap();
        assert_eq!(
            ends(&doc),
            vec![
                (1000, 1000, 1500, 1000),
                (1500, 1000, 1500, 1450),
                (1500, 1450, 1000, 1450),
                (1000, 1450, 1000, 1000),
                (1300, 1000, 1300, 800)
            ]
        );
        // The left wall, drawn upwards, measures 4 m: its end is the start of the top wall, which is carried too.
        let left = doc.floors[0].walls[3].id;
        apply(
            &mut doc,
            &Command::SetWallLength {
                wall: left,
                length_cm: 400,
            },
        )
        .unwrap();
        assert_eq!(
            ends(&doc)[..4],
            [
                (1000, 1050, 1500, 1050),
                (1500, 1050, 1500, 1450),
                (1500, 1450, 1000, 1450),
                (1000, 1450, 1000, 1050)
            ]
        );
        // Too far: the room would leave the plan. Nothing is kept of a refused command (the engine works on a copy).
        let mut copy = doc.clone();
        assert_eq!(
            apply(
                &mut copy,
                &Command::SetWallLength {
                    wall: top,
                    length_cm: 9_500
                }
            )
            .unwrap_err(),
            CoreError::InvalidValue
        );
    }

    #[test]
    fn walls_drawn_in_line_become_one() {
        use crate::model::WallKind::{Exterior, Partition};
        let start = || {
            let (doc, _, floor) = doc_with_light();
            (doc, floor)
        };
        let add = |doc: &mut Document, floor, (x1, y1, x2, y2), kind| {
            apply(
                doc,
                &Command::AddWall {
                    floor,
                    x1,
                    y1,
                    x2,
                    y2,
                    kind,
                },
            )
            .unwrap();
            doc.floors[0].walls.last().unwrap().id
        };
        let lengths = |d: &Document| {
            d.floors[0]
                .walls
                .iter()
                .map(|w| length_cm(w.x1, w.y1, w.x2, w.y2))
                .collect::<Vec<_>>()
        };
        // 2 m then 7.5 m: 9.5 m, whichever way each one is drawn.
        for first in [(1000, 1000, 1200, 1000), (1200, 1000, 1000, 1000)] {
            for second in [(1200, 1000, 1950, 1000), (1950, 1000, 1200, 1000)] {
                let (mut doc, floor) = start();
                let id = add(&mut doc, floor, first, Exterior);
                assert_eq!(add(&mut doc, floor, second, Exterior), id);
                assert_eq!(lengths(&doc), vec![950]);
            }
        }
        // Another kind, a corner, a gap, a wall going back over the first one: they stay two.
        for (second, kind) in [
            ((1200, 1000, 1950, 1000), Partition),
            ((1200, 1000, 1200, 1500), Exterior),
            ((1210, 1000, 1950, 1000), Exterior),
            ((1200, 1000, 1100, 1000), Exterior),
        ] {
            let (mut doc, floor) = start();
            add(&mut doc, floor, (1000, 1000, 1200, 1000), Exterior);
            add(&mut doc, floor, second, kind);
            assert_eq!(doc.floors[0].walls.len(), 2);
        }
        // A third wall leaves from where they meet: its corner stays.
        let (mut doc, floor) = start();
        add(&mut doc, floor, (1000, 1000, 1200, 1000), Exterior);
        add(&mut doc, floor, (1200, 1000, 1200, 1500), Partition);
        add(&mut doc, floor, (1200, 1000, 1950, 1000), Exterior);
        assert_eq!(lengths(&doc), vec![200, 500, 750]);
    }

    #[test]
    fn joined_walls_keep_their_openings_in_place() {
        for (left, right) in [
            ((1000, 1000, 1300, 1000), (1500, 1000, 1900, 1000)),
            ((1300, 1000, 1000, 1000), (1500, 1000, 1900, 1000)),
            ((1000, 1000, 1300, 1000), (1900, 1000, 1500, 1000)),
            ((1300, 1000, 1000, 1000), (1900, 1000, 1500, 1000)),
        ] {
            let (mut doc, _, floor) = doc_with_light();
            let kind = crate::model::WallKind::Exterior;
            for (x1, y1, x2, y2) in [left, right] {
                apply(
                    &mut doc,
                    &Command::AddWall {
                        floor,
                        x1,
                        y1,
                        x2,
                        y2,
                        kind,
                    },
                )
                .unwrap();
                let wall = doc.floors[0].walls.last().unwrap().id;
                let door = Command::AddOpening {
                    wall,
                    kind: OpeningKind::Door,
                    at: 50,
                    flip: 0,
                };
                apply(&mut doc, &door).unwrap();
            }
            let drawn = |d: &Document| {
                // Every point of every stroke, whatever their order: the wall may run the other way.
                let mut v: Vec<_> = opening_views(&d.floors[0])
                    .iter()
                    .flat_map(|o| {
                        o.lines
                            .iter()
                            .flatten()
                            .map(|q| (o.id, q[0].round() as i32, q[1].round() as i32))
                            .collect::<Vec<_>>()
                    })
                    .collect();
                v.sort();
                v.dedup();
                v
            };
            let before = drawn(&doc);
            // The stroke that fills the gap: one wall of 9 m.
            let (x1, y1, x2, y2) = (1300, 1000, 1500, 1000);
            apply(
                &mut doc,
                &Command::AddWall {
                    floor,
                    x1,
                    y1,
                    x2,
                    y2,
                    kind,
                },
            )
            .unwrap();
            let f = &doc.floors[0];
            assert_eq!(f.walls.len(), 1);
            let w = &f.walls[0];
            assert_eq!(length_cm(w.x1, w.y1, w.x2, w.y2), 900);
            assert!(f.openings.iter().all(|o| o.wall == w.id));
            assert_eq!(drawn(&doc), before);
        }
    }

    #[test]
    fn dragging_a_corner_moves_the_walls_that_meet_there() {
        let (mut doc, _, floor) = doc_with_light();
        for (x1, y1, x2, y2) in [
            (1000, 1000, 1400, 1000),
            (1400, 1000, 1400, 1300),
            (1400, 1300, 1000, 1300),
        ] {
            apply(
                &mut doc,
                &Command::AddWall {
                    floor,
                    x1,
                    y1,
                    x2,
                    y2,
                    kind: crate::model::WallKind::Partition,
                },
            )
            .unwrap();
        }
        let ends = |d: &Document| {
            d.floors[0]
                .walls
                .iter()
                .map(|w| (w.x1, w.y1, w.x2, w.y2))
                .collect::<Vec<_>>()
        };
        apply(
            &mut doc,
            &Command::MoveCorner {
                floor,
                x: 1400,
                y: 1300,
                to_x: 1360,
                to_y: 1300,
            },
        )
        .unwrap();
        assert_eq!(
            ends(&doc),
            vec![
                (1000, 1000, 1400, 1000),
                (1400, 1000, 1360, 1300),
                (1360, 1300, 1000, 1300)
            ]
        );
        assert_eq!(
            apply(
                &mut doc,
                &Command::MoveCorner {
                    floor,
                    x: 5,
                    y: 5,
                    to_x: 50,
                    to_y: 50
                }
            )
            .unwrap_err(),
            CoreError::UnknownPlanItem
        );
        // Onto the other end of a wall: it would have no length left.
        assert_eq!(
            apply(
                &mut doc.clone(),
                &Command::MoveCorner {
                    floor,
                    x: 1360,
                    y: 1300,
                    to_x: 1400,
                    to_y: 1000
                }
            )
            .unwrap_err(),
            CoreError::InvalidValue
        );
        assert_eq!(
            apply(
                &mut doc.clone(),
                &Command::MoveCorner {
                    floor,
                    x: 1360,
                    y: 1300,
                    to_x: -10,
                    to_y: 0
                }
            )
            .unwrap_err(),
            CoreError::InvalidValue
        );
    }

    #[test]
    fn an_opening_lives_in_its_wall() {
        let (mut doc, _, floor) = doc_with_light();
        apply(
            &mut doc,
            &Command::AddWall {
                floor,
                x1: 1000,
                y1: 1000,
                x2: 1400,
                y2: 1000,
                kind: crate::model::WallKind::Partition,
            },
        )
        .unwrap();
        let wall = doc.floors[0].walls[0].id;
        // Asked beyond the end of the wall: brought back inside it.
        apply(
            &mut doc,
            &Command::AddOpening {
                wall,
                kind: OpeningKind::Door,
                at: 390,
                flip: 0,
            },
        )
        .unwrap();
        apply(
            &mut doc,
            &Command::AddOpening {
                wall,
                kind: OpeningKind::Window,
                at: 50,
                flip: 0,
            },
        )
        .unwrap();
        let (door, window) = (doc.floors[0].openings[0].id, doc.floors[0].openings[1].id);
        let at = |d: &Document| {
            d.floors[0]
                .openings
                .iter()
                .map(|o| (o.at, o.width_cm))
                .collect::<Vec<_>>()
        };
        assert_eq!(at(&doc), vec![(320, 80), (50, 120)]);
        // A wider window keeps its middle; too wide for the wall is refused.
        apply(
            &mut doc,
            &Command::SetOpeningWidth {
                opening: window,
                width_cm: 160,
            },
        )
        .unwrap();
        assert_eq!(at(&doc)[1], (30, 160));
        for bad in [
            Command::SetOpeningWidth {
                opening: window,
                width_cm: 500,
            },
            Command::SetOpeningWidth {
                opening: window,
                width_cm: 10,
            },
        ] {
            assert_eq!(
                apply(&mut doc.clone(), &bad).unwrap_err(),
                CoreError::InvalidValue,
                "{bad:?}"
            );
        }
        // The wall gets shorter: the door slides back, the window gets narrower, both stay in the wall.
        apply(
            &mut doc,
            &Command::SetWallLength {
                wall,
                length_cm: 100,
            },
        )
        .unwrap();
        assert_eq!(at(&doc), vec![(20, 80), (0, 100)]);
        assert!(valid(&doc));
        // On a wall that does not exist: no document made by the commands says so.
        let mut broken = doc.clone();
        broken.floors[0].openings[0].wall = 9999;
        assert!(!valid(&broken));
        // Onto another wall, then the hinges to the other edge, the other side of the wall, and back.
        apply(
            &mut doc,
            &Command::AddWall {
                floor,
                x1: 1000,
                y1: 1000,
                x2: 1000,
                y2: 1300,
                kind: crate::model::WallKind::Partition,
            },
        )
        .unwrap();
        let other = doc.floors[0].walls[1].id;
        apply(
            &mut doc,
            &Command::MoveOpening {
                opening: door,
                wall: other,
                at: 110,
            },
        )
        .unwrap();
        assert_eq!(
            (doc.floors[0].openings[0].wall, doc.floors[0].openings[0].at),
            (other, 110)
        );
        for (side, expected) in [(false, 1), (true, 3), (false, 2), (true, 0)] {
            apply(
                &mut doc,
                &Command::FlipOpening {
                    opening: door,
                    side,
                },
            )
            .unwrap();
            assert_eq!(doc.floors[0].openings[0].flip, expected);
        }
        // A window turns neither way.
        for side in [false, true] {
            assert_eq!(
                apply(
                    &mut doc.clone(),
                    &Command::FlipOpening {
                        opening: window,
                        side
                    }
                )
                .unwrap_err(),
                CoreError::InvalidValue
            );
        }
        // The wall goes, its openings with it.
        apply(&mut doc, &Command::RemoveWall { wall: other }).unwrap();
        assert_eq!(
            doc.floors[0]
                .openings
                .iter()
                .map(|o| o.id)
                .collect::<Vec<_>>(),
            vec![window]
        );
        apply(&mut doc, &Command::RemoveOpening { opening: window }).unwrap();
        assert_eq!(
            apply(&mut doc, &Command::RemoveOpening { opening: window }).unwrap_err(),
            CoreError::UnknownPlanItem
        );
        assert_eq!(
            apply(
                &mut doc,
                &Command::AddOpening {
                    wall: 9999,
                    kind: OpeningKind::Garage,
                    at: 0,
                    flip: 0,
                }
            )
            .unwrap_err(),
            CoreError::UnknownPlanItem
        );
    }

    #[test]
    fn a_door_is_drawn_with_its_leaf_and_its_swing() {
        let (mut doc, _, floor) = doc_with_light();
        apply(
            &mut doc,
            &Command::AddWall {
                floor,
                x1: 1000,
                y1: 1000,
                x2: 1400,
                y2: 1000,
                kind: crate::model::WallKind::Partition,
            },
        )
        .unwrap();
        let wall = doc.floors[0].walls[0].id;
        apply(
            &mut doc,
            &Command::AddOpening {
                wall,
                kind: OpeningKind::Door,
                at: 100,
                flip: 0,
            },
        )
        .unwrap();
        let round_strokes = |strokes: &[Stroke]| {
            strokes
                .iter()
                .map(|l| {
                    l.iter()
                        .map(|p| [p[0].round() as i32, p[1].round() as i32])
                        .collect::<Vec<_>>()
                })
                .collect::<Vec<_>>()
        };
        let view = &opening_views(&doc.floors[0])[0];
        assert_eq!(
            (view.x1, view.y1, view.x2, view.y2),
            (1100.0, 1000.0, 1180.0, 1000.0)
        );
        let lines = round_strokes(&view.lines);
        let dashed = round_strokes(&view.dashed);
        // Two jambs across the 10 cm wall, two frame boxes (4 cm wide) and the rectangular leaf open at 30°.
        assert_eq!(
            lines[..2],
            [
                vec![[1100, 995], [1100, 1005]],
                vec![[1180, 995], [1180, 1005]],
            ]
        );
        assert_eq!(lines.len(), 5);
        // Leaf starts at the inner hinge corner (1104, 1005) and opens at 30° (72 * sin(30°) = 36 cm into the room).
        let leaf = &lines[4];
        assert_eq!(leaf.len(), 5);
        assert_eq!(leaf[0], [1104, 1005]);
        assert_eq!(leaf[1], [1166, 1041]);
        // Dashed swing arc from the closed edge (1176, 1005) to the tip of the leaf (1166, 1041).
        assert_eq!(dashed.len(), 1);
        assert_eq!((dashed[0][0], dashed[0][10]), ([1176, 1005], [1166, 1041]));
        // Far less room taken than 90°: 36 cm + leaf thickness (~4 cm) beyond the wall face instead of 80 cm.
        let b = bounds(&doc.floors[0]);
        assert!(b.h < 5 + 50 + 200, "30° door stays compact: h={}", b.h);
        // Hinged at the other edge, opening on the other side.
        let opening = doc.floors[0].openings[0].id;
        for side in [false, true] {
            apply(&mut doc, &Command::FlipOpening { opening, side }).unwrap();
        }
        let view = &opening_views(&doc.floors[0])[0];
        let lines = round_strokes(&view.lines);
        let dashed = round_strokes(&view.dashed);
        assert_eq!(lines[4][0], [1176, 995]);
        assert_eq!(lines[4][1], [1114, 959]);
        assert_eq!((dashed[0][0], dashed[0][10]), ([1104, 995], [1114, 959]));
        let labels = crate::labels::compute(&doc);
        assert_eq!(
            scene(&doc, &labels, &doc.floors[0], &Default::default())
                .openings
                .len(),
            1
        );
    }

    #[test]
    fn double_door_sliding_door_window_and_bay_window_draw_and_flip() {
        let (mut doc, _, floor) = doc_with_light();
        apply(
            &mut doc,
            &Command::AddWall {
                floor,
                x1: 1000,
                y1: 1000,
                x2: 2000,
                y2: 1000,
                kind: WallKind::Exterior,
            },
        )
        .unwrap();
        let wall = doc.floors[0].walls[0].id;
        // Initial flip on AddOpening works for allowed bits and is refused for invalid ones.
        assert_eq!(
            apply(
                &mut doc.clone(),
                &Command::AddOpening {
                    wall,
                    kind: OpeningKind::Window,
                    at: 0,
                    flip: 1,
                }
            )
            .unwrap_err(),
            CoreError::InvalidValue
        );
        assert_eq!(
            apply(
                &mut doc.clone(),
                &Command::AddOpening {
                    wall,
                    kind: OpeningKind::DoubleDoor,
                    at: 0,
                    flip: 1,
                }
            )
            .unwrap_err(),
            CoreError::InvalidValue
        );
        assert_eq!(
            apply(
                &mut doc.clone(),
                &Command::AddOpening {
                    wall,
                    kind: OpeningKind::BayWindow,
                    at: 0,
                    flip: 2,
                }
            )
            .unwrap_err(),
            CoreError::InvalidValue
        );

        // Double door: 140 cm default, two symmetrical leaves and two dashed arcs meeting at the centre.
        apply(
            &mut doc,
            &Command::AddOpening {
                wall,
                kind: OpeningKind::DoubleDoor,
                at: 50,
                flip: 2,
            },
        )
        .unwrap();
        // Sliding door: 80 cm default, stays entirely inside the wall thickness.
        apply(
            &mut doc,
            &Command::AddOpening {
                wall,
                kind: OpeningKind::SlidingDoor,
                at: 250,
                flip: 1,
            },
        )
        .unwrap();
        // Bay window: 240 cm default, two offset overlapping sashes.
        apply(
            &mut doc,
            &Command::AddOpening {
                wall,
                kind: OpeningKind::BayWindow,
                at: 400,
                flip: 0,
            },
        )
        .unwrap();
        // Window: 120 cm default, frame jambs + double glazing.
        apply(
            &mut doc,
            &Command::AddOpening {
                wall,
                kind: OpeningKind::Window,
                at: 700,
                flip: 0,
            },
        )
        .unwrap();

        let views = opening_views(&doc.floors[0]);
        assert_eq!(views[0].width_cm, 140);
        assert_eq!(views[0].dashed.len(), 2);
        // Both dashed arcs start at the same centre point on the opening face (y = 1000 - 10 = 990 because flip = 2).
        assert_eq!(views[0].dashed[0][0].map(|v| v.round() as i32), [1120, 990]);
        assert_eq!(views[0].dashed[1][0].map(|v| v.round() as i32), [1120, 990]);

        // Sliding door stays within wall thickness (990..=1010) and has a dashed track.
        assert_eq!(views[1].width_cm, 80);
        assert_eq!(views[1].dashed.len(), 1);
        for p in views[1].lines.iter().chain(&views[1].dashed).flatten() {
            assert!(
                (990.0..=1010.0).contains(&p[1]),
                "sliding door out of wall: {p:?}"
            );
        }

        // Bay window: 240 cm, two sashes overlapping around x = 1520, no dashed strokes.
        assert_eq!(views[2].width_cm, 240);
        assert!(views[2].dashed.is_empty());
        assert_eq!(views[2].lines.len(), 8); // 2 wall jambs + 2 wall faces + 2 frame boxes + 2 sashes
        let left_sash = &views[2].lines[6];
        let right_sash = &views[2].lines[7];
        let left_max_x = left_sash.iter().map(|p| p[0]).fold(f32::MIN, f32::max);
        let right_min_x = right_sash.iter().map(|p| p[0]).fold(f32::MAX, f32::min);
        assert!(
            left_max_x > right_min_x,
            "sashes must overlap at the centre"
        );

        // Window: 2 wall jambs + 2 wall faces + 2 frame boxes + 2 glazing lines.
        assert_eq!(views[3].lines.len(), 8);
        assert!(views[3].dashed.is_empty());

        // Flip rules: DoubleDoor flips side only, SlidingDoor and BayWindow flip hinge/sash only.
        let (dbl, sld, bay) = (views[0].id, views[1].id, views[2].id);
        apply(
            &mut doc,
            &Command::FlipOpening {
                opening: dbl,
                side: true,
            },
        )
        .unwrap();
        assert_eq!(
            apply(
                &mut doc.clone(),
                &Command::FlipOpening {
                    opening: dbl,
                    side: false
                }
            )
            .unwrap_err(),
            CoreError::InvalidValue
        );
        apply(
            &mut doc,
            &Command::FlipOpening {
                opening: sld,
                side: false,
            },
        )
        .unwrap();
        assert_eq!(
            apply(
                &mut doc.clone(),
                &Command::FlipOpening {
                    opening: sld,
                    side: true
                }
            )
            .unwrap_err(),
            CoreError::InvalidValue
        );
        apply(
            &mut doc,
            &Command::FlipOpening {
                opening: bay,
                side: false,
            },
        )
        .unwrap();
        assert_eq!(
            apply(
                &mut doc.clone(),
                &Command::FlipOpening {
                    opening: bay,
                    side: true
                }
            )
            .unwrap_err(),
            CoreError::InvalidValue
        );
        assert!(valid(&doc));
    }

    #[test]
    fn stairs_are_placed_sized_and_turned() {
        let (mut doc, _, floor) = doc_with_light();
        apply(
            &mut doc,
            &Command::AddStair {
                floor,
                x: 1000,
                y: 1000,
            },
        )
        .unwrap();
        let stair = doc.floors[0].stairs[0].id;
        let view = &stair_views(&doc.floors[0])[0];
        assert_eq!(
            view.outline,
            vec![
                [955.0, 850.0],
                [1045.0, 850.0],
                [1045.0, 1150.0],
                [955.0, 1150.0]
            ]
        );
        // The edge, eleven lines between twelve steps, the arrow and its head.
        assert_eq!(view.lines.len(), 1 + 11 + 2);
        apply(
            &mut doc,
            &Command::SetStair {
                stair,
                width_cm: 100,
                length_cm: 200,
                angle: 90,
                length2_cm: 0,
                mirror: false,
            },
        )
        .unwrap();
        apply(
            &mut doc,
            &Command::MoveStair {
                stair,
                x: 2000,
                y: 2000,
            },
        )
        .unwrap();
        let corners: Vec<[i32; 2]> = stair_views(&doc.floors[0])[0]
            .outline
            .iter()
            .map(|p| [p[0].round() as i32, p[1].round() as i32])
            .collect();
        assert_eq!(
            corners,
            vec![[2100, 1950], [2100, 2050], [1900, 2050], [1900, 1950]]
        );
        assert!(valid(&doc));
        let set = |width_cm, angle, length2_cm| Command::SetStair {
            stair,
            width_cm,
            length_cm: 200,
            angle,
            length2_cm,
            mirror: false,
        };
        for bad in [
            set(10, 0, 0),
            set(100, 360, 0),
            set(100, 0, 150),
            Command::MoveStair { stair, x: -1, y: 0 },
        ] {
            assert_eq!(
                apply(&mut doc.clone(), &bad).unwrap_err(),
                CoreError::InvalidValue,
                "{bad:?}"
            );
        }
        apply(&mut doc, &Command::RemoveStair { stair }).unwrap();
        assert!(doc.floors[0].stairs.is_empty());
    }

    #[test]
    fn a_garage_door_shows_its_lifted_door_on_the_garage_side() {
        let (mut doc, _, floor) = doc_with_light();
        apply(
            &mut doc,
            &Command::AddWall {
                floor,
                x1: 1000,
                y1: 1000,
                x2: 1400,
                y2: 1000,
                kind: crate::model::WallKind::Partition,
            },
        )
        .unwrap();
        let wall = doc.floors[0].walls[0].id;
        apply(
            &mut doc,
            &Command::AddOpening {
                wall,
                kind: OpeningKind::Garage,
                at: 50,
                flip: 0,
            },
        )
        .unwrap();
        let opening = doc.floors[0].openings[0].id;
        let reach = |d: &Document| {
            let v = &opening_views(&d.floors[0])[0];
            let ys = v
                .lines
                .iter()
                .chain(&v.dashed)
                .flatten()
                .map(|p| p[1].round() as i32)
                .collect::<Vec<_>>();
            (*ys.iter().min().unwrap(), *ys.iter().max().unwrap())
        };
        // 2.40 m wide: the door, lifted, reaches 1.92 m into the garage, beyond the face of the wall.
        assert_eq!(reach(&doc), (995, 1000 + 5 + 192));
        // "Retourner" puts it on the other side; its hinges mean nothing.
        apply(
            &mut doc,
            &Command::FlipOpening {
                opening,
                side: true,
            },
        )
        .unwrap();
        assert_eq!(reach(&doc), (1000 - 5 - 192, 1005));
        assert_eq!(
            apply(
                &mut doc,
                &Command::FlipOpening {
                    opening,
                    side: false
                }
            )
            .unwrap_err(),
            CoreError::InvalidValue
        );
        assert!(valid(&doc));
        let mut broken = doc.clone();
        broken.floors[0].openings[0].flip = 1;
        assert!(!valid(&broken), "a garage door has no hinges");
    }

    #[test]
    fn a_staircase_turns_a_quarter_or_winds_around_a_post() {
        let (mut doc, _, floor) = doc_with_light();
        apply(
            &mut doc,
            &Command::AddStair {
                floor,
                x: 2000,
                y: 2000,
            },
        )
        .unwrap();
        let stair = doc.floors[0].stairs[0].id;
        let corners = |d: &Document| {
            stair_views(&d.floors[0])[0]
                .outline
                .iter()
                .map(|p| [p[0].round() as i32, p[1].round() as i32])
                .collect::<Vec<_>>()
        };
        // A quarter turn: 3 m up, a 90 cm landing, 1.50 m to the right; centred on what it covers.
        apply(
            &mut doc,
            &Command::SetStairShape {
                stair,
                shape: StairShape::Quarter,
            },
        )
        .unwrap();
        assert_eq!(
            (
                doc.floors[0].stairs[0].width_cm,
                doc.floors[0].stairs[0].length2_cm
            ),
            (90, 150)
        );
        assert_eq!(
            corners(&doc),
            vec![
                [1880, 1805],
                [2120, 1805],
                [2120, 1895],
                [1970, 1895],
                [1970, 2195],
                [1880, 2195]
            ]
        );
        // To the left instead.
        apply(
            &mut doc,
            &Command::SetStair {
                stair,
                width_cm: 90,
                length_cm: 300,
                angle: 0,
                length2_cm: 150,
                mirror: true,
            },
        )
        .unwrap();
        assert_eq!(corners(&doc)[..2], [[2120, 1805], [1880, 1805]]);
        assert!(valid(&doc));
        let bad = Command::SetStair {
            stair,
            width_cm: 90,
            length_cm: 300,
            angle: 0,
            length2_cm: 1_001,
            mirror: true,
        };
        assert_eq!(
            apply(&mut doc.clone(), &bad).unwrap_err(),
            CoreError::InvalidValue,
            "a second flight of 10 m at most"
        );
        // A spiral: 1.40 m across, steps from the post to the edge, an arrow along them.
        apply(
            &mut doc,
            &Command::SetStairShape {
                stair,
                shape: StairShape::Spiral,
            },
        )
        .unwrap();
        let s = &doc.floors[0].stairs[0];
        assert_eq!(
            (s.shape, s.width_cm, s.length2_cm),
            (StairShape::Spiral, 140, 0)
        );
        let view = &stair_views(&doc.floors[0])[0];
        let far = view
            .outline
            .iter()
            .map(|p| ((p[0] - 2000.0).hypot(p[1] - 2000.0)).round() as i32)
            .collect::<Vec<_>>();
        assert!(far.iter().all(|r| *r == 70), "{far:?}");
        // The edge, the post, 13 steps, the arrow head and the arrow.
        assert_eq!(view.lines.len(), 2 + 13 + 2);
        let too_small = Command::SetStair {
            stair,
            width_cm: 40,
            length_cm: 300,
            angle: 0,
            length2_cm: 0,
            mirror: false,
        };
        assert_eq!(
            apply(&mut doc.clone(), &too_small).unwrap_err(),
            CoreError::InvalidValue
        );
        // Back to straight: the usual width again.
        apply(
            &mut doc,
            &Command::SetStairShape {
                stair,
                shape: StairShape::Straight,
            },
        )
        .unwrap();
        let s = &doc.floors[0].stairs[0];
        assert_eq!(
            (s.shape, s.width_cm, s.length_cm, s.length2_cm),
            (StairShape::Straight, 90, 300, 0)
        );
        assert!(valid(&doc));
        let mut broken = doc.clone();
        broken.floors[0].stairs[0].length2_cm = 120;
        assert!(!valid(&broken), "a straight flight has no second flight");
    }

    #[test]
    fn a_staircase_turns_on_winders_and_takes_any_size_the_drawing_needs() {
        let (mut doc, _, floor) = doc_with_light();
        apply(
            &mut doc,
            &Command::AddStair {
                floor,
                x: 2000,
                y: 2000,
            },
        )
        .unwrap();
        let stair = doc.floors[0].stairs[0].id;
        apply(
            &mut doc,
            &Command::SetStairShape {
                stair,
                shape: StairShape::Quarter,
            },
        )
        .unwrap();
        let landing = stair_views(&doc.floors[0])[0].clone();
        apply(
            &mut doc,
            &Command::SetStairShape {
                stair,
                shape: StairShape::Winder,
            },
        )
        .unwrap();
        let s = &doc.floors[0].stairs[0];
        // Nothing of the sizes is lost between a landing and winders.
        assert_eq!(
            (s.shape, s.width_cm, s.length_cm, s.length2_cm),
            (StairShape::Winder, 90, 300, 150)
        );
        let winders = &stair_views(&doc.floors[0])[0];
        assert_eq!(winders.outline, landing.outline, "the same floor covered");
        // Two lines more: the corner cut into three winders from its inner corner.
        assert_eq!(winders.lines.len(), landing.lines.len() + 2);
        let inner = [1970.0, 1895.0];
        let fan: Vec<_> = winders
            .lines
            .iter()
            .filter(|l| {
                l.len() == 2 && (l[0][0] - inner[0]).abs() < 0.5 && (l[0][1] - inner[1]).abs() < 0.5
            })
            .collect();
        assert_eq!(fan.len(), 2, "{fan:?}");
        assert!(valid(&doc));
        // A first flight of 10 cm, 20 cm wide: one step, drawn as asked.
        apply(
            &mut doc,
            &Command::SetStair {
                stair,
                width_cm: 20,
                length_cm: 10,
                angle: 0,
                length2_cm: 170,
                mirror: false,
            },
        )
        .unwrap();
        assert!(valid(&doc));
        for (w, l1, l2) in [(19, 10, 170), (20, -1, 170), (20, 10, 1_001)] {
            let bad = Command::SetStair {
                stair,
                width_cm: w,
                length_cm: l1,
                angle: 0,
                length2_cm: l2,
                mirror: false,
            };
            assert_eq!(
                apply(&mut doc.clone(), &bad).unwrap_err(),
                CoreError::InvalidValue,
                "{w} {l1} {l2}"
            );
        }
        // A first flight of 0 cm: the staircase starts on its winders, its outline an L without a corner of nothing.
        apply(
            &mut doc,
            &Command::SetStair {
                stair,
                width_cm: 90,
                length_cm: 0,
                angle: 0,
                length2_cm: 150,
                mirror: false,
            },
        )
        .unwrap();
        let start = &stair_views(&doc.floors[0])[0];
        assert_eq!(start.outline.len(), 4, "{:?}", start.outline);
        // The edge, the second flight's 6 steps, the two winder lines, the arrow and its head.
        assert_eq!(start.lines.len(), 1 + 6 + 2 + 2);
        // Back to a landing and to winders again: the 0 cm flight stays.
        for shape in [StairShape::Quarter, StairShape::Winder] {
            apply(&mut doc, &Command::SetStairShape { stair, shape }).unwrap();
            assert_eq!(doc.floors[0].stairs[0].length_cm, 0);
        }
        // Both flights at 0: the winders alone, a square.
        apply(
            &mut doc,
            &Command::SetStair {
                stair,
                width_cm: 90,
                length_cm: 0,
                angle: 0,
                length2_cm: 0,
                mirror: false,
            },
        )
        .unwrap();
        assert_eq!(stair_views(&doc.floors[0])[0].outline.len(), 4);
        assert!(valid(&doc));
        // A straight flight needs a length: from 0 cm it takes the usual one.
        apply(
            &mut doc,
            &Command::SetStairShape {
                stair,
                shape: StairShape::Straight,
            },
        )
        .unwrap();
        assert_eq!(doc.floors[0].stairs[0].length_cm, 300);
        assert!(valid(&doc));
        // A straight flight of one step: no step line, an arrow across it.
        apply(
            &mut doc,
            &Command::SetStairShape {
                stair,
                shape: StairShape::Straight,
            },
        )
        .unwrap();
        apply(
            &mut doc,
            &Command::SetStair {
                stair,
                width_cm: 20,
                length_cm: 10,
                angle: 0,
                length2_cm: 0,
                mirror: false,
            },
        )
        .unwrap();
        let view = &stair_views(&doc.floors[0])[0];
        // The edge, the arrow and its head.
        assert_eq!(view.lines.len(), 3);
        assert_eq!(view.lines[1], vec![[2000.0, 2005.0], [2000.0, 1995.0]]);
        // A spiral staircase from 50 cm across.
        apply(
            &mut doc,
            &Command::SetStairShape {
                stair,
                shape: StairShape::Spiral,
            },
        )
        .unwrap();
        for (d, ok) in [(50, true), (49, false)] {
            let set = Command::SetStair {
                stair,
                width_cm: d,
                length_cm: 10,
                angle: 0,
                length2_cm: 0,
                mirror: false,
            };
            assert_eq!(apply(&mut doc.clone(), &set).is_ok(), ok, "{d}");
        }
    }

    #[test]
    fn a_television_hangs_on_its_wall_or_stands_on_its_unit() {
        let (mut doc, _, floor) = doc_with_light();
        let add = |doc: &mut Document, kind: &str, y: i32| {
            apply(
                doc,
                &Command::AddFurniture {
                    floor,
                    kind: kind.into(),
                    x: 3_000,
                    y,
                    angle: 180,
                },
            )
            .unwrap();
            doc.floors[0].furniture.last().unwrap().id
        };
        let high = |doc: &Document, id: Id| {
            let views = furniture_views(&doc.floors[0]);
            views.into_iter().find(|m| m.id == id).unwrap().height
        };
        let tv = add(&mut doc, "tv", 3_005);
        assert_eq!(doc.floors[0].furniture[0].angle, 180);
        let hung = high(&doc, tv).unwrap();
        assert_eq!((hung.cm, hung.set), (TV_HEIGHT_CM, false));
        // Over its unit it stands on it: 125 cm wide, its screen is 70 high.
        let unit = add(&mut doc, "tv_unit", 3_020);
        assert_eq!(high(&doc, tv).unwrap().cm, TV_UNIT_CM + 35);
        assert_eq!(high(&doc, unit), None);
        // A height set by hand comes first, stays when it moves and in the file, and can be taken back.
        let set = |furniture, height_cm| Command::SetFurnitureHeight {
            furniture,
            height_cm,
        };
        apply(&mut doc, &set(tv, Some(140))).unwrap();
        apply(
            &mut doc,
            &Command::MoveFurniture {
                furniture: tv,
                x: 3_010,
                y: 3_005,
                angle: 180,
            },
        )
        .unwrap();
        assert_eq!(high(&doc, tv).unwrap().cm, 140);
        let text = crate::file::write(&doc);
        assert_eq!(crate::file::read(&text).unwrap(), doc);
        for bad in [set(tv, Some(-1)), set(tv, Some(251)), set(unit, Some(100))] {
            assert_eq!(
                apply(&mut doc.clone(), &bad).unwrap_err(),
                CoreError::InvalidValue
            );
        }
        let file = text.replace("\"height_cm\": 140", "\"height_cm\": 251");
        assert_ne!(file, text);
        assert_eq!(
            crate::file::read(&file).unwrap_err(),
            CoreError::FileDamaged
        );
        let older = text.replace(
            &format!("\"format\": {}", crate::model::FORMAT_VERSION),
            "\"format\": 30",
        );
        assert_eq!(
            crate::file::read(&older).unwrap_err(),
            CoreError::FileDamaged
        );
        apply(&mut doc, &set(tv, None)).unwrap();
        assert_eq!(high(&doc, tv).unwrap().cm, TV_UNIT_CM + 35);
        // Thinner than any other furniture, but not as wide as a wall.
        let size = |furniture, width_cm, depth_cm| Command::SetFurnitureSize {
            furniture,
            width_cm,
            depth_cm,
        };
        apply(&mut doc, &size(tv, 145, 5)).unwrap();
        for bad in [size(tv, 400, 5), size(unit, 160, 5)] {
            assert_eq!(
                apply(&mut doc.clone(), &bad).unwrap_err(),
                CoreError::InvalidValue
            );
        }
        assert!(valid(&doc));
    }

    #[test]
    fn furniture_is_put_moved_sized_and_never_an_appliance() {
        let (mut doc, _, floor) = doc_with_light();
        // Nothing of the furniture list is a point of the installation.
        assert!(
            FURNITURE.iter().all(|k| catalog::kind(k.key).is_none()),
            "an appliance is placed as a point"
        );
        apply(
            &mut doc,
            &Command::AddFurniture {
                floor,
                kind: "bed_double".into(),
                x: 3000,
                y: 3000,
                angle: 0,
            },
        )
        .unwrap();
        let bed = doc.floors[0].furniture[0].id;
        let view = &furniture_views(&doc.floors[0])[0];
        assert_eq!(
            view.outline,
            vec![
                [2920.0, 2900.0],
                [3080.0, 2900.0],
                [3080.0, 3100.0],
                [2920.0, 3100.0]
            ]
        );
        assert!(view.lines.len() >= 3, "the edge, the fold and two pillows");
        apply(
            &mut doc,
            &Command::MoveFurniture {
                furniture: bed,
                x: 3200,
                y: 3000,
                angle: 90,
            },
        )
        .unwrap();
        apply(
            &mut doc,
            &Command::SetFurnitureSize {
                furniture: bed,
                width_cm: 140,
                depth_cm: 190,
            },
        )
        .unwrap();
        let corners = furniture_views(&doc.floors[0])[0]
            .outline
            .iter()
            .map(|p| [p[0].round() as i32, p[1].round() as i32])
            .collect::<Vec<_>>();
        assert_eq!(
            corners,
            vec![[3295, 2930], [3295, 3070], [3105, 3070], [3105, 2930]]
        );
        // It counts in what the drawing covers, and is offered in the list with its drawing.
        assert_eq!(
            bounds_with(&doc.floors[0], 0, SYMBOL_CM),
            Bounds {
                x: 3105,
                y: 2930,
                w: 190,
                h: 140
            }
        );
        let labels = crate::labels::compute(&doc);
        let s = scene(&doc, &labels, &doc.floors[0], &Default::default());
        assert_eq!(
            (s.furniture.len(), s.furniture_choices.len()),
            (1, FURNITURE.len())
        );
        assert!(s
            .furniture_choices
            .iter()
            .flat_map(|c| c.icon.iter().flatten())
            .all(|p| (0.0..=40.0).contains(&p[0]) && (0.0..=40.0).contains(&p[1])));
        assert!(valid(&doc));
        for bad in [
            Command::AddFurniture {
                floor,
                kind: "washing_machine".into(),
                x: 0,
                y: 0,
                angle: 0,
            },
            Command::AddFurniture {
                floor,
                kind: "sofa".into(),
                x: -5,
                y: 0,
                angle: 0,
            },
            Command::MoveFurniture {
                furniture: bed,
                x: 0,
                y: 0,
                angle: 360,
            },
            Command::SetFurnitureSize {
                furniture: bed,
                width_cm: 5,
                depth_cm: 100,
            },
        ] {
            assert_eq!(
                apply(&mut doc.clone(), &bad).unwrap_err(),
                CoreError::InvalidValue,
                "{bad:?}"
            );
        }
        let mut broken = doc.clone();
        broken.floors[0].furniture[0].kind = "fridge".into();
        assert!(!valid(&broken));
        apply(&mut doc, &Command::RemoveFurniture { furniture: bed }).unwrap();
        assert!(doc.floors[0].furniture.is_empty());
        assert_eq!(
            apply(&mut doc, &Command::RemoveFurniture { furniture: bed }).unwrap_err(),
            CoreError::UnknownPlanItem
        );
    }

    #[test]
    fn an_outside_wall_is_thicker_than_a_partition_and_its_openings_follow() {
        let (mut doc, _, floor) = doc_with_light();
        apply(
            &mut doc,
            &Command::AddWall {
                floor,
                x1: 1000,
                y1: 1000,
                x2: 1400,
                y2: 1000,
                kind: WallKind::Exterior,
            },
        )
        .unwrap();
        apply(
            &mut doc,
            &Command::AddWall {
                floor,
                x1: 1000,
                y1: 1000,
                x2: 1000,
                y2: 1400,
                kind: WallKind::Partition,
            },
        )
        .unwrap();
        let (outside, inside) = (doc.floors[0].walls[0].id, doc.floors[0].walls[1].id);
        let labels = crate::labels::compute(&doc);
        let s = scene(&doc, &labels, &doc.floors[0], &Default::default());
        assert_eq!(
            s.walls
                .iter()
                .map(|w| (w.kind, w.thickness_cm))
                .collect::<Vec<_>>(),
            vec![(WallKind::Exterior, 20), (WallKind::Partition, 10)]
        );
        // A door in the outside wall: its jambs cross the 20 cm of the wall, and the wall is erased that wide.
        apply(
            &mut doc,
            &Command::AddOpening {
                wall: outside,
                kind: OpeningKind::Door,
                at: 100,
                flip: 0,
            },
        )
        .unwrap();
        let view = &opening_views(&doc.floors[0])[0];
        let ys: Vec<i32> = view.lines[0].iter().map(|p| p[1].round() as i32).collect();
        assert_eq!((ys, view.wall_cm), (vec![990, 1010], 20));
        // The kind changes in one undoable step; the axis does not move.
        let before = doc.clone();
        apply(
            &mut doc,
            &Command::SetWallKind {
                wall: inside,
                kind: WallKind::Exterior,
            },
        )
        .unwrap();
        assert_eq!(
            (doc.floors[0].walls[1].kind, doc.floors[0].walls[1].x1),
            (WallKind::Exterior, 1000)
        );
        assert_ne!(doc, before);
        assert_eq!(
            apply(
                &mut doc,
                &Command::SetWallKind {
                    wall: 9999,
                    kind: WallKind::Partition
                }
            )
            .unwrap_err(),
            CoreError::UnknownPlanItem
        );
        // A new level that takes the walls takes their kind too.
        apply(
            &mut doc,
            &Command::AddFloor {
                name: "Étage".into(),
                after: None,
                walls_from: Some(floor),
            },
        )
        .unwrap();
        assert!(doc.floors[1]
            .walls
            .iter()
            .all(|w| w.kind == WallKind::Exterior));
        // A file of format 13 has no kind: its walls are partitions; an unknown kind is a damaged file.
        let text = crate::file::write(&doc);
        let mut old: serde_json::Value = serde_json::from_str(&text).unwrap();
        old["format"] = 13.into();
        for f in old["document"]["floors"].as_array_mut().unwrap() {
            for w in f["walls"].as_array_mut().unwrap() {
                w.as_object_mut().unwrap().remove("kind");
            }
        }
        let back = crate::file::read(&old.to_string()).unwrap();
        assert!(back
            .floors
            .iter()
            .flat_map(|f| &f.walls)
            .all(|w| w.kind == WallKind::Partition));
        assert_eq!(
            crate::file::read(&text.replacen("\"exterior\"", "\"brick\"", 1)).unwrap_err(),
            CoreError::FileDamaged
        );
    }

    #[test]
    fn symbols_keep_one_size_on_paper_and_the_screen_draws_them_as_printed() {
        use crate::model::{SymbolSize, WallKind};
        let (mut doc, light, floor) = doc_with_light();
        // A house of 10 m by 10 m: on A4, printed at 1 : 75 (the sheet holds about 15 cm of height).
        for (x1, y1, x2, y2) in [
            (1000, 1000, 2000, 1000),
            (2000, 1000, 2000, 2000),
            (2000, 2000, 1000, 2000),
            (1000, 2000, 1000, 1000),
        ] {
            apply(
                &mut doc,
                &Command::AddWall {
                    floor,
                    x1,
                    y1,
                    x2,
                    y2,
                    kind: WallKind::Exterior,
                },
            )
            .unwrap();
        }
        let c = doc.circuits[0].id;
        apply(
            &mut doc,
            &Command::AddBranch {
                circuit: c,
                kind: "socket".into(),
            },
        )
        .unwrap();
        let socket = doc.circuits[0].points()[2].id;
        // The socket hangs inside the top wall (its face at y = 1015), its back to it; the light stands free.
        let off = sized(kind_mount("socket").unwrap(), SYMBOL_CM).offset_cm;
        for (what, x, y) in [
            (Placed::Point { point: socket }, 1500, 1015 + off),
            (Placed::Point { point: light }, 1500, 1500),
        ] {
            apply(
                &mut doc,
                &Command::Place {
                    floor,
                    what,
                    x,
                    y,
                    angle: 0,
                },
            )
            .unwrap();
        }
        let texts = crate::dossier::Texts::new();
        let paper_mm = |doc: &Document| {
            let s = scene(doc, &crate::labels::compute(doc), &doc.floors[0], &texts);
            // Sheet units per millimetre of an A4 sheet.
            (s.sizes.symbol * s.print.k / (crate::dossier::W / 297.0), s)
        };
        let (mm, s) = paper_mm(&doc);
        assert_eq!((s.print.scale, s.print.paper), (Some(75), "A4"));
        assert!((mm - 5.0).abs() < 0.5, "{mm} mm");
        // At 1 : 75, 5 mm of paper are 37,5 cm of the house.
        assert!((s.sizes.symbol - 37.5).abs() < 0.5);
        // Drawn smaller than the size its distance to the wall is counted for, the socket comes nearer the wall
        // and its stem still ends on its face; the free light is drawn where it is.
        let sock = &s.items[0];
        let drawn = off as f32 * s.sizes.symbol / SYMBOL_CM as f32;
        assert!((sock.y as f32 + sock.at[1] - (1015.0 + drawn)).abs() < 0.5);
        assert_eq!(s.items[1].at, [0.0, 0.0]);
        // The printed sheet draws the symbol at the same size.
        let pages = crate::layout::printed(&doc, &crate::labels::compute(&doc));
        let sheets = crate::dossier::sheets(&doc, &pages, &[], &texts);
        let scales: Vec<f32> = sheets
            .last()
            .unwrap()
            .items
            .iter()
            .filter_map(|i| match i {
                crate::dossier::Item::Symbol { scale, key, .. } if key != "board" => Some(*scale),
                _ => None,
            })
            .collect();
        assert!(!scales.is_empty());
        for sc in scales {
            assert!((sc * 40.0 - s.sizes.symbol * s.print.k).abs() < 0.01);
        }
        // Smaller and larger: 3 and 7 mm. The labels follow in proportion: as large as before for 7 mm.
        let label = |s: &PlanScene| s.sizes.label * s.print.k;
        let normal = label(&s);
        for (size, want) in [(SymbolSize::Small, 3.0), (SymbolSize::Large, 7.0)] {
            apply(&mut doc, &Command::SetSymbolSize { size }).unwrap();
            let (mm, s) = paper_mm(&doc);
            assert!((mm - want).abs() < want * 0.1, "{mm} mm for {want}");
            assert!((label(&s) / normal - want / 5.0).abs() < 0.01);
        }
        assert!((normal - 9.5 * 5.0 / 7.0).abs() < 0.01);
    }

    /// Labels arranged (`arrange_labels`, `docs/adr/0042-rangement-des-reperes.md`): with the sizes of a sheet, two
    /// symbols side by side have labels that would touch; one keeps its place, the other moves; a wall and a room
    /// name are avoided; a label moved by hand stays and the others avoid it; the same items give the same places.
    #[test]
    fn labels_arrange_themselves_around_what_they_would_touch() {
        use crate::model::{Room, Wall, WallKind};
        let sizes = PlanSizes {
            symbol: 50.0,
            label: 20.0,
            room: 25.0,
            room_dy: 8.0,
        };
        let arrange = |floor: &Floor, items: &mut [ItemView], sizes: &PlanSizes| {
            let rooms = arrange_rooms(floor, items, sizes);
            arrange_labels(floor, &rooms, items, sizes);
        };
        let item = |id: Id, x: i32, y: i32| ItemView {
            id,
            what: Placed::Point { point: id },
            x,
            y,
            drawing: String::new(),
            label: format!("A{id}"),
            name: String::new(),
            angle: 0,
            mount: None,
            at: [0.0, 0.0],
            label_at: [0.45 * 50.0, 0.4 * 50.0 + 7.0],
            label_anchor: "start",
            label_moved: false,
            label_crowded: false,
            wide: 1.0,
            stand: Fixing::Floor,
            height: None,
            face: None,
            hidden: None,
        };
        let boxes = |items: &[ItemView]| -> Vec<Rect> {
            items
                .iter()
                .map(|it| {
                    let w = crate::pdf::text_width(&it.label, 20.0, crate::pdf::Style::Bold);
                    label_box(
                        [it.x as f32 + it.label_at[0], it.y as f32 + it.label_at[1]],
                        it.label_anchor,
                        w,
                        20.0,
                    )
                })
                .collect()
        };
        let mut floor = Document::new().floors[0].clone();
        floor.walls.clear();
        floor.rooms.clear();
        // Alone: the usual place.
        let mut one = vec![item(1, 0, 0)];
        arrange(&floor, &mut one, &sizes);
        assert_eq!(one[0].label_at, item(1, 0, 0).label_at);
        // Side by side, the label of the first would be on the second symbol: it moves; neither touches anything.
        let mut two = vec![item(1, 0, 0), item(2, 60, 0)];
        arrange(&floor, &mut two, &sizes);
        assert_ne!(two[0].label_at, item(1, 0, 0).label_at);
        assert_eq!(two[1].label_at, item(2, 60, 0).label_at);
        let b = boxes(&two);
        assert!(!overlaps(b[0], b[1], 1.0));
        assert!(!two.iter().any(|i| i.label_crowded));
        // The same items, the same places.
        let mut again = vec![item(1, 0, 0), item(2, 60, 0)];
        arrange(&floor, &mut again, &sizes);
        assert_eq!(again, two);
        // A wall under the usual place, and a room name where the label would go next: both avoided.
        floor.walls.push(Wall {
            id: 90,
            x1: -200,
            y1: 30,
            x2: 300,
            y2: 30,
            kind: WallKind::Partition,
        });
        floor.rooms.push(Room {
            id: 91,
            name: "Hall".into(),
            x: 70,
            y: -8,
        });
        let mut walled = vec![item(1, 0, 0)];
        arrange(&floor, &mut walled, &sizes);
        let r = boxes(&walled)[0];
        assert!(!segment_hits(
            [r[0] - 5.0, r[1] - 5.0, r[2] + 5.0, r[3] + 5.0],
            -200.0,
            30.0,
            300.0,
            30.0
        ));
        let hall = label_box(
            [70.0, 0.0],
            "middle",
            crate::pdf::text_width("Hall", 25.0, crate::pdf::Style::Regular),
            25.0,
        );
        assert!(!overlaps(r, hall, 1.0));
        assert!(!walled[0].label_crowded);
        // Moved by hand onto the usual place of another: it stays, the other avoids it.
        floor.walls.clear();
        floor.rooms.clear();
        let mut hand = vec![item(1, 0, 0), item(2, 300, 0)];
        hand[1].label_moved = true;
        hand[1].label_anchor = "middle";
        hand[1].label_at = [-300.0 + 35.0, 27.0];
        let kept = hand[1].label_at;
        arrange(&floor, &mut hand, &sizes);
        assert_eq!(hand[1].label_at, kept);
        let b = boxes(&hand);
        assert!(!overlaps(b[0], b[1], 1.0));
        // Hemmed in on every side: it keeps its usual place and says so.
        let mut ring = vec![item(1, 0, 0)];
        for (k, (dx, dy)) in (-4..=4)
            .flat_map(|i| (-4..=4).map(move |j| (i, j)))
            .enumerate()
        {
            if (dx, dy) != (0, 0) {
                ring.push(item(100 + k as Id, dx * 40, dy * 40));
            }
        }
        arrange(&floor, &mut ring, &sizes);
        assert!(ring[0].label_crowded);
        assert_eq!(ring[0].label_at, item(1, 0, 0).label_at);
    }

    /// Room names (`arrange_rooms`, `docs/adr/0042-rangement-des-reperes.md`): a free place is kept; a name under a
    /// symbol goes to a free place on its side of the wall; hemmed in, it is covered less than on its point.
    #[test]
    fn room_names_step_aside_from_the_symbols_and_stay_in_their_room() {
        use crate::model::{Room, Wall, WallKind};
        let (mut doc, light, floor) = doc_with_light();
        let texts = crate::dossier::Texts::new();
        doc.floors[0].walls = [
            (0, 0, 600, 0),
            (600, 0, 600, 400),
            (600, 400, 0, 400),
            (0, 400, 0, 0),
        ]
        .iter()
        .enumerate()
        .map(|(i, &(x1, y1, x2, y2))| Wall {
            id: 900 + i as Id,
            x1,
            y1,
            x2,
            y2,
            kind: WallKind::Partition,
        })
        .collect();
        doc.floors[0].rooms = vec![Room {
            id: 950,
            name: "Buanderie".into(),
            x: 300,
            y: 340,
        }];
        let draw =
            |doc: &Document| scene(doc, &crate::labels::compute(doc), &doc.floors[0], &texts);
        assert_eq!(draw(&doc).rooms[0].at, [0, 0]);
        let place = |doc: &mut Document, x: i32, y: i32| {
            let what = Placed::Point { point: light };
            apply(
                doc,
                &Command::Place {
                    floor,
                    what,
                    x,
                    y,
                    angle: 0,
                },
            )
            .unwrap();
        };
        place(&mut doc, 300, 340);
        let s = draw(&doc);
        let r = &s.rooms[0];
        assert_ne!(r.at, [0, 0]);
        assert_eq!((r.x, r.y), (300, 340), "the recorded point does not move");
        assert_eq!(doc.floors[0].rooms[0].x, 300);
        let b = room_box(&r.name, r.x, r.y, r.at, &s.sizes);
        assert!(!overlaps(
            b,
            symbol_ink(&s.items[0], s.sizes.symbol),
            0.06 * s.sizes.room
        ));
        assert!(
            b[0] > 0.0 && b[1] > 0.0 && b[2] < 600.0 && b[3] < 400.0,
            "{b:?}"
        );
        assert_eq!(draw(&doc), s);
        // The room full of symbols: no place is free, the name takes the least covered one.
        let one = s.items[0].clone();
        let side = (s.sizes.symbol * 1.1) as i32;
        let grid: Vec<ItemView> = (-9..=9)
            .flat_map(|i| (-9..=9).map(move |j| (300 + i * side, 340 + j * side)))
            .map(|(x, y)| ItemView {
                x,
                y,
                ..one.clone()
            })
            .collect();
        let cover = |at: [i32; 2]| -> f32 {
            let r = room_box("Buanderie", 300, 340, at, &s.sizes);
            grid.iter()
                .map(|i| symbol_ink(i, s.sizes.symbol))
                .map(|b| {
                    (r[2].min(b[2]) - r[0].max(b[0])).max(0.0)
                        * (r[3].min(b[3]) - r[1].max(b[1])).max(0.0)
                })
                .sum()
        };
        let at = arrange_rooms(&doc.floors[0], &grid, &s.sizes)[0].at;
        assert!(cover(at) < cover([0, 0]), "{} {}", cover(at), cover([0, 0]));
    }

    /// On the demonstration, no room name is under a symbol, across a wall or on another name.
    #[test]
    fn the_demonstration_room_names_are_clear() {
        let doc = crate::file::read(include_str!("../../../ui/src/lib/demo/demo.unifil")).unwrap();
        let labels = crate::labels::compute(&doc);
        for f in &doc.floors {
            let s = scene(&doc, &labels, f, &crate::dossier::Texts::new());
            let tol = 0.06 * s.sizes.room;
            let b: Vec<Rect> = s
                .rooms
                .iter()
                .map(|r| room_box(&r.name, r.x, r.y, r.at, &s.sizes))
                .collect();
            for (k, r) in b.iter().enumerate() {
                let name = &s.rooms[k].name;
                println!("{name} {:?}", s.rooms[k].at);
                assert!(
                    !b[k + 1..].iter().any(|o| overlaps(*r, *o, tol)),
                    "{name} on a name"
                );
                for i in &s.items {
                    assert!(
                        !overlaps(*r, symbol_ink(i, s.sizes.symbol), tol),
                        "{name} under {}",
                        i.label
                    );
                }
            }
        }
    }

    /// The demonstration house has one staircase a level, inside its walls: on the ground floor a short flight,
    /// three winders and a long flight; upstairs one flight along the corridor.
    #[test]
    fn the_demonstration_stairs_stay_inside_their_walls() {
        let doc = crate::file::read(include_str!("../../../ui/src/lib/demo/demo.unifil")).unwrap();
        let shapes: Vec<Vec<StairShape>> = doc
            .floors
            .iter()
            .map(|f| f.stairs.iter().map(|s| s.shape).collect())
            .collect();
        assert_eq!(
            shapes,
            vec![vec![StairShape::Winder], vec![StairShape::Straight]]
        );
        let s = &doc.floors[0].stairs[0];
        assert!(
            s.length_cm < s.length2_cm,
            "the first flight is the short one"
        );
        let inside = |poly: &[[f32; 2]], p: [f32; 2]| {
            let mut i = false;
            for k in 0..poly.len() {
                let (a, b) = (poly[k], poly[(k + 1) % poly.len()]);
                if (a[1] > p[1]) != (b[1] > p[1])
                    && p[0] < a[0] + (p[1] - a[1]) * (b[0] - a[0]) / (b[1] - a[1])
                {
                    i = !i;
                }
            }
            i
        };
        for f in &doc.floors {
            for v in stair_views(f) {
                for w in &f.walls {
                    // Points of the wall, half a centimetre inside its faces: none may stand on the stairs.
                    let (dx, dy) = ((w.x2 - w.x1) as f32, (w.y2 - w.y1) as f32);
                    let len = dx.hypot(dy);
                    let (nx, ny) = (-dy / len, dx / len);
                    let half = w.kind.thickness_cm() as f32 / 2.0 - 0.5;
                    for i in 0..=len as i32 {
                        let t = i as f32 / len;
                        for o in [-half, 0.0, half] {
                            let p = [w.x1 as f32 + dx * t + nx * o, w.y1 as f32 + dy * t + ny * o];
                            assert!(
                                !inside(&v.outline, p),
                                "stair {} on wall {} at {p:?}",
                                v.id,
                                w.id
                            );
                        }
                    }
                }
            }
        }
    }

    /// On the demonstration project, no two labels touch any more, and few are left without a free place; moving one
    /// symbol moves only the labels around it.
    #[test]
    fn the_demonstration_plan_has_no_labels_on_one_another() {
        let mut doc =
            crate::file::read(include_str!("../../../ui/src/lib/demo/demo.unifil")).unwrap();
        let labels = crate::labels::compute(&doc);
        let texts = crate::dossier::Texts::new();
        for f in &doc.floors {
            let s = scene(&doc, &labels, f, &texts);
            let h = s.sizes.label;
            let b: Vec<Rect> = s
                .items
                .iter()
                .filter(|i| !i.label.is_empty())
                .map(|i| {
                    label_box(
                        [i.x as f32 + i.label_at[0], i.y as f32 + i.label_at[1]],
                        i.label_anchor,
                        crate::pdf::text_width(&i.label, h, crate::pdf::Style::Bold),
                        h,
                    )
                })
                .collect();
            for a in 0..b.len() {
                for c in a + 1..b.len() {
                    assert!(
                        !overlaps(b[a], b[c], 0.06 * h),
                        "{} touches {}",
                        s.items[a].label,
                        s.items[c].label
                    );
                }
            }
            assert!(s.items.iter().filter(|i| i.label_crowded).count() * 10 < s.items.len());
            assert_eq!(scene(&doc, &labels, f, &texts), s);
        }
        // Nudging a symbol in the middle of the list leaves the labels away from it where they were.
        let before = scene(&doc, &labels, &doc.floors[0], &texts);
        let middle = doc.floors[0].placements.len() / 2;
        doc.floors[0].placements[middle].x += 5;
        let after = scene(&doc, &labels, &doc.floors[0], &texts);
        let same = before
            .items
            .iter()
            .zip(&after.items)
            .filter(|(a, b)| a.label_at == b.label_at)
            .count();
        assert!(
            same + 5 >= before.items.len(),
            "{same} of {} kept",
            before.items.len()
        );
    }

    #[test]
    fn a_label_moves_by_hand_and_the_plan_writes_nothing_else_by_a_symbol() {
        let (mut doc, light, floor) = doc_with_light();
        apply(
            &mut doc,
            &Command::Place {
                floor,
                what: Placed::Point { point: light },
                x: 800,
                y: 500,
                angle: 0,
            },
        )
        .unwrap();
        apply(
            &mut doc,
            &Command::SetNote {
                point: light,
                note: "Hall".into(),
            },
        )
        .unwrap();
        let placement = doc.floors[0].placements[0].id;
        let texts = crate::dossier::Texts::new();
        let view =
            |doc: &Document| scene(doc, &crate::labels::compute(doc), &doc.floors[0], &texts);
        let before = view(&doc);
        assert!(!before.items[0].label_moved);
        // Moved: the label is centred where it was put, the note follows it.
        apply(
            &mut doc,
            &Command::MoveLabel {
                placement,
                at: Some([60, -40]),
            },
        )
        .unwrap();
        let s = view(&doc);
        let it = &s.items[0];
        assert!(it.label_moved);
        assert_eq!(it.label_anchor, "middle");
        assert_eq!(it.label_at[0], 60.0);
        // Too far, or on a symbol that does not exist: refused.
        for bad in [
            Command::MoveLabel {
                placement,
                at: Some([LABEL_REACH_CM + 1, 0]),
            },
            Command::MoveLabel {
                placement: 9_999,
                at: None,
            },
        ] {
            assert!(apply(&mut doc.clone(), &bad).is_err());
        }
        // Written in the file and read back; a file of format 23 cannot hold it.
        let text = crate::file::write(&doc);
        assert_eq!(
            crate::file::read(&text).unwrap().floors[0].placements[0].label,
            Some([60, -40])
        );
        let mut old: serde_json::Value = serde_json::from_str(&text).unwrap();
        old["format"] = 23.into();
        old["document"]["format"] = 23.into();
        assert_eq!(
            crate::file::read(&old.to_string()).unwrap_err(),
            CoreError::FileDamaged
        );
        let mut far: serde_json::Value = serde_json::from_str(&text).unwrap();
        far["document"]["floors"][0]["placements"][0]["label"] = serde_json::json!([0, 301]);
        assert_eq!(
            crate::file::read(&far.to_string()).unwrap_err(),
            CoreError::FileDamaged
        );
        // Back in its place.
        apply(
            &mut doc,
            &Command::MoveLabel {
                placement,
                at: None,
            },
        )
        .unwrap();
        assert_eq!(view(&doc).items[0].label_at, before.items[0].label_at);
        // The note stays on the point and on the diagram; the printed plan writes only the label.
        assert_eq!(doc.point(light).unwrap().note, "Hall");
        let pages = crate::layout::printed(&doc, &crate::labels::compute(&doc));
        let sheets = crate::dossier::sheets(&doc, &pages, &[], &texts);
        assert!(!sheets
            .last()
            .unwrap()
            .items
            .iter()
            .any(|i| matches!(i, crate::dossier::Item::Text { text, .. } if text == "Hall")));
        assert_eq!(view(&doc), before);
    }

    /// Usual height, height set by hand, worktop, and what has no height (`docs/adr/0053-vue-3d.md`).
    #[test]
    fn a_symbol_on_a_wall_has_a_usual_height_that_can_be_changed() {
        let (mut doc, light, floor) = doc_with_light();
        let circuit = doc.circuits[0].id;
        let put = |doc: &mut Document, kind: &str, x: i32| {
            apply(
                doc,
                &Command::AddPointOnPlan {
                    circuit,
                    kind: kind.into(),
                    floor,
                    x,
                    y: 1_000,
                    angle: 0,
                },
            )
            .unwrap();
            doc.floors[0].placements.last().unwrap().id
        };
        let socket = put(&mut doc, "socket", 1_000);
        let of = |doc: &Document, id: Id| {
            let f = &doc.floors[0];
            height(doc, f, f.placements.iter().find(|p| p.id == id).unwrap())
        };
        let usual = of(&doc, socket).unwrap();
        assert_eq!((usual.cm, usual.set), (usual.usual, false));
        let set = |height_cm| Command::SetHeight {
            placement: socket,
            height_cm,
        };
        apply(&mut doc, &set(Some(95))).unwrap();
        assert_eq!(of(&doc, socket).unwrap().cm, 95);
        // Kept when the symbol moves, and in the file; out of bounds, refused by the command and by the file.
        apply(
            &mut doc,
            &Command::MovePlacement {
                placement: socket,
                x: 1_100,
                y: 1_000,
                angle: 90,
            },
        )
        .unwrap();
        assert!(of(&doc, socket).unwrap().set);
        let text = crate::file::write(&doc);
        assert_eq!(crate::file::read(&text).unwrap(), doc);
        for bad in [-1, 251] {
            assert!(apply(&mut doc.clone(), &set(Some(bad))).is_err());
            let file = text.replace("\"height_cm\": 95", &format!("\"height_cm\": {bad}"));
            assert_ne!(file, text);
            assert_eq!(
                crate::file::read(&file).unwrap_err(),
                CoreError::FileDamaged
            );
        }
        apply(&mut doc, &set(None)).unwrap();
        assert_eq!(of(&doc, socket), Some(usual));
        // Against a kitchen unit, turned or not, an outlet is above the worktop.
        for angle in [0, 90] {
            let mut doc = doc.clone();
            apply(
                &mut doc,
                &Command::AddFurniture {
                    floor,
                    kind: "kitchen_unit".into(),
                    x: 1_100,
                    y: 1_020,
                    angle: 0,
                },
            )
            .unwrap();
            doc.floors[0].furniture[0].angle = angle;
            assert_eq!(of(&doc, socket).unwrap().cm, WORKTOP_CM);
        }
        // A light of the ceiling has no height to set.
        let placed = doc.floors[0]
            .placements
            .iter()
            .find(|p| p.what == Placed::Point { point: light })
            .map(|p| p.id);
        let lamp = placed.unwrap_or_else(|| put(&mut doc, "light", 2_000));
        assert_eq!(of(&doc, lamp), None);
        assert!(apply(
            &mut doc,
            &Command::SetHeight {
                placement: lamp,
                height_cm: Some(200)
            }
        )
        .is_err());
        // Every kind of the catalogue has a place, within what can be typed.
        for k in catalog::KINDS {
            assert!(HEIGHT_CM.contains(&stand_of(k.key).1), "{}", k.key);
        }
    }

    #[test]
    fn the_symbol_size_follows_the_project_and_what_hangs_on_a_wall_keeps_touching_it() {
        use crate::model::SymbolSize;
        let (mut doc, light, floor) = doc_with_light();
        let c = doc.circuits[0].id;
        apply(
            &mut doc,
            &Command::AddBranch {
                circuit: c,
                kind: "socket".into(),
            },
        )
        .unwrap();
        let socket = doc.circuits[0].points()[2].id;
        // The socket turned a quarter turn has its wall on its right; the light stands free.
        for (what, x, angle) in [
            (Placed::Point { point: socket }, 500, 90),
            (Placed::Point { point: light }, 800, 0),
        ] {
            apply(
                &mut doc,
                &Command::Place {
                    floor,
                    what,
                    x,
                    y: 524,
                    angle,
                },
            )
            .unwrap();
        }
        let at = |doc: &Document| {
            doc.floors[0]
                .placements
                .iter()
                .map(|p| (p.x, p.y))
                .collect::<Vec<_>>()
        };
        let labels = crate::labels::compute(&doc);
        let usual = scene(&doc, &labels, &doc.floors[0], &Default::default());
        assert_eq!(usual.symbol_cm, SYMBOL_CM);
        // Larger: the stem still ends on the wall, 6 cm further from it; the free light does not move.
        apply(
            &mut doc,
            &Command::SetSymbolSize {
                size: SymbolSize::Large,
            },
        )
        .unwrap();
        assert_eq!(at(&doc), vec![(494, 524), (800, 524)]);
        let s = scene(&doc, &labels, &doc.floors[0], &Default::default());
        assert_eq!(s.symbol_cm, 80);
        assert_eq!(s.items[0].mount.map(|m| m.offset_cm), Some(23));
        assert_eq!(s.kind_mounts["socket"].offset_cm, 23);
        assert!(
            s.bounds.w > usual.bounds.w,
            "the frame holds the larger symbols"
        );
        // Smaller, then back to the usual size: back where it was.
        apply(
            &mut doc,
            &Command::SetSymbolSize {
                size: SymbolSize::Small,
            },
        )
        .unwrap();
        assert_eq!(at(&doc), vec![(504, 524), (800, 524)]);
        assert_eq!(
            scene(&doc, &labels, &doc.floors[0], &Default::default()).symbol_cm,
            45
        );
        apply(
            &mut doc,
            &Command::SetSymbolSize {
                size: SymbolSize::Normal,
            },
        )
        .unwrap();
        assert_eq!(at(&doc), vec![(500, 524), (800, 524)]);
        assert_eq!(
            scene(&doc, &labels, &doc.floors[0], &Default::default()),
            usual
        );
        // The size is written only when it is not the usual one, and read back.
        assert!(!crate::file::write(&doc).contains("symbol_size"));
        apply(
            &mut doc,
            &Command::SetSymbolSize {
                size: SymbolSize::Large,
            },
        )
        .unwrap();
        let text = crate::file::write(&doc);
        assert_eq!(
            crate::file::read(&text).unwrap().meta.symbol_size,
            SymbolSize::Large
        );
        // A file of format 22 opens at the usual size; it cannot hold another one, nor can any file hold a fourth.
        let mut old: serde_json::Value = serde_json::from_str(&text).unwrap();
        old["format"] = 22.into();
        old["document"]["format"] = 22.into();
        assert_eq!(
            crate::file::read(&old.to_string()).unwrap_err(),
            CoreError::FileDamaged
        );
        old["document"]["meta"]
            .as_object_mut()
            .unwrap()
            .remove("symbol_size");
        let back = crate::file::read(&old.to_string()).unwrap();
        assert_eq!(back.meta.symbol_size, SymbolSize::Normal);
        assert_eq!(
            crate::file::read(&text.replacen("\"large\"", "\"huge\"", 1)).unwrap_err(),
            CoreError::FileDamaged
        );
    }

    #[test]
    fn what_hangs_on_a_wall_says_so_and_keeps_its_angle() {
        let (mut doc, light, floor) = doc_with_light();
        let c = doc.circuits[0].id;
        apply(
            &mut doc,
            &Command::AddBranch {
                circuit: c,
                kind: "socket".into(),
            },
        )
        .unwrap();
        let socket = doc.circuits[0].points()[2].id;
        assert_eq!(mount(&doc, Placed::Point { point: light }), None);
        assert_eq!(
            mount(&doc, Placed::Point { point: socket }),
            Some(Mount {
                turn: 0,
                offset_cm: 17
            })
        );
        assert!(mount(
            &doc,
            Placed::Point {
                point: switch(&doc)
            }
        )
        .is_some());
        apply(
            &mut doc,
            &Command::Place {
                floor,
                what: Placed::Point { point: socket },
                x: 500,
                y: 524,
                angle: 90,
            },
        )
        .unwrap();
        let placement = doc.floors[0].placements[0].id;
        let labels = crate::labels::compute(&doc);
        let s = scene(&doc, &labels, &doc.floors[0], &Default::default());
        assert_eq!(
            (s.items[0].angle, s.items[0].mount),
            (
                90,
                Some(Mount {
                    turn: 0,
                    offset_cm: 17
                })
            )
        );
        // Turned a quarter turn, its wall side is on the right: the label is written on its left.
        let (place, anchor) = label_place(s.items[0].mount, 90);
        assert_eq!(
            (place.map(|v| (v * 10.0).round() as i32), anchor),
            ([-6, 0], "end")
        );
        let it = &s.items[0];
        assert!((it.label_at[0] - (it.at[0] - 0.6 * s.sizes.symbol)).abs() < 0.01);
        assert_eq!(it.label_anchor, "end");
        assert_eq!(label_place(None, 0), ([0.45, 0.4], "start"));
        // The board, the switch and the socket hang on a wall; the ceiling light does not.
        assert!(s
            .to_place
            .iter()
            .all(|t| t.mount.is_some() == (t.what != Placed::Point { point: light })));
        apply(
            &mut doc,
            &Command::MovePlacement {
                placement,
                x: 600,
                y: 524,
                angle: 180,
            },
        )
        .unwrap();
        assert_eq!(doc.floors[0].placements[0].angle, 180);
        assert_eq!(
            apply(
                &mut doc,
                &Command::MovePlacement {
                    placement,
                    x: 600,
                    y: 524,
                    angle: 360
                }
            )
            .unwrap_err(),
            CoreError::InvalidValue
        );
        // A command written before the angle existed still reads: the symbol is upright.
        let old: Command =
            serde_json::from_str(r#"{"type":"move_placement","placement":1,"x":1,"y":2}"#).unwrap();
        assert_eq!(
            old,
            Command::MovePlacement {
                placement: 1,
                x: 1,
                y: 2,
                angle: 0
            }
        );
    }

    #[test]
    fn an_empty_plan_shows_a_default_area() {
        let doc = Document::new();
        assert_eq!(
            bounds(&doc.floors[0]),
            Bounds {
                x: 4400,
                y: 4600,
                w: 1200,
                h: 800
            }
        );
        assert!(valid(&doc));
    }
}
