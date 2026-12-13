//! Every mutation of the document is a command. The UI never edits the document itself.

use serde::{Deserialize, Serialize};

use crate::catalog;
use crate::model::*;
use crate::plan;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Command {
    SetNetwork {
        network: Network,
    },
    /// `parent == None`: a new head differential of `board` (the main board when `None`), right after the meter
    /// or the sub-board's feed. Under a `parent`, the new one sits in the parent's board.
    AddDifferential {
        parent: Option<Id>,
        #[serde(default)]
        board: Option<Id>,
    },
    /// Like `AddDifferential`, but the new one takes position `at` among its siblings: the head differentials of the
    /// board, or the differentials under `parent` (0 = first; `at` = their number = last).
    InsertDifferential {
        parent: Option<Id>,
        #[serde(default)]
        board: Option<Id>,
        at: u32,
    },
    /// Moves the differential, with its circuits (and, for a head, the differentials under it), to position `at`
    /// among the head differentials of its board (`parent == None`) or among those under the head `parent`, before
    /// the one now there (`at` = their number: last). Within its board only; a head that has differentials under
    /// it stays a head (two levels at most).
    MoveDifferential {
        differential: Id,
        parent: Option<Id>,
        at: u32,
    },
    SetDifferential {
        differential: Id,
        sensitivity_ma: u32,
        kind: DifferentialType,
        rating_a: u32,
    },
    /// The free name of a differential (`clean_name`): at most `MAX_DIFFERENTIAL_NAME` characters, one line; an
    /// empty name takes it away.
    RenameDifferential {
        differential: Id,
        name: String,
    },
    /// Only an empty differential can go, and one must remain.
    RemoveDifferential {
        differential: Id,
    },
    /// `differential`: a differential, or a sub-board to hang the circuit right on its feed.
    AddCircuit {
        differential: Id,
    },
    /// Like `AddCircuit`, but the new circuit takes position `at` among those of `differential` (0 = first;
    /// `at` = their number = last).
    InsertCircuit {
        differential: Id,
        at: u32,
    },
    /// A copy of the circuit right after it, under the same differential: same protection, cable and points, the
    /// points under new identifiers (still to place on the plan). Not the feed of a sub-board.
    DuplicateCircuit {
        circuit: Id,
    },
    /// Moves the circuit under `holder` (a differential, or a sub-board's feed) of the same board, before the
    /// circuit now at position `at` among those of `holder` (`at` = their number: last). Letters follow.
    MoveCircuit {
        circuit: Id,
        holder: Id,
        at: u32,
    },
    RenameCircuit {
        circuit: Id,
        name: String,
    },
    SetBreaker {
        circuit: Id,
        amps: u32,
    },
    SetSection {
        circuit: Id,
        section_x10: u32,
    },
    SetThreePhase {
        circuit: Id,
        on: bool,
    },
    SetCable {
        circuit: Id,
        cable: String,
    },
    /// One of `catalog::LAYINGS`. A laying that cannot be in a conduit (overhead) takes the conduit and its material
    /// away in the same step.
    SetLaying {
        circuit: Id,
        laying: String,
    },
    /// The cable runs in a conduit, whatever its laying (format 21); refused on an overhead one. Out of a conduit,
    /// the material of the conduit goes in the same step.
    SetInConduit {
        circuit: Id,
        on: bool,
    },
    SetCurve {
        circuit: Id,
        curve: Curve,
    },
    /// In tenths of kA: one of `BREAKING_KA_X10`.
    SetBreakingCapacity {
        circuit: Id,
        breaking_ka_x10: u32,
    },
    /// `None` removes the residual current function of the circuit's breaker. Not on the feed of a sub-board.
    SetRcbo {
        circuit: Id,
        rcd: Option<Rcd>,
    },
    /// `None` follows the network.
    SetConductors {
        circuit: Id,
        conductors: Option<u8>,
    },
    SetProtectiveConductor {
        circuit: Id,
        on: bool,
    },
    /// One of `catalog::FIRE_CLASSES`, or `None` when not stated.
    SetFireClass {
        circuit: Id,
        fire_class: Option<String>,
    },
    /// One of `catalog::CONDUITS`, or `None` when not stated. Only on a cable in a conduit (`SetInConduit`).
    SetConduit {
        circuit: Id,
        conduit: Option<String>,
    },
    /// Metres, from 1 to `MAX_LENGTH_M`; `None` when not known.
    SetLength {
        circuit: Id,
        length_m: Option<u32>,
    },
    /// A cable of its own for the branch; `None` goes back to the circuit's cable.
    SetSegment {
        branch: Id,
        segment: Option<Segment>,
    },
    RemoveCircuit {
        circuit: Id,
    },
    /// A new branch at the end of `circuit`, holding one element of `kind` (the "+" on the circuit's wire).
    AddBranch {
        circuit: Id,
        kind: String,
    },
    /// Like `AddBranch`, but the new branch takes position `at` in the circuit (0 = first; `at` = number of branches
    /// = last).
    InsertBranch {
        circuit: Id,
        kind: String,
        at: u32,
    },
    /// Moves the whole branch, its cable and board device with it, into `circuit` (its own or another) before the
    /// branch now at position `at` (`at` = number of branches: last). Its symbols on the plan stay; numbers follow.
    MoveBranch {
        branch: Id,
        circuit: Id,
        at: u32,
    },
    /// A copy of the branch right after it: same elements, cable and device, under new identifiers (to place).
    DuplicateBranch {
        branch: Id,
    },
    RemoveBranch {
        branch: Id,
    },
    /// A new element of `kind` at the end of `branch` (the "+" at the end of a branch).
    AddItem {
        branch: Id,
        kind: String,
    },
    /// Like `AddItem`, at position `at` of the branch (0 = first; `at` = number of elements = last).
    InsertItem {
        branch: Id,
        kind: String,
        at: u32,
    },
    /// Moves the element into `branch` (its own or another, in any circuit), before the element now at `at`. A
    /// branch left empty goes in the same step.
    MoveItem {
        point: Id,
        branch: Id,
        at: u32,
    },
    /// Takes the element out of its branch into a new branch of its own, at position `at` of `circuit`. A branch left
    /// empty goes in the same step.
    DetachItem {
        point: Id,
        circuit: Id,
        at: u32,
    },
    /// Like `MoveItem` for the control `point` with its group (`Branch::span_of_control`): the controls in series with
    /// it and everything they switch, both outputs of a double switch included, in the same order. Refused when
    /// `point` is no control.
    MoveGroup {
        point: Id,
        branch: Id,
        at: u32,
    },
    /// Like `DetachItem` for the control `point` with its group: they make a new branch at position `at` of `circuit`.
    DetachGroup {
        point: Id,
        circuit: Id,
        at: u32,
    },
    /// Removes the element; a branch left empty goes with it.
    RemoveItem {
        point: Id,
    },
    SetQuantity {
        point: Id,
        quantity: u32,
    },
    SetSideBySide {
        point: Id,
        on: bool,
    },
    SetPerBox {
        point: Id,
        per_box: u8,
    },
    /// `option` is one of `SOCKET_OPTIONS`. Only sockets have options, except "waterproof", which a light has too
    /// (format 20).
    SetSocketOption {
        point: Id,
        option: String,
        on: bool,
    },
    /// Another kind of control for a control (a switch becomes a two-way switch…): its symbols on the plan stay
    /// as far as they go. Its intermediates and outputs go back to their defaults.
    SetSwitchKind {
        point: Id,
        kind: String,
    },
    /// Push-buttons of the teleswitch (1 to `MAX_BUTTONS`) or of the timer (0 to `MAX_BUTTONS`) of `branch`. Fewer
    /// push-buttons take the extra E13 off the plan in the same step. Refused on a branch without either.
    SetButtons {
        branch: Id,
        buttons: u8,
    },
    /// Intermediate switches of a `control_two_way`: 0 (a plain pair) to `MAX_INTERMEDIATES`. Fewer intermediates
    /// take the extra E9 off the plan in the same step.
    SetIntermediates {
        point: Id,
        intermediates: u8,
    },
    /// Lights on the first output of a `control_double`, 1 to `MAX_ITEMS`; the following ones are on its second.
    SetSplit {
        point: Id,
        split: u8,
    },
    /// The three values of a `transformer`: voltage in, voltage out (1 to `MAX_VOLTS`) and power (1 to
    /// `MAX_POWER_W`), in volts and watts. Refused on any other element.
    SetTransformer {
        point: Id,
        volts_in: u16,
        volts_out: u16,
        power_w: u32,
    },
    /// The free note of any element (`clean_note`): at most `MAX_NOTE_CHARS` characters, one line, no control
    /// character; spaces at either end are dropped; an empty note takes it away.
    SetNote {
        point: Id,
        note: String,
    },
    /// `None` removes the board device of the branch. A teleswitch comes with `DEFAULT_BUTTONS` push-buttons, a timer
    /// with `DEFAULT_TIMER_BUTTONS`; one replacing the other keeps them; they go with the device.
    SetDevice {
        branch: Id,
        device: Option<String>,
    },
    SetSurge {
        on: bool,
    },
    /// Everything that comes in, set at once (`supply_ok`): the cable from the meter to the main board and, when
    /// known, the operator's part (street cable, breaker), and the resistance of the earth electrode.
    SetSupply {
        supply: Supply,
    },
    /// Makes an empty circuit the feed of a new sub-board named `name`.
    AddBoard {
        circuit: Id,
        name: String,
    },
    RenameBoard {
        board: Id,
        name: String,
    },
    /// Only an empty sub-board can go; its feed stays, as an empty circuit.
    RemoveBoard {
        board: Id,
    },
    /// `field` is one of `META_FIELDS`.
    SetMeta {
        field: String,
        value: String,
    },
    /// The client lives where the installation is: its own address is emptied, in one step.
    ClearClientAddress,
    SetPaper {
        a3: bool,
    },
    /// Sensitivities written in milliamperes rather than amperes (format 21).
    SetMilliamps {
        on: bool,
    },
    // Position plan. Coordinates are whole centimetres, from 0 to `PLAN_MAX_CM`.
    /// A wall from (`x1`, `y1`) to (`x2`, `y2`), on its axis; an outside wall or a partition (the default).
    AddWall {
        floor: Id,
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
        #[serde(default)]
        kind: WallKind,
    },
    /// An outside wall becomes a partition, or the other way round. Its axis stays: what is stuck to it does not move.
    SetWallKind {
        wall: Id,
        kind: WallKind,
    },
    /// Corrects the measure of a wall: its start and its direction stay, and what is built beyond its end is
    /// pushed along (`push_walls`), so that a rectangular room stays rectangular.
    SetWallLength {
        wall: Id,
        length_cm: u32,
    },
    /// Moves every wall end of the level that sits at (`x`, `y`): walls meeting at a corner stay joined.
    MoveCorner {
        floor: Id,
        x: i32,
        y: i32,
        to_x: i32,
        to_y: i32,
    },
    RemoveWall {
        wall: Id,
    },
    AddRoom {
        floor: Id,
        name: String,
        x: i32,
        y: i32,
    },
    RenameRoom {
        room: Id,
        name: String,
    },
    MoveRoom {
        room: Id,
        x: i32,
        y: i32,
    },
    RemoveRoom {
        room: Id,
    },
    /// Puts one symbol of `what` on the plan. Refused once everything of `what` is placed.
    /// `angle`: degrees, clockwise, 0 to 359 (a symbol set against a wall turns its back to it).
    Place {
        floor: Id,
        what: Placed,
        x: i32,
        y: i32,
        #[serde(default)]
        angle: u16,
    },
    /// A new branch at the end of `circuit` holding an element of `kind` (like `AddBranch`), with its first symbol
    /// put on the plan (like `Place`): one step, undone at once. A light comes with a switch before it on its branch,
    /// left to place.
    AddPointOnPlan {
        circuit: Id,
        kind: String,
        floor: Id,
        x: i32,
        y: i32,
        #[serde(default)]
        angle: u16,
    },
    MovePlacement {
        placement: Id,
        x: i32,
        y: i32,
        #[serde(default)]
        angle: u16,
    },
    /// Takes the symbol off the plan; the point stays in the installation.
    RemovePlacement {
        placement: Id,
    },
    /// Opens `wall` for a door, a window or a garage door, `at` centimetres from its start (brought back inside
    /// the wall if needed), at the usual width of its kind, or the length of the wall when it is shorter.
    AddOpening {
        wall: Id,
        kind: OpeningKind,
        at: i32,
    },
    /// Slides the opening along its wall, or onto another wall of the same level.
    MoveOpening {
        opening: Id,
        wall: Id,
        at: i32,
    },
    SetOpeningWidth {
        opening: Id,
        width_cm: i32,
    },
    /// Without `side`, a door puts its hinges at the other edge ("inverser"); with `side`, a door or a garage
    /// door opens on the other side of the wall ("retourner"). Anything else is refused.
    FlipOpening {
        opening: Id,
        #[serde(default)]
        side: bool,
    },
    RemoveOpening {
        opening: Id,
    },
    AddStair {
        floor: Id,
        x: i32,
        y: i32,
    },
    MoveStair {
        stair: Id,
        x: i32,
        y: i32,
    },
    /// Size and direction of a staircase, for its shape (`plan::stair_ok`); `angle` in degrees, clockwise, 0 to
    /// 359. `length2_cm`: the second flight of a quarter-turn staircase, 0 otherwise. `mirror`: turns left, or
    /// counter-clockwise.
    SetStair {
        stair: Id,
        width_cm: i32,
        length_cm: i32,
        angle: u16,
        #[serde(default)]
        length2_cm: i32,
        #[serde(default)]
        mirror: bool,
    },
    /// Straight, quarter-turn or spiral: the sizes the new shape needs take their usual value.
    SetStairShape {
        stair: Id,
        shape: StairShape,
    },
    RemoveStair {
        stair: Id,
    },
    /// Puts a piece of furniture of `plan::FURNITURE` at its usual size, its back towards the top.
    AddFurniture {
        floor: Id,
        kind: String,
        x: i32,
        y: i32,
    },
    MoveFurniture {
        furniture: Id,
        x: i32,
        y: i32,
        #[serde(default)]
        angle: u16,
    },
    SetFurnitureSize {
        furniture: Id,
        width_cm: i32,
        depth_cm: i32,
    },
    RemoveFurniture {
        furniture: Id,
    },
    /// Lays the picture `picture` on the level, `DEFAULT_IMAGE_CM` wide, centred on (x, y): printed (format 20,
    /// `docs/adr/0031-images-et-zones-du-plan.md`). Only the engine sends it, once the picture is checked and kept.
    #[serde(skip)]
    AddImage {
        floor: Id,
        picture: String,
        width_px: u32,
        height_px: u32,
        x: i32,
        y: i32,
    },
    /// Moves and turns a picture of the plan: its centre, degrees clockwise (0 to 359).
    MoveImage {
        image: Id,
        x: i32,
        y: i32,
        angle: u16,
    },
    /// Its width on the plan (`plan::IMAGE_CM`); its height follows the picture. `mirror` draws it the other way.
    SetImage {
        image: Id,
        width_cm: i32,
        mirror: bool,
    },
    RemoveImage {
        image: Id,
    },
    /// A coloured zone of `plan::DEFAULT_ZONE_CM`, centred on (x, y), in the first colour of `plan::ZONE_COLORS`.
    AddZone {
        floor: Id,
        x: i32,
        y: i32,
    },
    MoveZone {
        zone: Id,
        x: i32,
        y: i32,
        angle: u16,
    },
    /// Its size both ways (`plan::ZONE_CM`) and its colour, a key of `plan::ZONE_COLORS`.
    SetZone {
        zone: Id,
        width_cm: i32,
        depth_cm: i32,
        color: String,
    },
    RemoveZone {
        zone: Id,
    },
    /// Puts the picture `picture` under the level (`docs/adr/0018-fond-de-plan.md`), over the drawing already
    /// there. Only the engine sends it, once the picture is checked and kept: never read from a request.
    #[serde(skip)]
    SetBackground {
        floor: Id,
        picture: String,
        width_px: u32,
        height_px: u32,
    },
    /// Moves, scales or turns the picture of the level: its centre, centimetres per pixel, degrees.
    PlaceBackground {
        floor: Id,
        x: f64,
        y: f64,
        scale: f64,
        angle: f64,
    },
    /// Scales the picture so that the two points given on it are `length_cm` apart; the first one stays.
    ScaleBackground {
        floor: Id,
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        length_cm: f64,
    },
    RemoveBackground {
        floor: Id,
    },
    /// A new level, put right above `after` (at the top without it). With `walls_from`, it starts with the walls
    /// of that level, and nothing else of it: no opening, no room name, no symbol.
    AddFloor {
        name: String,
        #[serde(default)]
        after: Option<Id>,
        #[serde(default)]
        walls_from: Option<Id>,
    },
    RenameFloor {
        floor: Id,
        name: String,
    },
    /// One place up (towards the attic) or down in the list of levels, which is also the order of the sheets.
    MoveFloor {
        floor: Id,
        up: bool,
    },
    /// Removes the level with its walls; what was placed on it is to place again. The last level stays.
    RemoveFloor {
        floor: Id,
    },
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
    /// A picture for the plan that is not a JPEG or PNG file.
    PictureNotSupported,
    /// A picture for the plan too heavy or too large (`picture::MAX_PICTURE_B64`, `SIDE_PX`, `MAX_PIXELS`).
    PictureTooLarge,
    BadRequest,
    /// The file is not a Unifil project (another JSON file, a picture…).
    NotAProject,
    /// The file was written by a newer version of Unifil.
    FileTooNew,
    /// The file is a Unifil project but its content is invalid or truncated.
    FileDamaged,
    /// The file is not a Trikker file that Unifil can read (`trikker_read`): another file, a truncated one, or one
    /// with a document type or entities.
    NotATrikkerFile,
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
    UnknownBranch,
    /// A branch holds `model::MAX_ITEMS` elements.
    BranchFull,
    /// A circuit holds `MAX_BRANCHES` branches.
    CircuitFull,
    /// The plan holds as many walls, room names, openings or stairs as it can.
    PlanFull,
    /// The plan holds `plan::MAX_FLOORS` levels.
    TooManyFloors,
    /// A dwelling keeps at least one level.
    LastFloor,
}

/// `controlled` (format 19) is not part of the drawing: the switch before the socket says it.
pub const SOCKET_OPTIONS: [&str; 5] = [
    "earth",
    "child_safe",
    "waterproof",
    "switched",
    "controlled",
];
/// Up to 100 A for the feed of a sub-board (table 4.11 goes to 125 A for 35 mm²).
pub const BREAKERS_A: [u32; 10] = [10, 16, 20, 25, 32, 40, 50, 63, 80, 100];
pub const SECTIONS_X10: [u32; 8] = [15, 25, 40, 60, 100, 160, 250, 350];
/// Cross-sections of the cable from the meter to the main board.
pub const SUPPLY_SECTIONS_X10: [u32; 5] = [60, 100, 160, 250, 350];
/// Ratings of the operator's breaker at the meter.
pub const METER_A: [u32; 5] = [25, 32, 40, 50, 63];
/// Breaking capacities of the operator's breaker, in tenths of kA: at least 6000 A (5.3.5.5 e).
pub const METER_BREAKING_KA_X10: [u32; 2] = [60, 100];
/// Highest resistance of the earth electrode accepted, in tenths of an ohm (999,9 ohms): a bound of common
/// sense, not a rule; the Livre sets none.
pub const MAX_EARTH_OHM_X10: u32 = 9_999;

/// The supply as a command sets it and as a file must hold it: every value from its list.
pub fn supply_ok(s: &Supply) -> bool {
    let cable_ok =
        |cable: &str, section_x10: u32, laying: &str, in_conduit: bool, conductors: Option<u8>| {
            catalog::CABLES.contains(&cable)
                && SUPPLY_SECTIONS_X10.contains(&section_x10)
                && catalog::laying_ok(laying, in_conduit)
                && conductors.is_none_or(|n| CONDUCTORS.contains(&n))
        };
    cable_ok(
        &s.cable,
        s.section_x10,
        &s.laying,
        s.in_conduit,
        s.conductors,
    ) && s.meter_a.is_none_or(|a| METER_A.contains(&a))
        && s.fire_class
            .as_deref()
            .is_none_or(|f| catalog::FIRE_CLASSES.contains(&f))
        && s.street.as_ref().is_none_or(|t| {
            cable_ok(
                &t.cable,
                t.section_x10,
                &t.laying,
                t.in_conduit,
                t.conductors,
            )
        })
        && s.meter_breaking_ka_x10
            .is_none_or(|k| METER_BREAKING_KA_X10.contains(&k))
        && s.earth_ohm_x10
            .is_none_or(|r| (1..=MAX_EARTH_OHM_X10).contains(&r))
}

pub const MAX_BOARDS: usize = 10;
/// Boards fed one from another below the main board: three levels of sub-boards.
pub const MAX_BOARD_DEPTH: usize = 3;
/// 10 mA for a wet room device such as a whirlpool bath (format 19).
pub const SENSITIVITIES_MA: [u32; 4] = [10, 30, 100, 300];
/// Sensitivities of the residual current function of a combined breaker.
pub const RCBO_SENSITIVITIES_MA: [u32; 4] = [10, 30, 100, 300];
/// Breaking capacities offered, in tenths of kA: 3 kA at least in a dwelling (5.3.5.5 e), so nothing lower is offered.
pub const BREAKING_KA_X10: [u32; 4] = [30, 45, 60, 100];
/// Conductors of a cable, protective conductor included.
pub const CONDUCTORS: std::ops::RangeInclusive<u8> = 2..=5;
pub const MAX_LENGTH_M: u32 = 1_000;
/// 16 A for a 10 mA device in front of one appliance (format 19). A head differential still needs 40 A (5.3.5.3 a).
pub const DIFF_RATINGS_A: [u32; 4] = [16, 25, 40, 63];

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
            add_differential(doc, *parent, *board)?;
        }
        Command::InsertDifferential { parent, board, at } => {
            add_differential(doc, *parent, *board)?;
            // Added last; then taken to its place among its siblings.
            let d = doc
                .differentials
                .pop()
                .ok_or(CoreError::UnknownDifferential)?;
            let slot = differential_slot(doc, d.board, d.parent, *at as usize)
                .ok_or(CoreError::InvalidValue)?;
            doc.differentials.insert(slot, d);
        }
        Command::MoveDifferential {
            differential,
            parent,
            at,
        } => {
            let i = doc
                .differentials
                .iter()
                .position(|d| d.id == *differential)
                .ok_or(CoreError::UnknownDifferential)?;
            let board = doc.differentials[i].board;
            if let Some(p) = parent {
                let head = doc.differential(*p).ok_or(CoreError::UnknownDifferential)?;
                // Under a head of the same board, never under itself.
                if head.parent.is_some() || *p == *differential {
                    return Err(CoreError::DifferentialTooDeep);
                }
                if head.board != board {
                    return Err(CoreError::InvalidValue);
                }
                if doc
                    .differentials
                    .iter()
                    .any(|d| d.parent == Some(*differential))
                {
                    return Err(CoreError::DifferentialTooDeep);
                }
            }
            let mut slot = differential_slot(doc, board, *parent, *at as usize)
                .ok_or(CoreError::InvalidValue)?;
            let mut d = doc.differentials.remove(i);
            if i < slot {
                slot -= 1;
            }
            d.parent = *parent;
            doc.differentials.insert(slot, d);
        }
        Command::SetDifferential {
            differential,
            sensitivity_ma,
            kind,
            rating_a,
        } => {
            if !SENSITIVITIES_MA.contains(sensitivity_ma) || !DIFF_RATINGS_A.contains(rating_a) {
                return Err(CoreError::InvalidValue);
            }
            let d = doc
                .differentials
                .iter_mut()
                .find(|d| d.id == *differential)
                .ok_or(CoreError::UnknownDifferential)?;
            d.sensitivity_ma = *sensitivity_ma;
            d.kind = *kind;
            d.rating_a = *rating_a;
        }
        Command::RemoveDifferential { differential } => {
            doc.differential(*differential)
                .ok_or(CoreError::UnknownDifferential)?;
            let main = doc.main_board();
            let used = doc.circuits.iter().any(|c| c.differential == *differential)
                || doc
                    .differentials
                    .iter()
                    .any(|d| d.parent == Some(*differential));
            // The main board keeps a differential: nothing may come before the general one (4.2.4.3 b).
            let last_of_main = doc.differentials.iter().filter(|d| d.board == main).count() < 2
                && doc
                    .differential(*differential)
                    .is_some_and(|d| d.board == main);
            if used || last_of_main {
                return Err(CoreError::DifferentialInUse);
            }
            doc.differentials.retain(|d| d.id != *differential);
        }
        Command::AddCircuit { differential } => {
            doc.holder(*differential)
                .ok_or(CoreError::UnknownDifferential)?;
            let id = doc.fresh_id();
            doc.circuits.push(Circuit::new(id, *differential));
        }
        Command::InsertCircuit { differential, at } => {
            doc.holder(*differential)
                .ok_or(CoreError::UnknownDifferential)?;
            let slot =
                circuit_slot(doc, *differential, *at as usize).ok_or(CoreError::InvalidValue)?;
            let id = doc.fresh_id();
            doc.circuits.insert(slot, Circuit::new(id, *differential));
        }
        Command::DuplicateCircuit { circuit } => {
            let i = doc
                .circuits
                .iter()
                .position(|c| c.id == *circuit)
                .ok_or(CoreError::UnknownCircuit)?;
            // A copy of a feed would be a second feed of the same board.
            if doc.fed_board(*circuit).is_some() {
                return Err(CoreError::BoardInUse);
            }
            let mut copy = doc.circuits[i].clone();
            copy.id = doc.fresh_id();
            for b in &mut copy.branches {
                renew_ids(doc, b);
            }
            doc.circuits.insert(i + 1, copy);
        }
        Command::MoveCircuit {
            circuit,
            holder,
            at,
        } => {
            let i = doc
                .circuits
                .iter()
                .position(|c| c.id == *circuit)
                .ok_or(CoreError::UnknownCircuit)?;
            let to_board = match doc.holder(*holder).ok_or(CoreError::UnknownDifferential)? {
                Upstream::Differential(d) => d.board,
                Upstream::Board(b) => b.id,
            };
            // Within its board only: another board would change the tree of boards (docs/adr/0010-tableaux.md).
            if doc.board_of(&doc.circuits[i]) != Some(to_board) {
                return Err(CoreError::InvalidValue);
            }
            let mut slot =
                circuit_slot(doc, *holder, *at as usize).ok_or(CoreError::InvalidValue)?;
            let mut c = doc.circuits.remove(i);
            if i < slot {
                slot -= 1;
            }
            c.differential = *holder;
            doc.circuits.insert(slot, c);
        }
        Command::RenameDifferential { differential, name } => {
            let name = clean_name(name, crate::model::MAX_DIFFERENTIAL_NAME)?;
            if !crate::model::differential_name_ok(&name) {
                return Err(CoreError::InvalidValue);
            }
            doc.differentials
                .iter_mut()
                .find(|d| d.id == *differential)
                .ok_or(CoreError::UnknownDifferential)?
                .name = name;
        }
        Command::RenameCircuit { circuit, name } => {
            doc.circuit_mut(*circuit)
                .ok_or(CoreError::UnknownCircuit)?
                .name = name.trim().chars().take(60).collect();
        }
        Command::SetBreaker { circuit, amps } => {
            if !BREAKERS_A.contains(amps) {
                return Err(CoreError::InvalidValue);
            }
            doc.circuit_mut(*circuit)
                .ok_or(CoreError::UnknownCircuit)?
                .breaker_a = *amps;
        }
        Command::SetSection {
            circuit,
            section_x10,
        } => {
            if !SECTIONS_X10.contains(section_x10) {
                return Err(CoreError::InvalidValue);
            }
            doc.circuit_mut(*circuit)
                .ok_or(CoreError::UnknownCircuit)?
                .section_x10 = *section_x10;
        }
        Command::SetThreePhase { circuit, on } => {
            if *on && !doc.network.is_three_phase() {
                return Err(CoreError::InvalidValue);
            }
            doc.circuit_mut(*circuit)
                .ok_or(CoreError::UnknownCircuit)?
                .three_phase = *on;
        }
        Command::SetCable { circuit, cable } => {
            if !catalog::CABLES.contains(&cable.as_str()) {
                return Err(CoreError::InvalidValue);
            }
            doc.circuit_mut(*circuit)
                .ok_or(CoreError::UnknownCircuit)?
                .cable = cable.clone();
        }
        Command::SetLaying { circuit, laying } => {
            let l = catalog::laying(laying).ok_or(CoreError::InvalidValue)?;
            let c = doc.circuit_mut(*circuit).ok_or(CoreError::UnknownCircuit)?;
            c.laying = laying.clone();
            if l.conduit.is_none() {
                c.in_conduit = false;
                c.conduit = None;
            }
        }
        Command::SetInConduit { circuit, on } => {
            let c = doc.circuit_mut(*circuit).ok_or(CoreError::UnknownCircuit)?;
            if !catalog::laying_ok(&c.laying, *on) {
                return Err(CoreError::InvalidValue);
            }
            c.in_conduit = *on;
            if !on {
                c.conduit = None;
            }
        }
        Command::SetConduit { circuit, conduit } => {
            let c = doc.circuit_mut(*circuit).ok_or(CoreError::UnknownCircuit)?;
            if conduit
                .as_deref()
                .is_some_and(|m| !c.in_conduit || catalog::conduit(m).is_none())
            {
                return Err(CoreError::InvalidValue);
            }
            c.conduit = conduit.clone();
        }
        Command::SetCurve { circuit, curve } => {
            doc.circuit_mut(*circuit)
                .ok_or(CoreError::UnknownCircuit)?
                .curve = *curve
        }
        Command::SetBreakingCapacity {
            circuit,
            breaking_ka_x10,
        } => {
            if !BREAKING_KA_X10.contains(breaking_ka_x10) {
                return Err(CoreError::InvalidValue);
            }
            doc.circuit_mut(*circuit)
                .ok_or(CoreError::UnknownCircuit)?
                .breaking_ka_x10 = *breaking_ka_x10;
        }
        Command::SetRcbo { circuit, rcd } => {
            if rcd.is_some_and(|r| !RCBO_SENSITIVITIES_MA.contains(&r.sensitivity_ma)) {
                return Err(CoreError::InvalidValue);
            }
            // One device, one circuit: the feed of a sub-board would protect a whole board.
            if rcd.is_some() && doc.fed_board(*circuit).is_some() {
                return Err(CoreError::BoardInUse);
            }
            doc.circuit_mut(*circuit)
                .ok_or(CoreError::UnknownCircuit)?
                .rcd = *rcd;
        }
        Command::SetConductors {
            circuit,
            conductors,
        } => {
            if conductors.is_some_and(|n| !CONDUCTORS.contains(&n)) {
                return Err(CoreError::InvalidValue);
            }
            doc.circuit_mut(*circuit)
                .ok_or(CoreError::UnknownCircuit)?
                .conductors = *conductors;
        }
        Command::SetProtectiveConductor { circuit, on } => {
            doc.circuit_mut(*circuit)
                .ok_or(CoreError::UnknownCircuit)?
                .protective = *on
        }
        Command::SetFireClass {
            circuit,
            fire_class,
        } => {
            if fire_class
                .as_deref()
                .is_some_and(|f| !catalog::FIRE_CLASSES.contains(&f))
            {
                return Err(CoreError::InvalidValue);
            }
            doc.circuit_mut(*circuit)
                .ok_or(CoreError::UnknownCircuit)?
                .fire_class = fire_class.clone();
        }
        Command::SetLength { circuit, length_m } => {
            if !length_ok(*length_m) {
                return Err(CoreError::InvalidValue);
            }
            doc.circuit_mut(*circuit)
                .ok_or(CoreError::UnknownCircuit)?
                .length_m = *length_m;
        }
        Command::SetSegment { branch, segment } => {
            if segment.as_ref().is_some_and(|s| !segment_ok(s)) {
                return Err(CoreError::InvalidValue);
            }
            doc.branch_mut(*branch)
                .ok_or(CoreError::UnknownBranch)?
                .segment = segment.clone();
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
        Command::AddBranch { circuit, kind } => {
            let at = doc
                .circuit(*circuit)
                .ok_or(CoreError::UnknownCircuit)?
                .branches
                .len();
            add_branch(doc, *circuit, kind, at)?;
        }
        Command::InsertBranch { circuit, kind, at } => {
            if *at as usize
                > doc
                    .circuit(*circuit)
                    .ok_or(CoreError::UnknownCircuit)?
                    .branches
                    .len()
            {
                return Err(CoreError::InvalidValue);
            }
            add_branch(doc, *circuit, kind, *at as usize)?;
        }
        Command::MoveBranch {
            branch,
            circuit,
            at,
        } => {
            let from = doc
                .circuits
                .iter()
                .position(|c| c.branches.iter().any(|b| b.id == *branch))
                .ok_or(CoreError::UnknownBranch)?;
            let to = doc
                .circuits
                .iter()
                .position(|c| c.id == *circuit)
                .ok_or(CoreError::UnknownCircuit)?;
            // The feed of a sub-board carries the board, nothing else.
            if doc.fed_board(*circuit).is_some() {
                return Err(CoreError::BoardInUse);
            }
            let mut at = *at as usize;
            if at > doc.circuits[to].branches.len() {
                return Err(CoreError::InvalidValue);
            }
            if from != to && doc.circuits[to].branches.len() >= MAX_BRANCHES {
                return Err(CoreError::CircuitFull);
            }
            let j = doc.circuits[from]
                .branches
                .iter()
                .position(|b| b.id == *branch)
                .ok_or(CoreError::UnknownBranch)?;
            let b = doc.circuits[from].branches.remove(j);
            if from == to && j < at {
                at -= 1;
            }
            doc.circuits[to].branches.insert(at, b);
        }
        Command::DuplicateBranch { branch } => {
            let c = doc
                .circuits
                .iter()
                .position(|c| c.branches.iter().any(|b| b.id == *branch))
                .ok_or(CoreError::UnknownBranch)?;
            if doc.circuits[c].branches.len() >= MAX_BRANCHES {
                return Err(CoreError::CircuitFull);
            }
            let j = doc.circuits[c]
                .branches
                .iter()
                .position(|b| b.id == *branch)
                .ok_or(CoreError::UnknownBranch)?;
            let mut copy = doc.circuits[c].branches[j].clone();
            renew_ids(doc, &mut copy);
            doc.circuits[c].branches.insert(j + 1, copy);
        }
        Command::RemoveBranch { branch } => {
            let c = doc
                .circuits
                .iter_mut()
                .find(|c| c.branches.iter().any(|b| b.id == *branch))
                .ok_or(CoreError::UnknownBranch)?;
            c.branches.retain(|b| b.id != *branch);
        }
        Command::AddItem { branch, kind } => {
            let at = doc
                .branch(*branch)
                .ok_or(CoreError::UnknownBranch)?
                .items
                .len();
            add_item(doc, *branch, kind, at)?;
        }
        Command::InsertItem { branch, kind, at } => {
            if *at as usize
                > doc
                    .branch(*branch)
                    .ok_or(CoreError::UnknownBranch)?
                    .items
                    .len()
            {
                return Err(CoreError::InvalidValue);
            }
            add_item(doc, *branch, kind, *at as usize)?;
        }
        Command::MoveItem { point, branch, at } => {
            move_run(doc, *point, false, *branch, *at as usize)?
        }
        Command::DetachItem { point, circuit, at } => {
            detach_run(doc, *point, false, *circuit, *at as usize)?
        }
        Command::MoveGroup { point, branch, at } => {
            move_run(doc, *point, true, *branch, *at as usize)?
        }
        Command::DetachGroup { point, circuit, at } => {
            detach_run(doc, *point, true, *circuit, *at as usize)?
        }
        Command::RemoveItem { point } => {
            take_item(doc, *point)?;
        }
        Command::SetQuantity { point, quantity } => {
            let p = doc.point_mut(*point).ok_or(CoreError::UnknownPoint)?;
            if !(1..=8).contains(quantity) || p.is_control() && *quantity != 1 {
                return Err(CoreError::InvalidValue);
            }
            p.quantity = *quantity;
        }
        Command::SetSideBySide { point, on } => {
            let p = doc.point_mut(*point).ok_or(CoreError::UnknownPoint)?;
            if p.is_control() && *on {
                return Err(CoreError::InvalidValue);
            }
            p.side_by_side = *on;
        }
        Command::SetSocketOption { point, option, on } => {
            let p = doc.point_mut(*point).ok_or(CoreError::UnknownPoint)?;
            let kind = catalog::kind(&p.kind);
            if !kind.is_some_and(|k| k.socket || k.light && option == "waterproof") {
                return Err(CoreError::InvalidValue);
            }
            let slot = match option.as_str() {
                "earth" => &mut p.earth,
                "child_safe" => &mut p.child_safe,
                "waterproof" => &mut p.waterproof,
                "switched" => &mut p.switched,
                "controlled" => &mut p.controlled,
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
        Command::SetSwitchKind { point, kind } => {
            let k = catalog::kind(kind).ok_or(CoreError::UnknownKind)?;
            let p = doc.point_mut(*point).ok_or(CoreError::UnknownPoint)?;
            if !k.switch || !p.is_control() {
                return Err(CoreError::InvalidValue);
            }
            if p.kind != *kind {
                p.kind = kind.clone();
                (p.intermediates, p.split) = (0, 1);
            }
        }
        Command::SetButtons { branch, buttons } => {
            let b = doc.branch_mut(*branch).ok_or(CoreError::UnknownBranch)?;
            if !b.has_buttons() || !b.buttons_ok(*buttons) {
                return Err(CoreError::InvalidValue);
            }
            b.buttons = *buttons;
        }
        Command::SetIntermediates {
            point,
            intermediates,
        } => {
            let p = doc.point_mut(*point).ok_or(CoreError::UnknownPoint)?;
            if *intermediates > MAX_INTERMEDIATES || p.kind != "control_two_way" {
                return Err(CoreError::InvalidValue);
            }
            p.intermediates = *intermediates;
        }
        Command::SetSplit { point, split } => {
            let p = doc.point_mut(*point).ok_or(CoreError::UnknownPoint)?;
            if !(1..=MAX_ITEMS as u8).contains(split) || p.kind != "control_double" {
                return Err(CoreError::InvalidValue);
            }
            p.split = *split;
        }
        Command::SetTransformer {
            point,
            volts_in,
            volts_out,
            power_w,
        } => {
            let p = doc.point_mut(*point).ok_or(CoreError::UnknownPoint)?;
            if !p.is_transformer() || !transformer_ok(*volts_in, *volts_out, *power_w) {
                return Err(CoreError::InvalidValue);
            }
            (p.volts_in, p.volts_out, p.power_w) = (*volts_in, *volts_out, *power_w);
        }
        Command::SetNote { point, note } => {
            let note = clean_note(note)?;
            doc.point_mut(*point).ok_or(CoreError::UnknownPoint)?.note = note;
        }
        Command::SetDevice { branch, device } => {
            let dev = match device {
                Some(key) => Some(catalog::device(key).ok_or(CoreError::InvalidValue)?),
                None => None,
            };
            let b = doc.branch_mut(*branch).ok_or(CoreError::UnknownBranch)?;
            // A teleswitch or a timer drives what a switch could: put on a branch that has something to drive. Left
            // without it later (the last light removed), it stays and a hint says so (`device_controls_nothing`).
            if dev.is_some_and(|d| d.light_only) && !b.has_switchable() {
                return Err(CoreError::InvalidValue);
            }
            let before = b.buttons;
            b.device = device.clone();
            // A teleswitch keeps the buttons of a timer it replaces, and the other way round, when it accepts them.
            b.buttons = if !b.has_buttons() {
                0
            } else if before > 0 && b.buttons_ok(before) {
                before
            } else if b.has_teleswitch() {
                DEFAULT_BUTTONS
            } else {
                DEFAULT_TIMER_BUTTONS
            };
        }
        Command::SetSurge { on } => doc.surge = *on,
        Command::SetSupply { supply } => {
            if !supply_ok(supply) {
                return Err(CoreError::InvalidValue);
            }
            doc.supply = supply.clone();
        }
        Command::AddBoard { circuit, name } => {
            let name = board_name(name)?;
            let c = doc.circuit(*circuit).ok_or(CoreError::UnknownCircuit)?;
            if !c.is_empty() || doc.fed_board(*circuit).is_some() || c.rcd.is_some() {
                return Err(CoreError::BoardInUse);
            }
            let from = doc.board_of(c).ok_or(CoreError::UnknownBoard)?;
            if doc.boards.len() >= MAX_BOARDS || doc.board_depth(from) + 1 > MAX_BOARD_DEPTH {
                return Err(CoreError::TooManyBoards);
            }
            if doc
                .boards
                .iter()
                .any(|b| b.name.eq_ignore_ascii_case(&name))
            {
                return Err(CoreError::InvalidValue);
            }
            let id = doc.fresh_id();
            doc.boards.push(Board {
                id,
                name,
                feed: Some(*circuit),
            });
        }
        Command::RenameBoard { board, name } => {
            let name: String = name
                .chars()
                .filter(|c| !c.is_control())
                .collect::<String>()
                .trim()
                .chars()
                .take(MAX_BOARD_NAME)
                .collect();
            let main = doc.main_board();
            // A sub-board needs a name to be told apart; the main board's may be emptied back to its default.
            if (name.is_empty() && *board != main)
                || doc.boards.iter().any(|b| {
                    b.id != *board && !name.is_empty() && b.name.eq_ignore_ascii_case(&name)
                })
            {
                return Err(CoreError::InvalidValue);
            }
            doc.boards
                .iter_mut()
                .find(|b| b.id == *board)
                .ok_or(CoreError::UnknownBoard)?
                .name = name;
        }
        Command::RemoveBoard { board } => {
            let b = doc.board(*board).ok_or(CoreError::UnknownBoard)?;
            let used = doc.differentials.iter().any(|d| d.board == *board)
                || doc.circuits.iter().any(|c| c.differential == *board);
            if b.feed.is_none() || used {
                return Err(CoreError::BoardInUse);
            }
            doc.boards.retain(|b| b.id != *board);
        }
        Command::SetMeta { field, value } => {
            let slot = doc.meta.field_mut(field).ok_or(CoreError::InvalidValue)?;
            *slot = value.trim().chars().take(120).collect();
        }
        Command::ClearClientAddress => {
            for field in crate::model::CLIENT_ADDRESS_FIELDS {
                if let Some(v) = doc.meta.field_mut(field) {
                    v.clear();
                }
            }
        }
        Command::SetPaper { a3 } => doc.meta.a3 = *a3,
        Command::SetMilliamps { on } => doc.meta.milliamps = *on,
        Command::AddWall {
            floor,
            x1,
            y1,
            x2,
            y2,
            kind,
        } => {
            if !plan::in_plan(*x1, *y1)
                || !plan::in_plan(*x2, *y2)
                || plan::length_cm(*x1, *y1, *x2, *y2) < plan::MIN_WALL_CM as u32
            {
                return Err(CoreError::InvalidValue);
            }
            let id = doc.fresh_id();
            let f = floor_mut(doc, *floor)?;
            if f.walls.len() >= plan::MAX_WALLS {
                return Err(CoreError::PlanFull);
            }
            f.walls.push(Wall {
                id,
                x1: *x1,
                y1: *y1,
                x2: *x2,
                y2: *y2,
                kind: *kind,
            });
        }
        Command::SetWallKind { wall, kind } => {
            let w = doc
                .floors
                .iter_mut()
                .flat_map(|f| f.walls.iter_mut())
                .find(|w| w.id == *wall)
                .ok_or(CoreError::UnknownPlanItem)?;
            w.kind = *kind;
        }
        Command::SetWallLength { wall, length_cm } => {
            let f = doc
                .floors
                .iter_mut()
                .find(|f| f.walls.iter().any(|w| w.id == *wall))
                .ok_or(CoreError::UnknownPlanItem)?;
            let w = f
                .walls
                .iter()
                .find(|w| w.id == *wall)
                .ok_or(CoreError::UnknownPlanItem)?;
            let now = ((w.x2 - w.x1) as f64).hypot((w.y2 - w.y1) as f64);
            if *length_cm < plan::MIN_WALL_CM as u32
                || *length_cm > 2 * PLAN_MAX_CM as u32
                || now <= 0.0
            {
                return Err(CoreError::InvalidValue);
            }
            let k = *length_cm as f64 / now;
            let to = (
                w.x1 + ((w.x2 - w.x1) as f64 * k).round() as i32,
                w.y1 + ((w.y2 - w.y1) as f64 * k).round() as i32,
            );
            let (start, from) = ((w.x1, w.y1), (w.x2, w.y2));
            if to != from {
                push_walls(f, *wall, start, from, to)?;
            }
        }
        Command::MoveCorner {
            floor,
            x,
            y,
            to_x,
            to_y,
        } => move_corner(floor_mut(doc, *floor)?, (*x, *y), (*to_x, *to_y))?,
        Command::RemoveWall { wall } => {
            let f = doc
                .floors
                .iter_mut()
                .find(|f| f.walls.iter().any(|w| w.id == *wall))
                .ok_or(CoreError::UnknownPlanItem)?;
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
            f.rooms.push(Room {
                id,
                name,
                x: *x,
                y: *y,
            });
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
            let f = doc
                .floors
                .iter_mut()
                .find(|f| f.rooms.iter().any(|r| r.id == *room))
                .ok_or(CoreError::UnknownPlanItem)?;
            f.rooms.retain(|r| r.id != *room);
        }
        Command::Place {
            floor,
            what,
            x,
            y,
            angle,
        } => {
            if !plan::in_plan(*x, *y) || *angle >= 360 {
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
            floor_mut(doc, *floor)?.placements.push(Placement {
                id,
                what: *what,
                x: *x,
                y: *y,
                angle: *angle,
            });
        }
        Command::AddPointOnPlan {
            circuit,
            kind,
            floor,
            x,
            y,
            angle,
        } => {
            if !plan::in_plan(*x, *y) || *angle >= 360 {
                return Err(CoreError::InvalidValue);
            }
            floor_mut(doc, *floor)?;
            let at = doc
                .circuit(*circuit)
                .ok_or(CoreError::UnknownCircuit)?
                .branches
                .len();
            add_branch(doc, *circuit, kind, at)?;
            let b = doc
                .circuit(*circuit)
                .ok_or(CoreError::UnknownCircuit)?
                .branches[at]
                .id;
            // A light put down on the plan comes with its switch, before it on its new branch, left to place.
            if catalog::kind(kind).is_some_and(|k| k.light) {
                add_item(doc, b, "control_switch", 0)?;
            }
            let point = doc
                .branch(b)
                .and_then(|b| b.items.last())
                .map(|p| p.id)
                .ok_or(CoreError::UnknownBranch)?;
            let id = doc.fresh_id();
            floor_mut(doc, *floor)?.placements.push(Placement {
                id,
                what: Placed::Point { point },
                x: *x,
                y: *y,
                angle: *angle,
            });
        }
        Command::MovePlacement {
            placement,
            x,
            y,
            angle,
        } => {
            if !plan::in_plan(*x, *y) || *angle >= 360 {
                return Err(CoreError::InvalidValue);
            }
            let p = doc
                .floors
                .iter_mut()
                .flat_map(|f| f.placements.iter_mut())
                .find(|p| p.id == *placement)
                .ok_or(CoreError::UnknownPlanItem)?;
            (p.x, p.y, p.angle) = (*x, *y, *angle);
        }
        Command::RemovePlacement { placement } => {
            let f = doc
                .floors
                .iter_mut()
                .find(|f| f.placements.iter().any(|p| p.id == *placement))
                .ok_or(CoreError::UnknownPlanItem)?;
            f.placements.retain(|p| p.id != *placement);
        }
        Command::AddOpening { wall, kind, at } => {
            let id = doc.fresh_id();
            let f = doc
                .floors
                .iter_mut()
                .find(|f| f.walls.iter().any(|w| w.id == *wall))
                .ok_or(CoreError::UnknownPlanItem)?;
            if f.openings.len() >= plan::MAX_OPENINGS {
                return Err(CoreError::PlanFull);
            }
            let length = f
                .walls
                .iter()
                .find(|w| w.id == *wall)
                .map_or(0, |w| plan::length_cm(w.x1, w.y1, w.x2, w.y2) as i32);
            if length < plan::MIN_OPENING_CM {
                return Err(CoreError::InvalidValue);
            }
            // Brought back inside the wall by `plan::tidy`, like every opening after every command.
            f.openings.push(Opening {
                id,
                wall: *wall,
                kind: *kind,
                at: *at,
                width_cm: plan::default_width(*kind).min(length),
                flip: 0,
            });
        }
        Command::MoveOpening { opening, wall, at } => {
            let f = doc
                .floors
                .iter_mut()
                .find(|f| f.openings.iter().any(|o| o.id == *opening))
                .ok_or(CoreError::UnknownPlanItem)?;
            let length = f
                .walls
                .iter()
                .find(|w| w.id == *wall)
                .map(|w| plan::length_cm(w.x1, w.y1, w.x2, w.y2) as i32)
                .ok_or(CoreError::UnknownPlanItem)?;
            if length < plan::MIN_OPENING_CM {
                return Err(CoreError::InvalidValue);
            }
            let o = f
                .openings
                .iter_mut()
                .find(|o| o.id == *opening)
                .ok_or(CoreError::UnknownPlanItem)?;
            (o.wall, o.at) = (*wall, *at);
        }
        Command::SetOpeningWidth { opening, width_cm } => {
            let f = doc
                .floors
                .iter_mut()
                .find(|f| f.openings.iter().any(|o| o.id == *opening))
                .ok_or(CoreError::UnknownPlanItem)?;
            let o = f
                .openings
                .iter_mut()
                .find(|o| o.id == *opening)
                .ok_or(CoreError::UnknownPlanItem)?;
            let length = f
                .walls
                .iter()
                .find(|w| w.id == o.wall)
                .map_or(0, |w| plan::length_cm(w.x1, w.y1, w.x2, w.y2) as i32);
            if *width_cm < plan::MIN_OPENING_CM
                || *width_cm > plan::MAX_OPENING_CM
                || *width_cm > length
            {
                return Err(CoreError::InvalidValue);
            }
            // The middle of the opening stays where it is.
            o.at += (o.width_cm - *width_cm) / 2;
            o.width_cm = *width_cm;
        }
        Command::FlipOpening { opening, side } => {
            let o = doc
                .floors
                .iter_mut()
                .flat_map(|f| f.openings.iter_mut())
                .find(|o| o.id == *opening)
                .ok_or(CoreError::UnknownPlanItem)?;
            match (o.kind, side) {
                (OpeningKind::Door, false) => o.flip ^= 1,
                (OpeningKind::Door | OpeningKind::Garage, true) => o.flip ^= 2,
                _ => return Err(CoreError::InvalidValue),
            }
        }
        Command::RemoveOpening { opening } => {
            let f = doc
                .floors
                .iter_mut()
                .find(|f| f.openings.iter().any(|o| o.id == *opening))
                .ok_or(CoreError::UnknownPlanItem)?;
            f.openings.retain(|o| o.id != *opening);
        }
        Command::AddFloor {
            name,
            after,
            walls_from,
        } => {
            let name = room_name(name)?;
            if doc.floors.len() >= plan::MAX_FLOORS {
                return Err(CoreError::TooManyFloors);
            }
            let at = match after {
                Some(a) => {
                    doc.floors
                        .iter()
                        .position(|f| f.id == *a)
                        .ok_or(CoreError::UnknownPlanItem)?
                        + 1
                }
                None => doc.floors.len(),
            };
            let walls = match walls_from {
                Some(w) => doc
                    .floors
                    .iter()
                    .find(|f| f.id == *w)
                    .ok_or(CoreError::UnknownPlanItem)?
                    .walls
                    .clone(),
                None => vec![],
            };
            let mut floor = Floor::new(doc.fresh_id());
            floor.name = name;
            floor.walls = walls
                .into_iter()
                .map(|w| crate::model::Wall {
                    id: doc.fresh_id(),
                    ..w
                })
                .collect();
            doc.floors.insert(at, floor);
        }
        Command::RenameFloor { floor, name } => {
            let name = room_name(name)?;
            floor_mut(doc, *floor)?.name = name;
        }
        Command::MoveFloor { floor, up } => {
            let i = doc
                .floors
                .iter()
                .position(|f| f.id == *floor)
                .ok_or(CoreError::UnknownPlanItem)?;
            let j = if *up {
                i + 1
            } else {
                i.checked_sub(1).ok_or(CoreError::InvalidValue)?
            };
            if j >= doc.floors.len() {
                return Err(CoreError::InvalidValue);
            }
            doc.floors.swap(i, j);
        }
        Command::RemoveFloor { floor } => {
            floor_mut(doc, *floor)?;
            if doc.floors.len() == 1 {
                return Err(CoreError::LastFloor);
            }
            doc.floors.retain(|f| f.id != *floor);
        }
        Command::AddStair { floor, x, y } => {
            if !plan::in_plan(*x, *y) {
                return Err(CoreError::InvalidValue);
            }
            let id = doc.fresh_id();
            let f = floor_mut(doc, *floor)?;
            if f.stairs.len() >= plan::MAX_STAIRS {
                return Err(CoreError::PlanFull);
            }
            f.stairs.push(Stair {
                id,
                x: *x,
                y: *y,
                width_cm: plan::STAIR_CM.0,
                length_cm: plan::STAIR_CM.1,
                angle: 0,
                shape: StairShape::Straight,
                length2_cm: 0,
                mirror: false,
            });
        }
        Command::MoveStair { stair, x, y } => {
            if !plan::in_plan(*x, *y) {
                return Err(CoreError::InvalidValue);
            }
            let s = stair_mut(doc, *stair)?;
            (s.x, s.y) = (*x, *y);
        }
        Command::SetStair {
            stair,
            width_cm,
            length_cm,
            angle,
            length2_cm,
            mirror,
        } => {
            let s = stair_mut(doc, *stair)?;
            if !plan::stair_ok(s.shape, *width_cm, *length_cm, *length2_cm) || *angle >= 360 {
                return Err(CoreError::InvalidValue);
            }
            (s.width_cm, s.length_cm, s.angle, s.length2_cm, s.mirror) =
                (*width_cm, *length_cm, *angle, *length2_cm, *mirror);
        }
        Command::SetStairShape { stair, shape } => {
            let s = stair_mut(doc, *stair)?;
            match shape {
                StairShape::Spiral => (s.width_cm, s.length2_cm) = (plan::SPIRAL_CM, 0),
                StairShape::Quarter => {
                    if s.shape == StairShape::Spiral {
                        s.width_cm = plan::STAIR_CM.0;
                    }
                    if s.length2_cm == 0 {
                        s.length2_cm = plan::STAIR2_CM;
                    }
                }
                StairShape::Straight => {
                    if s.shape == StairShape::Spiral {
                        s.width_cm = plan::STAIR_CM.0;
                    }
                    s.length2_cm = 0;
                }
            }
            s.shape = *shape;
        }
        Command::RemoveStair { stair } => {
            let f = doc
                .floors
                .iter_mut()
                .find(|f| f.stairs.iter().any(|s| s.id == *stair))
                .ok_or(CoreError::UnknownPlanItem)?;
            f.stairs.retain(|s| s.id != *stair);
        }
        Command::SetBackground {
            floor,
            picture,
            width_px,
            height_px,
        } => {
            let f = floor_mut(doc, *floor)?;
            // Over what is already drawn, about as wide; a new level gets the usual area.
            let b = plan::bounds(f);
            let scale = (b.w as f64 / *width_px as f64)
                .clamp(plan::BACKGROUND_SCALE.0, plan::BACKGROUND_SCALE.1);
            // The drawing's area has a margin and can reach past the edge of the plan: the centre stays on it.
            let on_plan = |v: f64| v.clamp(0.0, PLAN_MAX_CM as f64);
            let (x, y) = (
                on_plan(b.x as f64 + b.w as f64 / 2.0),
                on_plan(b.y as f64 + b.h as f64 / 2.0),
            );
            let next = Background {
                picture: picture.clone(),
                width_px: *width_px,
                height_px: *height_px,
                x,
                y,
                scale,
                angle: 0.0,
            };
            if !plan::background_ok(&next) {
                return Err(CoreError::InvalidValue);
            }
            f.background = Some(next);
        }
        Command::PlaceBackground {
            floor,
            x,
            y,
            scale,
            angle,
        } => {
            let b = floor_mut(doc, *floor)?
                .background
                .as_mut()
                .ok_or(CoreError::UnknownPlanItem)?;
            let next = Background {
                x: *x,
                y: *y,
                scale: *scale,
                angle: *angle,
                ..b.clone()
            };
            if !plan::background_ok(&next) {
                return Err(CoreError::InvalidValue);
            }
            *b = next;
        }
        Command::ScaleBackground {
            floor,
            x1,
            y1,
            x2,
            y2,
            length_cm,
        } => {
            let b = floor_mut(doc, *floor)?
                .background
                .as_mut()
                .ok_or(CoreError::UnknownPlanItem)?;
            let measured = (x2 - x1).hypot(y2 - y1);
            if !measured.is_finite()
                || measured < plan::MIN_WALL_CM as f64
                || !length_cm.is_finite()
                || !(plan::MIN_WALL_CM as f64..=PLAN_MAX_CM as f64).contains(length_cm)
            {
                return Err(CoreError::InvalidValue);
            }
            // The first point stays where it is on the plan; the picture grows or shrinks around it.
            let k = length_cm / measured;
            let next = Background {
                x: x1 + (b.x - x1) * k,
                y: y1 + (b.y - y1) * k,
                scale: b.scale * k,
                ..b.clone()
            };
            if !plan::background_ok(&next) {
                return Err(CoreError::InvalidValue);
            }
            *b = next;
        }
        Command::RemoveBackground { floor } => {
            let f = floor_mut(doc, *floor)?;
            if f.background.take().is_none() {
                return Err(CoreError::UnknownPlanItem);
            }
        }
        Command::AddFurniture { floor, kind, x, y } => {
            let k = plan::furniture_kind(kind).ok_or(CoreError::InvalidValue)?;
            if !plan::in_plan(*x, *y) {
                return Err(CoreError::InvalidValue);
            }
            let id = doc.fresh_id();
            let f = floor_mut(doc, *floor)?;
            if f.furniture.len() >= plan::MAX_FURNITURE {
                return Err(CoreError::PlanFull);
            }
            f.furniture.push(Furniture {
                id,
                kind: k.key.to_string(),
                x: *x,
                y: *y,
                width_cm: k.size.0,
                depth_cm: k.size.1,
                angle: 0,
            });
        }
        Command::MoveFurniture {
            furniture,
            x,
            y,
            angle,
        } => {
            if !plan::in_plan(*x, *y) || *angle >= 360 {
                return Err(CoreError::InvalidValue);
            }
            let m = furniture_mut(doc, *furniture)?;
            (m.x, m.y, m.angle) = (*x, *y, *angle);
        }
        Command::SetFurnitureSize {
            furniture,
            width_cm,
            depth_cm,
        } => {
            if !plan::furniture_size_ok(*width_cm, *depth_cm) {
                return Err(CoreError::InvalidValue);
            }
            let m = furniture_mut(doc, *furniture)?;
            (m.width_cm, m.depth_cm) = (*width_cm, *depth_cm);
        }
        Command::RemoveFurniture { furniture } => {
            let f = doc
                .floors
                .iter_mut()
                .find(|f| f.furniture.iter().any(|m| m.id == *furniture))
                .ok_or(CoreError::UnknownPlanItem)?;
            f.furniture.retain(|m| m.id != *furniture);
        }
        Command::AddImage {
            floor,
            picture,
            width_px,
            height_px,
            x,
            y,
        } => {
            if !plan::in_plan(*x, *y)
                || !crate::picture::is_key(picture)
                || *width_px == 0
                || *height_px == 0
            {
                return Err(CoreError::InvalidValue);
            }
            let id = doc.fresh_id();
            let f = floor_mut(doc, *floor)?;
            if f.images.len() >= plan::MAX_IMAGES {
                return Err(CoreError::PlanFull);
            }
            // A very tall picture gets narrower, so that its height stays within bounds.
            let tall = (plan::IMAGE_CM.1 as i64 * *width_px as i64 / *height_px as i64) as i32;
            let width_cm = plan::DEFAULT_IMAGE_CM.min(tall).max(plan::IMAGE_CM.0);
            let image = PlanImage {
                id,
                picture: picture.clone(),
                width_px: *width_px,
                height_px: *height_px,
                x: *x,
                y: *y,
                width_cm,
                angle: 0,
                mirror: false,
            };
            if !plan::side_ok(image.height_cm(), plan::IMAGE_CM) {
                return Err(CoreError::InvalidValue);
            }
            f.images.push(image);
        }
        Command::MoveImage { image, x, y, angle } => {
            if !plan::in_plan(*x, *y) || *angle >= 360 {
                return Err(CoreError::InvalidValue);
            }
            let i = image_mut(doc, *image)?;
            (i.x, i.y, i.angle) = (*x, *y, *angle);
        }
        Command::SetImage {
            image,
            width_cm,
            mirror,
        } => {
            let i = image_mut(doc, *image)?;
            let next = PlanImage {
                width_cm: *width_cm,
                mirror: *mirror,
                ..i.clone()
            };
            if !plan::side_ok(next.width_cm, plan::IMAGE_CM)
                || !plan::side_ok(next.height_cm(), plan::IMAGE_CM)
            {
                return Err(CoreError::InvalidValue);
            }
            *i = next;
        }
        Command::RemoveImage { image } => {
            let f = doc
                .floors
                .iter_mut()
                .find(|f| f.images.iter().any(|i| i.id == *image))
                .ok_or(CoreError::UnknownPlanItem)?;
            f.images.retain(|i| i.id != *image);
        }
        Command::AddZone { floor, x, y } => {
            if !plan::in_plan(*x, *y) {
                return Err(CoreError::InvalidValue);
            }
            let id = doc.fresh_id();
            let f = floor_mut(doc, *floor)?;
            if f.zones.len() >= plan::MAX_ZONES {
                return Err(CoreError::PlanFull);
            }
            let (w, d) = plan::DEFAULT_ZONE_CM;
            f.zones.push(Zone {
                id,
                x: *x,
                y: *y,
                width_cm: w,
                depth_cm: d,
                angle: 0,
                color: plan::ZONE_COLORS[0].0.to_string(),
            });
        }
        Command::MoveZone { zone, x, y, angle } => {
            if !plan::in_plan(*x, *y) || *angle >= 360 {
                return Err(CoreError::InvalidValue);
            }
            let z = zone_mut(doc, *zone)?;
            (z.x, z.y, z.angle) = (*x, *y, *angle);
        }
        Command::SetZone {
            zone,
            width_cm,
            depth_cm,
            color,
        } => {
            if !plan::side_ok(*width_cm, plan::ZONE_CM)
                || !plan::side_ok(*depth_cm, plan::ZONE_CM)
                || plan::zone_color(color).is_none()
            {
                return Err(CoreError::InvalidValue);
            }
            let z = zone_mut(doc, *zone)?;
            (z.width_cm, z.depth_cm, z.color) = (*width_cm, *depth_cm, color.clone());
        }
        Command::RemoveZone { zone } => {
            let f = doc
                .floors
                .iter_mut()
                .find(|f| f.zones.iter().any(|z| z.id == *zone))
                .ok_or(CoreError::UnknownPlanItem)?;
            f.zones.retain(|z| z.id != *zone);
        }
    }
    // An opening lives in its wall: it goes with it, and stays inside it when the wall gets shorter.
    plan::tidy(doc);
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
    if f.walls
        .iter()
        .any(|w| plan::length_cm(w.x1, w.y1, w.x2, w.y2) < plan::MIN_WALL_CM as u32)
    {
        return Err(CoreError::InvalidValue);
    }
    Ok(())
}

/// Moves the end `from` of `wall` to `to` and carries along what is joined beyond it: a wall that leaves a moved
/// corner in another direction than the move is carried whole (its far corner moves too, and so on); a wall that
/// runs along the move only stretches, and stops the push. The start of the corrected wall never moves.
/// Only walls joined end to end follow: a wall that ends in the middle of another one stays where it is.
fn push_walls(
    f: &mut Floor,
    wall: Id,
    start: (i32, i32),
    from: (i32, i32),
    to: (i32, i32),
) -> Result<(), CoreError> {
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
            let along =
                cross <= 0.05 * (dir.0 as f64).hypot(dir.1 as f64) * (d.0 as f64).hypot(d.1 as f64);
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
    let ok = f.walls.iter().all(|w| {
        plan::in_plan(w.x1, w.y1)
            && plan::in_plan(w.x2, w.y2)
            && plan::length_cm(w.x1, w.y1, w.x2, w.y2) >= plan::MIN_WALL_CM as u32
    });
    if ok {
        Ok(())
    } else {
        Err(CoreError::InvalidValue)
    }
}

fn floor_mut(doc: &mut Document, id: Id) -> Result<&mut Floor, CoreError> {
    doc.floors
        .iter_mut()
        .find(|f| f.id == id)
        .ok_or(CoreError::UnknownPlanItem)
}

fn stair_mut(doc: &mut Document, id: Id) -> Result<&mut Stair, CoreError> {
    doc.floors
        .iter_mut()
        .flat_map(|f| f.stairs.iter_mut())
        .find(|s| s.id == id)
        .ok_or(CoreError::UnknownPlanItem)
}

fn image_mut(doc: &mut Document, id: Id) -> Result<&mut PlanImage, CoreError> {
    doc.floors
        .iter_mut()
        .flat_map(|f| f.images.iter_mut())
        .find(|i| i.id == id)
        .ok_or(CoreError::UnknownPlanItem)
}

fn zone_mut(doc: &mut Document, id: Id) -> Result<&mut Zone, CoreError> {
    doc.floors
        .iter_mut()
        .flat_map(|f| f.zones.iter_mut())
        .find(|z| z.id == id)
        .ok_or(CoreError::UnknownPlanItem)
}

fn furniture_mut(doc: &mut Document, id: Id) -> Result<&mut Furniture, CoreError> {
    doc.floors
        .iter_mut()
        .flat_map(|f| f.furniture.iter_mut())
        .find(|m| m.id == id)
        .ok_or(CoreError::UnknownPlanItem)
}

fn room_mut(doc: &mut Document, id: Id) -> Result<&mut Room, CoreError> {
    doc.floors
        .iter_mut()
        .flat_map(|f| f.rooms.iter_mut())
        .find(|r| r.id == id)
        .ok_or(CoreError::UnknownPlanItem)
}

fn room_name(name: &str) -> Result<String, CoreError> {
    let name: String = name.trim().chars().take(60).collect();
    if name.is_empty() {
        return Err(CoreError::InvalidValue);
    }
    Ok(name)
}

/// Most intermediate switches in one two-way chain.
pub const MAX_INTERMEDIATES: u8 = 4;

/// A length typed by hand: from 1 m to `MAX_LENGTH_M`, or unknown.
pub fn length_ok(length_m: Option<u32>) -> bool {
    length_m.is_none_or(|m| (1..=MAX_LENGTH_M).contains(&m))
}

/// A point's own cable: known type, section and laying, and a sensible length.
pub fn segment_ok(s: &Segment) -> bool {
    catalog::CABLES.contains(&s.cable.as_str())
        && SECTIONS_X10.contains(&s.section_x10)
        && catalog::laying_ok(&s.laying, s.in_conduit)
        && length_ok(s.length_m)
}

/// A board name as typed: without control characters, trimmed, at most `MAX_BOARD_NAME` characters, not empty.
fn board_name(name: &str) -> Result<String, CoreError> {
    let name: String = name
        .chars()
        .filter(|c| !c.is_control())
        .collect::<String>()
        .trim()
        .chars()
        .take(MAX_BOARD_NAME)
        .collect();
    if name.is_empty() {
        return Err(CoreError::InvalidValue);
    }
    Ok(name)
}

/// A new differential with its default settings, last in `doc.differentials`.
fn add_differential(
    doc: &mut Document,
    parent: Option<Id>,
    board: Option<Id>,
) -> Result<(), CoreError> {
    let main = doc.main_board();
    let board = match parent {
        Some(p) => {
            let parent = doc.differential(p).ok_or(CoreError::UnknownDifferential)?;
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
    let has_300 = doc
        .differentials
        .iter()
        .any(|d| d.parent.is_none() && d.board == main && d.sensitivity_ma > 30);
    let sensitivity_ma = if parent.is_some() || has_300 || board != main {
        30
    } else {
        300
    };
    let id = doc.fresh_id();
    doc.differentials.push(Differential {
        id,
        sensitivity_ma,
        kind: DifferentialType::A,
        rating_a: 40,
        parent,
        board,
        name: String::new(),
    });
    Ok(())
}

/// Where a differential goes in `doc.differentials` to stand at position `at` among its siblings (the heads of
/// `board`, or the differentials under `parent`): before the one now there, or right after the last one.
fn differential_slot(doc: &Document, board: Id, parent: Option<Id>, at: usize) -> Option<usize> {
    let of: Vec<usize> = doc
        .differentials
        .iter()
        .enumerate()
        .filter(|(_, d)| d.board == board && d.parent == parent)
        .map(|(i, _)| i)
        .collect();
    if at > of.len() {
        return None;
    }
    Some(match of.get(at) {
        Some(&i) => i,
        None => of.last().map_or(doc.differentials.len(), |&i| i + 1),
    })
}

/// Where a circuit goes in `doc.circuits` to stand at position `at` among the circuits of `holder`: before the
/// one now there, or right after the last one. `None` when `at` is beyond their number.
fn circuit_slot(doc: &Document, holder: Id, at: usize) -> Option<usize> {
    let of: Vec<usize> = doc
        .circuits
        .iter()
        .enumerate()
        .filter(|(_, c)| c.differential == holder)
        .map(|(i, _)| i)
        .collect();
    if at > of.len() {
        return None;
    }
    Some(match of.get(at) {
        Some(&i) => i,
        None => of.last().map_or(doc.circuits.len(), |&i| i + 1),
    })
}

/// A note as typed: spaces at either end dropped, at most `MAX_NOTE_CHARS` characters, a single line of text. A
/// control character (a line break, a tab, an escape…) or a line or paragraph separator is refused, never
/// replaced: the note is plain text, never anything else.
pub fn clean_note(note: &str) -> Result<String, CoreError> {
    clean_name(note, MAX_NOTE_CHARS)
}

/// A short free text of one line: spaces at either end dropped, at most `max` characters, no control character.
pub fn clean_name(text: &str, max: usize) -> Result<String, CoreError> {
    let text = text.trim();
    if text.chars().count() > max
        || text
            .chars()
            .any(|c| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}'))
    {
        return Err(CoreError::InvalidValue);
    }
    Ok(text.to_string())
}

/// Most branches on one circuit.
pub const MAX_BRANCHES: usize = 64;

/// A new element of `kind`, under a fresh identifier.
fn new_item(doc: &mut Document, kind: &str) -> Result<Point, CoreError> {
    catalog::kind(kind).ok_or(CoreError::UnknownKind)?;
    let id = doc.fresh_id();
    Ok(Point::new(id, kind))
}

/// A new branch holding one element of `kind`, at position `at` of the circuit (`at` already checked).
fn add_branch(doc: &mut Document, circuit: Id, kind: &str, at: usize) -> Result<(), CoreError> {
    // The feed of a sub-board carries the board, nothing else.
    if doc.fed_board(circuit).is_some() {
        return Err(CoreError::BoardInUse);
    }
    if doc
        .circuit(circuit)
        .ok_or(CoreError::UnknownCircuit)?
        .branches
        .len()
        >= MAX_BRANCHES
    {
        return Err(CoreError::CircuitFull);
    }
    let p = new_item(doc, kind)?;
    let id = doc.fresh_id();
    doc.circuit_mut(circuit)
        .ok_or(CoreError::UnknownCircuit)?
        .branches
        .insert(at, Branch::new(id, vec![p]));
    Ok(())
}

/// A new element of `kind` at position `at` of the branch (`at` already checked).
fn add_item(doc: &mut Document, branch: Id, kind: &str, at: usize) -> Result<(), CoreError> {
    if doc
        .branch(branch)
        .ok_or(CoreError::UnknownBranch)?
        .items
        .len()
        >= MAX_ITEMS
    {
        return Err(CoreError::BranchFull);
    }
    let p = new_item(doc, kind)?;
    doc.branch_mut(branch)
        .ok_or(CoreError::UnknownBranch)?
        .items
        .insert(at, p);
    Ok(())
}

/// The run of elements that `point` moves with: itself alone, or (`group`) the group the control `point` leads.
/// Answers its branch and its place on it, `start..end`.
fn run_of(doc: &Document, point: Id, group: bool) -> Result<(Id, usize, usize), CoreError> {
    let b = doc.branch_of(point).ok_or(CoreError::UnknownPoint)?;
    if !group {
        let j = b
            .items
            .iter()
            .position(|p| p.id == point)
            .ok_or(CoreError::UnknownPoint)?;
        return Ok((b.id, j, j + 1));
    }
    let sp = b.span_of_control(point).ok_or(CoreError::InvalidValue)?;
    Ok((b.id, sp.start, sp.end))
}

/// Takes `start..end` out of the branch; the branch goes when it is left empty.
fn take_run(
    doc: &mut Document,
    branch: Id,
    start: usize,
    end: usize,
) -> Result<Vec<Point>, CoreError> {
    let c = doc
        .circuits
        .iter_mut()
        .find(|c| c.branches.iter().any(|b| b.id == branch))
        .ok_or(CoreError::UnknownBranch)?;
    let j = c
        .branches
        .iter()
        .position(|b| b.id == branch)
        .ok_or(CoreError::UnknownBranch)?;
    let run: Vec<Point> = c.branches[j].items.drain(start..end).collect();
    if c.branches[j].items.is_empty() {
        c.branches.remove(j);
    }
    Ok(run)
}

/// Moves the run of `point` (`run_of`) into `branch`, before the element now at `at`. Dropped onto itself, nothing
/// moves. A branch left empty goes.
fn move_run(
    doc: &mut Document,
    point: Id,
    group: bool,
    branch: Id,
    mut at: usize,
) -> Result<(), CoreError> {
    let (from, start, end) = run_of(doc, point, group)?;
    let target = doc.branch(branch).ok_or(CoreError::UnknownBranch)?;
    if at > target.items.len() {
        return Err(CoreError::InvalidValue);
    }
    if from == branch {
        if (start..=end).contains(&at) {
            return Ok(());
        }
        if at > end {
            at -= end - start;
        }
    } else if target.items.len() + (end - start) > MAX_ITEMS {
        return Err(CoreError::BranchFull);
    }
    let run = take_run(doc, from, start, end)?;
    // Another branch emptied by `take_run` is never `branch`: it still exists.
    doc.branch_mut(branch)
        .ok_or(CoreError::UnknownBranch)?
        .items
        .splice(at..at, run);
    Ok(())
}

/// Takes the run of `point` out of its branch into a new branch at position `at` of `circuit`. A branch left empty
/// goes; the places after it in the same circuit move up.
fn detach_run(
    doc: &mut Document,
    point: Id,
    group: bool,
    circuit: Id,
    mut at: usize,
) -> Result<(), CoreError> {
    if doc.fed_board(circuit).is_some() {
        return Err(CoreError::BoardInUse);
    }
    let (from, start, end) = run_of(doc, point, group)?;
    let c = doc.circuit(circuit).ok_or(CoreError::UnknownCircuit)?;
    if at > c.branches.len() {
        return Err(CoreError::InvalidValue);
    }
    let here = c.branches.iter().position(|b| b.id == from);
    let emptied = here.is_some_and(|j| start == 0 && end == c.branches[j].items.len());
    if emptied && here.is_some_and(|j| j < at) {
        at -= 1;
    }
    if c.branches.len() - usize::from(emptied) >= MAX_BRANCHES {
        return Err(CoreError::CircuitFull);
    }
    let run = take_run(doc, from, start, end)?;
    let id = doc.fresh_id();
    doc.circuit_mut(circuit)
        .ok_or(CoreError::UnknownCircuit)?
        .branches
        .insert(at, Branch::new(id, run));
    Ok(())
}

/// Takes the element out of its branch; the branch goes when it is left empty.
fn take_item(doc: &mut Document, point: Id) -> Result<Point, CoreError> {
    let c = doc
        .circuits
        .iter_mut()
        .find(|c| c.items().any(|p| p.id == point))
        .ok_or(CoreError::UnknownPoint)?;
    let j = c
        .branches
        .iter()
        .position(|b| b.items.iter().any(|p| p.id == point))
        .ok_or(CoreError::UnknownPoint)?;
    let k = c.branches[j]
        .items
        .iter()
        .position(|p| p.id == point)
        .ok_or(CoreError::UnknownPoint)?;
    let p = c.branches[j].items.remove(k);
    if c.branches[j].items.is_empty() {
        c.branches.remove(j);
    }
    Ok(p)
}

/// New identifiers for a copied branch and its elements.
fn renew_ids(doc: &mut Document, b: &mut Branch) {
    b.id = doc.fresh_id();
    for p in &mut b.items {
        p.id = doc.fresh_id();
    }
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
        run(
            doc,
            Command::AddCircuit {
                differential: holder,
            },
        );
        let id = doc.circuits.last().unwrap().id;
        if let Some(kind) = kind {
            run(
                doc,
                Command::AddBranch {
                    circuit: id,
                    kind: kind.into(),
                },
            );
        }
        id
    }

    /// A feed on `holder` and the sub-board it feeds.
    fn sub_board(doc: &mut Document, holder: Id, name: &str) -> (Id, Id) {
        let feed = circuit(doc, holder, None);
        run(
            doc,
            Command::SetSection {
                circuit: feed,
                section_x10: 100,
            },
        );
        run(
            doc,
            Command::SetBreaker {
                circuit: feed,
                amps: 40,
            },
        );
        run(
            doc,
            Command::AddBoard {
                circuit: feed,
                name: name.into(),
            },
        );
        (feed, doc.boards.last().unwrap().id)
    }

    /// The branch holding `point`.
    fn branch(doc: &Document, point: Id) -> Id {
        doc.branch_of(point).unwrap().id
    }

    /// The branches of circuit `c`, each as the identifiers of its elements.
    fn shape(doc: &Document, c: Id) -> Vec<Vec<Id>> {
        doc.circuit(c)
            .unwrap()
            .branches
            .iter()
            .map(|b| b.items.iter().map(|p| p.id).collect())
            .collect()
    }

    fn codes(doc: &Document) -> Vec<&'static str> {
        rules::check(doc)
            .into_iter()
            .filter(|f| !rules::of_the_dossier(f.code))
            .map(|f| f.code)
            .collect()
    }

    #[test]
    fn a_feed_carries_its_board_and_nothing_else() {
        let mut doc = Document::new();
        let d = child(&doc);
        let busy = circuit(&mut doc, d, Some("socket"));
        assert_eq!(
            apply(
                &mut doc,
                &Command::AddBoard {
                    circuit: busy,
                    name: "Garage".into()
                }
            ),
            Err(CoreError::BoardInUse)
        );
        let (feed, board) = sub_board(&mut doc, d, "Garage");
        assert_eq!(
            apply(
                &mut doc,
                &Command::AddBranch {
                    circuit: feed,
                    kind: "socket".into()
                }
            ),
            Err(CoreError::BoardInUse)
        );
        assert_eq!(
            apply(
                &mut doc,
                &Command::AddBoard {
                    circuit: feed,
                    name: "Atelier".into()
                }
            ),
            Err(CoreError::BoardInUse)
        );
        assert_eq!(
            apply(&mut doc, &Command::RemoveCircuit { circuit: feed }),
            Err(CoreError::BoardInUse)
        );
        let other = circuit(&mut doc, d, None);
        assert_eq!(
            apply(
                &mut doc,
                &Command::AddBoard {
                    circuit: other,
                    name: "garage".into()
                }
            ),
            Err(CoreError::InvalidValue),
            "names are told apart"
        );
        // A circuit hangs right on the sub-board's feed; the sub-board can only go once empty.
        let c = circuit(&mut doc, board, Some("socket"));
        assert_eq!(doc.board_of(doc.circuit(c).unwrap()), Some(board));
        assert_eq!(
            apply(&mut doc, &Command::RemoveBoard { board }),
            Err(CoreError::BoardInUse)
        );
        run(&mut doc, Command::RemoveCircuit { circuit: c });
        run(&mut doc, Command::RemoveBoard { board });
        assert!(doc.fed_board(feed).is_none());
        let main = doc.main_board();
        assert_eq!(
            apply(&mut doc, &Command::RemoveBoard { board: main }),
            Err(CoreError::BoardInUse)
        );
        assert_eq!(
            apply(&mut doc, &Command::AddCircuit { differential: main }),
            Err(CoreError::UnknownDifferential),
            "nothing before the general differential"
        );
    }

    #[test]
    fn boards_nest_three_levels_deep_at_most() {
        let mut doc = Document::new();
        let (_, b1) = sub_board(&mut doc, child_of_new(), "TD1");
        let (_, b2) = sub_board(&mut doc, b1, "TD2");
        let (_, b3) = sub_board(&mut doc, b2, "TD3");
        let feed = circuit(&mut doc, b3, None);
        assert_eq!(
            apply(
                &mut doc,
                &Command::AddBoard {
                    circuit: feed,
                    name: "TD4".into()
                }
            ),
            Err(CoreError::TooManyBoards)
        );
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
        let letters: Vec<&str> = [a, feed, c, in_sub]
            .iter()
            .map(|id| l.circuits[id].as_str())
            .collect();
        assert_eq!(letters, ["A", "B", "C", "D"]);
        assert_eq!(l.boards[&board], "Garage");
    }

    #[test]
    fn a_reference_house_with_four_sub_boards_on_three_levels() {
        // The structure of the real plan studied in docs/07-releve-trikker.md, section 8.
        let mut doc = Document::new();
        run(
            &mut doc,
            Command::SetNetwork {
                network: Network::Tri230,
            },
        );
        let d = child(&doc);
        circuit(&mut doc, d, Some("socket"));
        let (_, garage) = sub_board(&mut doc, d, "Garage");
        let (_, attic) = sub_board(&mut doc, d, "Grenier");
        let (_, workshop) = sub_board(&mut doc, garage, "Atelier");
        let (_, pool) = sub_board(&mut doc, workshop, "Piscine");
        for b in [garage, attic, workshop, pool] {
            circuit(&mut doc, b, Some("socket"));
        }
        let order: Vec<&str> = doc
            .ordered_boards()
            .iter()
            .map(|b| b.name.as_str())
            .collect();
        assert_eq!(
            order,
            ["", "Garage", "Atelier", "Piscine", "Grenier"],
            "depth first, in the order of the feeds"
        );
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
        assert!(rules::check(&doc)
            .iter()
            .any(|f| f.code == "needs_30ma" && f.circuit == Some(bare)));
        run(&mut doc, Command::RemoveCircuit { circuit: bare });
        run(
            &mut doc,
            Command::AddDifferential {
                parent: None,
                board: Some(behind_300),
            },
        );
        let sub_30 = doc.differentials.last().unwrap();
        assert_eq!((sub_30.sensitivity_ma, sub_30.board), (30, behind_300));
        let sub_30 = sub_30.id;
        // A low rating at the head of a sub-board is not the head of the installation (5.3.5.3 a).
        run(
            &mut doc,
            Command::SetDifferential {
                differential: sub_30,
                sensitivity_ma: 30,
                kind: DifferentialType::A,
                rating_a: 25,
            },
        );
        circuit(&mut doc, sub_30, Some("socket"));
        assert!(codes(&doc).is_empty(), "{:?}", codes(&doc));
    }

    /// A house of a real project: the 300 mA head, a sub-board for the floor with a 30 mA at its head, and under it
    /// a sub-board for the bathroom with a 10 mA at its head. Three levels of residual current devices, through
    /// sub-boards.
    #[test]
    fn three_levels_of_differentials_go_through_sub_boards() {
        let mut doc = Document::new();
        let head = doc.differentials[0].id;
        let (_, floor) = sub_board(&mut doc, head, "Étage");
        run(
            &mut doc,
            Command::AddDifferential {
                parent: None,
                board: Some(floor),
            },
        );
        let d30 = doc.differentials.last().unwrap().id;
        circuit(&mut doc, d30, Some("socket"));
        let (_, bath) = sub_board(&mut doc, d30, "Salle de bain");
        run(
            &mut doc,
            Command::AddDifferential {
                parent: None,
                board: Some(bath),
            },
        );
        let d10 = doc.differentials.last().unwrap().id;
        run(
            &mut doc,
            Command::SetDifferential {
                differential: d10,
                sensitivity_ma: 10,
                kind: DifferentialType::A,
                rating_a: 40,
            },
        );
        let bath_sockets = circuit(&mut doc, d10, Some("socket"));
        let ups: Vec<u32> = doc
            .upstream(doc.circuit(bath_sockets).unwrap())
            .iter()
            .map(|d| d.sensitivity_ma)
            .collect();
        assert_eq!(ups, vec![10, 30, 300]);
        assert!(codes(&doc).is_empty(), "{:?}", codes(&doc));
    }

    #[test]
    fn a_differential_takes_a_name_but_never_a_lone_capital() {
        let mut doc = Document::new();
        let d = child(&doc);
        run(
            &mut doc,
            Command::RenameDifferential {
                differential: d,
                name: "  RDC ".into(),
            },
        );
        assert_eq!(doc.differential(d).unwrap().name, "RDC");
        for bad in ["B", "x".repeat(41).as_str(), "RDC\nétage"] {
            assert_eq!(
                apply(
                    &mut doc,
                    &Command::RenameDifferential {
                        differential: d,
                        name: bad.into()
                    }
                ),
                Err(CoreError::InvalidValue),
                "{bad}"
            );
        }
        let scene = layout::unifilaire(&doc, &labels::compute(&doc));
        assert!(scene.texts.iter().any(|t| t.text == "RDC"), "written by it");
        let back = file::read(&file::write(&doc)).unwrap();
        assert_eq!(back.differential(d).unwrap().name, "RDC");
        run(
            &mut doc,
            Command::RenameDifferential {
                differential: d,
                name: String::new(),
            },
        );
        assert!(
            serde_json::to_value(doc.differential(d).unwrap())
                .unwrap()
                .get("name")
                .is_none(),
            "not written while empty"
        );
    }

    #[test]
    fn a_conduit_material_needs_a_cable_in_a_conduit_and_goes_before_the_cable() {
        let mut doc = Document::new();
        let c = circuit(&mut doc, child_of_new(), Some("socket"));
        assert_eq!(
            apply(
                &mut doc,
                &Command::SetConduit {
                    circuit: c,
                    conduit: Some("icta".into())
                }
            ),
            Err(CoreError::InvalidValue),
            "embedded, not in a conduit"
        );
        run(
            &mut doc,
            Command::SetInConduit {
                circuit: c,
                on: true,
            },
        );
        assert_eq!(
            apply(
                &mut doc,
                &Command::SetConduit {
                    circuit: c,
                    conduit: Some("pvc".into())
                }
            ),
            Err(CoreError::InvalidValue)
        );
        run(
            &mut doc,
            Command::SetConduit {
                circuit: c,
                conduit: Some("icta".into()),
            },
        );
        run(
            &mut doc,
            Command::SetFireClass {
                circuit: c,
                fire_class: Some("Cca".into()),
            },
        );
        assert_eq!(
            layout::cable_text(&doc, doc.circuit(c).unwrap()),
            "ICTA - XVB 3G2,5 Cca"
        );
        run(
            &mut doc,
            Command::SetConduit {
                circuit: c,
                conduit: Some("rigid".into()),
            },
        );
        assert!(
            layout::unifilaire(&doc, &labels::compute(&doc))
                .legend
                .contains(&"conduit_rigid".to_string()),
            "RIG explained"
        );
        run(
            &mut doc,
            Command::SetInConduit {
                circuit: c,
                on: false,
            },
        );
        assert_eq!(
            doc.circuit(c).unwrap().conduit,
            None,
            "out of a conduit, no material"
        );
    }

    #[test]
    fn any_laying_but_overhead_can_be_in_a_conduit() {
        let mut doc = Document::new();
        let c = circuit(&mut doc, child_of_new(), Some("socket"));
        for laying in ["embedded", "surface", "buried"] {
            run(
                &mut doc,
                Command::SetLaying {
                    circuit: c,
                    laying: laying.into(),
                },
            );
            run(
                &mut doc,
                Command::SetInConduit {
                    circuit: c,
                    on: true,
                },
            );
            let got = doc.circuit(c).unwrap();
            assert_eq!(
                (got.laying.as_str(), got.in_conduit),
                (laying, true),
                "the laying stays, the conduit is added"
            );
            // Only C8 is of table 2.23; the laying's marks with the circle of C4 are explained in the legend.
            let legend = layout::unifilaire(&doc, &labels::compute(&doc)).legend;
            assert_eq!(
                legend.iter().any(|k| k.starts_with("laying_")),
                laying != "embedded",
                "{laying}"
            );
        }
        run(
            &mut doc,
            Command::SetConduit {
                circuit: c,
                conduit: Some("rigid".into()),
            },
        );
        // Overhead: never in a conduit; choosing it takes the conduit and its material away.
        run(
            &mut doc,
            Command::SetLaying {
                circuit: c,
                laying: "overhead".into(),
            },
        );
        let got = doc.circuit(c).unwrap();
        assert_eq!((got.in_conduit, got.conduit.as_deref()), (false, None));
        assert_eq!(
            apply(
                &mut doc,
                &Command::SetInConduit {
                    circuit: c,
                    on: true
                }
            ),
            Err(CoreError::InvalidValue)
        );
        assert!(!segment_ok(&Segment {
            in_conduit: true,
            laying: "overhead".into(),
            ..segment("XVB", 25)
        }));
        assert!(segment_ok(&Segment {
            in_conduit: true,
            laying: "buried".into(),
            ..segment("XVB", 25)
        }));
    }

    #[test]
    fn a_light_can_be_waterproof_and_is_then_explained_in_the_legend() {
        let mut doc = Document::new();
        let c = circuit(&mut doc, child_of_new(), Some("spot"));
        let p = doc.circuit(c).unwrap().points()[0].id;
        run(
            &mut doc,
            Command::SetSocketOption {
                point: p,
                option: "waterproof".into(),
                on: true,
            },
        );
        assert_eq!(
            apply(
                &mut doc,
                &Command::SetSocketOption {
                    point: p,
                    option: "earth".into(),
                    on: false
                }
            ),
            Err(CoreError::InvalidValue),
            "only waterproof"
        );
        let scene = layout::unifilaire(&doc, &labels::compute(&doc));
        assert!(scene
            .symbols
            .iter()
            .any(|s| s.kind == "spot" && s.opts == "w"));
        assert!(scene.legend.contains(&"spot:w".to_string()));
        assert!(crate::symbols::for_document(&doc)
            .get("spot:w")
            .is_some_and(|d| d.contains(">h</text>")));
        assert_eq!(file::read(&file::write(&doc)).unwrap(), doc);
        // A switch cannot be waterproof.
        let s = circuit(&mut doc, child_of_new(), Some("control_switch"));
        let sw = doc.circuit(s).unwrap().branches[0].items[0].id;
        assert_eq!(
            apply(
                &mut doc,
                &Command::SetSocketOption {
                    point: sw,
                    option: "waterproof".into(),
                    on: true
                }
            ),
            Err(CoreError::InvalidValue)
        );
    }

    #[test]
    fn the_bipolar_dimmer_and_the_beacon_are_in_the_catalogue() {
        let mut doc = Document::new();
        let c = circuit(&mut doc, child_of_new(), Some("beacon"));
        let b = doc.circuit(c).unwrap().branches[0].id;
        run(
            &mut doc,
            Command::InsertItem {
                branch: b,
                kind: "control_dimmer_bipolar".into(),
                at: 0,
            },
        );
        let scene = layout::unifilaire(&doc, &labels::compute(&doc));
        assert!(scene.legend.contains(&"control_dimmer_bipolar".to_string()));
        assert!(
            !scene.legend.contains(&"beacon".to_string()),
            "a light point (G1) with its word"
        );
        assert!(scene.texts.iter().any(|t| t.key == Some("mention.beacon")));
        assert!(
            !codes(&doc).contains(&"light_without_switch"),
            "{:?}",
            codes(&doc)
        );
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
                run(
                    &mut doc,
                    Command::AddDifferential {
                        parent: None,
                        board: Some(board),
                    },
                );
                doc.differentials.last().unwrap().id
            } else {
                board
            };
            for _ in 0..in_sub {
                circuit(&mut doc, holder, Some("socket"));
            }
            rules::check(&doc)
                .into_iter()
                .filter(|f| f.differential == Some(d))
                .map(|f| (f.code, f.value))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            build(3, false),
            [],
            "5 + 3: the feed is not a final circuit"
        );
        assert_eq!(build(4, false), [("too_many_circuits", 9)]);
        assert_eq!(
            build(6, true),
            [("too_many_circuits_downstream", 11)],
            "an open question: a warning"
        );
    }

    #[test]
    fn a_feed_is_checked_against_its_cable_and_the_board_against_its_feed() {
        let mut doc = Document::new();
        let (feed, board) = sub_board(&mut doc, child_of_new(), "Garage");
        run(
            &mut doc,
            Command::SetSection {
                circuit: feed,
                section_x10: 60,
            },
        );
        run(
            &mut doc,
            Command::SetBreaker {
                circuit: feed,
                amps: 50,
            },
        );
        assert!(rules::check(&doc)
            .iter()
            .any(|f| f.code == "breaker_too_high" && f.circuit == Some(feed) && f.limit == 40));
        run(
            &mut doc,
            Command::SetSection {
                circuit: feed,
                section_x10: 160,
            },
        );
        run(
            &mut doc,
            Command::SetBreaker {
                circuit: feed,
                amps: 80,
            },
        );
        assert!(
            !codes(&doc).contains(&"breaker_too_high"),
            "16 mm², 80 A: the limit"
        );
        run(
            &mut doc,
            Command::SetBreaker {
                circuit: feed,
                amps: 25,
            },
        );
        let c = circuit(&mut doc, board, Some("socket"));
        run(
            &mut doc,
            Command::SetSection {
                circuit: c,
                section_x10: 60,
            },
        );
        run(
            &mut doc,
            Command::SetBreaker {
                circuit: c,
                amps: 32,
            },
        );
        let advice = rules::check(&doc)
            .into_iter()
            .find(|f| f.code == "breaker_above_feed")
            .unwrap();
        assert_eq!(
            (advice.severity, advice.value, advice.limit, advice.verified),
            (rules::Severity::Warning, 32, 25, false)
        );
        run(
            &mut doc,
            Command::SetBreaker {
                circuit: c,
                amps: 25,
            },
        );
        assert!(
            !codes(&doc).contains(&"breaker_above_feed"),
            "equal ratings: nothing to say"
        );
    }

    #[test]
    fn a_charging_point_keeps_its_30ma_to_itself_across_boards() {
        let mut doc = Document::new();
        let d = child(&doc);
        let (_, board) = sub_board(&mut doc, d, "Garage");
        run(
            &mut doc,
            Command::AddDifferential {
                parent: None,
                board: Some(board),
            },
        );
        let own = doc.differentials.last().unwrap().id;
        run(
            &mut doc,
            Command::SetDifferential {
                differential: own,
                sensitivity_ma: 30,
                kind: DifferentialType::B,
                rating_a: 40,
            },
        );
        let charger = circuit(&mut doc, own, Some("charger"));
        circuit(&mut doc, d, Some("socket"));
        assert!(
            !codes(&doc).contains(&"charger_own_differential"),
            "its own 30 mA in the sub-board"
        );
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
        let refs = |p: &layout::Scene| {
            p.texts
                .iter()
                .filter_map(|t| t.page_ref.clone())
                .collect::<Vec<_>>()
        };
        assert!(refs(&pages[0])
            .iter()
            .any(|r| r.key == Some("ref.board") && r.page == 2 && r.detail == "Garage"));
        assert!(refs(&pages[1])
            .iter()
            .any(|r| r.key == Some("ref.feed") && r.page == 1 && r.detail == l.circuits[&feed]));
        assert!(
            pages[1].symbols.iter().all(|s| s.kind != "meter"),
            "the meter is on the main board's sheet"
        );
        // While editing, both boards follow each other, each with its "+" on its supply line.
        let scene = layout::unifilaire(&doc, &l);
        assert!(scene
            .plus
            .iter()
            .any(|p| p.target.t == "board" && p.target.id == board && p.y == 30.0));
        assert!(scene.plus.iter().any(|p| p.target.t == "meter"));
    }

    #[test]
    fn the_supply_cable_is_written_and_checked() {
        let mut doc = Document::new();
        assert_eq!(layout::supply_text(&doc), "XVB 4X10");
        let supply = Supply {
            cable: "EXVB".into(),
            section_x10: 160,
            laying: "surface".into(),
            meter_a: Some(40),
            ..Supply::default()
        };
        run(
            &mut doc,
            Command::SetSupply {
                supply: supply.clone(),
            },
        );
        let scene = layout::unifilaire(&doc, &labels::compute(&doc));
        assert!(
            scene.texts.iter().any(|t| t.text == "EXVB 4X16")
                && scene.texts.iter().any(|t| t.text == "In=40A")
        );
        assert_eq!(
            apply(
                &mut doc,
                &Command::SetSupply {
                    supply: Supply {
                        section_x10: 15,
                        ..supply
                    }
                }
            ),
            Err(CoreError::InvalidValue)
        );
    }

    #[test]
    fn the_whole_supply_is_set_at_once_and_checked() {
        let mut doc = Document::new();
        let full = Supply {
            conductors: Some(4),
            fire_class: Some("Cca".into()),
            street: Some(StreetCable {
                cable: "EXVB".into(),
                section_x10: 100,
                conductors: Some(4),
                laying: "buried".into(),
                in_conduit: false,
            }),
            meter_breaking_ka_x10: Some(100),
            meter_a: Some(40),
            earth_ohm_x10: Some(304),
            ..Supply::default()
        };
        run(
            &mut doc,
            Command::SetSupply {
                supply: full.clone(),
            },
        );
        assert_eq!(doc.supply, full);
        let bad = [
            Supply {
                conductors: Some(7),
                ..full.clone()
            },
            Supply {
                fire_class: Some("Xca".into()),
                ..full.clone()
            },
            Supply {
                street: Some(StreetCable {
                    cable: "ABC".into(),
                    ..full.street.clone().unwrap()
                }),
                ..full.clone()
            },
            Supply {
                street: Some(StreetCable {
                    laying: "nowhere".into(),
                    ..full.street.clone().unwrap()
                }),
                ..full.clone()
            },
            Supply {
                street: Some(StreetCable {
                    section_x10: 15,
                    ..full.street.clone().unwrap()
                }),
                ..full.clone()
            },
            Supply {
                laying: "overhead".into(),
                in_conduit: true,
                ..full.clone()
            },
            Supply {
                meter_breaking_ka_x10: Some(45),
                ..full.clone()
            },
            Supply {
                earth_ohm_x10: Some(0),
                ..full.clone()
            },
            Supply {
                earth_ohm_x10: Some(MAX_EARTH_OHM_X10 + 1),
                ..full.clone()
            },
        ];
        for b in bad {
            assert_eq!(
                apply(&mut doc, &Command::SetSupply { supply: b.clone() }),
                Err(CoreError::InvalidValue),
                "{b:?}"
            );
        }
        assert_eq!(doc.supply, full, "a refused value changes nothing");
    }

    #[test]
    fn a_board_tree_no_command_would_produce_is_a_damaged_file() {
        let mut doc = Document::new();
        let (feed, board) = sub_board(&mut doc, child_of_new(), "Garage");
        let in_sub = circuit(&mut doc, board, Some("socket"));
        let main = doc.main_board();
        let broken: Vec<Box<dyn Fn(&mut Document)>> = vec![
            // A feed with points.
            Box::new(move |d| {
                d.circuit_mut(feed)
                    .unwrap()
                    .push_alone(Point::new(900, "socket"))
            }),
            // The sub-board fed by one of its own circuits.
            Box::new(move |d| d.boards[1].feed = Some(in_sub)),
            // A second main board.
            Box::new(|d| d.boards[1].feed = None),
            // A circuit right on the main board, before the general differential.
            Box::new(move |d| d.circuit_mut(in_sub).unwrap().differential = main),
            // A differential under a parent of another board.
            Box::new(move |d| {
                let parent = d.differentials[0].id;
                d.differentials.push(Differential {
                    id: 901,
                    sensitivity_ma: 30,
                    kind: DifferentialType::A,
                    rating_a: 40,
                    parent: Some(parent),
                    board,
                    name: String::new(),
                });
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
            assert_eq!(
                file::validate(&bad),
                Err(CoreError::FileDamaged),
                "case {i}"
            );
        }
    }

    fn finding(doc: &Document, code: &str) -> Option<rules::Finding> {
        rules::check(doc).into_iter().find(|f| f.code == code)
    }

    fn segment(cable: &str, section_x10: u32) -> Segment {
        Segment {
            cable: cable.into(),
            section_x10,
            laying: "embedded".into(),
            in_conduit: false,
            length_m: Some(18),
        }
    }

    #[test]
    fn the_breaker_protects_the_smallest_section_of_the_run() {
        let mut doc = Document::new();
        let c = circuit(&mut doc, child_of_new(), Some("light"));
        run(
            &mut doc,
            Command::AddBranch {
                circuit: c,
                kind: "light".into(),
            },
        );
        let far = doc.circuit(c).unwrap().points()[1].id;
        assert!(
            finding(&doc, "breaker_too_high").is_none(),
            "C20 on 2.5 mm²"
        );
        let far = branch(&doc, far);
        run(
            &mut doc,
            Command::SetSegment {
                branch: far,
                segment: Some(segment("XVB", 15)),
            },
        );
        let f = finding(&doc, "breaker_too_high").unwrap();
        assert_eq!(
            (f.value, f.limit),
            (20, 16),
            "a 1.5 mm² stretch limits the breaker"
        );
        run(
            &mut doc,
            Command::SetBreaker {
                circuit: c,
                amps: 16,
            },
        );
        assert!(
            finding(&doc, "breaker_too_high").is_none(),
            "16 A: the limit"
        );
        // Lighting alone may be 1.5 mm²; a socket on the circuit asks 2.5 mm² on every stretch (table 5.1).
        assert!(finding(&doc, "socket_section_too_small").is_none());
        run(
            &mut doc,
            Command::AddBranch {
                circuit: c,
                kind: "socket".into(),
            },
        );
        assert_eq!(finding(&doc, "socket_section_too_small").unwrap().value, 15);
        run(
            &mut doc,
            Command::SetSegment {
                branch: far,
                segment: None,
            },
        );
        assert!(finding(&doc, "socket_section_too_small").is_none());
        assert_eq!(
            apply(
                &mut doc,
                &Command::SetSegment {
                    branch: far,
                    segment: Some(segment("XYZ", 25))
                }
            ),
            Err(CoreError::InvalidValue)
        );
    }

    #[test]
    fn a_combined_breaker_is_the_circuit_s_own_differential() {
        let mut doc = Document::new();
        let head = doc.differentials[0].id;
        let charger = circuit(&mut doc, head, Some("charger"));
        assert!(
            finding(&doc, "charger_own_differential").is_some(),
            "behind the 300 mA alone"
        );
        run(
            &mut doc,
            Command::SetRcbo {
                circuit: charger,
                rcd: Some(Rcd {
                    sensitivity_ma: 30,
                    kind: DifferentialType::B,
                }),
            },
        );
        assert!(
            finding(&doc, "charger_own_differential").is_none()
                && finding(&doc, "needs_30ma").is_none()
        );
        // It counts for itself, not among the eight of the 30 mA above it.
        let d = child(&doc);
        for _ in 0..8 {
            circuit(&mut doc, d, Some("socket"));
        }
        let own = circuit(&mut doc, d, Some("socket"));
        assert_eq!(finding(&doc, "too_many_circuits").map(|f| f.value), Some(9));
        run(
            &mut doc,
            Command::SetRcbo {
                circuit: own,
                rcd: Some(Rcd {
                    sensitivity_ma: 30,
                    kind: DifferentialType::A,
                }),
            },
        );
        assert!(finding(&doc, "too_many_circuits").is_none());
        // On the diagram, in the legend and in the list.
        let l = labels::compute(&doc);
        let scene = layout::unifilaire(&doc, &l);
        assert!(
            scene.texts.iter().any(|t| t.text == "Δ0,03A type B")
                && scene.legend.contains(&String::from("rcbo"))
        );
        assert!(crate::listing::rows(&doc, &l)
            .iter()
            .any(|r| r.rcbo && r.sensitivity_ma == 30));
        // One device, one circuit: not on the feed of a sub-board.
        let (feed, _) = sub_board(&mut doc, d, "Garage");
        assert_eq!(
            apply(
                &mut doc,
                &Command::SetRcbo {
                    circuit: feed,
                    rcd: Some(Rcd {
                        sensitivity_ma: 30,
                        kind: DifferentialType::A
                    })
                }
            ),
            Err(CoreError::BoardInUse)
        );
    }

    #[test]
    fn every_cable_of_a_dwelling_has_a_protective_conductor() {
        let mut doc = Document::new();
        let c = circuit(&mut doc, child_of_new(), Some("light"));
        run(
            &mut doc,
            Command::SetSection {
                circuit: c,
                section_x10: 15,
            },
        );
        run(
            &mut doc,
            Command::SetBreaker {
                circuit: c,
                amps: 16,
            },
        );
        assert_eq!(
            layout::cable_text(&doc, doc.circuit(c).unwrap()),
            "XVB 3G1,5"
        );
        run(
            &mut doc,
            Command::SetProtectiveConductor {
                circuit: c,
                on: false,
            },
        );
        assert_eq!(
            layout::cable_text(&doc, doc.circuit(c).unwrap()),
            "XVB 2X1,5",
            "written without its earth, as 4X10 in figure 3.1"
        );
        let f = finding(&doc, "missing_protective_conductor").unwrap();
        assert_eq!(
            (f.severity, f.reference),
            (rules::Severity::Error, "5.4.3.6")
        );
    }

    #[test]
    fn conductors_fire_class_curve_and_length_are_settings_of_the_cable() {
        let mut doc = Document::new();
        let c = circuit(&mut doc, child_of_new(), Some("socket"));
        run(
            &mut doc,
            Command::SetCurve {
                circuit: c,
                curve: Curve::B,
            },
        );
        run(
            &mut doc,
            Command::SetBreakingCapacity {
                circuit: c,
                breaking_ka_x10: 60,
            },
        );
        run(
            &mut doc,
            Command::SetFireClass {
                circuit: c,
                fire_class: Some("Cca".into()),
            },
        );
        run(
            &mut doc,
            Command::SetLength {
                circuit: c,
                length_m: Some(25),
            },
        );
        let scene = layout::unifilaire(&doc, &labels::compute(&doc));
        assert!(
            scene.texts.iter().any(|t| t.text == "B20")
                && scene.texts.iter().any(|t| t.text == "XVB 3G2,5 Cca")
        );
        assert!(
            scene.texts.iter().all(|t| !t.text.contains("25 m")),
            "the length is not printed"
        );
        assert_eq!(
            apply(
                &mut doc,
                &Command::SetBreakingCapacity {
                    circuit: c,
                    breaking_ka_x10: 15
                }
            ),
            Err(CoreError::InvalidValue),
            "3 kA at least (5.3.5.5 e)"
        );
        assert_eq!(
            apply(
                &mut doc,
                &Command::SetFireClass {
                    circuit: c,
                    fire_class: Some("Zca".into())
                }
            ),
            Err(CoreError::InvalidValue)
        );
        assert_eq!(
            apply(
                &mut doc,
                &Command::SetLength {
                    circuit: c,
                    length_m: Some(0)
                }
            ),
            Err(CoreError::InvalidValue)
        );
        // Fca: only where 5.2.7.1 exempts it.
        run(
            &mut doc,
            Command::SetFireClass {
                circuit: c,
                fire_class: Some("Fca".into()),
            },
        );
        assert!(finding(&doc, "fire_class_fca").is_some());
        run(
            &mut doc,
            Command::SetLaying {
                circuit: c,
                laying: "buried".into(),
            },
        );
        assert!(finding(&doc, "fire_class_fca").is_none());
        // Three-phase with neutral in a 3G cable: fewer conductors than it needs.
        run(
            &mut doc,
            Command::SetThreePhase {
                circuit: c,
                on: true,
            },
        );
        assert!(
            finding(&doc, "conductors_inconsistent").is_none(),
            "after the network: 5G"
        );
        run(
            &mut doc,
            Command::SetConductors {
                circuit: c,
                conductors: Some(3),
            },
        );
        let f = finding(&doc, "conductors_inconsistent").unwrap();
        assert_eq!((f.value, f.limit, f.verified), (3, 5, false));
        // Everything travels in the file.
        assert_eq!(file::read(&file::write(&doc)).unwrap(), doc);
    }

    #[test]
    fn one_switch_for_two_lights_is_labelled_with_both_and_placed_once() {
        let mut doc = Document::new();
        let c = circuit(&mut doc, child_of_new(), Some("control_switch"));
        let sw = point_ids(&doc, c)[0];
        let br = branch(&doc, sw);
        run(
            &mut doc,
            Command::AddItem {
                branch: br,
                kind: "light".into(),
            },
        );
        assert_eq!(
            codes(&doc),
            ["one_lighting_circuit"],
            "a switch and its light: nothing else to say"
        );
        run(
            &mut doc,
            Command::AddItem {
                branch: br,
                kind: "spot".into(),
            },
        );
        let [_, a1, a2] = point_ids(&doc, c)[..] else {
            panic!()
        };
        let l = labels::compute(&doc);
        // The switch takes no number; each light has its own; the switch carries both.
        assert_eq!(
            (
                l.points[&a1].as_str(),
                l.points[&a2].as_str(),
                l.points[&sw].as_str()
            ),
            ("A1", "A2", "A1, A2")
        );
        // One switch symbol to place, written with both numbers, on the plan and under the switch.
        assert_eq!(crate::plan::wanted(&doc, Placed::Point { point: sw }), 1);
        let plan = crate::plan::scene(&doc, &l, &doc.floors[0]);
        assert!(plan
            .to_place
            .iter()
            .any(|t| t.what == Placed::Point { point: sw }
                && t.label == "A1, A2"
                && t.name == "kind.control_switch"));
        assert!(plan
            .to_place
            .iter()
            .any(|t| t.what == Placed::Point { point: a2 }
                && t.mention == Some("mention.spot")
                && t.drawing == "spot"));
        let scene = layout::unifilaire(&doc, &l);
        assert!(scene.texts.iter().any(|t| t.text == "A1, A2"));
        assert!(scene.texts.iter().any(|t| t.key == Some("mention.spot")));
        // A control is one symbol, nothing more.
        assert_eq!(
            apply(
                &mut doc,
                &Command::SetQuantity {
                    point: sw,
                    quantity: 2
                }
            ),
            Err(CoreError::InvalidValue)
        );
        assert_eq!(
            apply(
                &mut doc,
                &Command::SetSideBySide {
                    point: sw,
                    on: true
                }
            ),
            Err(CoreError::InvalidValue)
        );
        assert_eq!(file::read(&file::write(&doc)).unwrap(), doc);
    }

    #[test]
    fn a_switch_switches_the_lights_right_after_it_on_its_branch() {
        let mut doc = Document::new();
        let c = circuit(&mut doc, child_of_new(), Some("control_switch"));
        let br = branch(&doc, point_ids(&doc, c)[0]);
        for kind in ["control_detector", "light", "socket", "light"] {
            run(
                &mut doc,
                Command::AddItem {
                    branch: br,
                    kind: kind.into(),
                },
            );
        }
        let [sw, det, l1, socket, l2] = point_ids(&doc, c)[..] else {
            panic!()
        };
        let groups = doc.branch(br).unwrap().groups();
        assert_eq!(groups.len(), 1);
        assert_eq!(
            (groups[0].controls.clone(), groups[0].out1.clone()),
            (vec![sw, det], vec![l1]),
            "two controls in series, one light"
        );
        // The socket ends the group: the light after it is switched by nothing.
        let l = labels::compute(&doc);
        assert_eq!(
            (
                l.points[&sw].as_str(),
                l.points[&det].as_str(),
                l.points[&socket].as_str(),
                l.points[&l2].as_str()
            ),
            ("A1", "A1", "A2", "A3")
        );
        assert_eq!(
            finding(&doc, "light_without_switch").map(|f| f.value),
            Some(1)
        );
        // A light moved behind another switch is switched by it.
        run(
            &mut doc,
            Command::MoveItem {
                point: l2,
                branch: br,
                at: 3,
            },
        );
        assert_eq!(doc.branch(br).unwrap().groups()[0].out1, vec![l1, l2]);
        assert!(finding(&doc, "light_without_switch").is_none());
        assert_eq!(labels::compute(&doc).points[&sw], "A1, A2");
        // A switch with no light after it switches nothing.
        let d0 = child(&doc);
        let other = circuit(&mut doc, d0, Some("control_dimmer"));
        assert!(finding(&doc, "switch_controls_nothing").is_some());
        assert_eq!(labels::compute(&doc).points[&point_ids(&doc, other)[0]], "");
    }

    #[test]
    fn an_appliance_after_a_socket_is_plugged_into_it() {
        let mut doc = Document::new();
        let c = circuit(&mut doc, child_of_new(), Some("socket"));
        let [socket] = point_ids(&doc, c)[..] else {
            panic!()
        };
        let target = branch(&doc, socket);
        run(
            &mut doc,
            Command::AddItem {
                branch: target,
                kind: "oven".into(),
            },
        );
        let oven = point_ids(&doc, c)[1];
        let l = labels::compute(&doc);
        // No number of its own, the label of its socket; one point on its dedicated circuit.
        assert_eq!(
            (l.points[&socket].as_str(), l.points[&oven].as_str()),
            ("A", "A")
        );
        assert!(finding(&doc, "dedicated_not_alone").is_none());
        assert_eq!(
            crate::plan::wanted(&doc, Placed::Point { point: oven }),
            1,
            "placed, with the label of its socket"
        );
        // Another socket on the circuit: two points, the oven is not alone any more.
        run(
            &mut doc,
            Command::AddBranch {
                circuit: c,
                kind: "socket".into(),
            },
        );
        assert_eq!(
            finding(&doc, "dedicated_not_alone").map(|f| f.value),
            Some(2)
        );
        // An oven on a branch of its own is a point.
        let d0 = child(&doc);
        let other = circuit(&mut doc, d0, Some("oven"));
        assert_eq!(
            labels::compute(&doc).points[&point_ids(&doc, other)[0]],
            "B"
        );
    }

    #[test]
    fn a_two_way_chain_draws_and_places_each_of_its_switches() {
        let mut doc = Document::new();
        let c = circuit(&mut doc, child_of_new(), Some("control_switch"));
        let p = doc.circuit(c).unwrap().points()[0].id;
        let target = branch(&doc, p);
        run(
            &mut doc,
            Command::AddItem {
                branch: target,
                kind: "light".into(),
            },
        );
        assert_eq!(
            apply(
                &mut doc,
                &Command::SetIntermediates {
                    point: p,
                    intermediates: 2
                }
            ),
            Err(CoreError::InvalidValue),
            "a plain switch has no chain"
        );
        run(
            &mut doc,
            Command::SetSwitchKind {
                point: p,
                kind: "control_two_way".into(),
            },
        );
        let count = |doc: &Document, key: &str| {
            layout::unifilaire(doc, &labels::compute(doc))
                .symbols
                .iter()
                .filter(|s| s.kind == key)
                .count()
        };
        assert_eq!(
            (
                count(&doc, "control_two_way"),
                crate::plan::wanted(&doc, Placed::Point { point: p })
            ),
            (2, 2)
        );
        run(
            &mut doc,
            Command::SetIntermediates {
                point: p,
                intermediates: 3,
            },
        );
        assert_eq!(
            (
                count(&doc, "control_two_way"),
                count(&doc, "control_intermediate")
            ),
            (2, 3),
            "E7, E9 x 3, E7"
        );
        assert_eq!(
            crate::plan::wanted(&doc, Placed::Intermediate { point: p }),
            3
        );
        // Fewer intermediates take the extra E9 off the plan in the same step; the two E7 stay.
        let floor = doc.floors[0].id;
        for x in 0..2 {
            run(
                &mut doc,
                Command::Place {
                    floor,
                    what: Placed::Point { point: p },
                    x: 100 + x * 100,
                    y: 100,
                    angle: 0,
                },
            );
        }
        for x in 0..3 {
            run(
                &mut doc,
                Command::Place {
                    floor,
                    what: Placed::Intermediate { point: p },
                    x: 400 + x * 100,
                    y: 100,
                    angle: 0,
                },
            );
        }
        let scene = crate::plan::scene(&doc, &labels::compute(&doc), &doc.floors[0]);
        assert_eq!(
            scene
                .items
                .iter()
                .filter(|i| i.drawing == "control_intermediate")
                .count(),
            3
        );
        run(
            &mut doc,
            Command::SetIntermediates {
                point: p,
                intermediates: 1,
            },
        );
        assert_eq!(
            (
                crate::plan::placed(&doc, Placed::Point { point: p }),
                crate::plan::placed(&doc, Placed::Intermediate { point: p })
            ),
            (2, 1)
        );
        assert_eq!(
            apply(
                &mut doc,
                &Command::SetIntermediates {
                    point: p,
                    intermediates: 5
                }
            ),
            Err(CoreError::InvalidValue)
        );
        // Back to a plain switch: one symbol, its intermediates gone.
        run(
            &mut doc,
            Command::SetSwitchKind {
                point: p,
                kind: "control_switch".into(),
            },
        );
        assert_eq!(
            (
                doc.point(p).unwrap().intermediates,
                crate::plan::placed(&doc, Placed::Point { point: p }),
                crate::plan::placed(&doc, Placed::Intermediate { point: p })
            ),
            (0, 1, 0)
        );
        assert_eq!(
            apply(
                &mut doc,
                &Command::SetSwitchKind {
                    point: p,
                    kind: "socket".into()
                }
            ),
            Err(CoreError::InvalidValue)
        );
        let light = point_ids(&doc, c)[1];
        assert_eq!(
            apply(
                &mut doc,
                &Command::SetSwitchKind {
                    point: light,
                    kind: "control_switch".into()
                }
            ),
            Err(CoreError::InvalidValue)
        );
        assert_eq!(file::read(&file::write(&doc)).unwrap(), doc);
    }

    #[test]
    fn a_double_switch_has_two_outputs() {
        let mut doc = Document::new();
        let c = circuit(&mut doc, child_of_new(), Some("control_double"));
        let e6 = point_ids(&doc, c)[0];
        let br = branch(&doc, e6);
        run(
            &mut doc,
            Command::AddItem {
                branch: br,
                kind: "light".into(),
            },
        );
        assert!(
            finding(&doc, "double_switch_one_point").is_some(),
            "nothing on its second output"
        );
        run(
            &mut doc,
            Command::AddItem {
                branch: br,
                kind: "light".into(),
            },
        );
        run(
            &mut doc,
            Command::AddItem {
                branch: br,
                kind: "wall_light".into(),
            },
        );
        assert!(finding(&doc, "double_switch_one_point").is_none());
        let [_, a, b, w] = point_ids(&doc, c)[..] else {
            panic!()
        };
        let g = &doc.branch(br).unwrap().groups()[0];
        assert_eq!(
            (g.out1.clone(), g.out2.clone()),
            (vec![a], vec![b, w]),
            "the first light on output 1 by default"
        );
        run(
            &mut doc,
            Command::SetSplit {
                point: e6,
                split: 2,
            },
        );
        let g = &doc.branch(br).unwrap().groups()[0];
        assert_eq!((g.out1.clone(), g.out2.clone()), (vec![a, b], vec![w]));
        assert_eq!(labels::compute(&doc).points[&e6], "A1, A2, A3");
        // The second output is drawn on a line of its own.
        let scene = layout::unifilaire(&doc, &labels::compute(&doc));
        let y = |id: Id| {
            scene
                .hits
                .iter()
                .find(|h| h.target == layout::Target { t: "point", id })
                .unwrap()
                .y
        };
        assert_eq!((y(a), y(b), y(w) - y(a)), (y(e6), y(e6), 60.0));
        assert_eq!(
            apply(
                &mut doc,
                &Command::SetSplit {
                    point: e6,
                    split: 0
                }
            ),
            Err(CoreError::InvalidValue)
        );
        assert_eq!(
            apply(&mut doc, &Command::SetSplit { point: a, split: 1 }),
            Err(CoreError::InvalidValue)
        );
        assert_eq!(file::read(&file::write(&doc)).unwrap(), doc);
    }

    fn point_ids(doc: &Document, c: Id) -> Vec<Id> {
        doc.circuit(c)
            .unwrap()
            .points()
            .into_iter()
            .map(|p| p.id)
            .collect()
    }

    fn circuit_ids(doc: &Document) -> Vec<Id> {
        doc.ordered_circuits().iter().map(|c| c.id).collect()
    }

    #[test]
    fn a_duplicated_circuit_follows_its_original_with_new_points_still_to_place() {
        let mut doc = Document::new();
        let d = child(&doc);
        let a = circuit(&mut doc, d, Some("control_switch"));
        let br = branch(&doc, point_ids(&doc, a)[0]);
        run(
            &mut doc,
            Command::AddItem {
                branch: br,
                kind: "light".into(),
            },
        );
        run(
            &mut doc,
            Command::AddBranch {
                circuit: a,
                kind: "socket".into(),
            },
        );
        run(
            &mut doc,
            Command::RenameCircuit {
                circuit: a,
                name: "Salon".into(),
            },
        );
        run(
            &mut doc,
            Command::SetBreaker {
                circuit: a,
                amps: 16,
            },
        );
        let ids = point_ids(&doc, a);
        let target = branch(&doc, ids[2]);
        run(
            &mut doc,
            Command::SetSegment {
                branch: target,
                segment: Some(segment("XVB", 25)),
            },
        );
        let b = circuit(&mut doc, d, Some("socket"));
        let floor = doc.floors[0].id;
        run(
            &mut doc,
            Command::Place {
                floor,
                what: Placed::Point { point: ids[0] },
                x: 100,
                y: 100,
                angle: 0,
            },
        );
        let placed = doc.floors[0].placements.len();

        run(&mut doc, Command::DuplicateCircuit { circuit: a });
        let order = circuit_ids(&doc);
        assert_eq!(
            (order[0], order[2]),
            (a, b),
            "the copy comes right after its original"
        );
        let copy = doc.circuit(order[1]).unwrap().clone();
        let original = doc.circuit(a).unwrap();
        assert_eq!(
            (
                copy.name.as_str(),
                copy.breaker_a,
                copy.differential,
                copy.points().len(),
                copy.branches.len()
            ),
            ("Salon", 16, d, 3, 2)
        );
        assert!(
            copy.points().into_iter().all(|p| !ids.contains(&p.id)),
            "new identifiers"
        );
        assert!(copy
            .branches
            .iter()
            .all(|b| original.branches.iter().all(|o| o.id != b.id)));
        assert_eq!(copy.branches[1].segment, original.branches[1].segment);
        let l = labels::compute(&doc);
        assert_eq!(
            (
                l.circuits[&a].as_str(),
                l.circuits[&copy.id].as_str(),
                l.circuits[&b].as_str()
            ),
            ("A", "B", "C")
        );
        assert_eq!(
            l.points[&copy.points()[0].id],
            "B1",
            "the copy of the switch switches the copy of the light"
        );
        assert_eq!(
            doc.floors[0].placements.len(),
            placed,
            "nothing of the copy on the plan yet"
        );
        assert_eq!(
            crate::plan::placed(
                &doc,
                Placed::Point {
                    point: copy.points()[0].id
                }
            ),
            0
        );
        assert_eq!(file::read(&file::write(&doc)).unwrap(), doc);
        // A feed is not copied: it would feed the same board twice.
        let (feed, _) = sub_board(&mut doc, d, "Garage");
        assert_eq!(
            apply(&mut doc, &Command::DuplicateCircuit { circuit: feed }),
            Err(CoreError::BoardInUse)
        );
    }

    #[test]
    fn a_branch_moves_within_its_circuit_and_its_points_take_their_new_numbers() {
        let mut doc = Document::new();
        let c = circuit(&mut doc, child_of_new(), Some("light"));
        run(
            &mut doc,
            Command::AddBranch {
                circuit: c,
                kind: "socket".into(),
            },
        );
        let [light, socket] = point_ids(&doc, c)[..] else {
            panic!()
        };
        let sb = branch(&doc, socket);
        run(
            &mut doc,
            Command::SetSegment {
                branch: sb,
                segment: Some(segment("XVB", 25)),
            },
        );
        let floor = doc.floors[0].id;
        run(
            &mut doc,
            Command::Place {
                floor,
                what: Placed::Point { point: socket },
                x: 100,
                y: 100,
                angle: 0,
            },
        );
        // The socket before the light.
        run(
            &mut doc,
            Command::MoveBranch {
                branch: sb,
                circuit: c,
                at: 0,
            },
        );
        assert_eq!(point_ids(&doc, c), [socket, light]);
        let l = labels::compute(&doc);
        assert_eq!(
            (l.points[&socket].as_str(), l.points[&light].as_str()),
            ("A1", "A2")
        );
        assert!(
            doc.branch(sb).unwrap().segment.is_some(),
            "its own cable goes with it"
        );
        assert_eq!(
            crate::plan::placed(&doc, Placed::Point { point: socket }),
            1,
            "still on the plan"
        );
        // Down again: "before the branch at 2" is after the light. Its own place is no move at all.
        run(
            &mut doc,
            Command::MoveBranch {
                branch: sb,
                circuit: c,
                at: 2,
            },
        );
        assert_eq!(point_ids(&doc, c), [light, socket]);
        run(
            &mut doc,
            Command::MoveBranch {
                branch: sb,
                circuit: c,
                at: 1,
            },
        );
        assert_eq!(point_ids(&doc, c), [light, socket]);
        assert_eq!(
            apply(
                &mut doc,
                &Command::MoveBranch {
                    branch: sb,
                    circuit: c,
                    at: 3
                }
            ),
            Err(CoreError::InvalidValue)
        );
        assert_eq!(
            apply(
                &mut doc,
                &Command::MoveBranch {
                    branch: 9_999,
                    circuit: c,
                    at: 0
                }
            ),
            Err(CoreError::UnknownBranch)
        );
    }

    /// A circuit holding one branch of `kinds`, in that order; answers the circuit, the branch and the elements.
    fn wired(doc: &mut Document, kinds: &[&str]) -> (Id, Id, Vec<Id>) {
        let d = child(doc);
        let c = circuit(doc, d, Some(kinds[0]));
        let br = doc.circuit(c).unwrap().branches[0].id;
        for kind in &kinds[1..] {
            run(
                doc,
                Command::AddItem {
                    branch: br,
                    kind: (*kind).into(),
                },
            );
        }
        (c, br, point_ids(doc, c))
    }

    #[test]
    fn a_switch_also_switches_the_fixed_appliances_after_it() {
        let mut doc = Document::new();
        let (_, br, ids) = wired(
            &mut doc,
            &["control_switch", "light", "hood", "socket", "fridge"],
        );
        let [sw, light, hood, socket, fridge] = ids[..] else {
            panic!()
        };
        // The hood after the light is switched "like a light"; the socket ends the group; the fridge is plugged in.
        assert_eq!(doc.branch(br).unwrap().groups()[0].out1, vec![light, hood]);
        let l = labels::compute(&doc);
        assert_eq!(
            (
                l.points[&sw].as_str(),
                l.points[&hood].as_str(),
                l.points[&socket].as_str(),
                l.points[&fridge].as_str()
            ),
            ("A1, A2", "A2", "A3", "A3")
        );
        // Counted as before: one point each, the switch and the plugged fridge never.
        let mixed = |doc: &Document| finding(doc, "mixed_too_many_points").map(|f| f.value);
        assert_eq!(mixed(&doc), None);
        // A switch before an appliance alone switches something.
        let mut doc = Document::new();
        let (_, _, ids) = wired(&mut doc, &["control_switch", "hood"]);
        assert!(finding(&doc, "switch_controls_nothing").is_none());
        assert_eq!(labels::compute(&doc).points[&ids[0]], "A");
        // Never a socket, nor what is plugged into it, nor a passive element.
        for kinds in [
            &["control_switch", "socket", "oven"][..],
            &["control_switch", "junction_box", "light"][..],
        ] {
            let mut doc = Document::new();
            wired(&mut doc, kinds);
            assert!(
                finding(&doc, "switch_controls_nothing").is_some(),
                "{kinds:?}"
            );
        }
        // A double switch: a light on one output, an appliance on the other.
        let mut doc = Document::new();
        let (_, br, ids) = wired(&mut doc, &["control_double", "light", "fan"]);
        let g = &doc.branch(br).unwrap().groups()[0];
        assert_eq!(
            (g.out1.clone(), g.out2.clone()),
            (vec![ids[1]], vec![ids[2]])
        );
        assert!(finding(&doc, "double_switch_one_point").is_none());
    }

    #[test]
    fn a_switch_moves_with_what_it_switches() {
        let mut doc = Document::new();
        let (a, b1, ids) = wired(
            &mut doc,
            &[
                "control_switch",
                "control_detector",
                "light",
                "hood",
                "socket",
            ],
        );
        let [sw, det, light, hood, socket] = ids[..] else {
            panic!()
        };
        run(
            &mut doc,
            Command::AddBranch {
                circuit: a,
                kind: "socket".into(),
            },
        );
        let b2 = doc.circuit(a).unwrap().branches[1].id;
        let other = doc.circuit(a).unwrap().branches[1].items[0].id;
        let floor = doc.floors[0].id;
        run(
            &mut doc,
            Command::Place {
                floor,
                what: Placed::Point { point: light },
                x: 100,
                y: 100,
                angle: 0,
            },
        );
        // Taken by its second control: both controls, in order, with what they switch, after the other socket.
        run(
            &mut doc,
            Command::MoveGroup {
                point: det,
                branch: b2,
                at: 1,
            },
        );
        assert_eq!(
            shape(&doc, a),
            vec![vec![socket], vec![other, sw, det, light, hood]]
        );
        assert_eq!(
            crate::plan::placed(&doc, Placed::Point { point: light }),
            1,
            "its symbols stay on the plan"
        );
        // Within its branch: to the front, then back to the end. Dropped onto itself, nothing moves.
        run(
            &mut doc,
            Command::MoveGroup {
                point: sw,
                branch: b2,
                at: 0,
            },
        );
        assert_eq!(shape(&doc, a)[1], vec![sw, det, light, hood, other]);
        let before = doc.clone();
        for at in 0..=4 {
            run(
                &mut doc,
                Command::MoveGroup {
                    point: sw,
                    branch: b2,
                    at,
                },
            );
            assert_eq!(doc, before, "at {at}: onto itself");
        }
        run(
            &mut doc,
            Command::MoveGroup {
                point: sw,
                branch: b2,
                at: 5,
            },
        );
        assert_eq!(shape(&doc, a)[1], vec![other, sw, det, light, hood]);
        // On a branch of its own, in another circuit; the branch it leaves, emptied, goes.
        let d = child(&doc);
        let c = circuit(&mut doc, d, Some("socket"));
        run(
            &mut doc,
            Command::DetachGroup {
                point: sw,
                circuit: c,
                at: 1,
            },
        );
        assert_eq!(shape(&doc, c)[1], vec![sw, det, light, hood]);
        assert_eq!(shape(&doc, a), vec![vec![socket], vec![other]]);
        let moved = shape(&doc, c)[1].clone();
        let nb = doc.circuit(c).unwrap().branches[1].id;
        run(
            &mut doc,
            Command::DetachGroup {
                point: sw,
                circuit: c,
                at: 0,
            },
        );
        assert_eq!(
            (
                shape(&doc, c)[0].clone(),
                doc.circuit(c).unwrap().branches.len()
            ),
            (moved, 2),
            "its emptied branch went"
        );
        assert!(doc.branch(nb).is_none());
        // Refused: a point that is no control, a branch that would hold more than eight elements, a feed.
        let b1_socket = doc.branch_of(socket).unwrap().id;
        assert_eq!(
            apply(
                &mut doc,
                &Command::MoveGroup {
                    point: light,
                    branch: b1_socket,
                    at: 0
                }
            ),
            Err(CoreError::InvalidValue)
        );
        for _ in 0..4 {
            run(
                &mut doc,
                Command::AddItem {
                    branch: b1_socket,
                    kind: "socket".into(),
                },
            );
        }
        assert_eq!(
            apply(
                &mut doc,
                &Command::MoveGroup {
                    point: sw,
                    branch: b1_socket,
                    at: 0
                }
            ),
            Err(CoreError::BranchFull)
        );
        let (feed, _) = sub_board(&mut doc, d, "Garage");
        assert_eq!(
            apply(
                &mut doc,
                &Command::DetachGroup {
                    point: sw,
                    circuit: feed,
                    at: 0
                }
            ),
            Err(CoreError::BoardInUse)
        );
        assert_eq!(
            apply(
                &mut doc,
                &Command::MoveGroup {
                    point: 9_999,
                    branch: b1_socket,
                    at: 0
                }
            ),
            Err(CoreError::UnknownPoint)
        );
        let _ = b1;
        assert_eq!(file::read(&file::write(&doc)).unwrap(), doc);
    }

    #[test]
    fn a_teleswitch_stays_when_the_last_light_of_its_branch_goes() {
        let mut doc = Document::new();
        let (a, br, ids) = wired(&mut doc, &["control_switch", "light", "light"]);
        run(
            &mut doc,
            Command::SetDevice {
                branch: br,
                device: Some("teleswitch".into()),
            },
        );
        run(&mut doc, Command::RemoveItem { point: ids[1] });
        assert_eq!(
            doc.branch(br).unwrap().device.as_deref(),
            Some("teleswitch"),
            "a light is left"
        );
        // The last light leaves the branch: the teleswitch stays (the user's entry is not erased, choice of
        // 20 November 2026) and a hint says it drives nothing; the document stays valid.
        run(
            &mut doc,
            Command::DetachItem {
                point: ids[2],
                circuit: a,
                at: 1,
            },
        );
        assert_eq!(
            doc.branch(br).unwrap().device.as_deref(),
            Some("teleswitch")
        );
        file::validate(&doc).unwrap();
        assert!(crate::rules::check(&doc)
            .iter()
            .any(|f| f.code == "device_controls_nothing"));
        // Put on a branch with nothing to drive, it is refused; a hood is something to drive (not after a socket:
        // it would be the appliance plugged into it).
        let (_, bare, _) = wired(&mut doc, &["data_socket"]);
        assert!(apply(
            &mut doc,
            &Command::SetDevice {
                branch: bare,
                device: Some("timer".into())
            }
        )
        .is_err());
        run(
            &mut doc,
            Command::AddItem {
                branch: bare,
                kind: "hood".into(),
            },
        );
        run(
            &mut doc,
            Command::SetDevice {
                branch: bare,
                device: Some("timer".into()),
            },
        );
        // A contactor stays: it may drive anything.
        run(
            &mut doc,
            Command::SetDevice {
                branch: br,
                device: Some("contactor".into()),
            },
        );
        run(
            &mut doc,
            Command::AddItem {
                branch: br,
                kind: "socket".into(),
            },
        );
        assert_eq!(doc.branch(br).unwrap().device.as_deref(), Some("contactor"));
    }

    #[test]
    fn a_teleswitch_has_its_push_buttons_drawn_in_parallel_and_placed_one_by_one() {
        let mut doc = Document::new();
        let (_, br, ids) = wired(&mut doc, &["light", "hood"]);
        run(
            &mut doc,
            Command::SetDevice {
                branch: br,
                device: Some("teleswitch".into()),
            },
        );
        assert_eq!(doc.branch(br).unwrap().buttons, 2, "two by default");
        let button = Placed::Button { branch: br };
        assert_eq!(crate::plan::wanted(&doc, button), 2);
        // It drives what a switch could: both, written on its buttons.
        let l = labels::compute(&doc);
        assert_eq!(l.branches[&br], "A1, A2");
        let plan = crate::plan::scene(&doc, &l, &doc.floors[0]);
        let t = plan.to_place.iter().find(|t| t.what == button).unwrap();
        assert_eq!(
            (
                t.label.as_str(),
                t.drawing.as_str(),
                t.name.as_str(),
                t.mount.map(|m| m.offset_cm)
            ),
            (
                "A1, A2",
                "control_pushbutton",
                "kind.control_pushbutton",
                Some(31)
            )
        );
        // On the diagram: the teleswitch heads the branch, its buttons stand side by side above it, on the screen and
        // on paper alike.
        run(
            &mut doc,
            Command::SetButtons {
                branch: br,
                buttons: 3,
            },
        );
        let count = |scene: &layout::Scene| {
            scene
                .symbols
                .iter()
                .filter(|s| s.kind == "control_pushbutton")
                .count()
        };
        let scene = layout::unifilaire(&doc, &labels::compute(&doc));
        let page = layout::printed(&doc, &labels::compute(&doc)).remove(0);
        assert_eq!((count(&scene), count(&page)), (3, 3));
        let buttons: Vec<&layout::Symbol> = scene
            .symbols
            .iter()
            .filter(|s| s.kind == "control_pushbutton")
            .collect();
        let teleswitch = scene
            .symbols
            .iter()
            .find(|s| s.kind == "device_teleswitch")
            .unwrap();
        assert!(
            buttons
                .windows(2)
                .all(|w| w[0].y == w[1].y && w[1].x > w[0].x),
            "in a row, in parallel"
        );
        assert!(
            buttons[0].y + 40.0 * buttons[0].scale <= teleswitch.y + 15.0,
            "above the branch"
        );
        assert!(
            scene.hits.iter().any(|h| h.target
                == layout::Target {
                    t: "branch",
                    id: br
                }
                && h.y < teleswitch.y + 15.0 - 20.0),
            "the buttons select the branch"
        );
        // All placed, then fewer buttons, then no teleswitch: the extra symbols go in the same step.
        let floor = doc.floors[0].id;
        for x in 0..3 {
            run(
                &mut doc,
                Command::Place {
                    floor,
                    what: button,
                    x: 100 + x * 100,
                    y: 100,
                    angle: 0,
                },
            );
        }
        assert_eq!(
            apply(
                &mut doc,
                &Command::Place {
                    floor,
                    what: button,
                    x: 500,
                    y: 100,
                    angle: 0
                }
            ),
            Err(CoreError::AlreadyPlaced)
        );
        run(
            &mut doc,
            Command::SetButtons {
                branch: br,
                buttons: 1,
            },
        );
        assert_eq!(crate::plan::placed(&doc, button), 1);
        assert_eq!(
            doc.floors[0].placements[0].x, 100,
            "the first one keeps its place"
        );
        // Bounds, and no buttons without a teleswitch.
        for n in [0, 11] {
            assert_eq!(
                apply(
                    &mut doc,
                    &Command::SetButtons {
                        branch: br,
                        buttons: n
                    }
                ),
                Err(CoreError::InvalidValue),
                "{n}"
            );
        }
        run(
            &mut doc,
            Command::SetButtons {
                branch: br,
                buttons: 10,
            },
        );
        assert_eq!(file::read(&file::write(&doc)).unwrap(), doc);
        // A timer replacing the teleswitch keeps its push-buttons (format 19), and may have none.
        run(
            &mut doc,
            Command::SetDevice {
                branch: br,
                device: Some("timer".into()),
            },
        );
        assert_eq!(doc.branch(br).unwrap().buttons, 10);
        run(
            &mut doc,
            Command::SetButtons {
                branch: br,
                buttons: 0,
            },
        );
        assert_eq!(
            (
                doc.branch(br).unwrap().buttons,
                crate::plan::placed(&doc, button)
            ),
            (0, 0)
        );
        assert_eq!(
            apply(
                &mut doc,
                &Command::SetButtons {
                    branch: br,
                    buttons: 11
                }
            ),
            Err(CoreError::InvalidValue)
        );
        assert_eq!(file::read(&file::write(&doc)).unwrap(), doc);
        // A teleswitch replacing a timer without buttons gets its default ones.
        run(
            &mut doc,
            Command::SetDevice {
                branch: br,
                device: Some("teleswitch".into()),
            },
        );
        assert_eq!(doc.branch(br).unwrap().buttons, DEFAULT_BUTTONS);
        run(
            &mut doc,
            Command::SetButtons {
                branch: br,
                buttons: 4,
            },
        );
        run(
            &mut doc,
            Command::SetDevice {
                branch: br,
                device: Some("teleswitch".into()),
            },
        );
        assert_eq!(
            doc.branch(br).unwrap().buttons,
            4,
            "set again, it keeps its buttons"
        );
        run(
            &mut doc,
            Command::SetDevice {
                branch: br,
                device: None,
            },
        );
        assert_eq!(doc.branch(br).unwrap().buttons, 0);
        assert_eq!(
            apply(
                &mut doc,
                &Command::SetButtons {
                    branch: 9_999,
                    buttons: 2
                }
            ),
            Err(CoreError::UnknownBranch)
        );
        // A copy of the branch keeps its buttons; the push-button is no element any more.
        run(
            &mut doc,
            Command::SetDevice {
                branch: br,
                device: Some("teleswitch".into()),
            },
        );
        run(&mut doc, Command::DuplicateBranch { branch: br });
        assert_eq!(doc.circuits[0].branches[1].buttons, 2);
        assert_eq!(
            apply(
                &mut doc,
                &Command::AddItem {
                    branch: br,
                    kind: "control_pushbutton".into()
                }
            ),
            Err(CoreError::UnknownKind)
        );
        let _ = ids;
    }

    #[test]
    fn a_transformer_counts_for_one_point_and_what_stands_behind_it_for_none() {
        let mut doc = Document::new();
        // Eight sockets and, behind a transformer, a LED strip, a bell and a TV socket: nine numbered points on the
        // circuit, eight counted.
        let (c, br, ids) = wired(&mut doc, &["transformer", "led_strip", "bell", "tv_socket"]);
        let [tr, strip, bell, tv] = ids[..] else {
            panic!()
        };
        let branch = doc.branch(br).unwrap();
        assert_eq!(
            branch.roles(),
            vec![Role::Load, Role::Behind, Role::Behind, Role::Behind]
        );
        // Behind or not, every one is numbered, drawn and to place; the transformer is the only one counted.
        let l = labels::compute(&doc);
        assert_eq!(
            [
                l.points[&tr].as_str(),
                l.points[&strip].as_str(),
                l.points[&bell].as_str(),
                l.points[&tv].as_str()
            ],
            ["A1", "A2", "A3", "A4"]
        );
        assert_eq!(doc.circuit(c).unwrap().loads().count(), 4);
        assert_eq!(
            doc.circuit(c)
                .unwrap()
                .counted()
                .map(|p| p.id)
                .collect::<Vec<_>>(),
            vec![tr]
        );
        assert_eq!(
            [tr, strip, bell, tv].map(|p| crate::plan::wanted(&doc, Placed::Point { point: p })),
            [1, 1, 1, 1]
        );
        // 8 sockets elsewhere on the circuit plus the transformer and 4 behind it: more than eight points would be
        // an error without the transformer; with it, only the nine counted ones matter.
        for _ in 0..7 {
            run(
                &mut doc,
                Command::AddBranch {
                    circuit: c,
                    kind: "socket".into(),
                },
            );
        }
        assert!(
            finding(&doc, "too_many_sockets").is_none(),
            "7 sockets and a transformer: 8 points"
        );
        run(
            &mut doc,
            Command::AddBranch {
                circuit: c,
                kind: "socket".into(),
            },
        );
        assert_eq!(
            finding(&doc, "too_many_sockets").map(|f| f.value),
            Some(9),
            "8 sockets and a transformer"
        );
        // What is behind still asks what a light or a socket asks: the 30 mA behind which they stand.
        assert!(finding(&doc, "needs_30ma").is_none());
        // Behind a transformer, six strips and the transformer are not seven lights: the first circuit never raises the
        // mixed-circuit warning, which the nine points of the second one do.
        let mut few = Document::new();
        wired(
            &mut few,
            &[
                "transformer",
                "led_strip",
                "led_strip",
                "led_strip",
                "led_strip",
                "led_strip",
                "led_strip",
            ],
        );
        let d0 = child(&few);
        let c2 = circuit(&mut few, d0, Some("socket"));
        for _ in 0..8 {
            run(
                &mut few,
                Command::AddBranch {
                    circuit: c2,
                    kind: "light".into(),
                },
            );
        }
        assert!(
            finding(&few, "mixed_too_many_points").is_some(),
            "nine points on the second circuit"
        );
        assert_eq!(few.circuits[0].counted().count(), 1);
        assert!(!rules::check(&few)
            .iter()
            .any(|f| f.circuit == Some(few.circuits[0].id) && f.code == "mixed_too_many_points"));
    }

    #[test]
    fn behind_a_transformer_a_socket_stays_a_socket_and_nothing_is_plugged_into_it() {
        let mut doc = Document::new();
        let (_, br, ids) = wired(&mut doc, &["transformer", "socket", "oven"]);
        let [_, socket, oven] = ids[..] else { panic!() };
        assert_eq!(
            doc.branch(br).unwrap().roles(),
            vec![Role::Load, Role::Behind, Role::Behind],
            "the oven is not plugged into it"
        );
        let l = labels::compute(&doc);
        assert_eq!(
            (l.points[&socket].as_str(), l.points[&oven].as_str()),
            ("A2", "A3"),
            "both numbered, each its own"
        );
        // The same socket and oven before any transformer: the oven is plugged in, as before.
        let mut plain = Document::new();
        let (_, br, _) = wired(&mut plain, &["socket", "oven"]);
        assert_eq!(
            plain.branch(br).unwrap().roles(),
            vec![
                Role::Load,
                Role::Plugged {
                    socket: plain.branch(br).unwrap().items[0].id
                }
            ]
        );
        // A transformer plugged into a socket is plugged like any appliance, and what is behind it is behind it.
        let mut doc = Document::new();
        let (_, br, ids) = wired(&mut doc, &["socket", "transformer", "bell"]);
        assert_eq!(
            doc.branch(br).unwrap().roles(),
            vec![Role::Load, Role::Plugged { socket: ids[0] }, Role::Behind]
        );
        // A control after a transformer keeps its role and switches what follows it.
        let mut doc = Document::new();
        let (_, br, ids) = wired(
            &mut doc,
            &[
                "control_switch",
                "transformer",
                "control_dimmer",
                "led_strip",
            ],
        );
        assert_eq!(
            doc.branch(br).unwrap().roles(),
            vec![Role::Control, Role::Load, Role::Control, Role::Behind]
        );
        let groups = doc.branch(br).unwrap().groups();
        assert_eq!(
            groups
                .iter()
                .map(|g| g.served().copied().collect::<Vec<_>>())
                .collect::<Vec<_>>(),
            vec![vec![ids[1]], vec![ids[3]]]
        );
        // Moved before the transformer, a strip is counted again: the role follows the place.
        let mut doc = Document::new();
        let (_, br, ids) = wired(&mut doc, &["transformer", "led_strip"]);
        run(
            &mut doc,
            Command::MoveItem {
                point: ids[1],
                branch: br,
                at: 0,
            },
        );
        assert_eq!(
            doc.branch(br).unwrap().roles(),
            vec![Role::Load, Role::Load]
        );
    }

    #[test]
    fn a_transformer_has_three_values_that_are_set_in_one_step_and_undone() {
        let mut doc = Document::new();
        let (_, _, ids) = wired(&mut doc, &["transformer", "led_strip"]);
        let [tr, strip] = ids[..] else { panic!() };
        let t = doc.point(tr).unwrap();
        assert_eq!(
            (
                t.volts_in,
                t.volts_out,
                t.power_w,
                t.transformer_text().as_deref()
            ),
            (230, 12, 60, Some("230/12 V · 60 W"))
        );
        assert_eq!(doc.point(strip).unwrap().transformer_text(), None);
        let before = doc.clone();
        run(
            &mut doc,
            Command::SetTransformer {
                point: tr,
                volts_in: 230,
                volts_out: 24,
                power_w: 150,
            },
        );
        assert_eq!(
            doc.point(tr).unwrap().transformer_text().as_deref(),
            Some("230/24 V · 150 W")
        );
        // Bounds, and nothing but a transformer.
        for (vi, vo, w) in [
            (0, 12, 60),
            (230, 0, 60),
            (230, 12, 0),
            (1_001, 12, 60),
            (230, 1_001, 60),
            (230, 12, 20_001),
        ] {
            assert_eq!(
                apply(
                    &mut doc,
                    &Command::SetTransformer {
                        point: tr,
                        volts_in: vi,
                        volts_out: vo,
                        power_w: w
                    }
                ),
                Err(CoreError::InvalidValue),
                "{vi} {vo} {w}"
            );
        }
        run(
            &mut doc,
            Command::SetTransformer {
                point: tr,
                volts_in: 1_000,
                volts_out: 1,
                power_w: 20_000,
            },
        );
        assert_eq!(
            apply(
                &mut doc,
                &Command::SetTransformer {
                    point: strip,
                    volts_in: 230,
                    volts_out: 12,
                    power_w: 60
                }
            ),
            Err(CoreError::InvalidValue)
        );
        assert_eq!(
            apply(
                &mut doc,
                &Command::SetTransformer {
                    point: 9_999,
                    volts_in: 230,
                    volts_out: 12,
                    power_w: 60
                }
            ),
            Err(CoreError::UnknownPoint)
        );
        // It travels in the file, and nothing else carries values.
        assert_eq!(file::read(&file::write(&doc)).unwrap(), doc);
        assert!(doc
            .circuits
            .iter()
            .flat_map(|c| c.items())
            .filter(|p| !p.is_transformer())
            .all(|p| (p.volts_in, p.volts_out, p.power_w) == (0, 0, 0)));
        // One step: the engine puts everything back (the snapshot is the whole document).
        let mut e = crate::engine::Engine::new();
        e.handle(crate::engine::Request::Load {
            document: serde_json::to_value(&before).unwrap(),
            pictures: Default::default(),
        })
        .unwrap();
        e.handle(crate::engine::Request::Apply {
            command: Command::SetTransformer {
                point: tr,
                volts_in: 230,
                volts_out: 5,
                power_w: 10,
            },
        })
        .unwrap();
        e.handle(crate::engine::Request::Undo).unwrap();
        assert_eq!(e.document(), &before);
    }

    #[test]
    fn a_note_is_one_line_of_plain_text_at_most_forty_characters_long() {
        let mut doc = Document::new();
        let (_, _, ids) = wired(&mut doc, &["socket", "control_switch"]);
        let [socket, switch] = ids[..] else { panic!() };
        run(
            &mut doc,
            Command::SetNote {
                point: socket,
                note: "  lave-linge  ".into(),
            },
        );
        assert_eq!(
            doc.point(socket).unwrap().note,
            "lave-linge",
            "spaces at the ends are dropped"
        );
        // On any element, a control too; written back empty it goes.
        run(
            &mut doc,
            Command::SetNote {
                point: switch,
                note: "entrée".into(),
            },
        );
        run(
            &mut doc,
            Command::SetNote {
                point: switch,
                note: "   ".into(),
            },
        );
        assert_eq!(doc.point(switch).unwrap().note, "");
        // Forty characters, not forty bytes; the forty-first is refused, after the ends are trimmed.
        let forty = "é".repeat(40);
        run(
            &mut doc,
            Command::SetNote {
                point: socket,
                note: forty.clone(),
            },
        );
        assert_eq!(doc.point(socket).unwrap().note, forty);
        run(
            &mut doc,
            Command::SetNote {
                point: socket,
                note: format!(" {forty} "),
            },
        );
        for bad in [
            "é".repeat(41),
            "deux\nlignes".into(),
            "un\rdeux".into(),
            "tab\tulation".into(),
            "nul\0".into(),
            "esc\u{1b}[0m".into(),
            "ligne\u{2028}deux".into(),
            "pa\u{2029}ra".into(),
            "a\n\nb".into(),
        ] {
            let before = doc.clone();
            assert_eq!(
                apply(
                    &mut doc,
                    &Command::SetNote {
                        point: socket,
                        note: bad.clone()
                    }
                ),
                Err(CoreError::InvalidValue),
                "{bad:?}"
            );
            assert_eq!(doc, before);
        }
        assert_eq!(
            apply(
                &mut doc,
                &Command::SetNote {
                    point: 9_999,
                    note: "x".into()
                }
            ),
            Err(CoreError::UnknownPoint)
        );
        // Markup is text: kept as typed, never read; the diagram, the plan and the list carry it unchanged.
        run(
            &mut doc,
            Command::SetNote {
                point: socket,
                note: "<b>&amp;</b>".into(),
            },
        );
        assert_eq!(doc.point(socket).unwrap().note, "<b>&amp;</b>");
        assert_eq!(file::read(&file::write(&doc)).unwrap(), doc);
        // Duplicated with its branch, moved with its element.
        let br = branch(&doc, socket);
        run(&mut doc, Command::DuplicateBranch { branch: br });
        assert_eq!(doc.circuits[0].branches[1].items[0].note, "<b>&amp;</b>");
    }

    #[test]
    fn a_double_switch_moves_with_both_its_outputs() {
        let mut doc = Document::new();
        let (a, _, ids) = wired(
            &mut doc,
            &[
                "light",
                "control_double",
                "light",
                "spot",
                "wall_light",
                "socket",
            ],
        );
        let [first, e6, l1, l2, l3, socket] = ids[..] else {
            panic!()
        };
        run(
            &mut doc,
            Command::SetSplit {
                point: e6,
                split: 2,
            },
        );
        run(
            &mut doc,
            Command::DetachGroup {
                point: e6,
                circuit: a,
                at: 1,
            },
        );
        assert_eq!(
            shape(&doc, a),
            vec![vec![first, socket], vec![e6, l1, l2, l3]]
        );
        let g = &doc.circuit(a).unwrap().branches[1].groups()[0];
        assert_eq!(
            (g.out1.clone(), g.out2.clone()),
            (vec![l1, l2], vec![l3]),
            "its outputs as they were"
        );
    }

    #[test]
    fn a_place_on_a_branch_tells_what_a_switch_put_there_would_switch() {
        let mut doc = Document::new();
        let (_, br, ids) = wired(&mut doc, &["socket", "oven", "light", "socket"]);
        let [_, oven, light, _] = ids[..] else {
            panic!()
        };
        let b = doc.branch(br).unwrap();
        // Between the socket and the oven: the oven is no longer plugged in, it is switched with the light after it.
        let got: Vec<Vec<Id>> = (0..=4).map(|at| b.would_control(at)).collect();
        assert_eq!(
            got,
            vec![vec![], vec![oven, light], vec![light], vec![], vec![]]
        );
        // Between a switch's lights: it takes those after it; next to a switch, it is in series with it.
        let mut doc = Document::new();
        let (_, br, ids) = wired(&mut doc, &["control_switch", "light", "light"]);
        let b = doc.branch(br).unwrap().clone();
        assert_eq!(
            (b.would_control(2), b.would_control(1), b.would_control(0)),
            (vec![ids[2]], vec![ids[1], ids[2]], vec![ids[1], ids[2]])
        );
        assert_eq!(b, *doc.branch(br).unwrap(), "nothing changes");
        // The diagram sends it with each place, except where it would switch nothing.
        let scene = layout::unifilaire(&doc, &labels::compute(&doc));
        let places: Vec<(u32, Vec<Id>)> = scene
            .item_inserts
            .iter()
            .filter(|i| i.branch == br)
            .map(|i| (i.at, i.would_control.clone()))
            .collect();
        assert_eq!(
            places,
            vec![
                (0, vec![ids[1], ids[2]]),
                (1, vec![ids[1], ids[2]]),
                (2, vec![ids[2]]),
                (3, vec![])
            ]
        );
        let json = serde_json::to_string(&scene.item_inserts.last().unwrap()).unwrap();
        assert!(!json.contains("would_control"), "{json}");
    }

    #[test]
    fn elements_move_between_branches_and_an_emptied_branch_goes() {
        let mut doc = Document::new();
        let d = child(&doc);
        let a = circuit(&mut doc, d, Some("control_switch"));
        let br = branch(&doc, point_ids(&doc, a)[0]);
        run(
            &mut doc,
            Command::AddItem {
                branch: br,
                kind: "light".into(),
            },
        );
        run(
            &mut doc,
            Command::AddBranch {
                circuit: a,
                kind: "light".into(),
            },
        );
        let [sw, l1, l2] = point_ids(&doc, a)[..] else {
            panic!()
        };
        // Onto the switch's branch, after its light: one branch left.
        run(
            &mut doc,
            Command::MoveItem {
                point: l2,
                branch: br,
                at: 2,
            },
        );
        assert_eq!(shape(&doc, a), vec![vec![sw, l1, l2]]);
        // Inserted before the switch: it is not switched any more.
        run(
            &mut doc,
            Command::MoveItem {
                point: l2,
                branch: br,
                at: 0,
            },
        );
        assert_eq!(shape(&doc, a), vec![vec![l2, sw, l1]]);
        assert!(finding(&doc, "light_without_switch").is_some());
        // Taken out on a branch of its own, in another circuit; then back.
        let b = circuit(&mut doc, d, Some("socket"));
        run(
            &mut doc,
            Command::DetachItem {
                point: l2,
                circuit: b,
                at: 0,
            },
        );
        assert_eq!(
            (shape(&doc, a), shape(&doc, b)[0].clone()),
            (vec![vec![sw, l1]], vec![l2])
        );
        run(
            &mut doc,
            Command::DetachItem {
                point: l2,
                circuit: b,
                at: 2,
            },
        );
        assert_eq!(
            shape(&doc, b)[1],
            vec![l2],
            "its emptied branch went first: the last place"
        );
        run(
            &mut doc,
            Command::MoveItem {
                point: l2,
                branch: br,
                at: 2,
            },
        );
        assert_eq!(
            shape(&doc, b).len(),
            1,
            "its branch, left empty, went in the same step"
        );
        // Its own place is no move at all; a full branch takes nothing more.
        run(
            &mut doc,
            Command::MoveItem {
                point: l2,
                branch: br,
                at: 3,
            },
        );
        assert_eq!(shape(&doc, a), vec![vec![sw, l1, l2]]);
        for _ in 0..5 {
            run(
                &mut doc,
                Command::AddItem {
                    branch: br,
                    kind: "light".into(),
                },
            );
        }
        assert_eq!(
            apply(
                &mut doc,
                &Command::AddItem {
                    branch: br,
                    kind: "light".into()
                }
            ),
            Err(CoreError::BranchFull)
        );
        let socket = shape(&doc, b)[0][0];
        assert_eq!(
            apply(
                &mut doc,
                &Command::MoveItem {
                    point: socket,
                    branch: br,
                    at: 0
                }
            ),
            Err(CoreError::BranchFull)
        );
        // Never onto a feed.
        let (feed, _) = sub_board(&mut doc, d, "Garage");
        assert_eq!(
            apply(
                &mut doc,
                &Command::DetachItem {
                    point: l1,
                    circuit: feed,
                    at: 0
                }
            ),
            Err(CoreError::BoardInUse)
        );
        assert_eq!(
            apply(
                &mut doc,
                &Command::MoveBranch {
                    branch: br,
                    circuit: feed,
                    at: 0
                }
            ),
            Err(CoreError::BoardInUse)
        );
        // Removing the last element removes its branch.
        run(&mut doc, Command::RemoveItem { point: socket });
        assert!(doc.circuit(b).unwrap().is_empty());
        assert_eq!(file::read(&file::write(&doc)).unwrap(), doc);
    }

    #[test]
    fn a_branch_is_duplicated_and_removed_whole() {
        let mut doc = Document::new();
        let c = circuit(&mut doc, child_of_new(), Some("control_switch"));
        let br = branch(&doc, point_ids(&doc, c)[0]);
        run(
            &mut doc,
            Command::AddItem {
                branch: br,
                kind: "light".into(),
            },
        );
        run(
            &mut doc,
            Command::SetDevice {
                branch: br,
                device: Some("timer".into()),
            },
        );
        run(&mut doc, Command::DuplicateBranch { branch: br });
        let copy = doc.circuit(c).unwrap().branches[1].clone();
        assert_eq!(
            (copy.items.len(), copy.device.as_deref()),
            (2, Some("timer"))
        );
        assert_ne!(copy.id, br);
        // A timer comes with one push-button (format 19), kept by its copy, and may have up to `MAX_BUTTONS`.
        assert_eq!(copy.buttons, DEFAULT_TIMER_BUTTONS);
        run(
            &mut doc,
            Command::SetButtons {
                branch: copy.id,
                buttons: 3,
            },
        );
        assert_eq!(doc.branch(copy.id).unwrap().buttons, 3);
        let mut labels = crate::labels::compute(&doc);
        assert!(
            !labels
                .branches
                .remove(&copy.id)
                .unwrap_or_default()
                .is_empty(),
            "its buttons carry the label of the light"
        );
        run(&mut doc, Command::RemoveBranch { branch: br });
        assert_eq!(doc.circuit(c).unwrap().branches.len(), 1);
        // A timer drives lights only.
        run(
            &mut doc,
            Command::AddBranch {
                circuit: c,
                kind: "socket".into(),
            },
        );
        let sb = doc.circuit(c).unwrap().branches[1].id;
        assert_eq!(
            apply(
                &mut doc,
                &Command::SetDevice {
                    branch: sb,
                    device: Some("timer".into())
                }
            ),
            Err(CoreError::InvalidValue)
        );
        run(
            &mut doc,
            Command::SetDevice {
                branch: sb,
                device: Some("contactor".into()),
            },
        );
        assert_eq!(file::read(&file::write(&doc)).unwrap(), doc);
    }

    #[test]
    fn a_circuit_moves_under_another_differential_of_its_board_only() {
        let mut doc = Document::new();
        let (head, d) = (doc.differentials[0].id, child(&doc));
        let a = circuit(&mut doc, d, Some("socket"));
        let b = circuit(&mut doc, d, Some("light"));
        let c = circuit(&mut doc, d, Some("socket"));
        // Up and down under the same differential: "before the circuit at `at`", counting itself.
        run(
            &mut doc,
            Command::MoveCircuit {
                circuit: c,
                holder: d,
                at: 0,
            },
        );
        assert_eq!(circuit_ids(&doc), [c, a, b]);
        run(
            &mut doc,
            Command::MoveCircuit {
                circuit: c,
                holder: d,
                at: 3,
            },
        );
        assert_eq!(circuit_ids(&doc), [a, b, c]);
        run(
            &mut doc,
            Command::MoveCircuit {
                circuit: a,
                holder: d,
                at: 2,
            },
        );
        assert_eq!(circuit_ids(&doc), [b, a, c]);
        assert_eq!(
            labels::compute(&doc).circuits[&a],
            "B",
            "letters follow the drawing"
        );
        assert_eq!(
            apply(
                &mut doc,
                &Command::MoveCircuit {
                    circuit: a,
                    holder: d,
                    at: 4
                }
            ),
            Err(CoreError::InvalidValue)
        );
        // Under the head differential alone: a socket circuit there misses its 30 mA, and says so.
        run(
            &mut doc,
            Command::MoveCircuit {
                circuit: c,
                holder: head,
                at: 0,
            },
        );
        assert_eq!(doc.circuit(c).unwrap().differential, head);
        assert!(rules::check(&doc)
            .iter()
            .any(|f| f.code == "needs_30ma" && f.circuit == Some(c)));
        // Not into another board.
        let (feed, board) = sub_board(&mut doc, d, "Garage");
        assert_eq!(
            apply(
                &mut doc,
                &Command::MoveCircuit {
                    circuit: a,
                    holder: board,
                    at: 0
                }
            ),
            Err(CoreError::InvalidValue)
        );
        // A feed moves within its board and keeps feeding its board.
        run(
            &mut doc,
            Command::MoveCircuit {
                circuit: feed,
                holder: d,
                at: 0,
            },
        );
        assert_eq!(doc.fed_board(feed).map(|x| x.id), Some(board));
        file::validate(&doc).unwrap();
    }

    #[test]
    fn a_circuit_is_inserted_between_two_others() {
        let mut doc = Document::new();
        let d = child(&doc);
        let a = circuit(&mut doc, d, Some("socket"));
        let b = circuit(&mut doc, d, Some("socket"));
        run(
            &mut doc,
            Command::InsertCircuit {
                differential: d,
                at: 1,
            },
        );
        let new = circuit_ids(&doc)[1];
        assert!(new != a && new != b && doc.circuit(new).unwrap().is_empty());
        assert_eq!(circuit_ids(&doc), [a, new, b]);
        run(
            &mut doc,
            Command::InsertCircuit {
                differential: d,
                at: 0,
            },
        );
        assert_eq!(circuit_ids(&doc)[1..], [a, new, b]);
        assert_eq!(
            apply(
                &mut doc,
                &Command::InsertCircuit {
                    differential: d,
                    at: 9
                }
            ),
            Err(CoreError::InvalidValue)
        );
        let main = doc.main_board();
        assert_eq!(
            apply(
                &mut doc,
                &Command::InsertCircuit {
                    differential: main,
                    at: 0
                }
            ),
            Err(CoreError::UnknownDifferential)
        );
    }

    fn diff_ids(doc: &Document, board: Id, parent: Option<Id>) -> Vec<Id> {
        doc.differentials
            .iter()
            .filter(|d| d.board == board && d.parent == parent)
            .map(|d| d.id)
            .collect()
    }

    #[test]
    fn a_differential_is_inserted_between_two_others() {
        let mut doc = Document::new();
        let main = doc.main_board();
        let (head, d1) = (doc.differentials[0].id, child(&doc));
        run(
            &mut doc,
            Command::AddDifferential {
                parent: Some(head),
                board: None,
            },
        );
        let d2 = doc.differentials.last().unwrap().id;
        run(
            &mut doc,
            Command::InsertDifferential {
                parent: Some(head),
                board: None,
                at: 1,
            },
        );
        let new = doc.differentials.iter().map(|d| d.id).max().unwrap();
        assert_eq!(diff_ids(&doc, main, Some(head)), [d1, new, d2]);
        assert_eq!(doc.differential(new).unwrap().sensitivity_ma, 30);
        // A head before the general one: a 30 mA, the general one being there already.
        run(
            &mut doc,
            Command::InsertDifferential {
                parent: None,
                board: None,
                at: 0,
            },
        );
        let first = diff_ids(&doc, main, None)[0];
        assert!(first != head && doc.differential(first).unwrap().sensitivity_ma == 30);
        assert_eq!(
            apply(
                &mut doc,
                &Command::InsertDifferential {
                    parent: Some(head),
                    board: None,
                    at: 9
                }
            ),
            Err(CoreError::InvalidValue)
        );
        assert_eq!(
            apply(
                &mut doc,
                &Command::InsertDifferential {
                    parent: Some(d1),
                    board: None,
                    at: 0
                }
            ),
            Err(CoreError::DifferentialTooDeep)
        );
        file::validate(&doc).unwrap();
    }

    #[test]
    fn a_differential_moves_with_its_circuits_within_its_board() {
        let mut doc = Document::new();
        let main = doc.main_board();
        let (h1, d1) = (doc.differentials[0].id, child(&doc));
        let a = circuit(&mut doc, d1, Some("socket"));
        run(
            &mut doc,
            Command::AddDifferential {
                parent: None,
                board: None,
            },
        );
        let h2 = doc.differentials.last().unwrap().id;
        run(
            &mut doc,
            Command::SetDifferential {
                differential: h2,
                sensitivity_ma: 30,
                kind: DifferentialType::A,
                rating_a: 40,
            },
        );
        let b = circuit(&mut doc, h2, Some("socket"));
        let (feed, board) = sub_board(&mut doc, h2, "Garage");
        let in_sub = circuit(&mut doc, board, Some("socket"));
        let letters = |doc: &Document| {
            [a, b, feed, in_sub].map(|c| labels::compute(doc).circuits[&c].clone())
        };
        assert_eq!(letters(&doc), ["A", "B", "C", "D"]);
        // The second head first: its circuits, its feed and the sub-board's letters move along.
        run(
            &mut doc,
            Command::MoveDifferential {
                differential: h2,
                parent: None,
                at: 0,
            },
        );
        assert_eq!(diff_ids(&doc, main, None), [h2, h1]);
        assert_eq!(
            letters(&doc),
            ["C", "A", "B", "D"],
            "the main board first, then the sub-board"
        );
        assert_eq!(doc.fed_board(feed).map(|x| x.id), Some(board));
        file::validate(&doc).unwrap();
        // Its own place: nothing moves.
        let before = doc.clone();
        run(
            &mut doc,
            Command::MoveDifferential {
                differential: h2,
                parent: None,
                at: 1,
            },
        );
        assert_eq!(doc, before);
        // A head with nothing under it goes under the other head, and back to a head.
        run(
            &mut doc,
            Command::MoveDifferential {
                differential: h2,
                parent: Some(h1),
                at: 0,
            },
        );
        assert_eq!(
            (
                doc.differential(h2).unwrap().parent,
                diff_ids(&doc, main, Some(h1))
            ),
            (Some(h1), vec![h2, d1])
        );
        assert!(codes(&doc).is_empty(), "{:?}", codes(&doc));
        file::validate(&doc).unwrap();
        run(
            &mut doc,
            Command::MoveDifferential {
                differential: d1,
                parent: None,
                at: 1,
            },
        );
        assert_eq!(diff_ids(&doc, main, None), [h1, d1]);
        assert_eq!(
            doc.circuit(a).unwrap().differential,
            d1,
            "its circuits follow"
        );
        file::validate(&doc).unwrap();
        // Two levels at most, one board, no place beyond the last.
        assert_eq!(
            apply(
                &mut doc,
                &Command::MoveDifferential {
                    differential: h1,
                    parent: Some(d1),
                    at: 0
                }
            ),
            Err(CoreError::DifferentialTooDeep),
            "h1 leads h2"
        );
        assert_eq!(
            apply(
                &mut doc,
                &Command::MoveDifferential {
                    differential: d1,
                    parent: Some(d1),
                    at: 0
                }
            ),
            Err(CoreError::DifferentialTooDeep)
        );
        assert_eq!(
            apply(
                &mut doc,
                &Command::MoveDifferential {
                    differential: h2,
                    parent: Some(h2),
                    at: 0
                }
            ),
            Err(CoreError::DifferentialTooDeep)
        );
        assert_eq!(
            apply(
                &mut doc,
                &Command::MoveDifferential {
                    differential: d1,
                    parent: None,
                    at: 3
                }
            ),
            Err(CoreError::InvalidValue)
        );
        run(
            &mut doc,
            Command::AddDifferential {
                parent: None,
                board: Some(board),
            },
        );
        let sub_head = doc.differentials.last().unwrap().id;
        assert_eq!(
            apply(
                &mut doc,
                &Command::MoveDifferential {
                    differential: d1,
                    parent: Some(sub_head),
                    at: 0
                }
            ),
            Err(CoreError::InvalidValue)
        );
        assert_eq!(file::read(&file::write(&doc)).unwrap(), doc);
    }

    #[test]
    fn a_child_of_25_a_moved_to_the_head_of_the_main_board_is_reported() {
        let mut doc = Document::new();
        let d = child(&doc);
        circuit(&mut doc, d, Some("socket"));
        run(
            &mut doc,
            Command::SetDifferential {
                differential: d,
                sensitivity_ma: 30,
                kind: DifferentialType::A,
                rating_a: 25,
            },
        );
        assert!(!codes(&doc).contains(&"head_rating_too_low"));
        run(
            &mut doc,
            Command::MoveDifferential {
                differential: d,
                parent: None,
                at: 0,
            },
        );
        assert!(
            codes(&doc).contains(&"head_rating_too_low"),
            "{:?}",
            codes(&doc)
        );
    }

    #[test]
    fn levels_are_added_named_ordered_and_removed() {
        let mut doc = Document::new();
        let child = doc.differentials[1].id;
        run(
            &mut doc,
            Command::AddCircuit {
                differential: child,
            },
        );
        let c = doc.circuits[0].id;
        run(
            &mut doc,
            Command::AddBranch {
                circuit: c,
                kind: "light".into(),
            },
        );
        let light = doc.circuits[0].points()[0].id;
        run(
            &mut doc,
            Command::SetQuantity {
                point: light,
                quantity: 3,
            },
        );
        let ground = doc.floors[0].id;
        run(
            &mut doc,
            Command::AddWall {
                floor: ground,
                x1: 0,
                y1: 0,
                x2: 400,
                y2: 0,
                kind: WallKind::Partition,
            },
        );
        run(
            &mut doc,
            Command::AddWall {
                floor: ground,
                x1: 400,
                y1: 0,
                x2: 400,
                y2: 300,
                kind: WallKind::Partition,
            },
        );
        let wall = doc.floors[0].walls[0].id;
        run(
            &mut doc,
            Command::AddOpening {
                wall,
                kind: OpeningKind::Door,
                at: 100,
            },
        );
        run(
            &mut doc,
            Command::AddRoom {
                floor: ground,
                name: "Salon".into(),
                x: 200,
                y: 150,
            },
        );

        // Above the ground floor, with its walls and nothing else of it; then a cellar, moved to the bottom.
        run(
            &mut doc,
            Command::AddFloor {
                name: "  Étage ".into(),
                after: Some(ground),
                walls_from: Some(ground),
            },
        );
        let upstairs = doc.floors[1].clone();
        assert_eq!(upstairs.name, "Étage");
        assert_eq!(
            upstairs
                .walls
                .iter()
                .map(|w| (w.x1, w.y1, w.x2, w.y2))
                .collect::<Vec<_>>(),
            vec![(0, 0, 400, 0), (400, 0, 400, 300)]
        );
        assert!(
            upstairs
                .walls
                .iter()
                .all(|w| doc.floors[0].walls.iter().all(|g| g.id != w.id)),
            "walls of its own"
        );
        assert!(
            upstairs.openings.is_empty()
                && upstairs.rooms.is_empty()
                && upstairs.placements.is_empty()
        );
        run(
            &mut doc,
            Command::AddFloor {
                name: "Cave".into(),
                after: None,
                walls_from: None,
            },
        );
        let cellar = doc.floors[2].id;
        assert!(doc.floors[2].walls.is_empty());
        run(
            &mut doc,
            Command::MoveFloor {
                floor: cellar,
                up: false,
            },
        );
        run(
            &mut doc,
            Command::MoveFloor {
                floor: cellar,
                up: false,
            },
        );
        assert_eq!(
            doc.floors
                .iter()
                .map(|f| f.name.as_str())
                .collect::<Vec<_>>(),
            vec!["Cave", "", "Étage"]
        );
        assert_eq!(
            apply(
                &mut doc,
                &Command::MoveFloor {
                    floor: cellar,
                    up: false
                }
            ),
            Err(CoreError::InvalidValue)
        );
        assert_eq!(
            apply(
                &mut doc,
                &Command::MoveFloor {
                    floor: upstairs.id,
                    up: true
                }
            ),
            Err(CoreError::InvalidValue)
        );
        run(
            &mut doc,
            Command::RenameFloor {
                floor: ground,
                name: "Rez-de-chaussée".into(),
            },
        );
        assert_eq!(doc.floors[1].name, "Rez-de-chaussée");
        assert_eq!(
            apply(
                &mut doc,
                &Command::RenameFloor {
                    floor: ground,
                    name: "  ".into()
                }
            ),
            Err(CoreError::InvalidValue)
        );
        assert_eq!(
            apply(
                &mut doc,
                &Command::AddFloor {
                    name: "X".into(),
                    after: Some(999),
                    walls_from: None
                }
            ),
            Err(CoreError::UnknownPlanItem)
        );
        assert!(crate::file::validate(&doc).is_ok());
        assert_eq!(crate::file::read(&crate::file::write(&doc)).unwrap(), doc);

        // One light in three copies, shared out between two levels; "to place" is counted for the whole house.
        run(
            &mut doc,
            Command::Place {
                floor: ground,
                what: Placed::Point { point: light },
                x: 100,
                y: 100,
                angle: 0,
            },
        );
        run(
            &mut doc,
            Command::Place {
                floor: ground,
                what: Placed::Point { point: light },
                x: 200,
                y: 100,
                angle: 0,
            },
        );
        run(
            &mut doc,
            Command::Place {
                floor: upstairs.id,
                what: Placed::Point { point: light },
                x: 100,
                y: 100,
                angle: 0,
            },
        );
        let left = plan::remaining(&doc);
        run(
            &mut doc,
            Command::SetQuantity {
                point: light,
                quantity: 2,
            },
        );
        assert_eq!(
            doc.floors.iter().map(|f| f.placements.len()).sum::<usize>(),
            2,
            "one symbol too many goes"
        );
        run(
            &mut doc,
            Command::SetQuantity {
                point: light,
                quantity: 3,
            },
        );

        // Removing a level gives back what was placed on it; the last level stays.
        let before = plan::remaining(&doc);
        let on_ground = doc.floors[1].placements.len() as u32;
        run(&mut doc, Command::RemoveFloor { floor: ground });
        assert_eq!(doc.floors.len(), 2);
        assert_eq!(plan::remaining(&doc), before + on_ground);
        assert!(left <= plan::remaining(&doc));
        run(&mut doc, Command::RemoveFloor { floor: cellar });
        assert_eq!(
            apply(&mut doc, &Command::RemoveFloor { floor: upstairs.id }),
            Err(CoreError::LastFloor)
        );
        assert_eq!(
            apply(&mut doc, &Command::RemoveFloor { floor: cellar }),
            Err(CoreError::UnknownPlanItem)
        );

        // No more levels than a file may hold.
        while doc.floors.len() < plan::MAX_FLOORS {
            run(
                &mut doc,
                Command::AddFloor {
                    name: "Niveau".into(),
                    after: None,
                    walls_from: None,
                },
            );
        }
        let full = doc.clone();
        assert_eq!(
            apply(
                &mut doc,
                &Command::AddFloor {
                    name: "Trop".into(),
                    after: None,
                    walls_from: None
                }
            ),
            Err(CoreError::TooManyFloors)
        );
        assert_eq!(doc, full);
    }

    // Format 19 (docs/adr/0028-minuterie-et-prise-commandee.md).

    #[test]
    fn the_2x230_network_behaves_as_single_phase_and_is_written_as_such() {
        let mut doc = Document::new();
        run(
            &mut doc,
            Command::SetNetwork {
                network: Network::Tri400N,
            },
        );
        let c = circuit(&mut doc, child(&Document::new()), Some("socket"));
        run(
            &mut doc,
            Command::SetThreePhase {
                circuit: c,
                on: true,
            },
        );
        run(
            &mut doc,
            Command::SetNetwork {
                network: Network::Bi230,
            },
        );
        assert!(
            !doc.circuit(c).unwrap().three_phase,
            "no three-phase circuit on two phases"
        );
        assert_eq!(
            (
                doc.network.poles(),
                doc.network.is_three_phase(),
                doc.network.text()
            ),
            (2, false, "2 x 230 V")
        );
        assert_eq!(
            apply(
                &mut doc,
                &Command::SetThreePhase {
                    circuit: c,
                    on: true
                }
            ),
            Err(CoreError::InvalidValue)
        );
        assert_eq!(file::read(&file::write(&doc)).unwrap(), doc);
    }

    #[test]
    fn a_10ma_16a_residual_current_device_is_accepted_below_the_head_only() {
        let mut doc = Document::new();
        let d = child(&doc);
        run(
            &mut doc,
            Command::SetDifferential {
                differential: d,
                sensitivity_ma: 10,
                kind: DifferentialType::A,
                rating_a: 16,
            },
        );
        let c = circuit(&mut doc, d, Some("whirlpool"));
        assert!(
            !codes(&doc)
                .iter()
                .any(|c| c.starts_with("needs_30ma") || c.starts_with("head_rating")),
            "{:?}",
            codes(&doc)
        );
        assert_eq!(file::read(&file::write(&doc)).unwrap(), doc);
        // At the head it is too small (5.3.5.3 a).
        let head = doc.differentials[0].id;
        run(
            &mut doc,
            Command::SetDifferential {
                differential: head,
                sensitivity_ma: 300,
                kind: DifferentialType::A,
                rating_a: 16,
            },
        );
        assert!(codes(&doc).contains(&"head_rating_too_low"));
        // A whirlpool bath uses water: behind 300 mA only it needs 30 mA (4.2.4.3 b).
        run(
            &mut doc,
            Command::SetDifferential {
                differential: head,
                sensitivity_ma: 300,
                kind: DifferentialType::A,
                rating_a: 63,
            },
        );
        run(
            &mut doc,
            Command::MoveCircuit {
                circuit: c,
                holder: head,
                at: 0,
            },
        );
        assert!(codes(&doc).contains(&"needs_30ma"));
        for (ma, a) in [(20, 40), (30, 20)] {
            assert_eq!(
                apply(
                    &mut doc,
                    &Command::SetDifferential {
                        differential: d,
                        sensitivity_ma: ma,
                        kind: DifferentialType::A,
                        rating_a: a
                    }
                ),
                Err(CoreError::InvalidValue)
            );
        }
    }

    #[test]
    fn a_pull_cord_switch_switches_like_a_switch_and_a_hob_stays_alone() {
        let mut doc = Document::new();
        let (c, br, ids) = wired(&mut doc, &["control_pull", "wall_light"]);
        let g = &doc.branch(br).unwrap().groups()[0];
        assert_eq!(
            (g.controls.clone(), g.out1.clone()),
            (vec![ids[0]], vec![ids[1]])
        );
        let l = labels::compute(&doc);
        assert_eq!(
            l.points[&ids[0]], l.points[&ids[1]],
            "the pull-cord switch carries the label of its light"
        );
        assert!(
            crate::symbols::upright("control_pull", 1).contains("V20"),
            "drawn as E11, with its cord"
        );
        let hob = circuit(&mut doc, child(&Document::new()), Some("hob"));
        assert!(!codes(&doc).contains(&"dedicated_not_alone"));
        run(
            &mut doc,
            Command::AddBranch {
                circuit: hob,
                kind: "oven".into(),
            },
        );
        assert!(
            codes(&doc).contains(&"dedicated_not_alone"),
            "a hob is alone on its circuit (5.2.1.2)"
        );
        assert_eq!(catalog::mention("whirlpool"), Some("mention.whirlpool"));
        let _ = c;
    }

    #[test]
    fn a_socket_is_switched_by_the_switch_before_it_only_when_marked() {
        let mut doc = Document::new();
        let (_, br, ids) = wired(&mut doc, &["control_bipolar", "socket"]);
        assert!(
            doc.branch(br).unwrap().groups()[0].out1.is_empty(),
            "unmarked, as before format 19"
        );
        assert!(codes(&doc).contains(&"switch_controls_nothing"));
        run(
            &mut doc,
            Command::SetSocketOption {
                point: ids[1],
                option: "controlled".into(),
                on: true,
            },
        );
        assert_eq!(doc.branch(br).unwrap().groups()[0].out1, vec![ids[1]]);
        assert!(!codes(&doc).contains(&"switch_controls_nothing"));
        let l = labels::compute(&doc);
        assert_eq!(
            l.points[&ids[0]], l.points[&ids[1]],
            "the switch carries the label of its socket"
        );
        assert_eq!(
            doc.point(ids[1]).unwrap().socket_flags(),
            "ec",
            "not part of the drawing"
        );
        assert_eq!(file::read(&file::write(&doc)).unwrap(), doc);
        // A board device still drives lights only: a teleswitch is refused on a branch with a controlled socket alone.
        let (_, sb, sids) = wired(&mut doc, &["socket"]);
        run(
            &mut doc,
            Command::SetSocketOption {
                point: sids[0],
                option: "controlled".into(),
                on: true,
            },
        );
        assert_eq!(
            apply(
                &mut doc,
                &Command::SetDevice {
                    branch: sb,
                    device: Some("teleswitch".into())
                }
            ),
            Err(CoreError::InvalidValue)
        );
        // Only a socket takes the option.
        let (_, _, lids) = wired(&mut doc, &["control_switch", "light"]);
        assert_eq!(
            apply(
                &mut doc,
                &Command::SetSocketOption {
                    point: lids[1],
                    option: "controlled".into(),
                    on: true
                }
            ),
            Err(CoreError::InvalidValue)
        );
    }
}
