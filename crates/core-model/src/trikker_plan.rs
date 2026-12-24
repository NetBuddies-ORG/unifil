//! The position plan of a Trikker file (`Grondplan`), read into the levels of the new project
//! (`docs/adr/0030-import-trikker.md`, lot 2). Every piece goes through a command, like the single-line diagram:
//! what a command refuses is left out and reported, never forced in.
//!
//! What the file gives, as seen on 13 December 2026: one `GrondplanPage` per level; walls (`Muur`), windows
//! (`Raam`), doors (`Deur`), a garage door (`Garagepoort`) and stairs (`Trap`) by their two ends; coloured zones
//! (`Vlak`) and pictures of furniture (`Figuur`) by their centre; one `GrondplanNode` per symbol, naming the node
//! of the installation it shows, with its position and its rotation. Lengths are in millimetres, angles of the
//! pieces in degrees, rotations of the symbols in radians.

use std::collections::BTreeMap;

use crate::command::Command;
use crate::model::*;
use crate::plan;
use crate::trikker_read::{line, About, El, Im};

/// A point of the file in centimetres of the plan.
type Pt = (f64, f64);

/// How far an end of a door or a window may sit from the axis of its wall, in centimetres.
const ON_WALL_CM: f64 = 8.0;
/// How far from a wall the two sides are tried to tell an outside wall from a partition.
const SIDE_CM: f64 = 40.0;

/// Reads the plan of `g` into the project of `im`. `nodes` is the `RootNodes` of the file: the nodes its symbols name.
pub(crate) fn read(im: &mut Im, g: &El, nodes: &El) {
    let pages: Vec<&El> = g
        .child("Pages")
        .map(|p| {
            p.kids
                .iter()
                .filter(|k| k.name == "GrondplanPage")
                .collect()
        })
        .unwrap_or_default();
    if pages.is_empty() {
        return;
    }
    // Names and texts of the file's nodes, by id.
    let mut tags: BTreeMap<String, (String, String)> = BTreeMap::new();
    index(nodes, &mut tags);
    let shift = shift(&pages);
    let mut r = Reader { im, shift, tags };
    r.im.note("plan", About::Nothing);
    let mut previous: Option<Id> = None;
    for (k, page) in pages.iter().enumerate() {
        let floor = match previous {
            None => r.im.doc.floors[0].id,
            Some(after) => {
                // The file names no level: "+1", "+2"…, to rename.
                if !r.im.run(Command::AddFloor {
                    name: format!("+{k}"),
                    after: Some(after),
                    walls_from: None,
                }) {
                    r.im.note("plan_floors", About::Nothing);
                    break;
                }
                r.im.note("floor_name", About::Nothing);
                match r.im.doc.floors.iter().position(|f| f.id == after) {
                    Some(at) => r.im.doc.floors[at + 1].id,
                    None => break,
                }
            }
        };
        previous = Some(floor);
        r.page(floor, page);
    }
}

/// Every node under `el` with an id: its element name and, for a note, its text.
fn index(el: &El, out: &mut BTreeMap<String, (String, String)>) {
    for k in &el.kids {
        if let Some(id) = k.attr("Id") {
            out.insert(
                id.to_string(),
                (k.name.clone(), k.attr("Tekst").unwrap_or("").to_string()),
            );
        }
        index(k, out);
    }
}

/// What to add to every point of the file, in centimetres, so that the whole plan lies on the positive side.
fn shift(pages: &[&El]) -> Pt {
    let mut min = (f64::INFINITY, f64::INFINITY);
    let mut each = |el: &El| {
        if let (Some(x), Some(y)) = (coord(el.attr("X")), coord(el.attr("Y"))) {
            min = (min.0.min(x), min.1.min(y));
        }
    };
    fn walk(el: &El, f: &mut dyn FnMut(&El)) {
        f(el);
        for k in &el.kids {
            walk(k, f);
        }
    }
    for p in pages {
        walk(p, &mut each);
    }
    let axis = |m: f64| {
        if m.is_finite() && m < 0.0 {
            -m + 50.0
        } else {
            0.0
        }
    };
    (axis(min.0), axis(min.1))
}

/// A length of the file (millimetres) in centimetres.
fn coord(v: Option<&str>) -> Option<f64> {
    v.and_then(|s| s.trim().replace(',', ".").parse::<f64>().ok())
        .filter(|v| v.is_finite() && v.abs() < 1e7)
        .map(|v| v / 10.0)
}

/// Degrees, clockwise, 0 to 359.
fn degrees(d: f64) -> u16 {
    if !d.is_finite() {
        return 0;
    }
    (d.round() as i64).rem_euclid(360) as u16
}

fn whole(v: f64) -> i32 {
    v.round().clamp(-1e6, 1e6) as i32
}

fn dist(a: Pt, b: Pt) -> f64 {
    ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt()
}

/// The zone colour of Unifil nearest to a colour of the file (a signed ARGB number).
fn zone_color(argb: Option<&str>) -> String {
    let rgb = argb
        .and_then(|s| s.trim().parse::<i64>().ok())
        .map(|v| (v as u32) & 0x00ff_ffff);
    let Some(rgb) = rgb else {
        return plan::ZONE_COLORS[0].0.to_string();
    };
    let split = |c: u32| {
        [
            ((c >> 16) & 0xff) as i32,
            ((c >> 8) & 0xff) as i32,
            (c & 0xff) as i32,
        ]
    };
    let want = split(rgb);
    plan::ZONE_COLORS
        .iter()
        .min_by_key(|(_, hex)| {
            let have = split(u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap_or(0));
            want.iter()
                .zip(have)
                .map(|(a, b)| (a - b).pow(2))
                .sum::<i32>()
        })
        .map(|(k, _)| k.to_string())
        .unwrap_or_default()
}

/// The piece of furniture a picture of the file shows, by the name of its picture.
fn furniture(file: &str, width_cm: i32) -> Option<&'static str> {
    let f = file.to_lowercase();
    let has = |w: &str| f.contains(w);
    Some(if has("bad") || has("baignoire") {
        "bathtub"
    } else if has("douche") {
        "shower"
    } else if has("wc") || has("toilet") {
        "wc"
    } else if has("lavabo") {
        "washbasin"
    } else if has("spoelbak") || has("evier") {
        "sink"
    } else if has("bed") || has("lit") {
        if width_cm >= 140 {
            "bed_double"
        } else {
            "bed_single"
        }
    } else if has("zetel") || has("sofa") || has("canape") {
        "sofa"
    } else if has("tafel") || has("table") {
        "table"
    } else if has("keuken") || has("cuisine") {
        "kitchen_unit"
    } else if has("kast") || has("armoire") {
        "wardrobe"
    } else if has("auto") || has("wagen") || has("voiture") {
        "car"
    } else {
        return None;
    })
}

/// Whether one of the four axis rays from `p` meets none of `walls`: `p` is then outside the dwelling.
fn outside(p: Pt, walls: &[(Pt, Pt)]) -> bool {
    let mut hit = [false; 4]; // right, left, down, up
    for &(a, b) in walls {
        // Crossing the horizontal line through p.
        if (a.1.min(b.1)..=a.1.max(b.1)).contains(&p.1) {
            let x = if (b.1 - a.1).abs() < 1e-9 {
                [a.0, b.0]
            } else {
                [a.0 + (p.1 - a.1) * (b.0 - a.0) / (b.1 - a.1); 2]
            };
            hit[0] |= x.iter().any(|&x| x > p.0);
            hit[1] |= x.iter().any(|&x| x < p.0);
        }
        if (a.0.min(b.0)..=a.0.max(b.0)).contains(&p.0) {
            let y = if (b.0 - a.0).abs() < 1e-9 {
                [a.1, b.1]
            } else {
                [a.1 + (p.0 - a.0) * (b.1 - a.1) / (b.0 - a.0); 2]
            };
            hit[2] |= y.iter().any(|&y| y > p.1);
            hit[3] |= y.iter().any(|&y| y < p.1);
        }
    }
    hit.iter().any(|h| !h)
}

/// A wall is outside when, beside its middle, one of its sides is out of the dwelling.
fn exterior(wall: (Pt, Pt), walls: &[(Pt, Pt)]) -> bool {
    let (a, b) = wall;
    let len = dist(a, b);
    if len < 1e-9 {
        return false;
    }
    let mid = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
    let n = (-(b.1 - a.1) / len, (b.0 - a.0) / len);
    [1.0, -1.0].iter().any(|s| {
        outside(
            (mid.0 + s * SIDE_CM * n.0, mid.1 + s * SIDE_CM * n.1),
            walls,
        )
    })
}

struct Reader<'a> {
    im: &'a mut Im,
    shift: Pt,
    /// Name and text of the file's nodes, by id.
    tags: BTreeMap<String, (String, String)>,
}

impl Reader<'_> {
    fn pt(&self, el: Option<&El>) -> Option<Pt> {
        let el = el?;
        Some((
            coord(el.attr("X"))? + self.shift.0,
            coord(el.attr("Y"))? + self.shift.1,
        ))
    }

    fn ends(&self, el: &El) -> Option<(Pt, Pt)> {
        Some((self.pt(el.child("P1"))?, self.pt(el.child("P2"))?))
    }

    fn floor(&self, floor: Id) -> Option<&Floor> {
        self.im.doc.floors.iter().find(|f| f.id == floor)
    }

    fn outside_plan(&mut self) {
        self.im.note("plan_outside", About::Nothing);
    }

    fn page(&mut self, floor: Id, page: &El) {
        let pieces: &[El] = page
            .child("GrondplanElementen")
            .map(|e| e.kids.as_slice())
            .unwrap_or(&[]);
        // Walls first: doors and windows go into them.
        let segments: Vec<(Pt, Pt)> = pieces
            .iter()
            .filter(|p| p.name == "Muur")
            .filter_map(|p| self.ends(p))
            .collect();
        let mut guessed = false;
        for &(a, b) in &segments {
            let kind = if exterior((a, b), &segments) {
                WallKind::Exterior
            } else {
                WallKind::Partition
            };
            guessed |= kind == WallKind::Exterior;
            let cmd = Command::AddWall {
                floor,
                x1: whole(a.0),
                y1: whole(a.1),
                x2: whole(b.0),
                y2: whole(b.1),
                kind,
            };
            if !self.im.run(cmd) {
                if dist(a, b) < plan::MIN_WALL_CM as f64 {
                    continue; // a stroke too short to be a wall
                }
                self.outside_plan();
            }
        }
        // Read once they are all there: two walls in line become one (`join_aligned`).
        let walls: Vec<(Id, Pt, Pt)> = self
            .floor(floor)
            .map(|f| f.walls.as_slice())
            .unwrap_or_default()
            .iter()
            .map(|w| (w.id, (w.x1 as f64, w.y1 as f64), (w.x2 as f64, w.y2 as f64)))
            .collect();
        if guessed {
            self.im.note("wall_kind", About::Nothing);
        }
        for p in pieces {
            match p.name.as_str() {
                "Muur" => {}
                "Raam" => self.opening(p, &walls, OpeningKind::Window),
                "Deur" => self.opening(p, &walls, OpeningKind::Door),
                "Garagepoort" => self.opening(p, &walls, OpeningKind::Garage),
                "Trap" => self.stair(floor, p),
                "Vlak" => self.zone(floor, p),
                "Figuur" => self.figure(floor, p),
                other => self.im.note("plan_skipped", About::Text(line(other, 30).0)),
            }
        }
        if let Some(symbols) = page.child("GrondplanNodes") {
            for n in symbols.kids.iter().filter(|n| n.name == "GrondplanNode") {
                self.symbol(floor, n);
            }
        }
    }

    /// A door, a window or a garage door, on the wall that holds both its ends.
    fn opening(&mut self, el: &El, walls: &[(Id, Pt, Pt)], kind: OpeningKind) {
        let Some((p1, p2)) = self.ends(el) else {
            return;
        };
        let mut best: Option<(f64, Id, f64, f64)> = None;
        for &(id, a, b) in walls {
            let len = dist(a, b);
            if len < 1e-9 {
                continue;
            }
            let d = ((b.0 - a.0) / len, (b.1 - a.1) / len);
            let along = |p: Pt| (p.0 - a.0) * d.0 + (p.1 - a.1) * d.1;
            let off = |p: Pt| ((p.0 - a.0) * d.1 - (p.1 - a.1) * d.0).abs();
            let (t1, t2) = (along(p1), along(p2));
            let fits = |t: f64| (-ON_WALL_CM..=len + ON_WALL_CM).contains(&t);
            if off(p1) <= ON_WALL_CM && off(p2) <= ON_WALL_CM && fits(t1) && fits(t2) {
                let score = off(p1) + off(p2);
                if best.is_none_or(|b| score < b.0) {
                    best = Some((score, id, t1, t2));
                }
            }
        }
        let Some((_, wall, t1, t2)) = best else {
            self.im.note("plan_opening", About::Nothing);
            return;
        };
        let at = whole(t1.min(t2).max(0.0));
        let width = whole((t2 - t1).abs()).clamp(plan::MIN_OPENING_CM, plan::MAX_OPENING_CM);
        if !self.im.run(Command::AddOpening {
            wall,
            kind,
            at,
            flip: 0,
        }) {
            self.im.note("plan_opening", About::Nothing);
            return;
        }
        let Some(opening) = self
            .im
            .doc
            .floors
            .iter()
            .find(|f| f.walls.iter().any(|w| w.id == wall))
            .and_then(|f| f.openings.last())
            .map(|o| o.id)
        else {
            return;
        };
        self.im.run(Command::SetOpeningWidth {
            opening,
            width_cm: width,
        });
        self.im.run(Command::MoveOpening { opening, wall, at });
        if kind == OpeningKind::Door {
            // Which edge Trikker hinges a "left" door on is not known: read from its first end, and reported.
            let reversed = t1 > t2;
            if (el.attr("Type") == Some("RechtsDraaiend")) != reversed {
                self.im.run(Command::FlipOpening {
                    opening,
                    side: false,
                });
            }
            self.im.note("door_swing", About::Nothing);
        }
        if kind != OpeningKind::Window && el.yes("Gespiegeld") {
            self.im.run(Command::FlipOpening {
                opening,
                side: true,
            });
        }
    }

    /// A straight flight from its first end (bottom) to its second (top), `Breedte` wide.
    fn stair(&mut self, floor: Id, el: &El) {
        let Some((a, b)) = self.ends(el) else { return };
        let mid = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
        if !self.im.run(Command::AddStair {
            floor,
            x: whole(mid.0),
            y: whole(mid.1),
        }) {
            self.outside_plan();
            return;
        }
        let Some(stair) = self
            .floor(floor)
            .and_then(|f| f.stairs.last())
            .map(|s| s.id)
        else {
            return;
        };
        let width_cm = coord(el.attr("Breedte"))
            .map(whole)
            .unwrap_or(90)
            .clamp(50, 300);
        let length_cm = whole(dist(a, b)).clamp(50, 1_000);
        // Angle 0 goes up towards the top of the plan; clockwise.
        let angle = degrees((b.0 - a.0).atan2(-(b.1 - a.1)).to_degrees());
        self.im.run(Command::SetStair {
            stair,
            width_cm,
            length_cm,
            angle,
            length2_cm: 0,
            mirror: false,
        });
        self.im.note("stair", About::Nothing);
    }

    fn zone(&mut self, floor: Id, el: &El) {
        let Some(c) = self.pt(el.child("Center")) else {
            return;
        };
        if !self.im.run(Command::AddZone {
            floor,
            x: whole(c.0),
            y: whole(c.1),
        }) {
            self.outside_plan();
            return;
        }
        let Some(zone) = self.floor(floor).and_then(|f| f.zones.last()).map(|z| z.id) else {
            return;
        };
        let side = |v: Option<&str>| {
            coord(v)
                .map(whole)
                .unwrap_or(100)
                .clamp(plan::ZONE_CM.0, plan::ZONE_CM.1)
        };
        let color = zone_color(el.text_of("KleurAsInt"));
        self.im.run(Command::SetZone {
            zone,
            width_cm: side(el.attr("Breedte")),
            depth_cm: side(el.attr("Hoogte")),
            color,
        });
        let angle = degrees(
            el.attr("Hoek")
                .and_then(|h| h.trim().parse::<f64>().ok())
                .unwrap_or(0.0),
        );
        self.im.run(Command::MoveZone {
            zone,
            x: whole(c.0),
            y: whole(c.1),
            angle,
        });
    }

    /// A picture of furniture becomes the piece of furniture it shows; the picture itself is not kept.
    fn figure(&mut self, floor: Id, el: &El) {
        let Some(c) = self.pt(el.child("Center")) else {
            return;
        };
        let side = |v: Option<&str>| {
            coord(v)
                .map(whole)
                .unwrap_or(100)
                .clamp(plan::FURNITURE_CM.0, plan::FURNITURE_CM.1)
        };
        let (width_cm, depth_cm) = (side(el.attr("Breedte")), side(el.attr("Hoogte")));
        let file = el.attr("FileName").unwrap_or("");
        let Some(kind) = furniture(file, width_cm) else {
            self.im.note("plan_figure", About::Text(line(file, 40).0));
            return;
        };
        if !self.im.run(Command::AddFurniture {
            floor,
            kind: kind.into(),
            x: whole(c.0),
            y: whole(c.1),
            angle: 0,
        }) {
            self.outside_plan();
            return;
        }
        let Some(furniture) = self
            .floor(floor)
            .and_then(|f| f.furniture.last())
            .map(|f| f.id)
        else {
            return;
        };
        self.im.run(Command::SetFurnitureSize {
            furniture,
            width_cm,
            depth_cm,
        });
        let angle = degrees(
            el.attr("Hoek")
                .and_then(|h| h.trim().parse::<f64>().ok())
                .unwrap_or(0.0),
        );
        self.im.run(Command::MoveFurniture {
            furniture,
            x: whole(c.0),
            y: whole(c.1),
            angle,
        });
        self.im.note("furniture", About::Nothing);
    }

    /// The symbol of a node of the installation, or the name of a room.
    fn symbol(&mut self, floor: Id, n: &El) {
        let Some(id) = n.text_of("NodeId") else {
            return;
        };
        let Some(at) = self.pt(n.child("Position")) else {
            return;
        };
        let (x, y) = (whole(at.0), whole(at.1));
        let angle = degrees(
            n.text_of("Rotation")
                .and_then(|r| r.replace(',', ".").parse::<f64>().ok())
                .unwrap_or(0.0)
                .to_degrees(),
        );
        if let Some(what) = self.im.placed.get(id).copied() {
            if !self.im.run(Command::Place {
                floor,
                what,
                x,
                y,
                angle,
            }) {
                self.im.note("plan_symbol", About::Nothing);
            }
            return;
        }
        let Some((tag, text)) = self.tags.get(id).cloned() else {
            return; // a node no longer in the installation: Trikker keeps its symbol
        };
        match tag.as_str() {
            "Nota" => {
                let (name, _) = line(&text, 60);
                if !name.is_empty() && !self.im.run(Command::AddRoom { floor, name, x, y }) {
                    self.outside_plan();
                }
            }
            "VerdeelbordGrondplan" => {
                let board = self.im.doc.main_board();
                if !self.im.run(Command::Place {
                    floor,
                    what: Placed::Board { board },
                    x,
                    y,
                    angle,
                }) {
                    self.im.note("plan_symbol", About::Nothing);
                }
            }
            // An element with no symbol in Unifil (an earth bar, a board device…).
            other => self.im.note("plan_skipped", About::Text(line(other, 30).0)),
        }
    }
}
