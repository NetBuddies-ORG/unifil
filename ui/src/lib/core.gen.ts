// Generated from the Rust contract by `cargo test -p core-model`. Do not edit.


/**
 * A problem of the verification that a change brings (`added`) or solves.
 */
export type AiEffect = { added: boolean, severity: Severity, 
/**
 * The rule's article has been read in the official text (`Finding::verified`).
 */
verified: boolean, 
/**
 * The finding in words, from the interface's translations.
 */
sentence: string, 
/**
 * Its article ("5.2.1.2"); empty for a rule of consistency.
 */
reference: string, };


/**
 * One change of the answer, as the review list shows it.
 */
export type AiProposal = { 
/**
 * Its place in the answer, from 0: what `ApplyAi::accepted` lists.
 */
index: number, 
/**
 * The AI's explanation, plain text, one line: shown as text, never as HTML.
 */
why: string, 
/**
 * The command's type as written ("set_breaker"); empty when there is none.
 */
kind: string, 
/**
 * The change in words, from the interface's translations ("Circuit C : disjoncteur 16 A → 20 A").
 */
summary: string, status: AiStatus, 
/**
 * Only with `Status::Refused`.
 */
error: CoreError | null, 
/**
 * The element it acts on, or the one it creates, to select it on the diagram; `None` when it is gone.
 */
target: Target | null, 
/**
 * The circuit it touches ("Circuit B « Four »"), or the differential or board when it touches no circuit, to
 * group the changes on screen; empty when it touches nothing known.
 */
group: string, 
/**
 * What it does to the verification, once the changes before it are made: problems it brings and problems it
 * solves. Empty when it is not applied or changes nothing there.
 */
effects: Array<AiEffect>, };


/**
 * What became of one change of the answer.
 */
export type AiStatus = "ready" | "applied" | "skipped" | "gone" | "changed" | "not_allowed" | "unreadable" | "missing_ref" | "refused" | "no_effect";


/**
 * A picture drawn by the interface: a level as a whole (no `room`), or one of its rooms. JPEG in base64.
 */
export type AlbumShot = { floor: number, room: number | null, 
/**
 * Every lamp lit; by day otherwise.
 */
night: boolean, 
/**
 * The lamps of the room lit, for want of a window: its only picture, day and night looking alike.
 */
lit: boolean, data: string, };


/**
 * A picture put under a level to trace over (format 13, `docs/adr/0018-fond-de-plan.md`). The picture itself is
 * kept beside the document (`picture::Pictures`), by `picture`, its key. Only shown on the screen, never printed.
 */
export type Background = { picture: string, 
/**
 * Size of the picture, in pixels, as checked when it was imported.
 */
width_px: number, height_px: number, 
/**
 * Where the centre of the picture is on the plan, in centimetres.
 */
x: number, y: number, 
/**
 * Centimetres of the dwelling per pixel of the picture.
 */
scale: number, 
/**
 * Degrees, clockwise, from -180 to 180: a photo is rarely quite straight.
 */
angle: number, };


/**
 * A distribution board (docs/adr/0010-tableaux.md). The main board comes right after the meter; a sub-board
 * is fed by a circuit of another board, its feed, which then carries no point.
 */
export type Board = { id: number, 
/**
 * Free name, written on the diagram and on the plan. Empty for the main board means its default name.
 */
name: string, 
/**
 * The circuit of another board that feeds this one; `None` for the main board.
 */
feed: number | null, 
/**
 * Modules on one row of its rail: one of `ROW_WIDTHS`.
 */
row_modules: number, };


/**
 * The front of one board.
 */
export type BoardFace = { board: number, 
/**
 * The board's name as written; empty for a main board left with its default name.
 */
name: string, 
/**
 * Letter of the circuit that feeds it; empty for the main board.
 */
fed_by: string, rows: number, row_modules: number, 
/**
 * Modules taken by the devices, and left free in the proposed enclosure.
 */
used: number, free: number, 
/**
 * Free room in percent of the enclosure, rounded down.
 */
free_percent: number, slots: Array<Slot>, 
/**
 * The free room, row by row, at the end of each row (the gaps left when a group moves to the next row included).
 */
spare: Array<Spare>, 
/**
 * The cable coming in from the meter, as on the diagram ("XVB 4G10"), for the main board; empty otherwise.
 */
supply: string, 
/**
 * Terminals on the earth bar: one per circuit leaving the board, and one for the cable coming in.
 */
earth_terminals: number, };


export type Bounds = { x: number, y: number, w: number, h: number, };


/**
 * A line leaving the wire of its circuit, with its elements one after the other, as they are wired: a switch then
 * the light it switches, a socket then the appliance plugged into it (figure 3.1). Never empty.
 */
export type Branch = { id: number, items: Array<Point>, 
/**
 * The cable of this branch when it is not the circuit's.
 */
segment: Segment | null, 
/**
 * Board device this branch goes through: key of `catalog::DEVICES`, drawn between the circuit and the branch.
 */
device: string | null, 
/**
 * Push-buttons of its teleswitch (`device` is "teleswitch"), 1 to `MAX_BUTTONS`, drawn in parallel by it and
 * placed one by one on the plan (`Placed::Button`); 0 without a teleswitch (format 17,
 * `docs/adr/0025-telerupteur-et-boutons-poussoirs.md`).
 */
buttons: number, };


/**
 * Where a sheet ends, shown as a dashed line while editing.
 */
export type Break = { x: number, 
/**
 * Number of the sheet that ends here.
 */
page: number, };


/**
 * Why an element gets no power: the first thing that cuts it, from the meter down.
 */
export type Cause = { "t": "differential", id: number, } | { "t": "tested", id: number, } | { "t": "breaker", circuit: number, } | { "t": "overload", circuit: number, } | { "t": "leak", id: number, } | { "t": "short", circuit: number, } | { "t": "device", branch: number, } | { "t": "control", point: number, };


/**
 * One entry of "Nouveautés". Title and summary are text keys (`change.<key>`, `change.<key>.text`).
 * `verified`: read in the official text; otherwise the entry says it is to be checked.
 */
export type Change = { key: string, 
/**
 * "rgie": a change of the regulation; "unifil": a rule added to or changed in Unifil.
 */
kind: string, 
/**
 * ISO date of publication (Moniteur belge) or of the change in Unifil.
 */
date: string, 
/**
 * ISO date it applies from, when it differs.
 */
in_force: string | null, reference: string, 
/**
 * Where it comes from, as the user can look it up (name, then address).
 */
source: string, url: string, verified: boolean, 
/**
 * Code of the rule of `REFERENCE.rules` it concerns, if any.
 */
rule: string | null, };


/**
 * A circuit: one breaker, one cable, its branches. A circuit that feeds a sub-board (`Board::feed`) has none.
 */
export type Circuit = { id: number, name: string, 
/**
 * What it hangs on: a differential, or a sub-board when it sits right on the sub-board's feed (a sub-board
 * is covered by the differentials upstream, 4.2.4.3 b). Never the main board: nothing comes before the
 * head differential there.
 */
differential: number, breaker_a: number, 
/**
 * Conductor cross-section in tenths of mm² (15 = 1.5 mm²), to avoid floats in the model.
 */
section_x10: number, three_phase: boolean, 
/**
 * Cable type: one of `catalog::CABLES`.
 */
cable: string, 
/**
 * How the cable is laid: key of `catalog::LAYINGS` (symbols of family C).
 */
laying: string, 
/**
 * The cable runs in a conduit, whatever its laying (format 21); never with an overhead one. Written only when set.
 */
in_conduit?: boolean, curve: Curve, 
/**
 * Breaking capacity in tenths of kA (30 = 3 kA, the minimum in a dwelling, 5.3.5.5 e).
 */
breaking_ka_x10: number, 
/**
 * The breaker also has a residual current function (RCBO).
 */
rcd: Rcd | null, 
/**
 * Conductors of the cable, protective conductor included (C12); `None` follows the network.
 */
conductors: number | null, 
/**
 * The cable has a protective conductor (5.4.3.6: always, in a dwelling, except towards switches).
 */
protective: boolean, 
/**
 * Reaction to fire class (table 4.6): one of `catalog::FIRE_CLASSES`; `None` when not stated.
 */
fire_class: string | null, 
/**
 * What the conduit is made of ("ICTA"), written before the cable: a key of `catalog::CONDUITS`. Only with a
 * cable in a conduit (`in_conduit`); `None` when not stated, and then not written (format 20).
 */
conduit?: string, 
/**
 * Typed by hand, for the list of materials; not printed on the diagram.
 */
length_m: number | null, 
/**
 * Part whose construction started before 1/10/1981: carries the mention "partie ancienne" on the diagram
 * (3.1.2.1 a, format 22). Written only when set.
 */
old_part?: boolean, 
/**
 * The lines leaving its wire, in order (format 16; before, each point was a branch of its own).
 */
branches: Array<Branch>, };


/**
 * A place on a bus where a circuit can be inserted (`Command::InsertCircuit`) or dropped (`Command::MoveCircuit`):
 * before one of the circuits of `holder`, or after the last one.
 */
export type CircuitInsert = { x: number, y: number, 
/**
 * The differential, or the sub-board for circuits right on its feed.
 */
holder: number, 
/**
 * The board `holder` is in: a circuit only moves within its board.
 */
board: number, at: number, 
/**
 * After the last circuit, where the bus "+" stands (or in the empty column): only a place to drop onto.
 */
end: boolean, };


/**
 * Ready-made circuit templates for fast entry on site.
 */
export type CircuitPreset = "sockets20a" | "lighting16a" | "dedicated20a" | "dedicated32a";


export type Command = { "type": "set_network", network: Network, } | { "type": "add_differential", parent: number | null, board?: number | null, } | { "type": "insert_differential", parent: number | null, board?: number | null, at: number, } | { "type": "move_differential", differential: number, parent: number | null, at: number, } | { "type": "set_differential", differential: number, sensitivity_ma: number, kind: DifferentialType, rating_a: number, } | { "type": "rename_differential", differential: number, name: string, } | { "type": "remove_differential", differential: number, } | { "type": "add_circuit", differential: number, } | { "type": "add_preset_circuit", differential: number, preset: CircuitPreset, name: string, } | { "type": "set_old_part", circuit: number, on: boolean, } | { "type": "insert_circuit", differential: number, at: number, } | { "type": "duplicate_circuit", circuit: number, } | { "type": "paste_circuit", holder: number, at: number, circuit: Circuit, } | { "type": "move_circuit", circuit: number, holder: number, at: number, } | { "type": "rename_circuit", circuit: number, name: string, } | { "type": "set_breaker", circuit: number, amps: number, } | { "type": "set_section", circuit: number, section_x10: number, } | { "type": "set_ratings", ratings: Array<Rating>, } | { "type": "set_three_phase", circuit: number, on: boolean, } | { "type": "set_cable", circuit: number, cable: string, } | { "type": "set_laying", circuit: number, laying: string, } | { "type": "set_in_conduit", circuit: number, on: boolean, } | { "type": "set_curve", circuit: number, curve: Curve, } | { "type": "set_breaking_capacity", circuit: number, breaking_ka_x10: number, } | { "type": "set_rcbo", circuit: number, rcd: Rcd | null, } | { "type": "set_conductors", circuit: number, conductors: number | null, } | { "type": "set_protective_conductor", circuit: number, on: boolean, } | { "type": "set_fire_class", circuit: number, fire_class: string | null, } | { "type": "set_conduit", circuit: number, conduit: string | null, } | { "type": "set_length", circuit: number, length_m: number | null, } | { "type": "set_segment", branch: number, segment: Segment | null, } | { "type": "remove_circuit", circuit: number, } | { "type": "add_branch", circuit: number, kind: string, } | { "type": "insert_branch", circuit: number, kind: string, at: number, } | { "type": "move_branch", branch: number, circuit: number, at: number, } | { "type": "duplicate_branch", branch: number, } | { "type": "paste_branch", circuit: number, at: number, branch: Branch, } | { "type": "remove_branch", branch: number, } | { "type": "add_item", branch: number, kind: string, } | { "type": "insert_item", branch: number, kind: string, at: number, } | { "type": "paste_item", branch: number, at: number, point: Point, } | { "type": "move_item", point: number, branch: number, at: number, } | { "type": "detach_item", point: number, circuit: number, at: number, } | { "type": "move_group", point: number, branch: number, at: number, } | { "type": "detach_group", point: number, circuit: number, at: number, } | { "type": "remove_item", point: number, } | { "type": "move_items", points: Array<number>, branch: number, at: number, } | { "type": "detach_items", points: Array<number>, circuit: number, at: number, } | { "type": "remove_items", points: Array<number>, } | { "type": "set_quantity", point: number, quantity: number, } | { "type": "set_side_by_side", point: number, on: boolean, } | { "type": "set_per_box", point: number, per_box: number, } | { "type": "set_socket_option", point: number, option: string, on: boolean, } | { "type": "set_switch_kind", point: number, kind: string, } | { "type": "set_buttons", branch: number, buttons: number, } | { "type": "set_intermediates", point: number, intermediates: number, } | { "type": "set_split", point: number, split: number, } | { "type": "set_transformer", point: number, volts_in: number, volts_out: number, power_w: number, } | { "type": "set_note", point: number, note: string, } | { "type": "set_lamp", point: number, tint?: LampTint | null, strength?: LampStrength | null, } | { "type": "set_device", branch: number, device: string | null, } | { "type": "set_surge", on: boolean, } | { "type": "set_supply", supply: Supply, } | { "type": "add_board", circuit: number, name: string, } | { "type": "rename_board", board: number, name: string, } | { "type": "set_board_width", board: number, modules: number, } | { "type": "remove_board", board: number, } | { "type": "set_meta", field: string, value: string, } | { "type": "set_meta_fields", values: Array<MetaValue>, } | { "type": "clear_client_address" } | { "type": "set_paper", a3: boolean, } | { "type": "set_milliamps", on: boolean, } | { "type": "set_logo", logo?: Logo | null, } | { "type": "set_dossier_labels", on: boolean, } | { "type": "set_dossier_split_lights", on: boolean, } | { "type": "set_dossier_pictures", on: boolean, } | { "type": "set_symbol_size", size: SymbolSize, } | { "type": "add_wall", floor: number, x1: number, y1: number, x2: number, y2: number, kind: WallKind, } | { "type": "set_wall_kind", wall: number, kind: WallKind, } | { "type": "set_wall_length", wall: number, length_cm: number, } | { "type": "move_corner", floor: number, x: number, y: number, to_x: number, to_y: number, } | { "type": "remove_wall", wall: number, } | { "type": "add_room", floor: number, name: string, x: number, y: number, } | { "type": "rename_room", room: number, name: string, } | { "type": "move_room", room: number, x: number, y: number, } | { "type": "remove_room", room: number, } | { "type": "place", floor: number, what: Placed, x: number, y: number, angle: number, } | { "type": "add_point_on_plan", circuit: number, kind: string, floor: number, x: number, y: number, angle: number, } | { "type": "move_placement", placement: number, x: number, y: number, angle: number, } | { "type": "move_label", placement: number, at?: [number, number] | null, } | { "type": "set_height", placement: number, height_cm?: number | null, } | { "type": "accept_hidden", placement: number, ok: boolean, } | { "type": "remove_placement", placement: number, } | { "type": "add_opening", wall: number, kind: OpeningKind, at: number, flip: number, } | { "type": "move_opening", opening: number, wall: number, at: number, } | { "type": "set_opening_width", opening: number, width_cm: number, } | { "type": "flip_opening", opening: number, side: boolean, } | { "type": "remove_opening", opening: number, } | { "type": "add_stair", floor: number, x: number, y: number, } | { "type": "move_stair", stair: number, x: number, y: number, } | { "type": "set_stair", stair: number, width_cm: number, length_cm: number, angle: number, length2_cm: number, mirror: boolean, } | { "type": "set_stair_shape", stair: number, shape: StairShape, } | { "type": "remove_stair", stair: number, } | { "type": "add_furniture", floor: number, kind: string, x: number, y: number, angle: number, } | { "type": "move_furniture", furniture: number, x: number, y: number, angle: number, } | { "type": "set_furniture_size", furniture: number, width_cm: number, depth_cm: number, } | { "type": "set_furniture_height", furniture: number, height_cm?: number | null, } | { "type": "remove_furniture", furniture: number, } | { "type": "move_image", image: number, x: number, y: number, angle: number, } | { "type": "set_image", image: number, width_cm: number, mirror: boolean, } | { "type": "remove_image", image: number, } | { "type": "add_zone", floor: number, x: number, y: number, } | { "type": "move_zone", zone: number, x: number, y: number, angle: number, } | { "type": "set_zone", zone: number, width_cm: number, depth_cm: number, color: string, } | { "type": "remove_zone", zone: number, } | { "type": "place_background", floor: number, x: number, y: number, scale: number, angle: number, } | { "type": "scale_background", floor: number, x1: number, y1: number, x2: number, y2: number, length_cm: number, } | { "type": "remove_background", floor: number, } | { "type": "add_floor", name: string, after?: number | null, walls_from?: number | null, } | { "type": "rename_floor", floor: number, name: string, } | { "type": "move_floor", floor: number, up: boolean, } | { "type": "remove_floor", floor: number, };


/**
 * What a cable's conduit is made of (format 20), written before the cable ("ICTA - XVB 3G2,5 Cca"). The Livre 1
 * does not note it (3.1.2.2 a asks only the laying, C4 / C8): an extra piece of information, with no rule. `text`
 * is printed as is in every language; "RIG" is explained in the legend (`legend_key`).
 */
export type Conduit = { key: string, text: string, legend_key: string | null, };


/**
 * The marks of a laying in a conduit. Only "embedded in a conduit" has a symbol of its own (C8); the others are the
 * laying's marks with the circle of C4 beside them, a combination of ours explained in the legend (3.1.2.1 a).
 */
export type ConduitMark = { 
/**
 * Drawn as `laying_{key}`.
 */
key: string, 
/**
 * The symbol of table 2.23, `None` for a combination of ours.
 */
official: string | null, };


/**
 * Open contact of a breaker or differential, drawn from `y` (top) over 30 units.
 */
export type Contact = { x: number, y: number, };


/**
 * The contacts of a control: `true` when flipped away from rest (`ways`).
 */
export type Contacts = { point: number, flipped: Array<boolean>, };


/**
 * Errors carry a stable code; the UI turns it into a translated sentence.
 */
export type CoreError = { "code": "unknown_differential" } | { "code": "unknown_circuit" } | { "code": "unknown_board" } | { "code": "board_in_use" } | { "code": "too_many_boards" } | { "code": "unknown_point" } | { "code": "unknown_kind" } | { "code": "differential_too_deep" } | { "code": "differential_in_use" } | { "code": "invalid_value" } | { "code": "picture_not_supported" } | { "code": "picture_too_large" } | { "code": "bad_request" } | { "code": "not_a_project" } | { "code": "file_too_new" } | { "code": "file_damaged" } | { "code": "not_a_trikker_file" } | { "code": "file_too_large" } | { "code": "empty_template" } | { "code": "template_too_large" } | { "code": "unknown_plan_item" } | { "code": "already_placed" } | { "code": "unknown_branch" } | { "code": "branch_full" } | { "code": "circuit_full" } | { "code": "plan_full" } | { "code": "too_many_floors" } | { "code": "last_floor" } | { "code": "ai_answer_unreadable" } | { "code": "ai_answer_too_new" };


/**
 * Tripping curve of a breaker. Livre 1 imposes none; figure 3.1 uses C everywhere.
 */
export type Curve = "B" | "C" | "D";


/**
 * A differential or a circuit (`id`) with no power behind it, and the first protection that cuts it, from the meter
 * down: itself, or one above it.
 */
export type Cut = { id: number, cause: Cause, };


/**
 * Device sitting in the board, drawn on the feed of the point it drives.
 */
export type Device = { key: string, official: string | null, 
/**
 * Drives lights (and what a switch could switch) on its branch: a teleswitch, which has push-buttons
 * (`Branch::buttons`), or a timer.
 */
light_only: boolean, };


/**
 * Whether the board device of a branch is closed.
 */
export type DeviceState = { branch: number, on: boolean, };


/**
 * Residual current device. `parent == None` means it sits at the head of its board: right after the meter
 * for the main board, right after the feed for a sub-board.
 */
export type Differential = { id: number, sensitivity_ma: number, kind: DifferentialType, rating_a: number, parent: number | null, 
/**
 * The board it sits in. Before format 7 there was only one board (`file::upgrade`).
 */
board: number, 
/**
 * Free name ("RDC"), written by it on the diagram and in the list of circuits; `MAX_DIFFERENTIAL_NAME`
 * characters at most, one line. Empty by default, and then not written (format 20).
 */
name?: string, };


/**
 * A place where a differential can be inserted (`Command::InsertDifferential`) or dropped
 * (`Command::MoveDifferential`): on the supply line among the head differentials of `board` (`parent == None`), or
 * on a head's bus among the differentials under it.
 */
export type DifferentialInsert = { x: number, y: number, board: number, parent: number | null, at: number, 
/**
 * After the last one, where the "+" of the supply line or of the bus stands: only a place to drop onto.
 */
end: boolean, };


/**
 * Type of a residual current device. AC is excluded (5.3.5.3 a); F is offered for a combined breaker, not
 * named by the text (to be checked).
 */
export type DifferentialType = "A" | "B" | "F";


export type Document = { 
/**
 * File format version, bumped on every breaking change of this structure.
 */
format: number, next_id: number, meta: Meta, network: Network, supply: Supply, 
/**
 * Surge arrester at the head of the board, wired to earth.
 */
surge: boolean, 
/**
 * The main board first, then the sub-boards. Never empty once the document is loaded (`file::upgrade`).
 */
boards: Array<Board>, differentials: Array<Differential>, circuits: Array<Circuit>, 
/**
 * The position plan, level by level. Never empty once the document is loaded (`file::upgrade`).
 */
floors: Array<Floor>, };


export type DossierPlacement = { page: number, x: number, y: number, w: number, h: number, };


/**
 * Where a symbol touches its wall, in centimetres, and which way that face of the wall looks.
 */
export type Face = { x: number, y: number, nx: number, ny: number, };


export type Fault = { "t": "leak", ma: number, } | { "t": "short" };


/**
 * A circuit with a simulated fault.
 */
export type Faulty = { circuit: number, fault: Fault, };


/**
 * A finding carries a stable code and its numbers; the UI builds the translated sentence.
 */
export type Finding = { severity: Severity, code: string, reference: string, verified: boolean, circuit: number | null, differential: number | null, value: number, limit: number, };


/**
 * Where a symbol stands in the room, for the 3D view (`docs/adr/0053-vue-3d.md`).
 */
export type Fixing = "floor" | "wall" | "ceiling";


/**
 * One level of the dwelling. The list goes from the bottom of the house to its top; a level never named is
 * shown as the ground floor.
 */
export type Floor = { id: number, name: string, walls: Array<Wall>, rooms: Array<Room>, placements: Array<Placement>, openings: Array<Opening>, stairs: Array<Stair>, furniture: Array<Furniture>, background?: Background, 
/**
 * Pictures laid on the plan and printed (format 20); not written while there is none.
 */
images?: Array<PlanImage>, 
/**
 * Coloured zones (format 20); not written while there is none.
 */
zones?: Array<Zone>, };


/**
 * The current through a breaker (`id` is its circuit), a differential, or the supply (`id` is then 0).
 */
export type Flow = { id: number, lines: Array<PhaseCurrent>, 
/**
 * 0 when it is not known (the supply).
 */
rating_a: number, strain: Strain, };


/**
 * A piece of furniture or a sanitary fitting, drawn on the plan to find one's way (format 12). Nothing of the
 * installation: an electrical appliance is a point, never a piece of furniture (`plan::FURNITURE`).
 * `x`, `y` is its centre; at angle 0 its back is towards the top of the plan.
 */
export type Furniture = { id: number, 
/**
 * A key of `plan::FURNITURE`.
 */
kind: string, x: number, y: number, width_cm: number, depth_cm: number, 
/**
 * Degrees, clockwise (0 to 359).
 */
angle: number, 
/**
 * Height of its centre above the finished floor, in centimetres, when it was set by hand (format 31); absent, the
 * usual one (`plan::furniture_height`). Only for a television, for the 3D view.
 */
height_cm?: number | null, };


/**
 * What the list of the plan offers to put down: its usual size, the least and the most of its width then of its
 * depth, whether it sets itself against a wall, and its drawing in a 40 x 40 box.
 */
export type FurnitureChoice = { key: string, width_cm: number, depth_cm: number, bounds: [[number, number], [number, number]], on_wall: boolean, icon: Array<Array<[number, number]>>, };


/**
 * A piece of furniture, ready to draw: `outline` is its footprint (the place to click), `lines` what is drawn
 * with a thin pen, on the screen and on the printed sheet.
 */
export type FurnitureView = { id: number, kind: string, x: number, y: number, width_cm: number, depth_cm: number, angle: number, 
/**
 * Only for what may hang on a wall.
 */
height: Height | null, outline: Array<[number, number]>, lines: Array<Array<[number, number]>>, };


/**
 * Where an element added or dropped on a mark would be drawn (`ItemInsert.ghost`, `Insert.ghost`), for the screen
 * to show it there as a ghost while it is dragged: the left end of its cell on the line of its wire, from which
 * the symbols of its kind are drawn (`Scene.stands`). Nothing moves aside: between two elements, or between two
 * branches, it is the place the next one leaves to it.
 */
export type Ghost = { x: number, y: number, 
/**
 * Ghost wires that would lead to it. Not written when empty: the wire is already there.
 */
lines?: Array<Line>, };


/**
 * How high a symbol hangs on its wall, in centimetres: the usual height, or the one set by hand. Usual heights are
 * an indication for the 3D view, never a rule of the RGIE (which gives no height for a socket since 1 March 2025,
 * `docs/01-domaine-rgie.md`): `rules.rs` ignores them and nothing prints them.
 */
export type Height = { cm: number, usual: number, set: boolean, };


/**
 * What hides a symbol, and whether the user said it is on purpose (`Placement::hidden_ok`).
 */
export type Hidden = { by: HiddenBy, accepted: boolean, };


export type HiddenBy = "wardrobe" | "door";


export type Hit = { x: number, y: number, w: number, h: number, target: Target, };


/**
 * A search for the circuit that leaks.
 */
export type Hunt = { 
/**
 * The differential it opens.
 */
differential: number, 
/**
 * The circuit, once every other one behind that differential has power again.
 */
found: number | null, };


/**
 * A picture laid on the level, as drawn: its key (the interface asks for its content once), its corners.
 */
export type ImageView = { id: number, picture: string, x: number, y: number, width_cm: number, height_cm: number, angle: number, mirror: boolean, corners: Array<[number, number]>, };


/**
 * What the home screen shows of a template.
 */
export type Info = { 
/**
 * A key of `TEMPLATES`, or the shell's id of a personal template.
 */
key: string, to_verify: boolean, circuits: number, points: number, 
/**
 * Only for a personal template.
 */
personal?: Personal, };


/**
 * A place in a circuit where a branch can be inserted (`Command::InsertBranch`) or dropped (`Command::MoveBranch`,
 * `Command::DetachItem`): before the first branch, between two branches, or after the last one.
 */
export type Insert = { x: number, y: number, circuit: number, 
/**
 * Position the new branch takes in the circuit.
 */
at: number, 
/**
 * After the last branch, where the circuit's "+" stands: only a place to drop onto.
 */
end: boolean, 
/**
 * Where the first element of a branch added or dropped here would be drawn.
 */
ghost: Ghost, };


/**
 * What a sheet is made of, besides the diagram. Colours are `#rrggbb`.
 */
export type Item = { "t": "rect", x: number, y: number, w: number, h: number, stroke: string | null, fill: string | null, width: number, } | { "t": "line", x1: number, y1: number, x2: number, y2: number, color: string, width: number, } | { "t": "text", x: number, y: number, text: string, size: number, bold: boolean, anchor: 'start' | 'middle' | 'end', color: string, rotate: number, } | { "t": "symbol", x: number, y: number, scale: number, key: string, rotate: number, } | { "t": "strokes", lines: Array<Array<[number, number]>>, color: string, width: number, dashed: boolean, } | { "t": "zone", points: Array<[number, number]>, fill: string, } | { "t": "image", x: number, y: number, w: number, h: number, rotate: number, mirror: boolean, picture: string, };


/**
 * A place on a branch where an element can be inserted (`Command::InsertItem`) or dropped (`Command::MoveItem`):
 * before its first element, between two elements, or after the last one.
 */
export type ItemInsert = { x: number, y: number, branch: number, 
/**
 * Position the new element takes on the branch.
 */
at: number, 
/**
 * After the last element, where the branch's "+" stands: only a place to drop onto.
 */
end: boolean, 
/**
 * What a switch added or dropped here would switch (`Branch::would_control`), for the screen to show it
 * beforehand. Not written when empty: at the end of a branch, or before nothing a switch can switch.
 */
would_control?: Array<number>, 
/**
 * Where an element added or dropped here would be drawn. After a double switch that feeds a second line, a
 * light added at the end goes on that second line: the mark does not know what is dropped, its ghost stays
 * on the first line.
 */
ghost: Ghost, };


/**
 * A symbol on the plan. `x`, `y` is its centre; `drawing` names its drawing in `View::symbols`.
 * A symbol placed on the level. The plan writes nothing by it but its label, the letter and number of its circuit
 * (demande de l'utilisateur du 13 décembre 2026, `docs/adr/0040-plan-a-l-echelle-du-papier.md`): its note and
 * its mention ("spot") stay on the single-line diagram and in the list to place.
 */
export type ItemView = { id: number, what: Placed, x: number, y: number, drawing: string, 
/**
 * Same label as on the single-line diagram; a switch carries the label of what it controls.
 */
label: string, 
/**
 * Text key of its name: `kind.<key>`, or `plan.board`.
 */
name: string, 
/**
 * Degrees, clockwise, around its centre.
 */
angle: number, mount: Mount | null, 
/**
 * Where the symbol is drawn, from (`x`, `y`), in centimetres: what hangs on a wall is drawn at the size
 * it takes on paper (`PlanSizes::symbol`), so it comes nearer the wall than its place, counted for
 * `Meta::symbol_size`, and still touches it.
 */
at: [number, number], 
/**
 * Where the label is written, from (`x`, `y`), in centimetres, on its baseline, and how it is anchored there
 * (`start`, `middle`, `end`): away from the wall for what hangs on one, or where it was moved
 * (`Placement::label`, then `label_moved`).
 */
label_at: [number, number], label_anchor: string, label_moved: boolean, 
/**
 * No free place was found near the symbol: the label stays at its usual place, where it touches something.
 * The screen marks it, never the sheet (`arrange_labels`).
 */
label_crowded: boolean, 
/**
 * Width of the drawing before it is turned, in sides of a symbol: more than 1 for sockets on one base.
 */
wide: number, 
/**
 * Where it stands in the room, and how high when it hangs on a wall (3D view, `docs/adr/0053-vue-3d.md`).
 */
stand: Fixing, height: Height | null, 
/**
 * Where it touches its wall; absent away from any wall and on the ceiling.
 */
face: Face | null, 
/**
 * Behind a wardrobe or an open door: marked on the screen, never on the sheet.
 */
hidden: Hidden | null, };


export type Kind = { key: string, category: string, official: string | null, 
/**
 * Socket outlet: counts towards the eight per circuit, drawn in line with the wire.
 */
socket: boolean, light: boolean, 
/**
 * Must be alone on its circuit (5.2.1.2): named in the text, whatever its power.
 */
dedicated: boolean, 
/**
 * Fixed electric heating: its circuits carry heating only, one or several heaters (5.2.1.2).
 */
heating: boolean, 
/**
 * Often 2600 W or more: then it needs a circuit of its own (5.2.1.2). The power is not in the model,
 * so sharing a circuit is only a warning.
 */
high_power: boolean, 
/**
 * Water-using machine: needs a 30 mA differential (4.2.4.3 b).
 */
water: boolean, fixed: boolean, 
/**
 * Vehicle charging point (7.22.4.1 b).
 */
charger: boolean, 
/**
 * Not an appliance (junction box, data outlet): never counted on a circuit.
 */
passive: boolean, 
/**
 * A control (family E): a switch, a dimmer, a motion detector. It switches the lights and appliances after it
 * on its branch (`Branch::groups`), takes no number and never counts as a point.
 */
switch: boolean, 
/**
 * A source of energy (panels, inverter): never switched by a control of its branch. Cutting it off is the
 * isolation of a source (5.3.3.1 a.2), not a functional control (5.3.3.2).
 */
source: boolean, };


export type Labels = { circuits: Record<string, string>, 
/**
 * Every element of every branch. A numbered point (`Role::Load`) has its own label. A control carries the
 * labels of the lights it switches, in the order of their numbers, "A2, A3" (3.1.2.1 a speaks of one point;
 * listing them is a choice of Unifil, to be checked), and none while it switches nothing. An appliance plugged
 * into a socket carries the label of its socket.
 */
points: Record<string, string>, 
/**
 * Board names as written; empty for a main board left with its default name (the UI names it).
 */
boards: Record<string, string>, 
/**
 * The label of the push-buttons of a teleswitch, by branch: every point it drives (`Branch::driven`), in order,
 * like a switch ("A1, A2"); empty while it drives nothing. Only for branches with a teleswitch.
 */
branches: Record<string, string>, };


/**
 * How much a light gives, compared with what its kind usually does.
 */
export type LampStrength = "weak" | "strong";


/**
 * The colour of a white light: about 2 700 K, 4 000 K or 6 500 K.
 */
export type LampTint = "warm" | "neutral" | "cold";


/**
 * How a cable is laid (family C). `below`: marks drawn on the other side of the wire. Whether it runs in a conduit
 * is a choice of its own (`Circuit::in_conduit`, format 21), offered when `conduit` says how to draw it.
 */
export type Laying = { key: string, official: string, below: boolean, 
/**
 * The marks of this laying in a conduit; `None`: never in a conduit (overhead).
 */
conduit: ConduitMark | null, };


/**
 * The current that leaks to earth behind a differential, or behind the breaker of a circuit with a residual current
 * function (`id` is then the circuit). Leaks add up as if all were on the same phase: the worst case.
 */
export type Leak = { id: number, ma: number, sensitivity_ma: number, 
/**
 * How many circuits leak.
 */
circuits: number, 
/**
 * Above half its sensitivity, a real one may trip or not; here it holds.
 */
may_trip: boolean, };


export type Lesson = { 
/**
 * The first sheet of the diagram, of the plan and of the board.
 */
sheets: Array<Sheet>, 
/**
 * The diagrams of these sheets (`Sheet::diagram`).
 */
pages: Array<Scene>, symbols: { [key in string]: string }, 
/**
 * One for each of `KEYS`; two for a step that compares two sheets.
 */
frames: Array<LessonFrame>, };


/**
 * A rectangle of `sheets[sheet]`, in its units. A frame as large as the sheet shows it whole.
 */
export type LessonFrame = { key: string, sheet: number, x: number, y: number, w: number, h: number, };


/**
 * How bright a dimmer lets its lamps be, or how bright a lamp is, in percent.
 */
export type Level = { point: number, percent: number, };


export type Line = { x1: number, y1: number, x2: number, y2: number, 
/**
 * "wire", "bus", "ghost" (dashed lead to a "+") or "frame" (thin, around a breaking capacity).
 */
class: 'wire' | 'bus' | 'ghost' | 'frame', };


/**
 * Something that draws power on a circuit, or could.
 */
export type Load = { circuit: number, 
/**
 * The element, or `null` for the extra appliance one can plug in.
 */
point: number | null, 
/**
 * Its usual power, all its identical items together (`load::watts`).
 */
watts: number, 
/**
 * Its own switch, whether or not power reaches it.
 */
on: boolean, 
/**
 * What it draws now, in watts.
 */
draws: number, };


/**
 * Company logo printed in the title block (format 22): JPEG kept beside the document (`Engine.pictures`).
 */
export type Logo = { picture: string, width_px: number, height_px: number, };


/**
 * White patch hiding the wire behind a symbol drawn on top of it.
 */
export type Mask = { x: number, y: number, w: number, h: number, };


/**
 * What the title block of every sheet says (3.1.2.1 a). Dates come from the shell: the core has no clock.
 */
export type Meta = { 
/**
 * The address of the installation as one free line: what formats 4 to 10 wrote. `file::upgrade` shares it
 * out between the fields below and empties it; it is never written again.
 */
address?: string, 
/**
 * The address of the installation, field by field (format 11).
 */
street: string, 
/**
 * House number, box included ("12 bte 3").
 */
house: string, postcode: string, city: string, 
/**
 * Optional: an installation under the RGIE is in Belgium.
 */
country: string, client: string, 
/**
 * Where the client lives, when it is not where the installation is. Optional: no rule asks for it.
 */
client_street: string, client_house: string, client_postcode: string, client_city: string, client_country: string, responsible: string, quality: string, vat: string, 
/**
 * The address of the person responsible for the work, taken from the profile. Optional as well.
 */
responsible_street: string, responsible_house: string, responsible_postcode: string, responsible_city: string, responsible_country: string, organism: string, number: string, version: string, date: string, 
/**
 * Print on A3 instead of A4.
 */
a3: boolean, 
/**
 * Sensitivities written in milliamperes ("Δ300mA") instead of amperes ("Δ0,3A"), on the diagram and the
 * sheets (format 21). Written only when set.
 */
milliamps?: boolean, 
/**
 * Company logo printed in the title block (format 22). JPEG kept beside the document.
 */
logo?: Logo | null, 
/**
 * The front of the boards, asked for apart from the labels before 28 December 2026: read from older files, never
 * set again. Read by `board_sheets`.
 */
dossier_boards?: boolean, 
/**
 * Print the front of each board as labels at their true size (format 22). Read by `board_sheets`.
 */
dossier_labels?: boolean, 
/**
 * Print the position plan of each level on two sheets, lighting and the rest (format 24,
 * `plan::on_sheets`). Written only when set.
 */
dossier_split_lights?: boolean, 
/**
 * End the dossier with pictures of the 3D view, by day and by night (format 33, `album`,
 * `docs/adr/0054-images-3d-dans-le-dossier.md`). Only this choice is kept, never a picture. Written only when set.
 */
dossier_pictures?: boolean, 
/**
 * Size of the symbols on the position plan, on the screen and on paper (format 23). Written only when not
 * the usual one.
 */
symbol_size?: SymbolSize, };


/**
 * A field of the title block and what it becomes. `field` is one of `META_FIELDS`.
 */
export type MetaValue = { field: string, value: string, };


/**
 * How a symbol sets itself against a wall: `turn` degrees bring its wall side to the top of its box, and its
 * centre then sits `offset_cm` from the face of the wall (format 14: walls have two thicknesses), that is
 * half the wall's thickness plus `offset_cm` from its axis.
 */
export type Mount = { turn: number, offset_cm: number, };


/**
 * Supply network at the meter.
 */
export type Network = "mono230" | "bi230" | "tri230" | "tri400_n";


/**
 * Something Unifil holds that the file says differently, or not at all: a key of the interface's texts
 * (`trikker.<code>`) and the labels or names it concerns, in order, without repeats.
 */
export type Note = { code: string, items: Array<string>, };


/**
 * An element that gets no power, and why.
 */
export type Off = { point: number, cause: Cause, };


/**
 * A situation the project allows, and the circuit to look at once it is set up.
 */
export type Offer = { key: Situation, target: number | null, };


/**
 * An opening along a wall (door, double door, sliding door, window, bay window or garage door): a stretch of
 * its wall, so it follows the wall wherever it goes.
 */
export type Opening = { id: number, wall: number, kind: OpeningKind, 
/**
 * Distance from the start of the wall to the near edge of the opening, in centimetres.
 */
at: number, width_cm: number, 
/**
 * Bit 0 (door, sliding door or bay window): hinged/sliding at the other edge ("inverser"); bit 1 (door,
 * double door or garage door): opening on the other side of the wall ("retourner"). A window has neither.
 */
flip: number, };


export type OpeningKind = "door" | "double_door" | "sliding_door" | "window" | "bay_window" | "garage";


/**
 * An opening along a wall, ready to draw: the wall is erased from (`x1`, `y1`) to (`x2`, `y2`), then `lines`
 * are drawn solid and `dashed` are drawn light and dashed (door swing arcs, lifted garage door, sliding rail).
 * The screen and the printed sheet draw the same strokes.
 */
export type OpeningView = { id: number, wall: number, kind: OpeningKind, at: number, width_cm: number, x1: number, y1: number, x2: number, y2: number, 
/**
 * Thickness of its wall: the screen and the sheet erase the wall that wide.
 */
wall_cm: number, lines: Array<Array<[number, number]>>, dashed: Array<Array<[number, number]>>, };


/**
 * "Continued on sheet n" (`to`) or "continued from sheet n"; `detail` names what continues (a differential).
 * `key` replaces the usual sentence: "ref.board" (this feed goes to board `detail`, sheet n) or "ref.feed"
 * (this board is fed by circuit `detail`, sheet n).
 */
export type PageRef = { to: boolean, page: number, detail: string, key?: 'ref.board' | 'ref.feed', };


/**
 * What a click of the trial acts on.
 */
export type Part = { "t": "protection", id: number, } | { "t": "test", id: number, } | { "t": "way", point: number, way: number, } | { "t": "device", branch: number, } | { "t": "level", point: number, percent: number, } | { "t": "load", point: number, } | { "t": "plug", circuit: number, } | { "t": "overload", circuit: number, } | { "t": "fault", circuit: number, fault: Fault | null, } | { "t": "situation", key: Situation, pick: number, };


/**
 * What the home screen shows of a personal template besides `Info`.
 */
export type Personal = { name: string, 
/**
 * Findings of `rules::check` on its installation, title block left aside. Unlike the built-in templates,
 * a personal template is not reviewed: the home screen says so, and these numbers tell what to correct.
 */
errors: number, warnings: number, 
/**
 * The content could not be read (`None`: it can). Such a template can only be deleted.
 */
error: CoreError | null, };


/**
 * The current in one live conductor.
 */
export type PhaseCurrent = { 
/**
 * 1 to 3 for L1 to L3, supposed; 0 on a network that is not three-phase.
 */
phase: number, 
/**
 * In tenths of an ampere, rounded.
 */
amps_x10: number, };


/**
 * What a symbol of the plan stands for. Nothing of the point is copied: the plan only says where it is.
 */
export type Placed = { "t": "board", board: number, } | { "t": "point", point: number, } | { "t": "intermediate", point: number, } | { "t": "button", branch: number, };


/**
 * A symbol on the plan; `x`, `y` is its centre.
 */
export type Placement = { id: number, what: Placed, x: number, y: number, 
/**
 * Degrees, clockwise, around its centre (0 to 359): a symbol against a wall turns its back to it.
 */
angle: number, 
/**
 * Where its label was moved to, from the centre of the symbol, in centimetres (format 24); absent, the
 * label takes its usual place (`plan::label_place`). Never further than `plan::LABEL_REACH_CM`.
 */
label?: [number, number] | null, 
/**
 * Height above the finished floor, in centimetres, when it was set by hand (format 30); absent, the symbol is
 * at the usual height of its kind (`plan::height`). Only for what hangs on a wall, for the 3D view.
 */
height_cm?: number | null, 
/**
 * The user said it is on purpose behind a wardrobe or a door (format 30, `reach.rs`): the plan stops marking it,
 * until the symbol moves.
 */
hidden_ok?: boolean, };


/**
 * A picture laid on the plan (format 20, `docs/adr/0031-images-et-zones-du-plan.md`): a photo of a detail, a
 * sketch. Unlike the background it is printed. The picture itself is kept beside the document, by its key; it is
 * a JPEG, the only kind the dossier writes.
 */
export type PlanImage = { id: number, picture: string, 
/**
 * Size of the picture, in pixels, as checked when it was imported.
 */
width_px: number, height_px: number, 
/**
 * Its centre on the plan, in centimetres.
 */
x: number, y: number, 
/**
 * Its width on the plan; its height follows the picture (`height_cm`).
 */
width_cm: number, 
/**
 * Degrees, clockwise (0 to 359).
 */
angle: number, 
/**
 * Drawn the other way round, left to right.
 */
mirror: boolean, };


/**
 * One level, ready to draw: the screen and the printed sheet use the same data.
 */
export type PlanScene = { floor: number, walls: Array<WallView>, rooms: Array<RoomView>, openings: Array<OpeningView>, stairs: Array<StairView>, 
/**
 * Furniture of this level, drawn thin under the symbols (format 12).
 */
furniture: Array<FurnitureView>, 
/**
 * Volumes of the baths and showers of this level (7.1.3.2), seen from above: on the screen only, never printed
 * (`docs/adr/0044-salle-de-bain-deduite-du-plan.md`).
 */
volumes: Array<VolumeView>, 
/**
 * What the list offers to put down (the same for every level).
 */
furniture_choices: Array<FurnitureChoice>, 
/**
 * The picture under the level, without its content: the interface asks for it once (`Request::Picture`).
 */
background: Background | null, 
/**
 * Pictures and coloured zones laid on the level, printed (format 20), and the colours a zone may take.
 */
images: Array<ImageView>, zones: Array<ZoneView>, zone_colors: Array<[string, string]>, items: Array<ItemView>, to_place: Array<ToPlace>, 
/**
 * How a new point of each kind that hangs on a wall sets itself against it, before the point exists: a
 * point added from the plan (`Command::AddPointOnPlan`). Kinds placed freely are absent.
 */
kind_mounts: { [key in string]: Mount }, 
/**
 * Symbols still to place, all entries together.
 */
remaining: number, 
/**
 * What the drawing occupies, with a margin; a default area while the plan is empty.
 */
bounds: Bounds, 
/**
 * The size by which distances to a wall are counted (`SymbolSize::cm`); symbols are drawn at `sizes.symbol`.
 */
symbol_cm: number, print: PrintLayout, sizes: PlanSizes, wall_cm: number, };


/**
 * Sizes on the plan, in centimetres, of what keeps one size on paper: the side of a symbol, and the height of
 * its label and of a room name. The screen draws them as the sheet prints them.
 */
export type PlanSizes = { symbol: number, label: number, room: number, 
/**
 * From a room's point to the baseline of its name.
 */
room_dy: number, };


/**
 * A "+" where something can be connected.
 */
export type Plus = { x: number, y: number, r: number, target: Target, 
/**
 * Ghost wires shown while the "+" is hovered: the line from the "+" goes on to where the usual new element
 * hangs (the next row for a point, a new column for a circuit or a differential). What it will be is chosen
 * after the click, so only the wire is drawn; nothing moves aside.
 */
preview: Array<Line>, };


/**
 * One element of a branch (`Branch::items`): a socket, a light, an appliance, or a control (switch, detector…)
 * drawn on the branch before the lights and appliances it switches. It exists once; both views draw it.
 */
export type Point = { id: number, 
/**
 * Key of `catalog::KINDS`.
 */
kind: string, 
/**
 * Identical items sharing the same label (for a socket: identical boxes). Always 1 for a control.
 */
quantity: number, 
/**
 * Draw the identical items side by side instead of one symbol with "x3".
 */
side_by_side: boolean, 
/**
 * Socket outlets in the same box (1 to 4). Only meaningful for sockets.
 */
per_box: number, 
/**
 * Intermediate switches of a `control_two_way` (0 to 4): E7, E9 x n, E7. 0 for anything else.
 */
intermediates: number, 
/**
 * Lights on the first output of a `control_double` (1 to 8); the others are on its second output. 1 for
 * anything else.
 */
split: number, 
/**
 * Earth contact drawn (F4). A socket drawn without it is reported (5.3.5.2 b).
 */
earth: boolean, 
/**
 * Child protection (F5).
 */
child_safe: boolean, 
/**
 * Semi-watertight, watertight or hermetic (F3, letter "h").
 */
waterproof: boolean, 
/**
 * Built-in two-pole switch (F7).
 */
switched: boolean, 
/**
 * Switched by the controls right before it on its branch (an outside socket behind a two-pole switch): it then
 * belongs to their group (`Branch::groups`) and they carry its label. Off by default, so a socket after a switch
 * stays unswitched as before format 19. Not part of its drawing (`socket_flags`); not written while off.
 */
controlled?: boolean, 
/**
 * Voltage in, voltage out (in volts) and rated power of a `transformer` (H1: "Uprim/Usec, Pn"), written under
 * its symbol; 0 for anything else, and then not written in the file (format 18).
 */
volts_in?: number, volts_out?: number, power_w?: number, 
/**
 * A short free note, one line of text (`MAX_NOTE_CHARS` at most, no control character, no space at either end):
 * "lave-linge" written on a socket. Shown beside the symbol on the diagram, on the plan, in the list of circuits
 * and on paper; never read as anything but text. Empty by default, and then not written (format 18).
 */
note?: string, 
/**
 * Colour and strength of a light, for the 3D visit only (format 32, `docs/adr/0053-vue-3d.md`): never printed,
 * never read by a rule. Absent, what its kind usually gives; always absent on anything but a light.
 */
tint?: LampTint | null, strength?: LampStrength | null, };


/**
 * What a trial shows (`View.trial`), every list in the order of the document.
 */
export type Power = { 
/**
 * Differentials and circuits (their breaker) that are off.
 */
open: Array<number>, 
/**
 * Those of `open` that opened by themselves; the others were cut by hand.
 */
tripped: Array<Tripped>, 
/**
 * Every differential, then every circuit, with no power behind it.
 */
cut: Array<Cut>, 
/**
 * Boards that get power.
 */
boards: Array<number>, 
/**
 * Circuits that get power.
 */
circuits: Array<number>, 
/**
 * Elements of the branches that get power: lights lit, sockets live, appliances running. Controls are never in
 * it: their state is in `controls`.
 */
on: Array<number>, 
/**
 * Every other element, with the first thing that cuts it.
 */
off: Array<Off>, controls: Array<Contacts>, devices: Array<DeviceState>, 
/**
 * Every dimmer, and where it is set.
 */
dimmers: Array<Level>, 
/**
 * Elements of `on` that a dimmer holds below 100 %.
 */
dimmed: Array<Level>, 
/**
 * Everything that draws power, or could, circuit after circuit.
 */
loads: Array<Load>, 
/**
 * The current through every differential, then every breaker.
 */
flows: Array<Flow>, 
/**
 * The current from the meter.
 */
supply: Flow | null, 
/**
 * The circuits with a simulated fault, whether or not they have power.
 */
faults: Array<Faulty>, 
/**
 * What leaks through each protection that sees it.
 */
leaks: Array<Leak>, 
/**
 * What a measure shows on each circuit.
 */
readings: Array<Reading>, 
/**
 * The situations this project allows.
 */
situations: Array<Offer>, 
/**
 * The fault to find, when one is hidden: it is then left out of `faults`.
 */
hunt: Hunt | null, };


/**
 * A shortcut of the library: a kind with some options already set ("Prise étanche" is a socket with its
 * waterproof option). Never stored: a command that adds an element of `key` adds an element of `kind` with these
 * options, in one step that one undo takes back. The key is never one of `KINDS`.
 */
export type Preset = { key: string, kind: string, 
/**
 * Socket outlets in the same box (F2).
 */
per_box: number, 
/**
 * Watertight socket (F3, letter "h").
 */
waterproof: boolean, 
/**
 * Socket with a built-in two-pole switch (F7).
 */
switched: boolean, };


/**
 * The pictures of an installation and where a visit of them stops, for the home screen (`Request::Preview`).
 */
export type Preview = { 
/**
 * `svg`, with its size.
 */
diagram: PreviewDrawing, 
/**
 * `plan`: the first level that has something placed; `None` (`null`) when no level has.
 */
plan: PreviewDrawing | null, 
/**
 * Where a visit stops, in order: on the diagram, then on the plan.
 */
stops: Array<PreviewStop>, };


/**
 * A picture: a standalone SVG and the size of its `viewBox`, the units of the stops.
 */
export type PreviewDrawing = { svg: string, width: number, height: number, };


/**
 * Where a visit stops: a rectangle of the picture `on`, in the units of its `viewBox`. On the diagram: the
 * supply (meter, earth, up to the head differential), the breakers of the circuits under their bus, the points
 * of a few circuits; on the plan: the whole level, then a group of symbols with their labels.
 */
export type PreviewStop = { on: 'diagram' | 'plan', key: 'supply' | 'breakers' | 'points' | 'floor' | 'labels', x: number, y: number, w: number, h: number, };


/**
 * How a level is printed: the largest round scale at which it fits its sheet (`dossier.rs`), the sheet units per
 * centimetre of the plan (`k`), and the part of the plan the sheet shows, in centimetres (`sheet`, x y w h),
 * around what is drawn (`drawing`). The screen shows this frame and the dossier draws in it.
 */
export type PrintLayout = { scale?: number | null, paper: string, k: number, sheet: [number, number, number, number], drawing: Bounds, };


/**
 * What the person responsible for the work writes in every title block, kept by the shell
 * ("Mes informations") and given to each new project.
 */
export type Profile = { responsible: string, quality: string, vat: string, 
/**
 * The person's own address, field by field like `Meta`. Absent from an older profile: empty.
 */
street: string, house: string, postcode: string, city: string, country: string, };


/**
 * The result for one circuit, recomputed with every view and never saved.
 */
export type ProtectedLength = { circuit: number, 
/**
 * Longest cable, in whole metres (rounded down), that keeps the minimum short-circuit current at the far
 * end above `Ia`.
 */
max_m: number, 
/**
 * `Ia` used, in amperes.
 */
trip_a: number, 
/**
 * The length typed for the circuit is longer than `max_m`. `false` when no length is typed.
 */
over: boolean, };


/**
 * The breaker and the section of a circuit, set together.
 */
export type Rating = { circuit: number, breaker_a: number, section_x10: number, };


/**
 * The residual current function of a combined breaker (RCBO): one device, one circuit. The text treats it as a
 * residual current device (4.4.4.2, 5.3.5.5 e).
 */
export type Rcd = { sensitivity_ma: number, kind: DifferentialType, };


/**
 * What a measure on a circuit shows, below its breaker.
 */
export type Reading = { circuit: number, 
/**
 * Between a phase and the neutral, or between two phases; 0 without power.
 */
volts: number, 
/**
 * Between two phases rather than with the neutral.
 */
phases: boolean, 
/**
 * Between a live wire and the earth; `null` beyond the scale, without a simulated leak.
 */
earth_ohm: number | null, 
/**
 * The two live wires touch.
 */
short: boolean, };


/**
 * The reference the rules come from, shown to the user as a mark of trust.
 */
export type Reference = { book: string, version: string, 
/**
 * ISO date of that version.
 */
date: string, 
/**
 * The complete official text (French PDF of the SPF Économie), opened in the browser on request.
 */
url: string, 
/**
 * PDF page = printed page + this offset: a rule opens the text at its page (`url#page=…`).
 */
pdf_page_offset: number, 
/**
 * The themes of the rules, in the order the interface shows them.
 */
themes: Array<string>, rules: Array<Rule>, 
/**
 * What changed recently, most recent first: in the RGIE, or in the rules Unifil applies.
 */
changes: Array<Change>, };


export type Reply = { ok: boolean, error: CoreError | null, 
/**
 * Omitted on requests that only answer a file, picture or template list (`Save`, `Thumbnail`, `Preview`,
 * `Lesson`, `ViewTemplate`, `Picture`, `Pdf`, `AlbumPlans`, `ForAi`, `Trikker`, `Templates`, `SaveTemplate`, `RenameTemplate`).
 */
view?: View, 
/**
 * The `.unifil` content in the reply to `Save`, the PDF to `Pdf`, the picture to `Thumbnail`.
 */
file?: string, 
/**
 * Only in the reply to `Templates`.
 */
templates?: Array<Info>, 
/**
 * Only in the reply to `Trikker` and `OpenTrikker`: what the file says differently from the project.
 */
report?: Array<Note>, 
/**
 * Only in the reply to `ReadAi` and `ApplyAi`: each change of the answer and what became of it.
 */
ai?: Array<AiProposal>, 
/**
 * Only in the reply to `Preview`.
 */
preview?: Preview, 
/**
 * Only in the reply to `Lesson`.
 */
lesson?: Lesson, 
/**
 * Only in the reply to `ViewTemplate`.
 */
template?: TemplateContent, 
/**
 * Only in the reply to `AlbumPlans`.
 */
plans?: Array<PlanScene>, };


export type Request = { "op": "get" } | { "op": "apply", command: Command, } | { "op": "undo" } | { "op": "redo" } | { "op": "load", 
/**
 * Kept as written, of any readable format: brought to the current one like a file (`file::from_value`).
 */
document: unknown, pictures: { [key in string]: string }, } | { "op": "background", floor: number, data: string, } | { "op": "image", floor: number, data: string, x: number, y: number, } | { "op": "logo", data?: string | null, } | { "op": "picture", key: string, } | { "op": "new", date: string, template?: string | null, template_file?: string | null, profile?: Profile | null, } | { "op": "duplicate", file: string, mode: 'version' | 'client', date: string, } | { "op": "thumbnail" } | { "op": "preview", template?: string | null, } | { "op": "lesson" } | { "op": "view_template", template?: string | null, template_file?: string | null, } | { "op": "open", file: string, } | { "op": "import", file: string, } | { "op": "open_trikker", file: string, date: string, } | { "op": "save" } | { "op": "saved" } | { "op": "texts", texts: { [key in string]: string }, } | { "op": "show", screen: Screen, floor?: number, } | { "op": "pdf" } | { "op": "pdf_labels" } | { "op": "album_plans" } | { "op": "set_album", shots: Array<AlbumShot>, } | { "op": "for_ai", goal: string, question: string, } | { "op": "read_ai", text: string, } | { "op": "apply_ai", text: string, accepted: Array<number>, } | { "op": "trikker", date: string, lang: string, } | { "op": "templates", personal: Array<Stored>, } | { "op": "save_template", name: string, } | { "op": "rename_template", file: string, name: string, } | { "op": "trial_start" } | { "op": "trial_end" } | { "op": "trial_flip", part: Part, };


/**
 * The name of a room, written on the plan where the user put it. Walls do not have to close around it.
 */
export type Room = { id: number, name: string, x: number, y: number, };


/**
 * The name of a room, ready to draw: `x`, `y` is its point, as recorded; it is written `at` from there, whole
 * centimetres, where it touches nothing (`arrange_rooms`).
 */
export type RoomView = { id: number, name: string, x: number, y: number, at: [number, number], };


/**
 * One line per circuit. Names of kinds and of the laying are keys: the UI translates them.
 */
export type Row = { 
/**
 * The circuit of this line, the board it sits in and what it hangs on (a differential, or the sub-board
 * itself for a circuit right on its feed): the screen groups and edits the lines with them; print ignores them.
 */
circuit: number, board: number, holder: number, letter: string, name: string, sensitivity_ma: number, differential_type: DifferentialType, breaker_a: number, 
/**
 * Tripping curve, written before the rating ("C20").
 */
curve: Curve, 
/**
 * The breaker has its own residual current function: the sensitivity and type above are its own.
 */
rcbo: boolean, poles: number, cable: string, 
/**
 * A key of `catalog::LAYINGS`, or of its `ConduitMark` for a cable in a conduit.
 */
laying: string, 
/**
 * Kind key and how many, in order of appearance.
 */
content: Array<[string, number]>, 
/**
 * The free notes of its elements, in order, each with the label of its point (a switch carries those of what
 * it switches): "A3", "lave-linge". Plain text. Empty when no element has a note.
 */
notes: Array<RowNote>, 
/**
 * Name of the sub-board this circuit feeds; empty for a final circuit.
 */
feeds: string, 
/**
 * Built before 1/10/1981 ("partie ancienne", RGIE 3.1.2.1 a).
 */
old_part: boolean, };


export type RowNote = { label: string, note: string, };


/**
 * One rule the core applies: its code (`finding.*` in the UI, `rule.*` for its short title), its article
 * and whether that article was checked against the official text (`docs/01-domaine-rgie.md`).
 */
export type Rule = { code: string, 
/**
 * One of `Reference::themes`, where the RGIE page of the home screen files it.
 */
theme: string, reference: string, verified: boolean, 
/**
 * ISO date the rule entered Unifil, or last changed in it.
 */
since: string, 
/**
 * Printed page of the article in `REFERENCE.url` (page numbers of `docs/01-domaine-rgie.md`).
 */
page: number, };


export type Scene = { width: number, height: number, lines: Array<Line>, contacts: Array<Contact>, masks: Array<Mask>, texts: Array<Text>, symbols: Array<Symbol>, hits: Array<Hit>, plus: Array<Plus>, 
/**
 * Places for a branch in a circuit, while editing only.
 */
inserts: Array<Insert>, 
/**
 * Places for an element on a branch, while editing only.
 */
item_inserts: Array<ItemInsert>, 
/**
 * Places for a circuit on a bus, while editing only.
 */
circuit_inserts: Array<CircuitInsert>, 
/**
 * Places for a differential, while editing only.
 */
differential_inserts: Array<DifferentialInsert>, 
/**
 * How a new element of each kind stands on the ghost of a mark, while editing only.
 */
stands: Array<Stand>, 
/**
 * Symbols drawn here that are not in table 2.23: the sheet's legend must explain them (3.1.2.1 a).
 */
legend: Array<string>, breaks: Array<Break>, 
/**
 * Sheet number and count, starting at 1.
 */
page: number, pages: number, 
/**
 * Name of the sub-board drawn on this printed sheet; empty for the main board and while editing.
 */
board: string, };


/**
 * The screens of the interface, as `Request::Show` names them. Only the plan, the dossier and the board view of
 * the installation change the view.
 */
export type Screen = "home" | "project" | "installation" | "board" | "plan" | "dossier";


/**
 * A cable of its own for the stretch that leads to one point (a longer run to a remote point, through a junction
 * box). Conductors and protective conductor follow the circuit's cable.
 */
export type Segment = { 
/**
 * One of `catalog::CABLES`.
 */
cable: string, section_x10: number, 
/**
 * Key of `catalog::LAYINGS`.
 */
laying: string, 
/**
 * The cable runs in a conduit, whatever its laying (format 21); never with an overhead one. Written only when set.
 */
in_conduit?: boolean, 
/**
 * Typed by hand, for the list of materials; not printed on the diagram (3.1.2.2 b only asks it outside dwellings).
 */
length_m: number | null, };


export type Severity = "error" | "warning";


/**
 * One printed sheet.
 */
export type Sheet = { part: SheetPart, width: number, height: number, 
/**
 * Where the diagram of `View::pages[page]` goes on this sheet, if it carries one.
 */
diagram?: DossierPlacement, items: Array<Item>, };


/**
 * The part of the dossier a sheet belongs to, for its table of contents on the screen.
 */
export type SheetPart = "diagram" | "list" | "plan" | "boards" | "pictures";


export type Situation = "winter" | "sockets" | "leak" | "hunt";


/**
 * One device on the rail.
 */
export type Slot = { kind: SlotKind, 
/**
 * What choosing it chooses: the differential, the circuit (its breaker and its board devices), the surge arrester.
 */
target: Target, 
/**
 * Row, from 0 at the top, and first module, from 0 at the left.
 */
row: number, start: number, 
/**
 * Width in modules of 17.5 mm.
 */
modules: number, poles: number, 
/**
 * The letter of its circuit, for a breaker and a board device; empty otherwise.
 */
letter: string, 
/**
 * What the label under it says: the name of the circuit or of the differential, as written; empty otherwise.
 */
name: string, 
/**
 * The number of a differential on its board, from 1, in the diagram's order; 0 otherwise.
 */
number: number, 
/**
 * What feeds it, for drawing the wires: a differential, or the board itself for what sits right on its supply
 * (the head differentials, the surge arrester, the circuits on a sub-board's feed).
 */
holder: number, 
/**
 * Rated current of a differential or a breaker, in amperes; 0 otherwise.
 */
rating_a: number, 
/**
 * Sensitivity of a differential or of a breaker with its own residual current function, in mA; 0 otherwise.
 */
sensitivity_ma: number, 
/**
 * Cross-section of the cable leaving a breaker, in tenths of mm²; 0 otherwise.
 */
section_x10: number, 
/**
 * What is written on its front, in the diagram's words: "C20", "40A Δ0,03A", "Type A".
 */
lines: Array<string>, 
/**
 * Key of `catalog::DEVICES` for a board device; empty otherwise.
 */
device: string, 
/**
 * The cable leaving it ("XVB 3G2,5"), for a breaker; empty otherwise.
 */
cable: string, 
/**
 * The sub-board it feeds, for a feed.
 */
feeds: number | null, };


/**
 * What a place on the rail holds. Plain keys: the interface names them in its language.
 */
export type SlotKind = "differential" | "breaker" | "rcbo" | "feed" | "surge" | "device";


/**
 * Free room on a row: `modules` free modules from `start`.
 */
export type Spare = { row: number, start: number, modules: number, };


/**
 * A flight of stairs; `x`, `y` is the centre of what it covers. At angle 0 the arrow (going up) leaves towards
 * the top of the plan.
 */
export type Stair = { id: number, x: number, y: number, 
/**
 * Width of a flight; the diameter of a spiral staircase.
 */
width_cm: number, 
/**
 * Length of the (first) flight; unused by a spiral staircase.
 */
length_cm: number, 
/**
 * Degrees, clockwise (0 to 359).
 */
angle: number, shape: StairShape, 
/**
 * Length of the second flight of a staircase that turns (quarter or winder), after the turn; 0 for the
 * other shapes.
 */
length2_cm: number, 
/**
 * Turns the other way: a staircase that turns goes left instead of right, a spiral one counter-clockwise.
 */
mirror: boolean, };


/**
 * The shape of a flight of stairs (format 12). Older files have straight stairs only.
 */
export type StairShape = "straight" | "quarter" | "winder" | "spiral";


/**
 * A staircase, ready to draw: `outline` is the floor it covers (the place to click), `lines` its edge, its
 * steps and the arrow that goes up.
 */
export type StairView = { id: number, x: number, y: number, width_cm: number, length_cm: number, angle: number, shape: StairShape, length2_cm: number, mirror: boolean, outline: Array<[number, number]>, lines: Array<Array<[number, number]>>, };


/**
 * How a new element of a kind stands on the place a mark gives it (`Ghost`): its symbols as the diagram draws
 * them (`item_symbols`), from the left end of its cell (x = 0) on the line of its wire (y = 0).
 */
export type Stand = { 
/**
 * A key of `catalog::KINDS`.
 */
kind: string, symbols: Array<Symbol>, };


/**
 * A personal template as the shell keeps it: its id (file name, storage key) and its content.
 */
export type Stored = { id: string, file: string, };


/**
 * How hard a device is loaded. A breaker must hold 1.13 times its rating and must open at 1.45 times, both within an
 * hour; in between, it may do either (EN 60898-1, known from a manufacturer's page, not from the standard). A
 * differential and the supply are only `Fine` or `Over`, above their rating: neither is shown opening for it.
 */
export type Strain = "fine" | "slight" | "over" | "trips";


/**
 * The distribution system operator's cable from the street to the meter (outside Livre 1, 1.2.2).
 */
export type StreetCable = { 
/**
 * One of `catalog::CABLES`.
 */
cable: string, 
/**
 * Cross-section in tenths of mm².
 */
section_x10: number, 
/**
 * Conductors as written; `None` follows the network.
 */
conductors: number | null, 
/**
 * Key of `catalog::LAYINGS`.
 */
laying: string, 
/**
 * The cable runs in a conduit, whatever its laying (format 21); never with an overhead one. Written only when set.
 */
in_conduit?: boolean, };


/**
 * What comes in: the cable from the meter to the main board, and what the distribution system operator put
 * there. Only the cable is asked by the RGIE (3.1.2.2 a); the meter and its breaker are outside Livre 1 (1.2.2).
 */
export type Supply = { 
/**
 * Cable from the meter to the main board: one of `catalog::CABLES`.
 */
cable: string, 
/**
 * Cross-section in tenths of mm².
 */
section_x10: number, 
/**
 * Key of `catalog::LAYINGS`.
 */
laying: string, 
/**
 * The cable runs in a conduit, whatever its laying (format 21); never with an overhead one. Written only when set.
 */
in_conduit?: boolean, 
/**
 * Rating of the operator's breaker at the meter, written next to it when known (figure 3.1: "In=32A").
 */
meter_a: number | null, 
/**
 * Conductors of the cable from the meter, as written ("4X10"); `None` follows the network.
 */
conductors: number | null, 
/**
 * Fire class of the cable from the meter, written after it (figure 3.1: "XVB 4X10 Cca"): one of
 * `catalog::FIRE_CLASSES`, `None` when not stated.
 */
fire_class: string | null, 
/**
 * The operator's cable from the street to the meter, when stated.
 */
street: StreetCable | null, 
/**
 * Breaking capacity of the operator's breaker at the meter, in tenths of kA (one of
 * `command::METER_BREAKING_KA_X10`), when stated. Its poles follow the network.
 */
meter_breaking_ka_x10: number | null, 
/**
 * Resistance of the earth electrode in tenths of an ohm, as declared by the installer (the approved body
 * measures it again, 6.4.5.2), written by the earth when stated. No rule reads it yet.
 */
earth_ohm_x10: number | null, 
/**
 * The earth electrode is shared by several dwellings of a building (5.4.2.1 c, format 25). Written only when set.
 */
common_earth?: boolean, 
/**
 * Where the common disconnector of that shared earth stands, as typed (5.4.2.1 c.2 7°): empty when not stated,
 * at most `MAX_NOTE_CHARS` characters, always empty without `common_earth`.
 */
common_earth_switch?: string, };


export type Symbol = { x: number, y: number, scale: number, 
/**
 * A catalogue key, or "meter" / "earth".
 */
kind: string, 
/**
 * Drawn in line with the wire (sockets): the UI rotates the official symbol a quarter turn.
 */
inline: boolean, per_box: number, 
/**
 * Laying marks: drawn for a horizontal wire, to be turned along a vertical one.
 */
vertical: boolean, 
/**
 * Socket options that are on (`Point::socket_flags`); empty for anything that is not a socket.
 */
opts: string, };


/**
 * Size of the symbols on the position plan: three steps, chosen for the whole project (one dossier, one legend).
 * Symbols are not to scale; a small dwelling or a crowded level reads better with another step.
 */
export type SymbolSize = "small" | "normal" | "large";


export type Target = { 
/**
 * "meter", "earth", "board", "differential", "circuit", "branch", "point", "surge", or "device": the board device
 * of the branch `id` (teleswitch, timer…) and its push-buttons, chosen apart from the branch.
 */
t: 'meter' | 'earth' | 'board' | 'differential' | 'circuit' | 'branch' | 'point' | 'surge' | 'device', id: number, };


/**
 * What a template holds, drawn as in a project (`Request::ViewTemplate`).
 */
export type TemplateContent = { 
/**
 * The single-line diagram, texts included.
 */
scene: Scene, 
/**
 * The symbol drawings it needs, by name (`symbols::for_document`).
 */
symbols: { [key in string]: string }, 
/**
 * The first level that has something placed; `null` when none has, as in a personal template.
 */
plan: PreviewDrawing | null, rows: Array<Row>, };


export type Text = { x: number, y: number, text: string, 
/**
 * "start", "middle" or "end".
 */
anchor: 'start' | 'middle' | 'end', 
/**
 * Written along a vertical wire, reading upwards.
 */
vertical: boolean, bold: boolean, 
/**
 * Set instead of `text` for a cross-reference between sheets: the UI writes the translated sentence.
 */
page_ref?: PageRef, 
/**
 * Set instead of `text` for a word of the interface written by a symbol (`catalog::mention`): the UI writes
 * its translation, the PDF the one sent by `Request::Texts`.
 */
key?: string, };


/**
 * Something of the installation that is not entirely on the plan yet.
 */
export type ToPlace = { what: Placed, drawing: string, label: string, 
/**
 * Text key of its name: `kind.<key>`, or `plan.board`.
 */
name: string, 
/**
 * Text key of a word written by the symbol (`catalog::mention`): "spot".
 */
mention?: string, 
/**
 * The free note of the point; absent when empty.
 */
note?: string, remaining: number, total: number, mount: Mount | null, };


/**
 * What tripped a protection.
 */
export type Trip = { "t": "test" } | { "t": "overload" } | { "t": "leak", ma: number, } | { "t": "short" };


/**
 * A protection that tripped, and through what.
 */
export type Tripped = { id: number, by: Trip, };


/**
 * Everything a view needs to draw itself; derived data is computed here, never in the UI.
 */
export type View = { document: Document, 
/**
 * The address of the installation on one line (`Meta::address_line`), to name the project.
 */
address: string, labels: Labels, 
/**
 * The single-line diagram, laid out: the UI draws these primitives as they are.
 */
scene: Scene, 
/**
 * The diagram as printed, one scene per sheet. Empty unless the dossier is shown (`Request::Show`).
 */
pages: Array<Scene>, 
/**
 * The list of circuits printed in the file.
 */
rows: Array<Row>, 
/**
 * The printed dossier, sheet by sheet: what the preview shows and the PDF contains. Empty unless the
 * dossier is shown (`Request::Show`).
 */
sheets: Array<Sheet>, 
/**
 * The front of each board, in the order of the boards; empty unless the board view is shown (`Request::Show`).
 */
boards: Array<BoardFace>, 
/**
 * The position plan of the level shown, alone; empty unless the plan is shown (`Request::Show`).
 * Its `remaining` and `to_place` still count every level.
 */
plans: Array<PlanScene>, 
/**
 * Every symbol drawing the document needs, by name (`symbols::for_document`): the single source for the
 * screen and the PDF.
 */
symbols: { [key in string]: string }, catalog: Array<Kind>, 
/**
 * Shortcuts of the library: a kind with its options set, added by any command that takes a kind.
 */
presets: Array<Preset>, devices: Array<Device>, cables: Array<string>, layings: Array<Laying>, 
/**
 * Materials of a conduit, offered for a laying in a conduit (format 20).
 */
conduits: Array<Conduit>, 
/**
 * The RGIE version and the rules applied, shown on the home screen.
 */
reference: Reference, findings: Array<Finding>, 
/**
 * Breakers and sections that `Command::SetRatings` corrects in one step (`rules::rating_fixes`).
 */
rating_fixes: Array<Rating>, 
/**
 * Calculation aid shown in a circuit's panel, never printed: the longest cable its breaker still protects
 * (`calc`, `docs/adr/0051-aide-longueur-maximale-protegee.md`). Not a finding.
 */
protected: Array<ProtectedLength>, can_undo: boolean, can_redo: boolean, 
/**
 * The document differs from the last file opened or saved.
 */
dirty: boolean, 
/**
 * The dossier asks for pictures of the 3D view and has none of the installation as it is now: the interface draws
 * them (`Request::AlbumPlans`). Until then the dossier goes without.
 */
album_due: boolean, 
/**
 * What gets power while the installation is tried out (`Request::TrialStart`); `null` otherwise.
 */
trial: Power | null, };


/**
 * One volume drawn on the plan screen, never printed: its zone (1 for volumes 0 and 1, 2 for volume 2), its
 * outline cut at the walls, and where its number goes.
 */
export type VolumeView = { zone: number, outline: Array<[number, number]>, label: [number, number], };


/**
 * A wall of the position plan, drawn segment by segment. Its ends are on its axis.
 */
export type Wall = { id: number, x1: number, y1: number, x2: number, y2: number, kind: WallKind, };


/**
 * What a wall is, which gives its thickness on the plan (format 14, `docs/adr/0019-murs-exterieurs-et-cloisons.md`).
 * Older files have no type: their walls are partitions.
 */
export type WallKind = "exterior" | "partition";


export type WallView = { id: number, x1: number, y1: number, x2: number, y2: number, length_cm: number, kind: WallKind, 
/**
 * Thickness as drawn: an outside wall 20 cm, a partition 10 cm.
 */
thickness_cm: number, };


/**
 * A coloured zone of the plan (format 20): a rectangle filled with a light, half-transparent colour, to mark an
 * area (a volume of a bathroom, a terrace). Printed under the symbols.
 */
export type Zone = { id: number, 
/**
 * Its centre, in centimetres.
 */
x: number, y: number, width_cm: number, depth_cm: number, 
/**
 * Degrees, clockwise (0 to 359).
 */
angle: number, 
/**
 * A key of `plan::ZONE_COLORS`.
 */
color: string, };


/**
 * A coloured zone as drawn: its colour as `#rrggbb` beside its key.
 */
export type ZoneView = { id: number, x: number, y: number, width_cm: number, depth_cm: number, angle: number, color: string, fill: string, corners: Array<[number, number]>, };

