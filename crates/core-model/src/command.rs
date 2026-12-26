//! Every mutation of the document is a command. The UI never edits the document itself.

use serde::{Deserialize, Serialize};

use crate::catalog;
use crate::file;
use crate::model::*;
use crate::plan;

mod limits;
#[path = "command/plan.rs"]
mod plan_ops;
#[path = "command/tree.rs"]
mod tree;

pub use limits::*;
use plan_ops::{
    floor_mut, furniture_mut, image_mut, join_aligned, move_corner, push_walls, room_mut,
    room_name, stair_mut, zone_mut,
};
use tree::{
    add_branch, add_differential, add_item, board_name, circuit_slot, detach_picked, detach_run,
    differential_slot, move_picked, move_run, remove_picked, renew_ids, take_item,
};

/// The breaker and the section of a circuit, set together.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Rating {
    pub circuit: Id,
    pub breaker_a: u32,
    pub section_x10: u32,
}

/// A field of the title block and what it becomes. `field` is one of `META_FIELDS`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct MetaValue {
    pub field: String,
    pub value: String,
}

/// Ready-made circuit templates for fast entry on site.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum CircuitPreset {
    /// 20 A · 2.5 mm² · XVB · 1 socket outlet.
    Sockets20a,
    /// 16 A · 1.5 mm² · XVB · 1 switch + 1 light point.
    Lighting16a,
    /// 20 A · 2.5 mm² · XVB (dedicated appliance).
    Dedicated20a,
    /// 32 A · 6 mm² · XVB (hob / cooker / charger).
    Dedicated32a,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Command {
    SetNetwork {
        network: Network,
    },
    /// `parent == None`: a new head differential of `board` (the main board when `None`), right after the meter
    /// or the sub-board's feed. Under a `parent`, the new one sits in the parent's board.
    AddDifferential {
        parent: Option<Id>,
        #[cfg_attr(test, ts(optional = nullable))]
        #[serde(default)]
        board: Option<Id>,
    },
    /// Like `AddDifferential`, but the new one takes position `at` among its siblings: the head differentials of the
    /// board, or the differentials under `parent` (0 = first; `at` = their number = last).
    InsertDifferential {
        parent: Option<Id>,
        #[cfg_attr(test, ts(optional = nullable))]
        #[serde(default)]
        board: Option<Id>,
        at: u32,
    },
    /// Moves the differential, with its circuits and the differentials under it, to position `at` among the head
    /// differentials of its board (`parent == None`) or among those under `parent`, before the one now there (`at` =
    /// their number: last). Within its board only, never under itself, and `MAX_DIFFERENTIAL_DEPTH` levels at most
    /// with what hangs under it.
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
    /// Adds a pre-configured circuit under `differential` in one undoable step.
    AddPresetCircuit {
        differential: Id,
        preset: CircuitPreset,
        #[serde(default)]
        name: String,
    },
    /// Marks a circuit as built before 1/10/1981 ("partie ancienne", RGIE 3.1.2.1 a, format 22).
    SetOldPart {
        circuit: Id,
        on: bool,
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
    /// Inserts a validated copy of `circuit` under `holder` (a differential or a sub-board's feed) at position `at`
    /// among those of `holder` (`at` = their number: last). All identifiers are renewed (still to place on the plan).
    PasteCircuit {
        holder: Id,
        at: u32,
        circuit: Circuit,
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
    /// Breaker and section of several circuits in one step: the corrections of `View.rating_fixes`. All or nothing;
    /// refused when empty or when a circuit is named twice.
    SetRatings {
        ratings: Vec<Rating>,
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
    /// Inserts a validated copy of `branch` at position `at` of `circuit` (`at` = number of branches: last),
    /// under new identifiers (still to place on the plan). Not on the feed of a sub-board.
    PasteBranch {
        circuit: Id,
        at: u32,
        branch: Branch,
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
    /// Inserts a validated copy of `point` at position `at` of `branch` (`at` = number of elements: last),
    /// under a new identifier (still to place on the plan).
    PasteItem {
        branch: Id,
        at: u32,
        point: Point,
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
    /// Moves the elements chosen together on the diagram (1 to `MAX_PICKED`, from any branches and circuits) into
    /// `branch`, side by side before the element now at `at`, in the order the diagram reads them. A control brings its
    /// group, as with `MoveGroup`; an element named twice counts once. All or nothing: refused with `BranchFull` when
    /// `branch` would hold more than `MAX_ITEMS`. Branches left empty go in the same step.
    MoveItems {
        points: Vec<Id>,
        branch: Id,
        at: u32,
    },
    /// Like `MoveItems`, into one new branch at position `at` of `circuit` (places counted before anything moves).
    DetachItems {
        points: Vec<Id>,
        circuit: Id,
        at: u32,
    },
    /// Removes the elements chosen together, each alone (a control without what it switches), in one step; branches
    /// left empty go.
    RemoveItems {
        points: Vec<Id>,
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
    /// Colour and strength of a light in the 3D visit; `None` gives back what its kind usually has (format 32).
    SetLamp {
        point: Id,
        #[cfg_attr(test, ts(optional = nullable))]
        #[serde(default)]
        tint: Option<crate::model::LampTint>,
        #[cfg_attr(test, ts(optional = nullable))]
        #[serde(default)]
        strength: Option<crate::model::LampStrength>,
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
    /// The width of the rows of a board, in modules: one of `ROW_WIDTHS`.
    SetBoardWidth {
        board: Id,
        modules: u32,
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
    /// Several fields of the title block in one step: a locality with its postcode, or "Mes informations". All or
    /// nothing; refused when empty or when a field is named twice.
    SetMetaFields {
        values: Vec<MetaValue>,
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
    /// Company logo printed in the title block (format 22); set via `Request::Logo`.
    SetLogo {
        #[cfg_attr(test, ts(optional = nullable))]
        logo: Option<Logo>,
    },
    /// Include DIN board front sheets in the printed dossier (format 22).
    SetDossierBoards {
        on: bool,
    },
    /// Include 1:1 DIN rail label strips in the printed dossier (format 22).
    SetDossierLabels {
        on: bool,
    },
    /// Print the position plan of each level on two sheets, lighting and the rest (format 24).
    SetDossierSplitLights {
        on: bool,
    },
    /// End the dossier with pictures of the 3D view (format 33).
    SetDossierPictures {
        on: bool,
    },
    /// Size of the symbols on the position plan (format 23). What hangs on a wall moves with it, in the same step,
    /// so that it keeps touching its wall.
    SetSymbolSize {
        size: SymbolSize,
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
    /// Moves the label of a symbol to `at`, centimetres from the centre of the symbol, within
    /// `plan::LABEL_REACH_CM`; `None` puts it back in its usual place (format 24).
    MoveLabel {
        placement: Id,
        #[cfg_attr(test, ts(optional = nullable))]
        #[serde(default)]
        at: Option<[i32; 2]>,
    },
    /// Sets how high a symbol hangs on its wall, centimetres above the finished floor, within
    /// `plan::HEIGHT_CM`; `None` gives back the usual height of its kind (format 30).
    SetHeight {
        placement: Id,
        #[cfg_attr(test, ts(optional = nullable))]
        #[serde(default)]
        height_cm: Option<i32>,
    },
    /// Says that a symbol behind a wardrobe or an open door is there on purpose, or takes it back (format 30).
    AcceptHidden {
        placement: Id,
        ok: bool,
    },
    /// Takes the symbol off the plan; the point stays in the installation.
    RemovePlacement {
        placement: Id,
    },
    /// Opens `wall` for a door, double door, sliding door, window, bay window or garage door, `at` centimetres
    /// from its start (brought back inside the wall if needed), at the usual width of its kind, or the length of
    /// the wall when it is shorter. `flip` sets its initial orientation (checked with `plan::opening_flip_ok`).
    AddOpening {
        wall: Id,
        kind: OpeningKind,
        at: i32,
        #[serde(default)]
        flip: u8,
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
    /// Without `side`, puts the hinges or sliding leaf at the other edge ("inverser": door, sliding door, bay
    /// window); with `side`, opens on the other side of the wall ("retourner": door, double door, garage door).
    /// Anything else is refused.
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
    /// Puts a piece of furniture of `plan::FURNITURE` at its usual size, its back towards the top at angle 0.
    AddFurniture {
        floor: Id,
        kind: String,
        x: i32,
        y: i32,
        #[serde(default)]
        angle: u16,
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
    /// Sets how high the centre of a television is, centimetres above the finished floor, within `plan::HEIGHT_CM`;
    /// `None` gives back its usual height (format 31).
    SetFurnitureHeight {
        furniture: Id,
        #[cfg_attr(test, ts(optional = nullable))]
        #[serde(default)]
        height_cm: Option<i32>,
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
        #[cfg_attr(test, ts(optional = nullable))]
        #[serde(default)]
        after: Option<Id>,
        #[cfg_attr(test, ts(optional = nullable))]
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
#[cfg_attr(test, derive(ts_rs::TS))]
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
    /// A differential hangs `MAX_DIFFERENTIAL_DEPTH` levels deep at most, never under itself.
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
    /// The answer pasted from an AI holds no readable block of changes (`ai::read`).
    AiAnswerUnreadable,
    /// The answer pasted from an AI was written for a newer format of the exchange.
    AiAnswerTooNew,
}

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
                let above = doc.differential(*p).ok_or(CoreError::UnknownDifferential)?;
                // In the same board, never under itself nor under one that hangs under it, and with what hangs
                // under it, `MAX_DIFFERENTIAL_DEPTH` levels at most.
                if *p == *differential
                    || doc.is_under(*p, *differential)
                    || doc.differential_depth(*p) + 1 + doc.levels_below(*differential)
                        > MAX_DIFFERENTIAL_DEPTH
                {
                    return Err(CoreError::DifferentialTooDeep);
                }
                if above.board != board {
                    return Err(CoreError::InvalidValue);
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
        Command::AddPresetCircuit {
            differential,
            preset,
            name,
        } => {
            doc.holder(*differential)
                .ok_or(CoreError::UnknownDifferential)?;
            let id = doc.fresh_id();
            let mut c = Circuit::new(id, *differential);
            c.name = name.trim().chars().take(60).collect();
            match preset {
                CircuitPreset::Sockets20a => {
                    c.breaker_a = 20;
                    c.section_x10 = 25;
                    let (b, p) = (doc.fresh_id(), doc.fresh_id());
                    c.branches
                        .push(Branch::new(b, vec![Point::new(p, "socket")]));
                }
                CircuitPreset::Lighting16a => {
                    c.breaker_a = 16;
                    c.section_x10 = 15;
                    let (b, sw, l) = (doc.fresh_id(), doc.fresh_id(), doc.fresh_id());
                    c.branches.push(Branch::new(
                        b,
                        vec![Point::new(sw, "control_single"), Point::new(l, "light")],
                    ));
                }
                CircuitPreset::Dedicated20a => {
                    c.breaker_a = 20;
                    c.section_x10 = 25;
                }
                CircuitPreset::Dedicated32a => {
                    c.breaker_a = 32;
                    c.section_x10 = 60;
                }
            }
            doc.circuits.push(c);
        }
        Command::SetOldPart { circuit, on } => {
            doc.circuit_mut(*circuit)
                .ok_or(CoreError::UnknownCircuit)?
                .old_part = *on;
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
        Command::PasteCircuit {
            holder,
            at,
            circuit,
        } => {
            doc.holder(*holder).ok_or(CoreError::UnknownDifferential)?;
            let slot = circuit_slot(doc, *holder, *at as usize).ok_or(CoreError::InvalidValue)?;
            if !file::circuit_fields_ok(circuit) {
                return Err(CoreError::InvalidValue);
            }
            let total_points: usize = doc.circuits.iter().map(|c| c.items().count()).sum();
            if doc.circuits.len() >= file::MAX_CIRCUITS
                || total_points + circuit.items().count() > file::MAX_POINTS
            {
                return Err(CoreError::InvalidValue);
            }
            let mut copy = circuit.clone();
            copy.id = doc.fresh_id();
            copy.differential = *holder;
            if !doc.network.is_three_phase() {
                copy.three_phase = false;
            }
            for b in &mut copy.branches {
                renew_ids(doc, b);
            }
            doc.circuits.insert(slot, copy);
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
        Command::SetRatings { ratings } => {
            let mut seen = std::collections::BTreeSet::new();
            if ratings.is_empty() || !ratings.iter().all(|r| seen.insert(r.circuit)) {
                return Err(CoreError::InvalidValue);
            }
            for r in ratings {
                let (circuit, amps, section_x10) = (r.circuit, r.breaker_a, r.section_x10);
                apply(doc, &Command::SetBreaker { circuit, amps })?;
                apply(
                    doc,
                    &Command::SetSection {
                        circuit,
                        section_x10,
                    },
                )?;
            }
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
        Command::PasteBranch {
            circuit,
            at,
            branch,
        } => {
            if doc.fed_board(*circuit).is_some() {
                return Err(CoreError::BoardInUse);
            }
            let c = doc.circuit(*circuit).ok_or(CoreError::UnknownCircuit)?;
            if c.branches.len() >= MAX_BRANCHES {
                return Err(CoreError::CircuitFull);
            }
            if *at as usize > c.branches.len() || !file::branch_ok(branch) {
                return Err(CoreError::InvalidValue);
            }
            let total_points: usize = doc.circuits.iter().map(|c| c.items().count()).sum();
            if total_points + branch.items.len() > file::MAX_POINTS {
                return Err(CoreError::InvalidValue);
            }
            let mut copy = branch.clone();
            renew_ids(doc, &mut copy);
            doc.circuit_mut(*circuit)
                .ok_or(CoreError::UnknownCircuit)?
                .branches
                .insert(*at as usize, copy);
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
        Command::PasteItem { branch, at, point } => {
            let b = doc.branch(*branch).ok_or(CoreError::UnknownBranch)?;
            if b.items.len() >= MAX_ITEMS {
                return Err(CoreError::BranchFull);
            }
            if *at as usize > b.items.len() || !file::point_ok(point) {
                return Err(CoreError::InvalidValue);
            }
            let total_points: usize = doc.circuits.iter().map(|c| c.items().count()).sum();
            if total_points + 1 > file::MAX_POINTS {
                return Err(CoreError::InvalidValue);
            }
            let mut copy = point.clone();
            copy.id = doc.fresh_id();
            doc.branch_mut(*branch)
                .ok_or(CoreError::UnknownBranch)?
                .items
                .insert(*at as usize, copy);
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
        Command::MoveItems { points, branch, at } => {
            move_picked(doc, points, *branch, *at as usize)?
        }
        Command::DetachItems {
            points,
            circuit,
            at,
        } => detach_picked(doc, points, *circuit, *at as usize)?,
        Command::RemoveItems { points } => remove_picked(doc, points)?,
        Command::SetQuantity { point, quantity } => {
            let p = doc.point_mut(*point).ok_or(CoreError::UnknownPoint)?;
            if !(1..=8).contains(quantity) || p.is_control() && *quantity != 1 {
                return Err(CoreError::InvalidValue);
            }
            // Several sockets start side by side; the "x3" writing stays one click away (`SetSideBySide`).
            if p.quantity == 1 && *quantity > 1 && catalog::kind(&p.kind).is_some_and(|k| k.socket)
            {
                p.side_by_side = true;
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
        Command::SetLamp {
            point,
            tint,
            strength,
        } => {
            let p = doc.point_mut(*point).ok_or(CoreError::UnknownPoint)?;
            if !p.is_light() {
                return Err(CoreError::InvalidValue);
            }
            (p.tint, p.strength) = (*tint, *strength);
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
                row_modules: crate::model::ROW_WIDTHS[0],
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
        Command::SetBoardWidth { board, modules } => {
            if !crate::model::ROW_WIDTHS.contains(modules) {
                return Err(CoreError::InvalidValue);
            }
            doc.boards
                .iter_mut()
                .find(|b| b.id == *board)
                .ok_or(CoreError::UnknownBoard)?
                .row_modules = *modules;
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
        Command::SetMetaFields { values } => {
            let mut seen = std::collections::BTreeSet::new();
            if values.is_empty() || !values.iter().all(|v| seen.insert(v.field.as_str())) {
                return Err(CoreError::InvalidValue);
            }
            for MetaValue { field, value } in values.iter().cloned() {
                apply(doc, &Command::SetMeta { field, value })?;
            }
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
        Command::SetLogo { logo } => {
            if let Some(l) = logo {
                if l.picture.is_empty() || l.width_px == 0 || l.height_px == 0 {
                    return Err(CoreError::InvalidValue);
                }
            }
            doc.meta.logo = logo.clone();
        }
        Command::SetDossierBoards { on } => doc.meta.dossier_boards = *on,
        Command::SetDossierLabels { on } => doc.meta.dossier_labels = *on,
        Command::SetDossierSplitLights { on } => doc.meta.dossier_split_lights = *on,
        Command::SetDossierPictures { on } => doc.meta.dossier_pictures = *on,
        Command::SetSymbolSize { size } => {
            let (old, new) = (doc.meta.symbol_size.cm(), size.cm());
            let moves: Vec<(usize, usize, i32, i32)> = doc
                .floors
                .iter()
                .enumerate()
                .flat_map(|(fi, f)| {
                    f.placements
                        .iter()
                        .enumerate()
                        .map(move |(pi, p)| (fi, pi, p))
                })
                .filter_map(|(fi, pi, p)| {
                    let before = plan::mount_sized(doc, p.what, old)?;
                    let after = plan::mount_sized(doc, p.what, new)?;
                    let d = (after.offset_cm - before.offset_cm) as f64;
                    // Away from the wall: the symbol turns its back to it (`plan::mount`, `label_place`).
                    let a = (((p.angle as i32 - before.turn as i32).rem_euclid(360)) as f64)
                        .to_radians();
                    let x = (p.x as f64 - a.sin() * d).round() as i32;
                    let y = (p.y as f64 + a.cos() * d).round() as i32;
                    Some((fi, pi, x.clamp(0, PLAN_MAX_CM), y.clamp(0, PLAN_MAX_CM)))
                })
                .collect();
            for (fi, pi, x, y) in moves {
                let p = &mut doc.floors[fi].placements[pi];
                (p.x, p.y) = (x, y);
            }
            doc.meta.symbol_size = *size;
        }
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
            join_aligned(f);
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
                label: None,
                height_cm: None,
                hidden_ok: false,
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
                label: None,
                height_cm: None,
                hidden_ok: false,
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
            // What was on purpose there may not be here.
            p.hidden_ok &= (p.x, p.y, p.angle) == (*x, *y, *angle);
            (p.x, p.y, p.angle) = (*x, *y, *angle);
        }
        Command::MoveLabel { placement, at } => {
            if at.is_some_and(|a| !plan::label_within_reach(a)) {
                return Err(CoreError::InvalidValue);
            }
            let p = doc
                .floors
                .iter_mut()
                .flat_map(|f| f.placements.iter_mut())
                .find(|p| p.id == *placement)
                .ok_or(CoreError::UnknownPlanItem)?;
            p.label = *at;
        }
        Command::AcceptHidden { placement, ok } => {
            let (f, i) = doc
                .floors
                .iter()
                .enumerate()
                .find_map(|(f, floor)| {
                    let i = floor.placements.iter().position(|p| p.id == *placement)?;
                    Some((f, i))
                })
                .ok_or(CoreError::UnknownPlanItem)?;
            let floor = &doc.floors[f];
            let p = &floor.placements[i];
            let stand = plan::stand(doc, p.what).0;
            let face = crate::reach::face(floor, p, stand, plan::mount(doc, p.what));
            if *ok && crate::reach::hidden(doc, floor, p, face).is_none() {
                return Err(CoreError::InvalidValue);
            }
            doc.floors[f].placements[i].hidden_ok = *ok;
        }
        Command::SetHeight {
            placement,
            height_cm,
        } => {
            let what = doc
                .floors
                .iter()
                .flat_map(|f| f.placements.iter())
                .find(|p| p.id == *placement)
                .ok_or(CoreError::UnknownPlanItem)?
                .what;
            if height_cm.is_some_and(|h| !plan::height_allowed(doc, what, h)) {
                return Err(CoreError::InvalidValue);
            }
            for p in doc
                .floors
                .iter_mut()
                .flat_map(|f| f.placements.iter_mut())
                .filter(|p| p.id == *placement)
            {
                p.height_cm = *height_cm;
            }
        }
        Command::RemovePlacement { placement } => {
            let f = doc
                .floors
                .iter_mut()
                .find(|f| f.placements.iter().any(|p| p.id == *placement))
                .ok_or(CoreError::UnknownPlanItem)?;
            f.placements.retain(|p| p.id != *placement);
        }
        Command::AddOpening {
            wall,
            kind,
            at,
            flip,
        } => {
            if !plan::opening_flip_ok(*kind, *flip) {
                return Err(CoreError::InvalidValue);
            }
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
                flip: *flip,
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
                (OpeningKind::Door | OpeningKind::SlidingDoor | OpeningKind::BayWindow, false) => {
                    o.flip ^= 1
                }
                (OpeningKind::Door | OpeningKind::DoubleDoor | OpeningKind::Garage, true) => {
                    o.flip ^= 2
                }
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
            let turned = matches!(s.shape, StairShape::Quarter | StairShape::Winder);
            // A turning staircase may have a flight of 0 cm; a straight or spiral one needs a length.
            if !matches!(shape, StairShape::Quarter | StairShape::Winder)
                && s.length_cm < plan::STAIR_MIN_CM.1
            {
                s.length_cm = plan::STAIR_CM.1;
            }
            match shape {
                StairShape::Spiral => (s.width_cm, s.length2_cm) = (plan::SPIRAL_CM, 0),
                StairShape::Quarter | StairShape::Winder => {
                    if s.shape == StairShape::Spiral {
                        s.width_cm = plan::STAIR_CM.0;
                    }
                    // From a landing to winders and back, every size is kept, a flight of 0 cm too.
                    if !turned {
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
        Command::AddFurniture {
            floor,
            kind,
            x,
            y,
            angle,
        } => {
            let k = plan::furniture_kind(kind).ok_or(CoreError::InvalidValue)?;
            if !plan::in_plan(*x, *y) || *angle >= 360 {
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
                angle: *angle,
                height_cm: None,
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
            let m = furniture_mut(doc, *furniture)?;
            if !plan::furniture_size_ok(&m.kind, *width_cm, *depth_cm) {
                return Err(CoreError::InvalidValue);
            }
            (m.width_cm, m.depth_cm) = (*width_cm, *depth_cm);
        }
        Command::SetFurnitureHeight {
            furniture,
            height_cm,
        } => {
            let m = furniture_mut(doc, *furniture)?;
            if height_cm.is_some_and(|h| !plan::furniture_height_allowed(&m.kind, h)) {
                return Err(CoreError::InvalidValue);
            }
            m.height_cm = *height_cm;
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

#[cfg(test)]
#[path = "command/tests.rs"]
mod tests;
