//! Outlets behind a wardrobe and switches behind an open door (`docs/adr/0053-vue-3d.md`): advice of Unifil on where
//! things are, shown on the plan and in the 3D view. No article of the RGIE asks for it: it is neither a finding of
//! `rules.rs` nor printed. In doubt (a symbol away from any wall, a wardrobe off the wall), nothing is said.

use serde::Serialize;

use crate::catalog;
use crate::model::{Document, Floor, Furniture, Opening, OpeningKind, Placed, Placement, Wall};
use crate::plan::{self, Fixing, Mount};

/// Where a symbol touches its wall, in centimetres, and which way that face of the wall looks.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Face {
    pub x: f32,
    pub y: f32,
    pub nx: f32,
    pub ny: f32,
}

#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum HiddenBy {
    Wardrobe,
    Door,
}

/// What hides a symbol, and whether the user said it is on purpose (`Placement::hidden_ok`).
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Hidden {
    pub by: HiddenBy,
    pub accepted: bool,
}

/// Height of a wardrobe and of a door, as the 3D view draws them.
const WARDROBE_CM: i32 = 200;
const DOOR_CM: i32 = 210;
/// A wardrobe further than this from the wall leaves room to reach behind it.
const GAP_CM: i32 = 15;

/// The face of the wall a symbol hangs on. The document does not keep the wall: it is found by its distance and its
/// direction. `None` away from any wall, and for what hangs from the ceiling.
pub fn face(floor: &Floor, p: &Placement, stand: Fixing, mount: Option<Mount>) -> Option<Face> {
    if stand == Fixing::Ceiling {
        return None;
    }
    let reach = mount.map_or(90.0, |m| m.offset_cm as f32 + 25.0);
    let mut best: Option<(f32, Face)> = None;
    for w in &floor.walls {
        let (dx, dy) = ((w.x2 - w.x1) as f32, (w.y2 - w.y1) as f32);
        let len = dx.hypot(dy);
        if len < 1.0 {
            continue;
        }
        let (ux, uy) = (dx / len, dy / len);
        let (px, py) = ((p.x - w.x1) as f32, (p.y - w.y1) as f32);
        let (along, across) = (px * ux + py * uy, py * ux - px * uy);
        let (side, half) = (
            if across < 0.0 { -1.0 } else { 1.0 },
            w.kind.thickness_cm() as f32 / 2.0,
        );
        let beyond = (-along - half).max(along - len - half);
        let gap = (across.abs() - half).max(0.0);
        if beyond > 1.0 || gap > reach {
            continue;
        }
        // Near a corner two walls are within reach: the right one is parallel to the symbol, at its usual distance.
        let cost = mount.map_or(gap, |m| {
            let turn =
                (p.angle as f32 - m.turn as f32 - uy.atan2(ux).to_degrees()).rem_euclid(180.0);
            (gap - m.offset_cm as f32).abs() + turn.min(180.0 - turn) * 2.0
        });
        if best.is_none_or(|(c, _)| cost < c) {
            let (nx, ny) = (-uy * side, ux * side);
            best = Some((
                cost,
                Face {
                    x: w.x1 as f32 + ux * along + nx * half,
                    y: w.y1 as f32 + uy * along + ny * half,
                    nx,
                    ny,
                },
            ));
        }
    }
    best.map(|(_, f)| f)
}

/// What hides the symbol `p`, whose wall face is `face`.
pub fn hidden(doc: &Document, floor: &Floor, p: &Placement, face: Option<Face>) -> Option<Hidden> {
    let face = face?;
    let cm = plan::height(doc, floor, p)?.cm;
    let kind = match p.what {
        Placed::Board { .. } => return None,
        Placed::Intermediate { .. } | Placed::Button { .. } => "control_switch",
        Placed::Point { point } => doc.point(point)?.kind.as_str(),
    };
    let outlet = matches!(kind, "socket" | "data_socket" | "tv_socket");
    let control = kind == "doorbell_button" || catalog::kind(kind).is_some_and(|k| k.switch);
    let by = if outlet
        && cm < WARDROBE_CM
        && floor
            .furniture
            .iter()
            .any(|m| m.kind == "wardrobe" && covers(m, face))
    {
        HiddenBy::Wardrobe
    } else if control && cm < DOOR_CM && floor.openings.iter().any(|o| swings_over(floor, o, face))
    {
        HiddenBy::Door
    } else {
        return None;
    };
    Some(Hidden {
        by,
        accepted: p.hidden_ok,
    })
}

/// Going straight out of the wall from `face`, the wardrobe is met at once.
fn covers(m: &Furniture, face: Face) -> bool {
    let (sin, cos) = (m.angle as f32).to_radians().sin_cos();
    (0..=GAP_CM).any(|d| {
        let dx = face.x + face.nx * d as f32 - m.x as f32;
        let dy = face.y + face.ny * d as f32 - m.y as f32;
        (dx * cos + dy * sin).abs() <= m.width_cm as f32 / 2.0
            && (dy * cos - dx * sin).abs() <= m.depth_cm as f32 / 2.0
    })
}

/// Whether a leaf of the door, opened as far as the walls let it, comes in front of `face`: on the wall of the door
/// past its hinges, or on the wall that makes a corner there.
fn swings_over(floor: &Floor, o: &Opening, face: Face) -> bool {
    let Some(w) = floor.walls.iter().find(|w| w.id == o.wall) else {
        return false;
    };
    plan::hinges(w, o).into_iter().any(|h| {
        let (rx, ry) = (face.x - h.x, face.y - h.y);
        // `along` grows towards the doorway, `out` towards the room the door opens into.
        let (along, out) = (rx * h.ux + ry * h.uy, rx * h.nx + ry * h.ny);
        let same_wall = face.nx * h.nx + face.ny * h.ny > 0.9 && out.abs() <= 1.0;
        let corner = face.nx * h.ux + face.ny * h.uy > 0.5 && out > 0.0;
        along <= 1.0
            && rx.hypot(ry) <= h.leaf
            && (same_wall || corner)
            && !floor.walls.iter().any(|w| {
                crosses(
                    w,
                    (h.x + h.nx, h.y + h.ny),
                    (face.x + face.nx, face.y + face.ny),
                )
            })
    })
}

/// Whether the axis of a wall cuts the segment from `a` to `b`.
fn crosses(w: &Wall, a: (f32, f32), b: (f32, f32)) -> bool {
    let (c, d) = ((w.x1 as f32, w.y1 as f32), (w.x2 as f32, w.y2 as f32));
    let side = |p: (f32, f32), q: (f32, f32), r: (f32, f32)| {
        (q.0 - p.0) * (r.1 - p.1) - (q.1 - p.1) * (r.0 - p.0)
    };
    side(a, b, c) * side(a, b, d) < 0.0 && side(c, d, a) * side(c, d, b) < 0.0
}

/// A hinged leaf: its hinge on the face of the wall, the direction of the doorway from there, the way it opens.
pub struct Hinge {
    pub x: f32,
    pub y: f32,
    pub ux: f32,
    pub uy: f32,
    pub nx: f32,
    pub ny: f32,
    pub leaf: f32,
}

/// Only these have leaves that turn: a sliding door stays in its wall, a garage door goes up.
pub fn is_hinged(kind: OpeningKind) -> bool {
    matches!(kind, OpeningKind::Door | OpeningKind::DoubleDoor)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::{apply, Command, CoreError};
    use crate::model::{Id, WallKind};

    /// A room of 4 m by 3 m, walls on their axis, with one symbol of `kind`.
    fn room(kind: &str, x: i32, y: i32, angle: u16) -> (Document, Id) {
        let mut doc = Document::new();
        let differential = doc.differentials[1].id;
        apply(&mut doc, &Command::AddCircuit { differential }).unwrap();
        doc.next_id = 100_000;
        let floor = doc.floors[0].id;
        for (i, (x1, y1, x2, y2)) in [
            (1_000, 1_000, 1_400, 1_000),
            (1_400, 1_000, 1_400, 1_300),
            (1_400, 1_300, 1_000, 1_300),
            (1_000, 1_300, 1_000, 1_000),
        ]
        .into_iter()
        .enumerate()
        {
            doc.floors[0].walls.push(Wall {
                id: 90_000 + i as Id,
                x1,
                y1,
                x2,
                y2,
                kind: WallKind::Partition,
            });
        }
        let circuit = doc.circuits[0].id;
        apply(
            &mut doc,
            &Command::AddPointOnPlan {
                circuit,
                kind: kind.into(),
                floor,
                x,
                y,
                angle,
            },
        )
        .unwrap();
        let id = doc.floors[0].placements.last().unwrap().id;
        (doc, id)
    }

    fn by(doc: &Document, id: Id) -> Option<HiddenBy> {
        seen(doc, id).map(|h| h.by)
    }

    fn seen(doc: &Document, id: Id) -> Option<Hidden> {
        let f = &doc.floors[0];
        let p = f.placements.iter().find(|p| p.id == id).unwrap();
        let at = face(f, p, plan::stand(doc, p.what).0, plan::mount(doc, p.what));
        hidden(doc, f, p, at)
    }

    fn furniture(doc: &mut Document, kind: &str, x: i32, y: i32) {
        doc.floors[0].furniture = vec![Furniture {
            id: 95_000,
            kind: kind.into(),
            x,
            y,
            width_cm: 120,
            depth_cm: 60,
            angle: 0,
            height_cm: None,
        }];
    }

    fn door(doc: &mut Document, kind: OpeningKind, wall: usize, at: i32, flip: u8) {
        doc.floors[0].openings = vec![Opening {
            id: 96_000,
            wall: doc.floors[0].walls[wall].id,
            kind,
            at,
            width_cm: 80,
            flip,
        }];
    }

    #[test]
    fn an_outlet_behind_a_wardrobe_is_told() {
        let (mut doc, id) = room("socket", 1_200, 1_025, 0);
        assert_eq!(by(&doc, id), None);
        furniture(&mut doc, "wardrobe", 1_200, 1_036);
        assert_eq!(by(&doc, id), Some(HiddenBy::Wardrobe));
        // Beside it, off the wall, behind something else, across the wall: nothing.
        furniture(&mut doc, "wardrobe", 1_290, 1_036);
        assert_eq!(by(&doc, id), None);
        furniture(&mut doc, "wardrobe", 1_200, 1_080);
        assert_eq!(by(&doc, id), None);
        furniture(&mut doc, "wardrobe", 1_200, 964);
        assert_eq!(by(&doc, id), None);
        for other in ["bed_double", "sofa", "kitchen_unit"] {
            furniture(&mut doc, other, 1_200, 1_036);
            assert_eq!(by(&doc, id), None, "{other}");
        }
        // Above the wardrobe it can be reached.
        furniture(&mut doc, "wardrobe", 1_200, 1_036);
        let set = |cm| Command::SetHeight {
            placement: id,
            height_cm: Some(cm),
        };
        apply(&mut doc, &set(210)).unwrap();
        assert_eq!(by(&doc, id), None);
        // Away from any wall, its place says nothing.
        let (mut doc, id) = room("socket", 1_200, 1_150, 0);
        furniture(&mut doc, "wardrobe", 1_200, 1_150);
        assert_eq!(by(&doc, id), None);
    }

    #[test]
    fn a_switch_behind_an_open_door_is_told() {
        // On the wall of the door, 40 cm past the hinges (door from 1200 to 1280, opening into the room).
        let (mut doc, id) = room("control_switch", 1_160, 1_036, 0);
        door(&mut doc, OpeningKind::Door, 0, 200, 0);
        assert_eq!(by(&doc, id), Some(HiddenBy::Door));
        door(&mut doc, OpeningKind::DoubleDoor, 0, 170, 0);
        assert_eq!(by(&doc, id), Some(HiddenBy::Door));
        // Hinges on the other edge, opening on the other side, or a door that does not turn: nothing.
        for (kind, flip) in [
            (OpeningKind::Door, 1),
            (OpeningKind::Door, 2),
            (OpeningKind::SlidingDoor, 0),
            (OpeningKind::Garage, 0),
        ] {
            door(&mut doc, kind, 0, 200, flip);
            assert_eq!(by(&doc, id), None, "{kind:?} {flip}");
        }
        // Too far for the leaf.
        door(&mut doc, OpeningKind::Door, 0, 270, 0);
        assert_eq!(by(&doc, id), None);
        // An outlet there is not a switch.
        let (mut doc, id) = room("socket", 1_160, 1_025, 0);
        door(&mut doc, OpeningKind::Door, 0, 200, 0);
        assert_eq!(by(&doc, id), None);
    }

    #[test]
    fn a_switch_on_the_corner_wall_is_behind_the_door_too() {
        // On the left wall, 50 cm from the corner; the door hangs 10 cm from that corner.
        let (mut doc, id) = room("control_switch", 1_036, 1_050, 270);
        door(&mut doc, OpeningKind::Door, 0, 15, 0);
        assert_eq!(by(&doc, id), Some(HiddenBy::Door));
        door(&mut doc, OpeningKind::Door, 0, 15, 1);
        assert_eq!(by(&doc, id), None);
        // Further along that wall than the leaf is wide.
        let (mut doc, id) = room("control_switch", 1_036, 1_150, 270);
        door(&mut doc, OpeningKind::Door, 0, 15, 0);
        assert_eq!(by(&doc, id), None);
    }

    #[test]
    fn it_can_be_on_purpose_until_the_symbol_moves() {
        let (mut doc, id) = room("socket", 1_200, 1_025, 0);
        let accept = |ok| Command::AcceptHidden { placement: id, ok };
        // Nothing to accept yet.
        assert_eq!(
            apply(&mut doc, &accept(true)).unwrap_err(),
            CoreError::InvalidValue
        );
        furniture(&mut doc, "wardrobe", 1_200, 1_036);
        let findings = crate::rules::check(&doc);
        apply(&mut doc, &accept(true)).unwrap();
        assert!(seen(&doc, id).unwrap().accepted);
        assert_eq!(crate::rules::check(&doc), findings);
        let text = crate::file::write(&doc);
        assert_eq!(crate::file::read(&text).unwrap(), doc);
        // An older format never carried it.
        let old = text.replacen(
            &format!("\"format\": {}", crate::model::FORMAT_VERSION),
            "\"format\": 29",
            1,
        );
        assert_ne!(old, text);
        assert_eq!(crate::file::read(&old).unwrap_err(), CoreError::FileDamaged);
        let to = |x| Command::MovePlacement {
            placement: id,
            x,
            y: 1_025,
            angle: 0,
        };
        apply(&mut doc, &to(1_200)).unwrap();
        assert!(seen(&doc, id).unwrap().accepted, "it did not move");
        apply(&mut doc, &to(1_210)).unwrap();
        assert!(!seen(&doc, id).unwrap().accepted);
        apply(&mut doc, &accept(true)).unwrap();
        apply(&mut doc, &accept(false)).unwrap();
        assert!(!seen(&doc, id).unwrap().accepted);
    }

    #[test]
    fn a_symbol_touches_the_face_of_its_wall_on_its_own_side() {
        for (kind, half) in [(WallKind::Partition, 5), (WallKind::Exterior, 10)] {
            for side in [1, -1] {
                let angle = if side == 1 { 0 } else { 180 };
                let (mut doc, id) = room("socket", 1_200, 1_000 + side * (half + 17), angle);
                doc.floors[0].walls[0].kind = kind;
                let f = &doc.floors[0];
                let p = f.placements.iter().find(|p| p.id == id).unwrap();
                let at = face(f, p, Fixing::Wall, plan::mount(&doc, p.what)).unwrap();
                assert_eq!((at.x, at.y), (1_200.0, (1_000 + side * half) as f32));
                assert_eq!(at.ny, side as f32);
            }
        }
    }

    /// Moved from the 3D view (`house.ts`), which now reads it from here.
    #[test]
    fn the_wall_of_a_symbol_is_the_one_it_is_turned_to() {
        // In a corner, two walls are within reach.
        for (x, y, angle, nx, ny) in [(1_036, 1_036, 0, 0.0, 1.0), (1_036, 1_036, 270, 1.0, 0.0)] {
            let (doc, id) = room("control_switch", x, y, angle);
            let f = &doc.floors[0];
            let p = f.placements.iter().find(|p| p.id == id).unwrap();
            let at = face(f, p, Fixing::Wall, plan::mount(&doc, p.what)).unwrap();
            assert!(
                (at.nx - nx).abs() < 0.01 && (at.ny - ny).abs() < 0.01,
                "{at:?}"
            );
            assert_eq!(face(f, p, Fixing::Ceiling, None), None);
        }
    }
}
