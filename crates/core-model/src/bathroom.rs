//! The location containing a bath or a shower (RGIE 7.1), worked out from the plan of position
//! (`docs/adr/0044-salle-de-bain-deduite-du-plan.md`). Nothing is stored: the location and its volumes follow the
//! `bathtub` and `shower` furniture, the walls and the symbols of the same level, seen from above. The height is not
//! in the plan, so a symbol above the furniture counts as in volume 1.

use serde::Serialize;

use crate::model::*;
use crate::plan::Stroke;

/// 7.1.1.1: the location reaches 4 m from the fixed water outlets, stopped by fixed walls.
pub const REACH_CM: f32 = 400.0;
/// 7.1.3.2: volumes 0 and 1 of a shower, 1.20 m around its water outlet (the plan only knows the tray's centre).
pub const SHOWER_RADIUS_CM: f32 = 120.0;
/// 7.1.3.2: volume 2 of a bath, a band of 0.60 m around volume 1. There is none for a shower.
pub const TUB_BAND_CM: f32 = 60.0;

/// Where a symbol stands, the most exposed first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Zone {
    /// Volume 0 or 1: they differ by height only, which the plan does not know.
    Volume01,
    Volume2,
    /// In the location, outside the volumes.
    Location,
}

/// One volume drawn on the plan screen, never printed: its zone (1 for volumes 0 and 1, 2 for volume 2), its
/// outline cut at the walls, and where its number goes.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct VolumeView {
    pub zone: u8,
    pub outline: Stroke,
    pub label: [f32; 2],
}

fn is_tub(f: &Furniture) -> bool {
    f.kind == "bathtub"
}

fn fixtures(floor: &Floor) -> impl Iterator<Item = &Furniture> {
    floor
        .furniture
        .iter()
        .filter(|f| f.kind == "bathtub" || f.kind == "shower")
}

/// Whether the level has a bath or a shower.
pub fn has_fixture(floor: &Floor) -> bool {
    fixtures(floor).next().is_some()
}

fn half(f: &Furniture) -> (f32, f32) {
    (f.width_cm as f32 / 2.0, f.depth_cm as f32 / 2.0)
}

fn trig(f: &Furniture) -> (f32, f32) {
    (f.angle as f32).to_radians().sin_cos()
}

/// From the plan to the furniture's own axes (the inverse of `plan::placed_at`).
fn to_local(f: &Furniture, [x, y]: [f32; 2]) -> [f32; 2] {
    let (sin, cos) = trig(f);
    let (dx, dy) = (x - f.x as f32, y - f.y as f32);
    [dx * cos + dy * sin, -dx * sin + dy * cos]
}

fn to_plan(f: &Furniture, [lx, ly]: [f32; 2]) -> [f32; 2] {
    let (sin, cos) = trig(f);
    [
        f.x as f32 + lx * cos - ly * sin,
        f.y as f32 + lx * sin + ly * cos,
    ]
}

/// The point of the furniture's outline (or inside it) nearest to `p`.
fn nearest(f: &Furniture, p: [f32; 2]) -> [f32; 2] {
    let (hw, hd) = half(f);
    let [lx, ly] = to_local(f, p);
    to_plan(f, [lx.clamp(-hw, hw), ly.clamp(-hd, hd)])
}

fn dist(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn cross(o: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
}

/// Where along `a`→`b` (0 to 1) the segment first crosses the wall `w`, if it does. Touching an end is not crossing.
fn crossing(a: [f32; 2], b: [f32; 2], w: &Wall) -> Option<f32> {
    let (c, d) = ([w.x1 as f32, w.y1 as f32], [w.x2 as f32, w.y2 as f32]);
    let (d1, d2) = (cross(c, d, a), cross(c, d, b));
    let (d3, d4) = (cross(a, b, c), cross(a, b, d));
    if d1 * d2 < 0.0 && d3 * d4 < 0.0 {
        Some(d1 / (d1 - d2))
    } else {
        None
    }
}

/// Whether a wall drawn on the level stands between `a` and `b`.
fn walled(floor: &Floor, a: [f32; 2], b: [f32; 2]) -> bool {
    floor.walls.iter().any(|w| crossing(a, b, w).is_some())
}

/// `b` pulled back to the first wall met on the way from `a`.
fn clip(floor: &Floor, a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    let t = floor
        .walls
        .iter()
        .filter_map(|w| crossing(a, b, w))
        .fold(1.0_f32, f32::min);
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

fn zone_of(floor: &Floor, f: &Furniture, p: [f32; 2]) -> Option<Zone> {
    let near = nearest(f, p);
    let gap = dist(p, near);
    if gap > REACH_CM || walled(floor, p, near) {
        return None;
    }
    let centre = [f.x as f32, f.y as f32];
    if is_tub(f) {
        Some(if gap == 0.0 {
            Zone::Volume01
        } else if gap <= TUB_BAND_CM {
            Zone::Volume2
        } else {
            Zone::Location
        })
    } else if gap == 0.0 || (dist(p, centre) <= SHOWER_RADIUS_CM && !walled(floor, p, centre)) {
        Some(Zone::Volume01)
    } else {
        Some(Zone::Location)
    }
}

/// Where a symbol centred at (`x`, `y`) stands with respect to every bath and shower of its level, the most exposed
/// zone first; `None` outside any location.
pub fn zone(floor: &Floor, x: i32, y: i32) -> Option<Zone> {
    let p = [x as f32, y as f32];
    fixtures(floor).filter_map(|f| zone_of(floor, f, p)).min()
}

fn rounded_band(f: &Furniture) -> Vec<[f32; 2]> {
    let (hw, hd) = half(f);
    let r = TUB_BAND_CM;
    let mut out = Vec::new();
    // Corners in order, each an arc of a quarter turn, clockwise on screen (y down).
    for (cx, cy, from) in [
        (hw, -hd, -90.0_f32),
        (hw, hd, 0.0),
        (-hw, hd, 90.0),
        (-hw, -hd, 180.0),
    ] {
        for i in 0..=6 {
            let a = (from + i as f32 * 15.0).to_radians();
            out.push([cx + r * a.cos(), cy + r * a.sin()]);
        }
    }
    out
}

/// The volumes of every bath and shower of the level, for the plan screen.
pub fn volume_views(floor: &Floor) -> Vec<VolumeView> {
    let mut out = Vec::new();
    for f in fixtures(floor) {
        let centre = [f.x as f32, f.y as f32];
        let (hw, hd) = half(f);
        if is_tub(f) {
            let band = rounded_band(f)
                .into_iter()
                .map(|p| clip(floor, centre, to_plan(f, p)))
                .collect();
            out.push(VolumeView {
                zone: 2,
                outline: band,
                label: to_plan(f, [0.0, hd + TUB_BAND_CM / 2.0]),
            });
            let inside = [[-hw, -hd], [hw, -hd], [hw, hd], [-hw, hd]]
                .into_iter()
                .map(|p| to_plan(f, p))
                .collect();
            out.push(VolumeView {
                zone: 1,
                outline: inside,
                label: centre,
            });
        } else {
            let circle = (0..48)
                .map(|i| {
                    let a = (i as f32 * 7.5).to_radians();
                    let p = [
                        centre[0] + SHOWER_RADIUS_CM * a.cos(),
                        centre[1] + SHOWER_RADIUS_CM * a.sin(),
                    ];
                    clip(floor, centre, p)
                })
                .collect();
            out.push(VolumeView {
                zone: 1,
                outline: circle,
                label: centre,
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn floor(kind: &str, angle: u16) -> Floor {
        let mut f = Floor::new(1);
        let (w, d) = if kind == "bathtub" {
            (170, 75)
        } else {
            (90, 90)
        };
        f.furniture.push(Furniture {
            id: 2,
            kind: kind.into(),
            x: 0,
            y: 0,
            width_cm: w,
            depth_cm: d,
            angle,
            height_cm: None,
        });
        f
    }

    #[test]
    fn a_bath_has_its_inside_a_band_of_60_cm_and_a_location_of_4_m() {
        let f = floor("bathtub", 0);
        assert_eq!(zone(&f, 50, 10), Some(Zone::Volume01));
        assert_eq!(zone(&f, 85 + 59, 0), Some(Zone::Volume2));
        assert_eq!(zone(&f, 85 + 61, 0), Some(Zone::Location));
        assert_eq!(zone(&f, 85 + 400, 0), Some(Zone::Location));
        assert_eq!(zone(&f, 85 + 401, 0), None);
        // Turned a quarter: the long side now runs along y.
        let f = floor("bathtub", 90);
        assert_eq!(zone(&f, 0, 80), Some(Zone::Volume01));
        assert_eq!(zone(&f, 80, 0), Some(Zone::Volume2));
    }

    #[test]
    fn a_shower_has_1_20_m_around_its_centre_and_no_volume_2() {
        let f = floor("shower", 0);
        assert_eq!(zone(&f, 119, 0), Some(Zone::Volume01));
        assert_eq!(zone(&f, 125, 0), Some(Zone::Location));
    }

    #[test]
    fn a_wall_between_stops_the_location_and_cuts_the_drawn_volume() {
        let mut f = floor("shower", 0);
        assert_eq!(zone(&f, 200, 0), Some(Zone::Location));
        f.walls.push(Wall {
            id: 3,
            x1: 100,
            y1: -300,
            x2: 100,
            y2: 300,
            kind: WallKind::default(),
        });
        assert_eq!(zone(&f, 200, 0), None);
        assert_eq!(zone(&f, 90, 0), Some(Zone::Volume01));
        let v = volume_views(&f);
        assert!(v[0].outline.iter().all(|p| p[0] <= 100.01));
        assert_eq!(zone(&Floor::new(4), 0, 0), None);
    }
}
