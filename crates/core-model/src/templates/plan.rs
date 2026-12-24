//! Example position plans for the built-in templates (`templates.rs`).
//!
//! Every wall, opening, room name, stair, piece of furniture, zone and symbol placement goes through
//! `command::apply`, so a template can never produce a plan that the commands or `file::validate` would
//! refuse. Coordinates are written in centimetres relative to `(OX, OY)` in the middle of the plan space
//! so the user can extend the dwelling in any direction.

use crate::command::{apply, Command, CoreError};
use crate::dossier::{tr, Texts};
use crate::model::{Document, Id, OpeningKind, Placed, WallKind};
use crate::plan;

/// Origin of every template plan, near the centre of `0..=PLAN_MAX_CM`.
const OX: i32 = 4_500;
const OY: i32 = 4_500;

/// Socket of a plugged appliance, below it on the plan.
const BELOW: (i32, i32) = (0, 50);

/// Builds the example position plan of the built-in template `key` (already normalised: `example` -> `house`).
pub fn build(doc: &mut Document, key: &str, texts: &Texts) -> Result<(), CoreError> {
    let mut b = Builder { doc, texts };
    match key {
        "house" => house(&mut b),
        "apartment" => apartment(&mut b),
        "renovation" => renovation(&mut b),
        "annex" => annex(&mut b),
        "charger" => charger(&mut b),
        "solar" => solar(&mut b),
        _ => Err(CoreError::InvalidValue),
    }
}

struct Builder<'a> {
    doc: &'a mut Document,
    texts: &'a Texts,
}

impl Builder<'_> {
    fn run(&mut self, cmd: Command) -> Result<(), CoreError> {
        apply(self.doc, &cmd)
    }

    fn ground(&self) -> Result<Id, CoreError> {
        self.doc
            .floors
            .first()
            .map(|f| f.id)
            .ok_or(CoreError::UnknownPlanItem)
    }

    fn add_floor(&mut self, after: Id, name_key: &str) -> Result<Id, CoreError> {
        let name = tr(self.texts, name_key, &[]);
        self.run(Command::AddFloor {
            name,
            after: Some(after),
            walls_from: None,
        })?;
        self.doc
            .floors
            .iter()
            .position(|f| f.id == after)
            .and_then(|i| self.doc.floors.get(i + 1))
            .map(|f| f.id)
            .ok_or(CoreError::UnknownPlanItem)
    }

    fn wall(
        &mut self,
        floor: Id,
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
        kind: WallKind,
    ) -> Result<Id, CoreError> {
        self.run(Command::AddWall {
            floor,
            x1: OX + x1,
            y1: OY + y1,
            x2: OX + x2,
            y2: OY + y2,
            kind,
        })?;
        self.doc
            .floors
            .iter()
            .find(|f| f.id == floor)
            .and_then(|f| f.walls.last())
            .map(|w| w.id)
            .ok_or(CoreError::UnknownPlanItem)
    }

    /// Four exterior walls drawn clockwise: `[top, right, bottom, left]`.
    /// Because they run clockwise, the `+1` side of each wall faces inside the dwelling.
    fn rect_exterior(&mut self, floor: Id, w: i32, h: i32) -> Result<[Id; 4], CoreError> {
        let top = self.wall(floor, 0, 0, w, 0, WallKind::Exterior)?;
        let right = self.wall(floor, w, 0, w, h, WallKind::Exterior)?;
        let bottom = self.wall(floor, w, h, 0, h, WallKind::Exterior)?;
        let left = self.wall(floor, 0, h, 0, 0, WallKind::Exterior)?;
        Ok([top, right, bottom, left])
    }

    fn partition(
        &mut self,
        floor: Id,
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
    ) -> Result<Id, CoreError> {
        self.wall(floor, x1, y1, x2, y2, WallKind::Partition)
    }

    fn opening(
        &mut self,
        wall: Id,
        kind: OpeningKind,
        at: i32,
        width: Option<i32>,
        flip_hinge: bool,
        flip_side: bool,
    ) -> Result<Id, CoreError> {
        self.run(Command::AddOpening {
            wall,
            kind,
            at,
            flip: 0,
        })?;
        let id = self
            .doc
            .floors
            .iter()
            .find_map(|f| f.openings.iter().rev().find(|o| o.wall == wall))
            .map(|o| o.id)
            .ok_or(CoreError::UnknownPlanItem)?;
        if let Some(width_cm) = width {
            self.run(Command::SetOpeningWidth {
                opening: id,
                width_cm,
            })?;
        }
        if flip_hinge {
            self.run(Command::FlipOpening {
                opening: id,
                side: false,
            })?;
        }
        if flip_side {
            self.run(Command::FlipOpening {
                opening: id,
                side: true,
            })?;
        }
        Ok(id)
    }

    fn room(&mut self, floor: Id, key: &str, x: i32, y: i32) -> Result<(), CoreError> {
        let name = tr(self.texts, &format!("template.room.{key}"), &[]);
        self.run(Command::AddRoom {
            floor,
            name,
            x: OX + x,
            y: OY + y,
        })
    }

    fn furniture(
        &mut self,
        floor: Id,
        kind: &str,
        x: i32,
        y: i32,
        angle: u16,
        size: Option<(i32, i32)>,
    ) -> Result<(), CoreError> {
        self.run(Command::AddFurniture {
            floor,
            kind: kind.into(),
            x: OX + x,
            y: OY + y,
            angle: 0,
        })?;
        let id = self
            .doc
            .floors
            .iter()
            .find(|f| f.id == floor)
            .and_then(|f| f.furniture.last())
            .map(|m| m.id)
            .ok_or(CoreError::UnknownPlanItem)?;
        if angle != 0 {
            self.run(Command::MoveFurniture {
                furniture: id,
                x: OX + x,
                y: OY + y,
                angle,
            })?;
        }
        if let Some((width_cm, depth_cm)) = size {
            self.run(Command::SetFurnitureSize {
                furniture: id,
                width_cm,
                depth_cm,
            })?;
        }
        Ok(())
    }

    fn stair(
        &mut self,
        floor: Id,
        x: i32,
        y: i32,
        width_cm: i32,
        length_cm: i32,
        angle: u16,
    ) -> Result<(), CoreError> {
        self.run(Command::AddStair {
            floor,
            x: OX + x,
            y: OY + y,
        })?;
        let id = self
            .doc
            .floors
            .iter()
            .find(|f| f.id == floor)
            .and_then(|f| f.stairs.last())
            .map(|s| s.id)
            .ok_or(CoreError::UnknownPlanItem)?;
        self.run(Command::SetStair {
            stair: id,
            width_cm,
            length_cm,
            angle,
            length2_cm: 0,
            mirror: false,
        })
    }

    fn zone(
        &mut self,
        floor: Id,
        x: i32,
        y: i32,
        width_cm: i32,
        depth_cm: i32,
        color: &str,
    ) -> Result<(), CoreError> {
        self.run(Command::AddZone {
            floor,
            x: OX + x,
            y: OY + y,
        })?;
        let id = self
            .doc
            .floors
            .iter()
            .find(|f| f.id == floor)
            .and_then(|f| f.zones.last())
            .map(|z| z.id)
            .ok_or(CoreError::UnknownPlanItem)?;
        self.run(Command::SetZone {
            zone: id,
            width_cm,
            depth_cm,
            color: color.into(),
        })
    }

    fn board(&self) -> Placed {
        Placed::Board {
            board: self.doc.main_board(),
        }
    }

    /// The load point of branch `branch_idx` of circuit `circuit_idx` (its last item).
    fn point(&self, circuit_idx: usize, branch_idx: usize) -> Result<Placed, CoreError> {
        let point = self
            .doc
            .circuits
            .get(circuit_idx)
            .and_then(|c| c.branches.get(branch_idx))
            .and_then(|b| b.items.last())
            .map(|p| p.id)
            .ok_or(CoreError::UnknownPoint)?;
        Ok(Placed::Point { point })
    }

    /// The switch placed before the light on branch `branch_idx` of circuit `circuit_idx`.
    fn switch(&self, circuit_idx: usize, branch_idx: usize) -> Result<Placed, CoreError> {
        let point = self
            .doc
            .circuits
            .get(circuit_idx)
            .and_then(|c| c.branches.get(branch_idx))
            .and_then(|b| b.items.first().filter(|p| p.is_control()))
            .map(|p| p.id)
            .ok_or(CoreError::UnknownPoint)?;
        Ok(Placed::Point { point })
    }

    fn place(
        &mut self,
        floor: Id,
        what: Placed,
        x: i32,
        y: i32,
        angle: u16,
    ) -> Result<(), CoreError> {
        self.run(Command::Place {
            floor,
            what,
            x: OX + x,
            y: OY + y,
            angle,
        })
    }

    /// Places an appliance plugged into its socket (`templates::PLUGGED`): the appliance at (`x`, `y`), its single
    /// socket `socket_at` from it, clear of the other symbols.
    fn place_plugged(
        &mut self,
        floor: Id,
        circuit_idx: usize,
        branch_idx: usize,
        x: i32,
        y: i32,
        socket_at: (i32, i32),
    ) -> Result<(), CoreError> {
        let appliance = self.point(circuit_idx, branch_idx)?;
        let socket = self
            .doc
            .circuits
            .get(circuit_idx)
            .and_then(|c| c.branches.get(branch_idx))
            .and_then(|b| b.items.first().filter(|p| p.kind == "socket"))
            .map(|p| Placed::Point { point: p.id })
            .ok_or(CoreError::UnknownPoint)?;
        self.place(floor, appliance, x, y, 0)?;
        self.place(floor, socket, x + socket_at.0, y + socket_at.1, 0)
    }

    /// Places a wall-mounted symbol flush against `wall`, `along` cm from its start, on side `side`
    /// (`+1`: right of the wall's drawing direction, `-1`: left), using the same `plan::mount` rule as the UI.
    fn place_on_wall(
        &mut self,
        floor: Id,
        wall: Id,
        along: i32,
        side: i32,
        what: Placed,
    ) -> Result<(), CoreError> {
        let w = self
            .doc
            .floors
            .iter()
            .find(|f| f.id == floor)
            .and_then(|f| f.walls.iter().find(|w| w.id == wall))
            .ok_or(CoreError::UnknownPlanItem)?;
        let dx = (w.x2 - w.x1) as f64;
        let dy = (w.y2 - w.y1) as f64;
        let len = dx.hypot(dy);
        if len == 0.0 {
            return Err(CoreError::InvalidValue);
        }
        let (ux, uy) = (dx / len, dy / len);
        let (nx, ny) = (-uy * side as f64, ux * side as f64);
        let m = plan::mount(self.doc, what).ok_or(CoreError::InvalidValue)?;
        let dist = w.kind.thickness_cm() as f64 / 2.0 + m.offset_cm as f64;
        let x = (w.x1 as f64 + ux * along as f64 + nx * dist).round() as i32;
        let y = (w.y1 as f64 + uy * along as f64 + ny * dist).round() as i32;
        let angle =
            ((-nx).atan2(ny).to_degrees().round() as i32 + m.turn as i32).rem_euclid(360) as u16;
        self.run(Command::Place {
            floor,
            what,
            x,
            y,
            angle,
        })
    }
}

/// Single-family house (`house` and `example`): 11 m × 8 m on two levels (ground floor + upstairs).
fn house(b: &mut Builder<'_>) -> Result<(), CoreError> {
    // --- Ground floor: living room (west), kitchen & hall (centre), utility & garage (east) ---
    let ground = b.ground()?;
    let [top, right, bottom, left] = b.rect_exterior(ground, 1_100, 800)?;
    let p_living = b.partition(ground, 460, 0, 460, 800)?;
    let p_east = b.partition(ground, 780, 0, 780, 800)?;
    let p_kitchen_hall = b.partition(ground, 460, 400, 780, 400)?;
    let p_utility_garage = b.partition(ground, 780, 300, 1_100, 300)?;

    // Exterior openings (clockwise perimeter -> doors and garage open inward).
    b.opening(top, OpeningKind::Window, 140, Some(180), false, false)?;
    b.opening(top, OpeningKind::Window, 570, Some(100), false, false)?;
    b.opening(top, OpeningKind::Window, 890, Some(100), false, false)?;
    b.opening(left, OpeningKind::Window, 490, Some(160), false, false)?; // y = 150..310
    b.opening(bottom, OpeningKind::Garage, 40, Some(240), false, false)?; // x = 820..1060
    b.opening(bottom, OpeningKind::Door, 470, Some(90), false, false)?; // x = 540..630
    b.opening(bottom, OpeningKind::Window, 790, Some(160), false, false)?; // x = 150..310

    // Interior doors.
    b.opening(p_living, OpeningKind::Door, 450, None, false, false)?; // opens into living room
    b.opening(p_kitchen_hall, OpeningKind::Door, 25, None, true, true)?; // x = 485..565, opens up into kitchen
    b.opening(p_east, OpeningKind::Door, 150, None, false, true)?; // y = 150..230, opens right into utility
    b.opening(p_east, OpeningKind::Door, 420, None, false, true)?; // y = 420..500, opens right into garage
    b.opening(p_utility_garage, OpeningKind::Door, 120, None, true, false)?; // x = 900..980, opens down into garage

    // Staircase in the hall, aligned with the upstairs landing.
    b.stair(ground, 725, 660, 90, 240, 0)?;

    // Rooms.
    b.room(ground, "living", 230, 385)?;
    b.room(ground, "kitchen", 630, 300)?;
    b.room(ground, "hall", 585, 650)?;
    b.room(ground, "utility", 940, 250)?;
    b.room(ground, "garage", 860, 385)?;

    // Furniture.
    b.furniture(ground, "table", 235, 200, 0, None)?;
    b.furniture(ground, "sofa", 90, 520, 270, None)?;
    b.furniture(ground, "sink", 620, 45, 0, Some((100, 60)))?;
    b.furniture(ground, "kitchen_unit", 495, 200, 270, None)?;
    b.furniture(ground, "car", 950, 580, 0, Some((170, 370)))?;

    // Main board on the north wall of the garage, clear of doors and car.
    let board = b.board();
    b.place_on_wall(ground, p_utility_garage, 55, 1, board)?;

    // Dedicated kitchen & utility appliances (circuits 0, 1, 2, 7, 8, 9).
    let cooker = b.point(0, 0)?;
    let heat_pump = b.point(2, 0)?;
    b.place(ground, cooker, 505, 165, 0)?;
    b.place_plugged(ground, 1, 0, 505, 245, (-40, -50))?;
    b.place_plugged(ground, 7, 0, 630, 120, BELOW)?;
    b.place_plugged(ground, 8, 0, 870, 75, BELOW)?;
    b.place_plugged(ground, 9, 0, 950, 75, BELOW)?;
    b.place(ground, heat_pump, 1_030, 75, 0)?;

    // Ground floor lighting (circuit 3): hall, living (x2), kitchen, utility+garage (x2), front wall light.
    let sw_hall = b.switch(3, 0)?;
    let lt_hall = b.point(3, 0)?;
    let sw_living = b.switch(3, 1)?;
    let lt_living = b.point(3, 1)?;
    let sw_kitchen = b.switch(3, 2)?;
    let lt_kitchen = b.point(3, 2)?;
    let sw_utility = b.switch(3, 3)?;
    let lt_utility = b.point(3, 3)?;
    let sw_entry = b.switch(3, 4)?;
    let wl_entry = b.point(3, 4)?;
    b.place_on_wall(ground, p_living, 575, -1, sw_hall)?;
    b.place(ground, lt_hall, 590, 550, 0)?;
    b.place_on_wall(ground, p_living, 565, 1, sw_living)?;
    b.place(ground, lt_living, 235, 200, 0)?;
    b.place(ground, lt_living, 235, 560, 0)?;
    b.place_on_wall(ground, p_kitchen_hall, 125, -1, sw_kitchen)?; // x = 585
    b.place(ground, lt_kitchen, 630, 235, 0)?;
    b.place_on_wall(ground, p_east, 120, -1, sw_utility)?;
    b.place(ground, lt_utility, 940, 185, 0)?;
    b.place(ground, lt_utility, 950, 480, 0)?;
    b.place_on_wall(ground, bottom, 445, 1, sw_entry)?; // x = 655 inside hall
    b.place_on_wall(ground, bottom, 410, -1, wl_entry)?; // x = 690 outside front door

    // Living room sockets (circuit 5, 8 points).
    for (idx, (wall, along, side)) in [
        (top, 105, 1),
        (top, 390, 1),
        (left, 675, 1),   // y = 125
        (left, 410, 1),   // y = 390
        (left, 145, 1),   // y = 655
        (bottom, 985, 1), // x = 115
        (bottom, 715, 1), // x = 385
        (p_living, 260, 1),
    ]
    .into_iter()
    .enumerate()
    {
        let p = b.point(5, idx)?;
        b.place_on_wall(ground, wall, along, side, p)?;
    }

    // Kitchen sockets + hood, microwave (circuit 6).
    for (idx, (wall, along, side)) in [
        (top, 510, 1),
        (p_east, 110, 1),
        (top, 725, 1),
        (p_east, 275, 1),
        (p_kitchen_hall, 195, -1), // x = 655
    ]
    .into_iter()
    .enumerate()
    {
        let p = b.point(6, idx)?;
        b.place_on_wall(ground, wall, along, side, p)?;
    }
    b.place_plugged(ground, 6, 5, 570, 175, BELOW)?;
    b.place_plugged(ground, 6, 6, 505, 325, BELOW)?;
    // Fridge on its own circuit (circuit 10).
    b.place_plugged(ground, 10, 0, 715, 340, BELOW)?;

    // Utility & garage sockets (circuit 12, 5 points: 2 utility, 3 garage).
    for (idx, (wall, along, side)) in [
        (right, 180, 1),
        (p_utility_garage, 230, -1), // x = 1010 in utility
        (p_east, 570, -1),
        (p_east, 695, -1),
        (right, 540, 1),
    ]
    .into_iter()
    .enumerate()
    {
        let p = b.point(13, idx)?;
        b.place_on_wall(ground, wall, along, side, p)?;
    }

    // --- Upstairs: 3 bedrooms, landing, bathroom ---
    let upstairs = b.add_floor(ground, "floor.preset.upstairs")?;
    let [utop, uright, ubottom, uleft] = b.rect_exterior(upstairs, 1_100, 800)?;
    let u_mid = b.partition(upstairs, 0, 380, 1_100, 380)?;
    b.partition(upstairs, 550, 0, 550, 380)?;
    let u_bath = b.partition(upstairs, 380, 380, 380, 800)?;
    let u_east = b.partition(upstairs, 780, 380, 780, 800)?;

    // Exterior windows.
    b.opening(utop, OpeningKind::Window, 200, Some(150), false, false)?;
    b.opening(utop, OpeningKind::Window, 750, Some(150), false, false)?;
    b.opening(ubottom, OpeningKind::Window, 100, Some(120), false, false)?; // Ch. 3, x = 880..1000
    b.opening(ubottom, OpeningKind::Window, 860, Some(100), false, false)?; // Bathroom, x = 140..240

    // Doors from the landing.
    b.opening(u_mid, OpeningKind::Door, 420, None, false, true)?; // opens up into bedroom 1
    b.opening(u_mid, OpeningKind::Door, 600, None, true, true)?; // opens up into bedroom 2
    b.opening(u_bath, OpeningKind::Door, 45, None, false, false)?; // y = 425..505, opens left into bathroom
    b.opening(u_east, OpeningKind::Door, 45, None, false, true)?; // y = 425..505, opens right into bedroom 3

    // Staircase arriving at the same spot as on the ground floor.
    b.stair(upstairs, 725, 660, 90, 240, 0)?;

    // Rooms.
    b.room(upstairs, "bedroom1", 275, 290)?;
    b.room(upstairs, "bedroom2", 825, 290)?;
    b.room(upstairs, "bathroom", 200, 680)?;
    b.room(upstairs, "landing", 550, 650)?;
    b.room(upstairs, "bedroom3", 940, 680)?;

    // Furniture (bathroom sanitary fittings kept well clear of sockets and wall light).
    b.furniture(upstairs, "bed_double", 275, 115, 0, None)?;
    b.furniture(upstairs, "wardrobe", 45, 210, 270, None)?;
    b.furniture(upstairs, "bed_single", 825, 115, 0, None)?;
    b.furniture(upstairs, "wardrobe", 1_055, 120, 90, None)?;
    b.furniture(upstairs, "bed_single", 985, 520, 90, None)?;
    b.furniture(upstairs, "wardrobe", 845, 755, 180, None)?;
    b.furniture(upstairs, "bathtub", 53, 475, 270, None)?;
    b.furniture(upstairs, "shower", 60, 740, 0, None)?;
    b.furniture(upstairs, "wc", 275, 752, 180, None)?;
    b.furniture(upstairs, "washbasin", 352, 650, 90, None)?;

    // Upstairs lighting (circuit 4): landing, bedroom 1, bedroom 2, bedroom 3.
    let sw_land = b.switch(4, 0)?;
    let lt_land = b.point(4, 0)?;
    let sw_b1 = b.switch(4, 1)?;
    let lt_b1 = b.point(4, 1)?;
    let sw_b2 = b.switch(4, 2)?;
    let lt_b2 = b.point(4, 2)?;
    let sw_b3 = b.switch(4, 3)?;
    let lt_b3 = b.point(4, 3)?;
    b.place_on_wall(upstairs, u_bath, 165, -1, sw_land)?; // x = 416, y = 545
    b.place(upstairs, lt_land, 560, 540, 0)?;
    b.place_on_wall(upstairs, u_mid, 385, -1, sw_b1)?;
    b.place(upstairs, lt_b1, 275, 195, 0)?;
    b.place_on_wall(upstairs, u_mid, 715, -1, sw_b2)?;
    b.place(upstairs, lt_b2, 825, 195, 0)?;
    b.place_on_wall(upstairs, u_east, 165, -1, sw_b3)?;
    b.place(upstairs, lt_b3, 935, 615, 0)?;

    // Upstairs sockets (circuit 10, 8 points: 3 Ch.1, 2 Ch.2, 2 Ch.3, 1 landing).
    for (idx, (wall, along, side)) in [
        (utop, 120, 1),
        (utop, 440, 1),
        (uleft, 480, 1), // y = 320 in Ch.1
        (utop, 960, 1),
        (uright, 280, 1),
        (uright, 665, 1),
        (ubottom, 45, 1),  // x = 1055 in Ch.3, clear of window
        (ubottom, 590, 1), // x = 510 in landing
    ]
    .into_iter()
    .enumerate()
    {
        let p = b.point(11, idx)?;
        b.place_on_wall(upstairs, wall, along, side, p)?;
    }

    // Bathroom (circuit 11): ceiling light, basin wall light, 2 sockets clear of tub/shower, fan.
    let sw_bath = b.switch(12, 0)?;
    let lt_bath = b.point(12, 0)?;
    let sw_mirror = b.switch(12, 1)?;
    let wl_mirror = b.point(12, 1)?;
    let sk_bath1 = b.point(12, 2)?;
    let sk_bath2 = b.point(12, 3)?;
    let fan = b.point(12, 4)?;
    b.place_on_wall(upstairs, u_mid, 285, 1, sw_bath)?;
    b.place(upstairs, lt_bath, 200, 585, 0)?;
    b.place_on_wall(upstairs, u_bath, 175, 1, sw_mirror)?; // y = 555
    b.place_on_wall(upstairs, u_bath, 270, 1, wl_mirror)?; // y = 650 above washbasin
    b.place_on_wall(upstairs, u_bath, 355, 1, sk_bath1)?; // y = 735 beside washbasin
    b.place_on_wall(upstairs, u_mid, 195, 1, sk_bath2)?; // x = 195 (>105 cm from tub)
    b.place(upstairs, fan, 170, 505, 0)?;

    Ok(())
}

/// Two-bedroom apartment (`apartment`): 10.8 m × 7.6 m on one level around a central hall.
fn apartment(b: &mut Builder<'_>) -> Result<(), CoreError> {
    let floor = b.ground()?;
    let [top, right, bottom, left] = b.rect_exterior(floor, 1_080, 760)?;
    let p_west = b.partition(floor, 450, 0, 450, 760)?;
    let p_east = b.partition(floor, 770, 0, 770, 760)?;
    b.partition(floor, 0, 420, 450, 420)?;
    let p_kitchen_hall = b.partition(floor, 450, 320, 770, 320)?;
    let p_bath_b2 = b.partition(floor, 770, 420, 1_080, 420)?;

    // Exterior openings.
    b.opening(top, OpeningKind::Window, 140, Some(160), false, false)?;
    b.opening(top, OpeningKind::Window, 560, Some(100), false, false)?;
    b.opening(top, OpeningKind::Window, 875, Some(100), false, false)?;
    b.opening(left, OpeningKind::Window, 490, Some(140), false, false)?; // living room, y = 130..270
    b.opening(bottom, OpeningKind::Window, 800, Some(140), false, false)?; // Ch. 1, x = 140..280
    b.opening(bottom, OpeningKind::Door, 425, Some(90), false, false)?; // flat entrance, x = 565..655
    b.opening(bottom, OpeningKind::Window, 100, Some(120), false, false)?; // Ch. 2, x = 860..980

    // Interior doors from the hall.
    b.opening(p_west, OpeningKind::Door, 330, None, false, false)?; // opens left into living room
    b.opening(p_west, OpeningKind::Door, 465, None, false, false)?; // opens left into bedroom 1
    b.opening(p_kitchen_hall, OpeningKind::Door, 95, None, false, true)?; // x = 545..625, opens up into kitchen
    b.opening(p_east, OpeningKind::Door, 330, None, false, true)?; // opens right into bathroom
    b.opening(p_east, OpeningKind::Door, 465, None, false, true)?; // opens right into bedroom 2

    // Rooms.
    b.room(floor, "living", 225, 290)?;
    b.room(floor, "kitchen", 600, 265)?;
    b.room(floor, "bathroom", 930, 260)?;
    b.room(floor, "hall", 610, 565)?;
    b.room(floor, "bedroom1", 300, 645)?;
    b.room(floor, "bedroom2", 910, 475)?;

    // Furniture.
    b.furniture(floor, "table", 200, 125, 0, Some((150, 130)))?;
    b.furniture(floor, "sofa", 205, 365, 180, Some((180, 85)))?;
    b.furniture(floor, "sink", 610, 45, 0, Some((100, 60)))?;
    b.furniture(floor, "kitchen_unit", 485, 185, 270, Some((200, 60)))?;
    b.furniture(floor, "bathtub", 1_027, 105, 90, None)?;
    b.furniture(floor, "wc", 1_032, 275, 90, None)?;
    b.furniture(floor, "washbasin", 798, 155, 270, None)?;
    b.furniture(floor, "bed_double", 115, 585, 270, None)?;
    b.furniture(floor, "wardrobe", 260, 455, 0, None)?;
    b.furniture(floor, "bed_single", 1_015, 525, 0, None)?;
    b.furniture(floor, "wardrobe", 845, 715, 180, None)?;

    // Main board in the hall.
    let board = b.board();
    b.place_on_wall(floor, p_west, 615, -1, board)?;

    // Dedicated appliances (circuits 0 hob, 1 oven, 2 boiler, 7 washing_machine, 8 dishwasher).
    let hob = b.point(0, 0)?;
    let boiler = b.point(2, 0)?;
    b.place(floor, hob, 500, 120, 0)?;
    b.place_plugged(floor, 1, 0, 500, 195, (-50, 0))?;
    b.place_plugged(floor, 8, 0, 615, 115, (50, 0))?;
    b.place(floor, boiler, 845, 75, 0)?;
    b.place_plugged(floor, 7, 0, 925, 75, BELOW)?;

    // Lighting living & kitchen (circuit 3): hall, living (x2), kitchen.
    let sw_hall = b.switch(3, 0)?;
    let lt_hall = b.point(3, 0)?;
    let sw_living = b.switch(3, 1)?;
    let lt_living = b.point(3, 1)?;
    let sw_kitchen = b.switch(3, 2)?;
    let lt_kitchen = b.point(3, 2)?;
    b.place_on_wall(floor, bottom, 395, 1, sw_hall)?; // x = 685 inside entrance
    b.place(floor, lt_hall, 610, 475, 0)?;
    b.place_on_wall(floor, p_west, 290, 1, sw_living)?;
    b.place(floor, lt_living, 200, 130, 0)?;
    b.place(floor, lt_living, 240, 255, 0)?;
    b.place_on_wall(floor, p_kitchen_hall, 50, -1, sw_kitchen)?; // x = 500
    b.place(floor, lt_kitchen, 620, 205, 0)?;

    // Lighting bedrooms & bathroom (circuit 4): Ch.1, Ch.2, bathroom light, bathroom mirror light.
    let sw_b1 = b.switch(4, 0)?;
    let lt_b1 = b.point(4, 0)?;
    let sw_b2 = b.switch(4, 1)?;
    let lt_b2 = b.point(4, 1)?;
    let sw_bath = b.switch(4, 2)?;
    let lt_bath = b.point(4, 2)?;
    let sw_mirror = b.switch(4, 3)?;
    let wl_mirror = b.point(4, 3)?;
    b.place_on_wall(floor, p_west, 575, 1, sw_b1)?;
    b.place(floor, lt_b1, 280, 565, 0)?;
    b.place_on_wall(floor, p_east, 575, -1, sw_b2)?;
    b.place(floor, lt_b2, 900, 565, 0)?;
    b.place_on_wall(floor, p_east, 295, -1, sw_bath)?;
    b.place(floor, lt_bath, 920, 195, 0)?;
    b.place_on_wall(floor, p_bath_b2, 120, -1, sw_mirror)?; // x = 890, clear of door arc
    b.place_on_wall(floor, p_east, 155, -1, wl_mirror)?; // above washbasin

    // Living & bedrooms sockets (circuit 5, 8 points: 4 living, 2 Ch.1, 2 Ch.2).
    for (idx, (wall, along, side)) in [
        (top, 80, 1),
        (top, 370, 1),
        (left, 415, 1), // y = 345
        (p_west, 140, 1),
        (left, 270, 1),    // y = 490 in Ch.1
        (bottom, 730, 1),  // x = 350 in Ch.1
        (right, 675, 1),   // Ch.2
        (p_east, 655, -1), // Ch.2
    ]
    .into_iter()
    .enumerate()
    {
        let p = b.point(5, idx)?;
        b.place_on_wall(floor, wall, along, side, p)?;
    }

    // Kitchen & bathroom sockets + hood, microwave (circuit 6).
    for (idx, (wall, along, side)) in [
        (top, 505, 1),
        (top, 710, 1),
        (p_kitchen_hall, 205, -1), // x = 655 in kitchen
        (p_east, 225, -1),         // beside washbasin, >160 cm from tub
        (p_bath_b2, 225, -1),      // x = 995 in bathroom, away from tub
    ]
    .into_iter()
    .enumerate()
    {
        let p = b.point(6, idx)?;
        b.place_on_wall(floor, wall, along, side, p)?;
    }
    b.place_plugged(floor, 6, 5, 560, 145, BELOW)?;
    b.place_plugged(floor, 6, 6, 710, 165, (-50, 0))?;
    // Fridge on its own circuit (circuit 9).
    b.place_plugged(floor, 9, 0, 710, 250, BELOW)?;

    Ok(())
}

/// Partial renovation (`renovation`): renovated living room & kitchen (8.6 m × 5.2 m).
fn renovation(b: &mut Builder<'_>) -> Result<(), CoreError> {
    let floor = b.ground()?;
    let [top, right, bottom, left] = b.rect_exterior(floor, 860, 520)?;
    let p_mid = b.partition(floor, 500, 0, 500, 520)?;

    b.opening(top, OpeningKind::Window, 150, Some(180), false, false)?;
    b.opening(top, OpeningKind::Window, 620, Some(120), false, false)?;
    b.opening(bottom, OpeningKind::Door, 650, Some(80), false, false)?; // x = 130..210
    b.opening(bottom, OpeningKind::Window, 440, Some(140), false, false)?; // x = 280..420
    b.opening(p_mid, OpeningKind::Door, 210, None, false, false)?; // opens into living room

    b.room(floor, "living", 260, 265)?;
    b.room(floor, "kitchen", 680, 310)?;

    b.furniture(floor, "table", 250, 145, 0, Some((160, 130)))?;
    b.furniture(floor, "sofa", 85, 290, 270, Some((180, 85)))?;
    b.furniture(floor, "sink", 680, 45, 0, None)?;
    b.furniture(floor, "kitchen_unit", 815, 230, 90, Some((240, 60)))?;

    // Existing board near the entry.
    let board = b.board();
    b.place_on_wall(floor, left, 80, 1, board)?; // y = 440

    // Kitchen lighting (circuit 0): ceiling (x2) + under-cabinet fluorescent.
    let sw_k = b.switch(0, 0)?;
    let lt_k = b.point(0, 0)?;
    let sw_fl = b.switch(0, 1)?;
    let fl = b.point(0, 1)?;
    b.place_on_wall(floor, p_mid, 165, -1, sw_k)?;
    b.place(floor, lt_k, 655, 195, 0)?;
    b.place(floor, lt_k, 655, 385, 0)?;
    b.place_on_wall(floor, p_mid, 325, -1, sw_fl)?;
    b.place(floor, fl, 780, 270, 90)?;

    // Living room lighting (circuit 1): ceiling (x2) + wall lights (x2).
    let sw_l = b.switch(1, 0)?;
    let lt_l = b.point(1, 0)?;
    let sw_wl = b.switch(1, 1)?;
    let wl = b.point(1, 1)?;
    b.place_on_wall(floor, bottom, 610, 1, sw_l)?; // x = 250
    b.place(floor, lt_l, 250, 145, 0)?;
    b.place(floor, lt_l, 270, 365, 0)?;
    b.place_on_wall(floor, p_mid, 325, 1, sw_wl)?;
    b.place_on_wall(floor, left, 370, 1, wl)?; // y = 150
    b.place_on_wall(floor, p_mid, 120, 1, wl)?; // y = 120

    // Kitchen sockets + hood, microwave (circuit 2) + dishwasher (circuit 3).
    for (idx, (wall, along, side)) in [
        (top, 540, 1),
        (top, 780, 1),
        (right, 110, 1),
        (right, 355, 1),
        (bottom, 190, 1), // x = 670
    ]
    .into_iter()
    .enumerate()
    {
        let p = b.point(2, idx)?;
        b.place_on_wall(floor, wall, along, side, p)?;
    }
    b.place_plugged(floor, 2, 5, 755, 180, BELOW)?;
    b.place_plugged(floor, 2, 6, 785, 455, BELOW)?;
    b.place_plugged(floor, 3, 0, 615, 115, BELOW)?;
    // Fridge on its own circuit (circuit 4).
    b.place_plugged(floor, 4, 0, 560, 455, BELOW)?;

    Ok(())
}

/// Annex or garage (`annex`): 6.4 m × 6.2 m garage with workshop side and two outdoor wall lights.
fn annex(b: &mut Builder<'_>) -> Result<(), CoreError> {
    let floor = b.ground()?;
    let [top, right, bottom, left] = b.rect_exterior(floor, 640, 620)?;

    b.opening(top, OpeningKind::Window, 160, Some(120), false, false)?;
    b.opening(bottom, OpeningKind::Garage, 70, Some(240), false, false)?; // x = 330..570
    b.opening(left, OpeningKind::Door, 80, Some(80), false, false)?; // y = 460..540

    b.room(floor, "garage", 230, 320)?;
    b.furniture(floor, "car", 450, 375, 0, Some((180, 400)))?;

    let board = b.board();
    b.place_on_wall(floor, left, 270, 1, board)?; // y = 350 above service door

    // Interior lighting (circuit 0): 2 fluorescents + 1 workshop light.
    let sw_fl = b.switch(0, 0)?;
    let fl = b.point(0, 0)?;
    let sw_lt = b.switch(0, 1)?;
    let lt = b.point(0, 1)?;
    b.place_on_wall(floor, left, 195, 1, sw_fl)?; // y = 425
    b.place(floor, fl, 265, 230, 90)?;
    b.place(floor, fl, 265, 440, 90)?;
    b.place_on_wall(floor, top, 95, 1, sw_lt)?;
    b.place(floor, lt, 145, 220, 0)?;

    // Outdoor lighting (circuit 1): 2 facade wall lights flanking the garage door.
    let sw_out = b.switch(1, 0)?;
    let wl_out = b.point(1, 0)?;
    b.place_on_wall(floor, bottom, 530, 1, sw_out)?; // x = 110 inside near service door
    b.place_on_wall(floor, bottom, 355, -1, wl_out)?; // x = 285 outside left of garage door
    b.place_on_wall(floor, bottom, 30, -1, wl_out)?; // x = 610 outside right of garage door

    // Garage sockets (circuit 2, 4 points).
    for (idx, (wall, along, side)) in [
        (top, 370, 1),
        (top, 550, 1),
        (left, 440, 1), // y = 180
        (right, 310, 1),
    ]
    .into_iter()
    .enumerate()
    {
        let p = b.point(2, idx)?;
        b.place_on_wall(floor, wall, along, side, p)?;
    }

    // Garage door motor (circuit 3).
    let motor = b.point(3, 0)?;
    b.place(floor, motor, 450, 115, 0)?;

    Ok(())
}

/// EV charging point (`charger`): 5.2 m × 6.0 m garage with board and wallbox beside the car.
fn charger(b: &mut Builder<'_>) -> Result<(), CoreError> {
    let floor = b.ground()?;
    let [top, _right, bottom, left] = b.rect_exterior(floor, 520, 600)?;

    b.opening(top, OpeningKind::Door, 60, Some(80), false, false)?;
    b.opening(bottom, OpeningKind::Garage, 140, Some(240), false, false)?; // x = 140..380

    b.room(floor, "garage", 260, 110)?;
    b.furniture(floor, "car", 285, 365, 0, Some((180, 410)))?;

    let board = b.board();
    b.place_on_wall(floor, left, 440, 1, board)?; // y = 160

    let wallbox = b.point(0, 0)?;
    b.place(floor, wallbox, 95, 340, 0)?;

    Ok(())
}

/// Photovoltaic panels (`solar`): technical room (board + inverter) next to a roof zone holding the panels.
fn solar(b: &mut Builder<'_>) -> Result<(), CoreError> {
    let floor = b.ground()?;
    let [top, _right, bottom, left] = b.rect_exterior(floor, 440, 400)?;

    b.opening(top, OpeningKind::Window, 170, Some(100), false, false)?;
    b.opening(bottom, OpeningKind::Door, 180, Some(80), false, false)?;

    b.room(floor, "technical", 260, 200)?;
    b.zone(floor, 610, 200, 240, 320, "blue")?;
    b.room(floor, "roof", 610, 110)?;

    let board = b.board();
    b.place_on_wall(floor, left, 260, 1, board)?; // y = 140

    let inverter = b.point(0, 0)?;
    let panels = b.point(0, 1)?;
    b.place(floor, inverter, 130, 265, 0)?;
    b.place(floor, panels, 610, 225, 0)?;

    Ok(())
}
