//! Layout of the single-line diagram. The core computes one scene of plain primitives; the screen
//! (SVG) and, later, the PDF both draw that same scene, so they cannot disagree.
//! Geometry ported from the validated mock-up (`maquette/app.js`).

use std::sync::OnceLock;

use serde::Serialize;

use crate::catalog;
use crate::labels::{self, Labels};
use crate::model::*;

/// Width of a circuit column with plain points: room for the symbol and, before the next wire, for its row numbers.
const COL_W: f32 = 104.0;
const X0: f32 = 170.0;
const Y_SUPPLY: f32 = 30.0;
const Y_BUS_HEAD: f32 = 95.0;
const Y_BUS_CHILD: f32 = 150.0;
/// The bus of a differential on the third level, one level below `Y_BUS_CHILD` (format 28).
const Y_BUS_GRAND: f32 = Y_BUS_CHILD + LEVEL_H;
/// Height of one level of differentials: its contact and texts, down to its bus. A scene that shows a third level
/// draws everything under the buses this much lower.
const LEVEL_H: f32 = Y_BUS_CHILD - Y_BUS_HEAD;
const Y_BREAKER: f32 = 162.0;
/// Where the first point of a circuit is drawn. Under the breaker, room for its texts, the laying marks and the
/// cable name written upwards along the wire, even a long one ("RIG - EXVB 5G16 B2ca").
const Y_POINTS: f32 = 388.0;
/// Middle of the room left under a breaker's texts and above the first point: the cable name and the laying marks
/// are centred on it, so that a short name leaves no gap above it (user's request, 13 December 2026).
const Y_CABLE: f32 = (Y_BREAKER + 52.0 + Y_POINTS - 20.0) / 2.0;
/// Pitch between two branches of a circuit: leaves room for the labels written under switches.
const ROW_H: f32 = 60.0;
/// Width taken on a branch by one switch symbol (drawn at `CONTROL_SCALE`).
const CONTROL_W: f32 = 24.0;
const CONTROL_SCALE: f32 = 0.6;
/// Space between the switches of one chain (two-way, intermediates): drawn touching, they read as one blot.
const CONTROL_SPACING: f32 = 8.0;
/// Room between two elements of a branch.
const ITEM_GAP: f32 = 8.0;
/// Where the first element of a branch starts, right of the circuit's wire (after its board device).
const BRANCH_START: f32 = 12.0;
/// Advance between two identical symbols drawn side by side.
const SYM_W: f32 = 36.0;
/// Extra length of a socket symbol per additional outlet in the same box (symbol pitch 10 x scale 0.85).
const BOX_PITCH: f32 = 8.5;
/// Advance between two identical sockets drawn side by side: tighter than `SYM_W`, as a socket is narrow along its
/// wire, but about twice `BOX_PITCH`, so that separate boxes never read as one box with several outlets (F2).
const SOCKET_PITCH: f32 = 16.0;
/// The same with a built-in switch (F7): its lever leans back towards the socket before.
const SWITCHED_SOCKET_PITCH: f32 = 22.0;
const SYM_SCALE: f32 = 0.85;
/// Room taken on a point's feed by a board device.
const DEVICE_W: f32 = 28.0;

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Target {
    /// "meter", "earth", "board", "differential", "circuit", "branch", "point", "surge", or "device": the board device
    /// of the branch `id` (teleswitch, timer…) and its push-buttons, chosen apart from the branch.
    #[cfg_attr(
        test,
        ts(
            type = "'meter' | 'earth' | 'board' | 'differential' | 'circuit' | 'branch' | 'point' | 'surge' | 'device'"
        )
    )]
    pub t: &'static str,
    pub id: Id,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Line {
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
    /// "wire", "bus", "ghost" (dashed lead to a "+") or "frame" (thin, around a breaking capacity).
    #[cfg_attr(test, ts(type = "'wire' | 'bus' | 'ghost' | 'frame'"))]
    pub class: &'static str,
}

/// Open contact of a breaker or differential, drawn from `y` (top) over 30 units.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Contact {
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Text {
    pub x: f32,
    pub y: f32,
    pub text: String,
    /// "start", "middle" or "end".
    #[cfg_attr(test, ts(type = "'start' | 'middle' | 'end'"))]
    pub anchor: &'static str,
    /// Written along a vertical wire, reading upwards.
    pub vertical: bool,
    pub bold: bool,
    /// Set instead of `text` for a cross-reference between sheets: the UI writes the translated sentence.
    #[cfg_attr(test, ts(optional))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_ref: Option<PageRef>,
    /// Set instead of `text` for a word of the interface written by a symbol (`catalog::mention`): the UI writes
    /// its translation, the PDF the one sent by `Request::Texts`.
    #[cfg_attr(test, ts(optional))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<&'static str>,
}

/// "Continued on sheet n" (`to`) or "continued from sheet n"; `detail` names what continues (a differential).
/// `key` replaces the usual sentence: "ref.board" (this feed goes to board `detail`, sheet n) or "ref.feed"
/// (this board is fed by circuit `detail`, sheet n).
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PageRef {
    pub to: bool,
    pub page: u32,
    pub detail: String,
    #[cfg_attr(test, ts(type = "'ref.board' | 'ref.feed'"))]
    #[cfg_attr(test, ts(optional))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<&'static str>,
}

/// Where a sheet ends, shown as a dashed line while editing.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Break {
    pub x: f32,
    /// Number of the sheet that ends here.
    pub page: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Symbol {
    pub x: f32,
    pub y: f32,
    pub scale: f32,
    /// A catalogue key, or "meter" / "earth".
    pub kind: String,
    /// Drawn in line with the wire (sockets): the UI rotates the official symbol a quarter turn.
    pub inline: bool,
    pub per_box: u8,
    /// Laying marks: drawn for a horizontal wire, to be turned along a vertical one.
    pub vertical: bool,
    /// Socket options that are on (`Point::socket_flags`); empty for anything that is not a socket.
    pub opts: String,
}

/// White patch hiding the wire behind a symbol drawn on top of it.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Mask {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Hit {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub target: Target,
}

/// A "+" where something can be connected.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Plus {
    pub x: f32,
    pub y: f32,
    pub r: f32,
    pub target: Target,
    /// Ghost wires shown while the "+" is hovered: the line from the "+" goes on to where the usual new element
    /// hangs (the next row for a point, a new column for a circuit or a differential). What it will be is chosen
    /// after the click, so only the wire is drawn; nothing moves aside.
    pub preview: Vec<Line>,
}

/// A new column's wire stands this far right of the "+" that adds it: clear of the last column's texts, and of
/// the next column (at least `COL_W` away from the last wire).
const PREVIEW_STEP: f32 = 32.0;
/// Where a new, empty circuit's wire ends: above its cable name.
const PREVIEW_BOTTOM: f32 = Y_POINTS - 34.0;

fn ghost(x1: f32, y1: f32, x2: f32, y2: f32) -> Line {
    Line {
        x1,
        y1,
        x2,
        y2,
        class: "ghost",
    }
}

/// From a "+" at (`x`, `y`) on a horizontal line, the line goes on to a new column and down to `y_bottom`.
fn column_preview(x: f32, y: f32, r: f32, y_bottom: f32) -> Vec<Line> {
    let xn = x + PREVIEW_STEP;
    vec![ghost(x + r, y, xn, y), ghost(xn, y, xn, y_bottom)]
}

/// Where an element added or dropped on a mark would be drawn (`ItemInsert.ghost`, `Insert.ghost`), for the screen
/// to show it there as a ghost while it is dragged: the left end of its cell on the line of its wire, from which
/// the symbols of its kind are drawn (`Scene.stands`). Nothing moves aside: between two elements, or between two
/// branches, it is the place the next one leaves to it.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Ghost {
    pub x: f32,
    pub y: f32,
    /// Ghost wires that would lead to it. Not written when empty: the wire is already there.
    #[serde(default)]
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub lines: Vec<Line>,
}

/// How a new element of a kind stands on the place a mark gives it (`Ghost`): its symbols as the diagram draws
/// them (`item_symbols`), from the left end of its cell (x = 0) on the line of its wire (y = 0).
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Stand {
    /// A key of `catalog::KINDS`.
    pub kind: &'static str,
    pub symbols: Vec<Symbol>,
}

/// The stand of every kind of the catalogue, computed once: it only depends on the catalogue.
fn stands() -> &'static [Stand] {
    static STANDS: OnceLock<Vec<Stand>> = OnceLock::new();
    STANDS.get_or_init(|| {
        catalog::KINDS
            .iter()
            .map(|k| {
                let mut symbols = Vec::new();
                item_symbols(&mut symbols, &Point::new(0, k.key), 0.0, 0.0);
                Stand {
                    kind: k.key,
                    symbols,
                }
            })
            .collect()
    })
}

/// A place in a circuit where a branch can be inserted (`Command::InsertBranch`) or dropped (`Command::MoveBranch`,
/// `Command::DetachItem`): before the first branch, between two branches, or after the last one.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Insert {
    pub x: f32,
    pub y: f32,
    pub circuit: Id,
    /// Position the new branch takes in the circuit.
    pub at: u32,
    /// After the last branch, where the circuit's "+" stands: only a place to drop onto.
    pub end: bool,
    /// Where the first element of a branch added or dropped here would be drawn.
    pub ghost: Ghost,
}

/// A place on a branch where an element can be inserted (`Command::InsertItem`) or dropped (`Command::MoveItem`):
/// before its first element, between two elements, or after the last one.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ItemInsert {
    pub x: f32,
    pub y: f32,
    pub branch: Id,
    /// Position the new element takes on the branch.
    pub at: u32,
    /// After the last element, where the branch's "+" stands: only a place to drop onto.
    pub end: bool,
    /// What a switch added or dropped here would switch (`Branch::would_control`), for the screen to show it
    /// beforehand. Not written when empty: at the end of a branch, or before nothing a switch can switch.
    #[serde(default)]
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub would_control: Vec<Id>,
    /// Where an element added or dropped here would be drawn. After a double switch that feeds a second line, a
    /// light added at the end goes on that second line: the mark does not know what is dropped, its ghost stays
    /// on the first line.
    pub ghost: Ghost,
}

/// A place on a bus where a circuit can be inserted (`Command::InsertCircuit`) or dropped (`Command::MoveCircuit`):
/// before one of the circuits of `holder`, or after the last one.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CircuitInsert {
    pub x: f32,
    pub y: f32,
    /// The differential, or the sub-board for circuits right on its feed.
    pub holder: Id,
    /// The board `holder` is in: a circuit only moves within its board.
    pub board: Id,
    pub at: u32,
    /// After the last circuit, where the bus "+" stands (or in the empty column): only a place to drop onto.
    pub end: bool,
}

/// A place where a differential can be inserted (`Command::InsertDifferential`) or dropped
/// (`Command::MoveDifferential`): on the supply line among the head differentials of `board` (`parent == None`), or
/// on a head's bus among the differentials under it.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DifferentialInsert {
    pub x: f32,
    pub y: f32,
    pub board: Id,
    pub parent: Option<Id>,
    pub at: u32,
    /// After the last one, where the "+" of the supply line or of the bus stands: only a place to drop onto.
    pub end: bool,
}

#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Scene {
    pub width: f32,
    pub height: f32,
    pub lines: Vec<Line>,
    pub contacts: Vec<Contact>,
    pub masks: Vec<Mask>,
    pub texts: Vec<Text>,
    pub symbols: Vec<Symbol>,
    pub hits: Vec<Hit>,
    pub plus: Vec<Plus>,
    /// Places for a branch in a circuit, while editing only.
    pub inserts: Vec<Insert>,
    /// Places for an element on a branch, while editing only.
    pub item_inserts: Vec<ItemInsert>,
    /// Places for a circuit on a bus, while editing only.
    pub circuit_inserts: Vec<CircuitInsert>,
    /// Places for a differential, while editing only.
    pub differential_inserts: Vec<DifferentialInsert>,
    /// How a new element of each kind stands on the ghost of a mark, while editing only.
    pub stands: &'static [Stand],
    /// Symbols drawn here that are not in table 2.23: the sheet's legend must explain them (3.1.2.1 a).
    pub legend: Vec<String>,
    pub breaks: Vec<Break>,
    /// Sheet number and count, starting at 1.
    pub page: u32,
    pub pages: u32,
    /// Name of the sub-board drawn on this printed sheet; empty for the main board and while editing.
    pub board: String,
}

enum Col<'a> {
    Circuit(&'a Circuit),
    /// Placeholder under a differential that has no circuit yet, or in a sub-board that has nothing yet.
    Empty(Id),
}

/// A bus and the columns hanging on it: a differential, or (`diff == None`) the feed of a sub-board for the
/// circuits that sit right on it.
struct Span<'a> {
    diff: Option<&'a Differential>,
    /// The differential, or the sub-board: what a "+" on this bus adds a circuit to.
    holder: Id,
    first: usize,
    last: usize,
    children: Vec<Span<'a>>,
}

/// One board: its columns `first..=last`, drawn after its own supply line. Boards never share a printed sheet.
struct Block<'a> {
    board: &'a Board,
    first: usize,
    last: usize,
    heads: Vec<Span<'a>>,
}

/// A differential's own circuits, then each differential under it with its own: columns pushed onto `cols`, one
/// empty place when there is nothing at all. `level`: 1 for a head; bounded by `MAX_DIFFERENTIAL_DEPTH`.
fn differential_span<'a>(
    doc: &'a Document,
    d: &'a Differential,
    level: usize,
    cols: &mut Vec<Col<'a>>,
) -> Span<'a> {
    let first = cols.len();
    cols.extend(
        doc.circuits
            .iter()
            .filter(|c| c.differential == d.id)
            .map(Col::Circuit),
    );
    let mut children = Vec::new();
    if level < crate::command::MAX_DIFFERENTIAL_DEPTH {
        for child in doc.differentials.iter().filter(|x| x.parent == Some(d.id)) {
            children.push(differential_span(doc, child, level + 1, cols));
        }
    }
    if cols.len() == first {
        cols.push(Col::Empty(d.id));
    }
    Span {
        diff: Some(d),
        holder: d.id,
        first,
        last: cols.len() - 1,
        children,
    }
}

fn columns(doc: &Document) -> (Vec<Col<'_>>, Vec<Block<'_>>) {
    let mut cols = Vec::new();
    let mut blocks = Vec::new();
    for board in doc.ordered_boards() {
        let block_first = cols.len();
        let mut heads = Vec::new();
        let heads_here: Vec<&Differential> = doc
            .differentials
            .iter()
            .filter(|d| d.parent.is_none() && d.board == board.id)
            .collect();
        // Circuits right on a sub-board's feed come first. An empty sub-board shows one place, below.
        let direct: Vec<&Circuit> = doc
            .circuits
            .iter()
            .filter(|c| c.differential == board.id)
            .collect();
        if !direct.is_empty() {
            let first = cols.len();
            cols.extend(direct.into_iter().map(Col::Circuit));
            heads.push(Span {
                diff: None,
                holder: board.id,
                first,
                last: cols.len() - 1,
                children: vec![],
            });
        }
        for head in heads_here {
            heads.push(differential_span(doc, head, 1, &mut cols));
        }
        if cols.len() == block_first {
            cols.push(Col::Empty(board.id));
        }
        blocks.push(Block {
            board,
            first: block_first,
            last: cols.len() - 1,
            heads,
        });
    }
    (cols, blocks)
}

/// Room taken between the circuit's wire and the branch by its board device.
fn device_w(b: &Branch) -> f32 {
    if b.device.as_deref().and_then(catalog::device).is_some() {
        DEVICE_W
    } else {
        0.0
    }
}

/// The switch symbols of a control, in series on its branch (3.1.2.2 a asks the switches; figure 3.1 draws each
/// one of a two-way pair): a two-way chain is its two two-way switches with its intermediates between them.
fn control_keys(p: &Point) -> Vec<&'static str> {
    match p.kind.as_str() {
        "control_two_way" => {
            let mut keys = vec!["control_two_way"];
            keys.extend(std::iter::repeat_n(
                "control_intermediate",
                p.intermediates.min(4) as usize,
            ));
            keys.push("control_two_way");
            keys
        }
        k => catalog::kind(k)
            .filter(|k| k.switch)
            .map_or(vec![], |k| vec![k.key]),
    }
}

/// Width of a chain of `n` switch symbols, spaced by `CONTROL_SPACING`.
fn control_span(n: usize) -> f32 {
    n as f32 * CONTROL_W + n.saturating_sub(1) as f32 * CONTROL_SPACING
}

/// Where the branch's wire meets a load's symbol, from the symbol's left edge: in from the left, out to the
/// next element. A light (G1) is "a cross at the end of the wire": the wire reaches its centre and leaves from it,
/// so that two lights in a row are joined by one wire, not by short dashes. A boxed device is reached at its
/// frame (7 to 33 in its 40 box).
fn load_attach(kind: &str) -> (f32, f32) {
    match kind {
        "light" | "spot" | "emergency_light" => (20.0 * SYM_SCALE, 20.0 * SYM_SCALE),
        _ => (7.0 * SYM_SCALE, 33.0 * SYM_SCALE),
    }
}

/// Height of the contact of a switch symbol in its 40 x 40 box: the wire of the branch runs through it.
fn control_cy(key: &str) -> f32 {
    match key {
        "control_switch" | "control_pull" | "control_bipolar" | "control_dimmer" => 28.0,
        "control_double" => 30.0,
        "control_detector_wide" | "control_detector_narrow" => 32.0,
        _ => 20.0,
    }
}

/// Where an element of a branch is drawn, from the circuit's wire: `x` its left edge, `w` its width, on the
/// branch's first line (`row` 0) or on the second output of a double switch (`row` 1).
#[derive(Clone, Debug, PartialEq)]
struct ItemGeo {
    x: f32,
    w: f32,
    /// How far the element reaches to the right with what is written under it (`under_w`): at least `w`. The next
    /// element starts after it, so that two notes never overlap.
    reach: f32,
    /// How far the symbol stands from the left edge of the cell: centred over what is written under it when that is
    /// wider (`(reach - w) / 2`), 0 otherwise. The text under it still starts at the left edge of the cell.
    dx: f32,
    row: usize,
}

/// Lines written under an element: the values of a transformer, at `UNDER_VALUES`, and its note, at `UNDER_NOTE`,
/// both from its left edge, below the symbol and clear of the branch under it (symbols start 43 below at the soonest).
const UNDER_VALUES: f32 = 28.0;
const UNDER_NOTE: f32 = 39.0;

/// Width of what is written under an element.
fn under_w(p: &Point) -> f32 {
    [p.transformer_text(), Some(p.note.clone())]
        .into_iter()
        .flatten()
        .map(|t| text_w(&t))
        .fold(0.0, f32::max)
}

/// Extra horizontal shift before the `xN` multiplier of a waterproof light, so it stays clear of the symbol's "h"
/// (drawn at x = 35 in the 40 box, i.e. 29.75 at `SYM_SCALE`, reaching ~32.5).
const WATERPROOF_QTY_SHIFT: f32 = 6.0;

fn waterproof_qty_shift(p: &Point) -> f32 {
    if p.waterproof && p.is_light() && p.quantity > 1 && !p.side_by_side {
        WATERPROOF_QTY_SHIFT
    } else {
        0.0
    }
}

/// The elements of a branch one after the other. The lights on the second output of a double switch go on a second
/// line, below the first, from right after the double switch.
fn branch_geo(b: &Branch) -> (Vec<ItemGeo>, usize) {
    let second: Vec<Id> = b.groups().into_iter().flat_map(|g| g.out2).collect();
    let mut out = Vec::with_capacity(b.items.len());
    let mut cursor = [BRANCH_START + device_w(b), 0.0];
    for p in &b.items {
        let w = if p.is_control() {
            control_span(control_keys(p).len())
        } else {
            let (n, adv, extra) = span_of(p);
            (n - 1) as f32 * adv + extra + SYM_W + waterproof_qty_shift(p)
        };
        let row = usize::from(second.contains(&p.id));
        if row == 1 && cursor[1] == 0.0 {
            cursor[1] = cursor[0];
        }
        let reach = w.max(under_w(p));
        out.push(ItemGeo {
            x: cursor[row],
            w,
            reach,
            dx: (reach - w) / 2.0,
            row,
        });
        cursor[row] += reach + ITEM_GAP;
        if p.kind == "control_double" {
            cursor[1] = cursor[0];
        }
    }
    let rows = 1 + usize::from(!second.is_empty());
    (out, rows)
}

/// Lines taken by the branches of a circuit.
fn circuit_rows(c: &Circuit) -> usize {
    branch_lines(c).last().map_or(0, |&(at, rows)| at + rows)
}

/// The first line of each branch and the lines it takes. A branch whose push-buttons stand above it starts one line
/// lower when the branch above writes under its elements (a note, a transformer's values): the buttons would cover
/// that text (seen on a timer under a noted branch, 30 November 2026).
fn branch_lines(c: &Circuit) -> Vec<(usize, usize)> {
    let mut at = 0;
    let mut out = Vec::with_capacity(c.branches.len());
    for (i, b) in c.branches.iter().enumerate() {
        let writes_under = |b: &Branch| {
            b.items
                .iter()
                .any(|q| q.transformer_text().is_some() || !q.note.is_empty())
        };
        if i > 0 && b.has_buttons() && b.buttons > 0 && writes_under(&c.branches[i - 1]) {
            at += 1;
        }
        let rows = branch_geo(b).1;
        out.push((at, rows));
        at += rows;
    }
    out
}

/// Push-buttons of a teleswitch: drawn at this scale (E13 is a circle of 12 in its 40 box), this far apart. At 0.4
/// and 11 apart they nearly touched on paper (1.7 mm circles, 0.2 mm apart, seen on 22 November 2026): now about
/// 2 mm circles, 1.4 mm apart, so that three buttons read as three.
const BUTTON_SCALE: f32 = 0.5;
const BUTTON_PITCH: f32 = 20.0;
/// Middle of the teleswitch drawn on a branch, from the circuit's wire; the top of its box above the branch.
const DEVICE_MID: f32 = 15.0;
const DEVICE_TOP: f32 = 6.0;
/// The line the push-buttons stand on, above the branch: clear of the texts of the branch above.
const BUTTON_BUS: f32 = 22.0;

/// Right end of the push-buttons of a teleswitch, from the circuit's wire; 0 without any.
fn buttons_end(b: &Branch) -> f32 {
    if b.has_buttons() && b.buttons > 0 {
        DEVICE_MID + (b.buttons - 1) as f32 * BUTTON_PITCH + 20.0 * BUTTON_SCALE
    } else {
        0.0
    }
}

/// Right end of a branch's drawing, from the circuit's wire.
fn branch_end(b: &Branch) -> f32 {
    branch_geo(b)
        .0
        .iter()
        .map(|g| g.x + g.reach)
        .fold(BRANCH_START + SYM_W, f32::max)
        .max(buttons_end(b))
}

fn span_of(p: &Point) -> (u32, f32, f32) {
    let socket = catalog::kind(&p.kind).is_some_and(|k| k.socket);
    let extra = if socket {
        (p.per_box.clamp(1, 4) - 1) as f32 * BOX_PITCH
    } else {
        0.0
    };
    let count = if p.side_by_side { p.quantity.max(1) } else { 1 };
    let pitch = match (socket, p.switched) {
        (true, false) => SOCKET_PITCH,
        (true, true) => SWITCHED_SOCKET_PITCH,
        (false, _) => SYM_W,
    };
    (count, pitch + extra, extra)
}

/// The symbols of an element whose cell starts at `x`, on the line `y` of its wire: the switches of a control in
/// series, or a load drawn as many times as it stands side by side. One rule for the diagram and for the ghost
/// of a dragged element (`Stand`), so that they cannot disagree.
fn item_symbols(out: &mut Vec<Symbol>, p: &Point, x: f32, y: f32) {
    if p.is_control() {
        for (k, key) in control_keys(p).iter().enumerate() {
            out.push(Symbol {
                x: x + k as f32 * (CONTROL_W + CONTROL_SPACING),
                y: y - control_cy(key) * CONTROL_SCALE,
                scale: CONTROL_SCALE,
                kind: key.to_string(),
                inline: false,
                per_box: 1,
                vertical: false,
                opts: String::new(),
            });
        }
        return;
    }
    let (count, advance, _) = span_of(p);
    let inline = catalog::kind(&p.kind).is_some_and(|k| k.socket);
    for r in 0..count {
        out.push(Symbol {
            x: x + r as f32 * advance,
            y: y - 17.0,
            scale: SYM_SCALE,
            kind: p.kind.clone(),
            inline,
            per_box: p.per_box.clamp(1, 4),
            vertical: false,
            opts: if inline {
                p.socket_flags()
            } else if p.waterproof && p.is_light() {
                crate::symbols::WATERPROOF.into()
            } else {
                String::new()
            },
        });
    }
}

/// A sensitivity after the sign of the residual current function (Δ, table 2.23 D): "Δ0,3A", or "Δ300mA" when the
/// project writes milliamperes (`Meta::milliamps`, format 21).
pub fn sensitivity_text(doc: &Document, ma: u32) -> String {
    if doc.meta.milliamps {
        format!("Δ{ma}mA")
    } else {
        format!("Δ{}A", fr(ma as f32 / 1000.0))
    }
}

/// The two lines written right of a differential's contact: its rating and sensitivity ("40A Δ0,3A", as the user
/// asked on 13 December 2026, the official D5 writing "40/0.3A"), then its type and poles.
fn differential_texts(doc: &Document, d: &Differential) -> [String; 2] {
    [
        format!(
            "{}A {}",
            d.rating_a,
            sensitivity_text(doc, d.sensitivity_ma)
        ),
        format!("Type {:?} · {}P", d.kind, doc.network.poles()),
    ]
}

/// A breaking capacity in amperes ("3000"), framed as it is marked on the device (5.3.5.5 e), the text starting at
/// `x` on the baseline `y`. Thin lines of class "frame".
fn framed(s: &mut Scene, x: f32, y: f32, ka_x10: u32) {
    let t = (ka_x10 * 100).to_string();
    let (x0, x1, y0, y1) = (x - 3.0, x + text_w(&t) + 1.0, y - 10.5, y + 3.0);
    for (a, b, c, d) in [
        (x0, y0, x1, y0),
        (x1, y0, x1, y1),
        (x1, y1, x0, y1),
        (x0, y1, x0, y0),
    ] {
        s.lines.push(Line {
            x1: a,
            y1: b,
            x2: c,
            y2: d,
            class: "frame",
        });
    }
    s.texts.push(Text {
        x,
        y,
        text: t,
        anchor: "start",
        vertical: false,
        bold: false,
        page_ref: None,
        key: None,
    });
}

/// The widest text written by a differential: its two lines and its name (format 20).
fn differential_widest(doc: &Document, d: &Differential) -> f32 {
    differential_texts(doc, d)
        .iter()
        .map(|t| text_w(t))
        .fold(text_w(&d.name), f32::max)
}

/// Width of a line of the diagram's small text, from the Helvetica widths of the PDF, widened by a tenth for the
/// screen's font (Inter, 11.5 px): enough to keep texts apart, not to place them.
fn text_w(text: &str) -> f32 {
    let em: u32 = text
        .chars()
        .map(|ch| {
            crate::metrics::winansi(ch)
                .and_then(|b| crate::metrics::HELVETICA.get(b as usize - 32).copied())
                .filter(|w| *w > 0)
                .unwrap_or(556) as u32
        })
        .sum();
    em as f32 * 11.5 / 1000.0 * 1.1
}

/// Room kept between a differential's texts and the contact of the next device on the right.
const TEXT_GAP: f32 = 48.0;

fn col_width(doc: &Document, col: &Col) -> f32 {
    match col {
        // A differential with nothing under it yet: its column holds its texts, clear of the next one.
        Col::Empty(holder) => doc.differential(*holder).map_or(COL_W, |d| {
            let widest = differential_widest(doc, d);
            COL_W.max(8.0 + widest + TEXT_GAP)
        }),
        Col::Circuit(c) => {
            // A branch longer than one symbol widens its column by the difference.
            let widest = c
                .branches
                .iter()
                .map(|b| branch_end(b) - (BRANCH_START + SYM_W) + segment_w(doc, c, b))
                .fold(0.0, f32::max);
            COL_W + widest
        }
    }
}

/// Decimal comma, no trailing zero: 25 tenths -> "2,5", 30 mA -> "0,03".
fn fr(value: f32) -> String {
    let s = format!("{:.3}", value);
    s.trim_end_matches('0')
        .trim_end_matches('.')
        .replace('.', ",")
}

/// Conductors of a circuit's cable, protective conductor included: as set, or after the network.
pub fn conductors(doc: &Document, c: &Circuit) -> u8 {
    c.conductors.unwrap_or_else(|| {
        let with_earth = if c.three_phase {
            doc.network.three_phase_conductors()
        } else {
            3
        };
        if c.protective {
            with_earth
        } else {
            with_earth - 1
        }
    })
}

/// "XVB 3G2,5 Cca": "G" with a protective conductor, "X" without (figure 3.1: "XVB 4X10 Cca").
fn cable_words(
    cable: &str,
    conductors: u8,
    protective: bool,
    section_x10: u32,
    fire: Option<&str>,
) -> String {
    let core = format!(
        "{cable} {conductors}{}{}",
        if protective { "G" } else { "X" },
        fr(section_x10 as f32 / 10.0)
    );
    match fire {
        Some(f) => format!("{core} {f}"),
        None => core,
    }
}

/// The cable of a circuit, after the material of its conduit when stated: "ICTA - XVB 3G2,5 Cca" (format 20).
pub fn cable_text(doc: &Document, c: &Circuit) -> String {
    let words = cable_words(
        &c.cable,
        conductors(doc, c),
        c.protective,
        c.section_x10,
        c.fire_class.as_deref(),
    );
    match c.conduit.as_deref().and_then(catalog::conduit) {
        Some(m) => format!("{} - {words}", m.text),
        None => words,
    }
}

/// The cable of the stretch leading to a point that has one of its own; conductors follow the circuit.
pub fn segment_text(doc: &Document, c: &Circuit, s: &Segment) -> String {
    cable_words(
        &s.cable,
        conductors(doc, c),
        c.protective,
        s.section_x10,
        None,
    )
}

/// Width taken after a point's symbols by the text of its own cable.
fn segment_w(doc: &Document, c: &Circuit, b: &Branch) -> f32 {
    b.segment.as_ref().map_or(0.0, |s| {
        14.0 + segment_text(doc, c, s).chars().count() as f32 * 6.0
    })
}

/// The cable from the meter to the main board, without its earth conductor ("X", as in figure 3.1: "XVB 4X10
/// Cca"): as many conductors as set, or as the network has live ones; its fire class at the end when stated.
pub fn supply_text(doc: &Document) -> String {
    let s = &doc.supply;
    cable_words(
        &s.cable,
        s.conductors.unwrap_or(doc.network.poles()),
        false,
        s.section_x10,
        s.fire_class.as_deref(),
    )
}

/// The operator's cable from the street to the meter, written as the supply cable ("EXVB 4X10").
pub fn street_text(doc: &Document, street: &StreetCable) -> String {
    cable_words(
        &street.cable,
        street.conductors.unwrap_or(doc.network.poles()),
        false,
        street.section_x10,
        None,
    )
}

/// What is written under the operator's breaker: its breaking capacity in amperes when stated ("10000"), then its
/// poles, after the network, and its rating when stated ("2P-40A").
fn meter_breaker_texts(doc: &Document) -> Vec<String> {
    let s = &doc.supply;
    let poles = doc.network.poles();
    let mut out: Vec<String> = s
        .meter_breaking_ka_x10
        .map(|k| (k * 100).to_string())
        .into_iter()
        .collect();
    out.push(match s.meter_a {
        Some(a) => format!("{poles}P-{a}A"),
        None => format!("{poles}P"),
    });
    out
}

/// The resistance of the earth electrode, as written under the earth: "R = 30,4 Ω".
pub fn earth_text(ohm_x10: u32) -> String {
    format!("R = {} Ω", fr(ohm_x10 as f32 / 10.0))
}

/// The main board's head differential, when it is the only one: it is then drawn on the supply line, in line with
/// the meter, as on most dossiers. Several heads (a charging point beside the general differential, figure 3.1)
/// hang from the supply line as before.
fn inline_head(doc: &Document) -> Option<&Differential> {
    let main = doc.main_board();
    let mut heads = doc
        .differentials
        .iter()
        .filter(|d| d.parent.is_none() && d.board == main);
    match (heads.next(), heads.next()) {
        (Some(d), None) => Some(d),
        _ => None,
    }
}

/// Where the meter symbol stands when it is drawn alone.
const METER_X: f32 = 16.0;
/// Where the cable text of the supply starts, right of the meter.
const SUPPLY_TEXT_X: f32 = 56.0;
/// Laying marks of the supply cable, over the line right of the meter (marks in 5..35 of their 40-unit box).
const SUPPLY_LAYING_X: f32 = 52.0;

/// Layout of the main board's supply, in units from the start of its block. The earth is always linked: to the
/// main bus (beside the general differential drawn in line), or to the supply line when several heads hang there.
struct SupplyGeo {
    /// The cable text goes under the line when laying marks stand on or over it.
    text_below: bool,
    /// The earth wire: down from the main bus (in line) or from the supply line.
    x_earth: f32,
    /// The surge arrester's wire, down from the supply line, when there is one.
    x_surge: Option<f32>,
    /// In line: where the general differential's contact starts on the supply line.
    x_contact: Option<f32>,
    /// Room before the first column of the main board.
    lead: f32,
    /// Where the meter symbol stands (`METER_X` when it is drawn alone).
    meter: f32,
    /// How far the cable from the meter and what follows it move right of where they stand with the meter alone.
    after: f32,
    /// The operator's part, when it is drawn.
    operator: Option<OperatorGeo>,
}

/// The operator's part, left of the supply cable, in a dashed frame: the street cable, the operator's breaker (a
/// contact on the line, its texts under it) and the meter. The line comes in from the block's left edge.
struct OperatorGeo {
    /// Right end of the operator's part, just after the meter (it was the right edge of a dashed frame).
    frame_right: f32,
    /// Where the breaker's contact symbol stands (its wire runs from `breaker + 5` to `breaker + 35`).
    breaker: f32,
    /// Where the meter symbol stands (its box from `meter + 7` to `meter + 33`).
    meter: f32,
}

/// Left end of the operator's part, and where the street cable's laying marks stand.
const FRAME_LEFT: f32 = 4.0;
const STREET_X: f32 = 8.0;

fn operator_geo(doc: &Document) -> Option<OperatorGeo> {
    if !doc.supply.operator_drawn() {
        return None;
    }
    // The street cable, its text from `STREET_X + 4`, then the breaker; without it, the breaker comes first.
    let breaker = doc.supply.street.as_ref().map_or(FRAME_LEFT + 4.0, |st| {
        STREET_X + (text_w(&street_text(doc, st)) + 14.0).max(48.0) + 2.0
    });
    let texts_w = meter_breaker_texts(doc)
        .iter()
        .map(|t| text_w(t))
        .fold(0.0, f32::max);
    // The meter after the breaker's contact, the network written under it (centred) clear of the breaker's texts.
    let half_network = text_w(doc.network.text()) / 2.0;
    let meter = (breaker + 36.0).max(breaker + 8.0 + texts_w + 6.0 + half_network - 20.0);
    let frame_right = (meter + 37.0).max(meter + 20.0 + half_network + 4.0);
    Some(OperatorGeo {
        frame_right,
        breaker,
        meter,
    })
}

fn supply_geo(doc: &Document) -> SupplyGeo {
    let laying = catalog::laying(&doc.supply.laying);
    let text_below = laying.is_some_and(|l| !l.below);
    let operator = operator_geo(doc);
    let meter = operator.as_ref().map_or(METER_X, |o| o.meter);
    // The supply cable starts at the meter; its marks and text keep clear of the frame.
    let after = operator
        .as_ref()
        .map_or(0.0, |o| o.frame_right - (METER_X + 33.0));
    let free = SUPPLY_TEXT_X + after + text_w(&supply_text(doc)) + 12.0;
    let geo = |text_below, x_earth, x_surge, x_contact, lead| SupplyGeo {
        text_below,
        x_earth,
        x_surge,
        x_contact,
        lead,
        meter,
        after,
        operator,
    };
    match inline_head(doc) {
        Some(d) => {
            // Supply line: meter, cable, surge arrester down to the earth, then the contact with its texts under it,
            // then down to the main bus. The earth hangs from the bus, left of the first circuit.
            let x_surge = doc.surge.then_some(free);
            let x_contact = free + if doc.surge { 14.0 } else { 0.0 };
            let widest = differential_widest(doc, d);
            let lead = X0.max(x_contact + 42.0).max(x_contact + widest + 10.0);
            geo(text_below, lead - 46.0, x_surge, Some(x_contact), lead)
        }
        None => {
            // The earth hangs from the supply line, then the surge arrester; the heads come after.
            let x_surge = doc.surge.then_some(free + 28.0);
            let lead = X0.max(x_surge.map_or(free + 42.0, |xs| xs + 30.0));
            geo(text_below, free, x_surge, None, lead)
        }
    }
}

/// One printed sheet of the diagram: columns `first..=last`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sheet {
    pub first: usize,
    pub last: usize,
}

/// Width available to the drawing on a sheet, and the scale below which print is no longer readable.
const PAGE_W: f32 = 1063.0;
const MIN_SCALE: f32 = 0.75;

/// Splits the diagram into sheets. Each board starts on a sheet of its own. Within a board, a head differential
/// stays whole if it fits, otherwise the cut falls between the differentials under it (level by level), and between
/// two circuits only as a last resort.
pub fn sheets(doc: &Document) -> Vec<Sheet> {
    let (cols, blocks) = columns(doc);
    let w: Vec<f32> = cols.iter().map(|c| col_width(doc, c)).collect();
    let min_scale = if doc.meta.a3 {
        MIN_SCALE / 1.414
    } else {
        MIN_SCALE
    };
    // The main board's supply may take more room than the others: the same width for every sheet, the widest.
    let max_w = PAGE_W / min_scale - supply_geo(doc).lead - 40.0;
    let width = |a: usize, b: usize| w[a..=b].iter().sum::<f32>();
    let split = |units: &mut Vec<(usize, usize)>, a: usize, b: usize| {
        let mut start = a;
        for i in a..=b {
            if i > start && width(start, i) > max_w {
                units.push((start, i - 1));
                start = i;
            }
        }
        units.push((start, b));
    };
    let mut out: Vec<Sheet> = Vec::new();
    for block in &blocks {
        let mut units: Vec<(usize, usize)> = Vec::new();
        // A differential stays whole if it fits; otherwise its own circuits, then each differential under it, likewise.
        let mut todo: Vec<&Span> = block.heads.iter().rev().collect();
        while let Some(span) = todo.pop() {
            if width(span.first, span.last) <= max_w {
                units.push((span.first, span.last));
                continue;
            }
            let first_child = span.children.first().map_or(span.last + 1, |c| c.first);
            if first_child > span.first {
                split(&mut units, span.first, first_child - 1);
            }
            todo.extend(span.children.iter().rev());
        }
        if units.is_empty() {
            units.push((block.first, block.last));
        }
        let start = out.len();
        for (a, b) in units {
            let fresh = out.len() == start;
            match out.last_mut() {
                Some(last) if !fresh && width(last.first, b) <= max_w => last.last = b,
                _ => out.push(Sheet { first: a, last: b }),
            }
        }
    }
    out
}

/// The whole diagram, for editing: with "+" marks and sheet breaks.
pub fn unifilaire(doc: &Document, labels: &Labels) -> Scene {
    build(doc, labels, None)
}

/// The diagram as printed: one scene per sheet, with cross-references between sheets.
pub fn printed(doc: &Document, labels: &Labels) -> Vec<Scene> {
    let all = sheets(doc);
    (0..all.len())
        .map(|i| build(doc, labels, Some((i, &all))))
        .collect()
}

/// The bus of a differential on `level` (1 for a head).
fn bus_y(level: usize) -> f32 {
    match level {
        0 | 1 => Y_BUS_HEAD,
        2 => Y_BUS_CHILD,
        _ => Y_BUS_GRAND,
    }
}

/// Room between two boards while editing.
const BOARD_GAP: f32 = 60.0;
/// A place for a circuit sits on the bus, this far left of the wire of the circuit it comes before.
const BAY_X: f32 = 30.0;

/// The places for a circuit on the bus of `span`, whose own circuits are the columns `span.first..own_end`.
fn circuit_inserts(
    s: &mut Scene,
    cols: &[Col],
    xs: &[f32],
    span: &Span,
    own_end: usize,
    (y_bus, y_breaker): (f32, f32),
    board: Id,
) {
    let n = (span.first..own_end)
        .filter(|&i| matches!(cols[i], Col::Circuit(_)))
        .count();
    for k in 0..=n {
        let (x, y) = if k < n {
            (xs[span.first + k] - BAY_X, y_bus)
        } else if own_end <= span.last {
            (xs[own_end] - BAY_X, y_bus) // before the first child differential
        } else if n == 0 {
            (xs[span.first], y_breaker + 30.0) // the empty column, where its "+" stands
        } else {
            (xs[span.last] + 24.0, y_bus) // the "+" at the end of the bus
        };
        s.circuit_inserts.push(CircuitInsert {
            x,
            y,
            holder: span.holder,
            board,
            at: k as u32,
            end: k == n,
        });
    }
}

fn build(doc: &Document, labels: &Labels, page: Option<(usize, &[Sheet])>) -> Scene {
    let (cols, blocks) = columns(doc);
    let interactive = page.is_none();
    let (a, b) = match page {
        Some((i, all)) => (all[i].first, all[i].last),
        None => (0, cols.len().saturating_sub(1)),
    };
    let index = page.map_or(0, |(i, _)| i);
    let in_range = |i: usize| i >= a && i <= b;
    let block_here = |bl: &Block| bl.last >= a && bl.first <= b;
    // A board shown here with a third level of differentials takes everything under the buses one level lower.
    let dy = if blocks.iter().filter(|bl| block_here(bl)).any(|bl| {
        bl.heads
            .iter()
            .any(|h| h.children.iter().any(|c| !c.children.is_empty()))
    }) {
        LEVEL_H
    } else {
        0.0
    };
    let (y_breaker, y_points) = (Y_BREAKER + dy, Y_POINTS + dy);
    let (y_cable, preview_bottom) = (Y_CABLE + dy, PREVIEW_BOTTOM + dy);
    let main = doc.main_board();
    let geo = supply_geo(doc);
    let inline = inline_head(doc).map(|d| d.id);
    // Room before a board's first column: its supply (meter, or feed); the main board's may be wider.
    let lead = |bl: &Block| {
        if bl.board.id == main && in_range(bl.first) {
            geo.lead
        } else {
            X0
        }
    };
    // Only the columns of this sheet take room; each board drawn here is preceded by its supply (meter, or feed).
    let mut xs = Vec::with_capacity(cols.len() + 1);
    // Right edge of each column, before the room left for the next board.
    let mut ends = Vec::with_capacity(cols.len());
    let mut starts: Vec<f32> = vec![0.0; blocks.len()];
    let mut acc = 0.0;
    let mut drawn = 0;
    for (i, col) in cols.iter().enumerate() {
        if let Some(k) = blocks.iter().position(|bl| bl.first == i) {
            if block_here(&blocks[k]) {
                if drawn > 0 {
                    acc += BOARD_GAP;
                }
                acc += lead(&blocks[k]);
                starts[k] = acc - lead(&blocks[k]);
                drawn += 1;
            }
        }
        xs.push(acc);
        if in_range(i) {
            acc += col_width(doc, col);
        }
        ends.push(acc);
    }
    xs.push(acc);
    let x_right = acc;
    let rows = cols
        .iter()
        .enumerate()
        .filter(|(i, _)| in_range(*i))
        .map(|(_, c)| match c {
            Col::Circuit(c) => circuit_rows(c),
            Col::Empty(_) => 0,
        })
        .max()
        .unwrap_or(0)
        .max(1);
    let mut s = Scene {
        // While editing, room for the ghost of a differential added after the last one.
        width: x_right
            + if interactive {
                PREVIEW_STEP + 24.0
            } else {
                20.0
            },
        height: y_points + rows as f32 * ROW_H + if interactive { 40.0 } else { 0.0 },
        page: index as u32 + 1,
        pages: page.map_or(1, |(_, all)| all.len() as u32),
        stands: if interactive { stands() } else { &[] },
        ..Scene::default()
    };

    let wire = |s: &mut Scene, x1: f32, y1: f32, x2: f32, y2: f32, class: &'static str| {
        s.lines.push(Line {
            x1,
            y1,
            x2,
            y2,
            class,
        })
    };
    let text = |s: &mut Scene,
                x: f32,
                y: f32,
                t: String,
                anchor: &'static str,
                vertical: bool,
                bold: bool| {
        s.texts.push(Text {
            x,
            y,
            text: t,
            anchor,
            vertical,
            bold,
            page_ref: None,
            key: None,
        })
    };
    let page_ref = |s: &mut Scene,
                    x: f32,
                    y: f32,
                    to: bool,
                    page: u32,
                    detail: String,
                    anchor: &'static str,
                    key: Option<&'static str>| {
        s.texts.push(Text {
            x,
            y,
            text: String::new(),
            anchor,
            vertical: false,
            bold: false,
            page_ref: Some(PageRef {
                to,
                page,
                detail,
                key,
            }),
            key: None,
        })
    };
    let symbol = |s: &mut Scene, x: f32, y: f32, scale: f32, kind: &str| {
        s.symbols.push(Symbol {
            x,
            y,
            scale,
            kind: kind.into(),
            inline: false,
            per_box: 1,
            vertical: false,
            opts: String::new(),
        })
    };
    let sheet_of = |col: usize| {
        page.map_or(0, |(_, all)| {
            all.iter()
                .position(|sh| col >= sh.first && col <= sh.last)
                .unwrap_or(0)
        })
    };
    let col_of = |id: Id| {
        cols.iter()
            .position(|c| matches!(c, Col::Circuit(c) if c.id == id))
    };

    for (k, block) in blocks.iter().enumerate() {
        if !block_here(block) {
            continue;
        }
        let x0 = starts[k];
        if !interactive {
            s.board = block.board.name.clone();
        }
        let block_start = in_range(block.first);
        let heads_here: Vec<&Span> = block.heads.iter().filter(|h| in_range(h.first)).collect();
        let more_heads = block.heads.iter().any(|h| h.first > b);
        let supply_target = if block.board.id == main {
            Target { t: "meter", id: 0 }
        } else {
            Target {
                t: "board",
                id: block.board.id,
            }
        };
        if block_start && block.board.id == main {
            // Supply: meter, its cable to the board with its laying marks, earth and surge arrester; the general
            // differential in line when it is the only head.
            symbol(&mut s, x0 + geo.meter, Y_SUPPLY - 20.0, 1.0, "meter");
            if let Some(op) = &geo.operator {
                // The operator's part: the street cable with its laying marks and its text, the operator's breaker (a
                // contact on the line, its texts under it) and the meter. No dashed frame around it any more: the user
                // found it unsightly (22 November 2026); the room it took stays, so nothing else moves.
                let bx = x0 + op.breaker;
                wire(&mut s, x0, Y_SUPPLY, bx + 5.0, Y_SUPPLY, "wire");
                if let Some(st) = &doc.supply.street {
                    let laying = catalog::laying(&st.laying);
                    if let Some((marks, _)) = catalog::laying_marks(&st.laying, st.in_conduit) {
                        s.symbols.push(Symbol {
                            x: x0 + STREET_X,
                            y: Y_SUPPLY - 26.0,
                            scale: 1.0,
                            kind: format!("laying_{marks}"),
                            inline: false,
                            per_box: 1,
                            vertical: false,
                            opts: String::new(),
                        });
                    }
                    let y = if laying.is_some_and(|l| !l.below) {
                        Y_SUPPLY + 14.0
                    } else {
                        Y_SUPPLY - 6.0
                    };
                    text(
                        &mut s,
                        x0 + STREET_X + 4.0,
                        y,
                        street_text(doc, st),
                        "start",
                        false,
                        false,
                    );
                }
                symbol(&mut s, bx, Y_SUPPLY - 20.0, 1.0, "contact");
                // The breaking capacity, when stated, comes first and is framed like the circuits' ones.
                let framed_first = doc.supply.meter_breaking_ka_x10;
                for (i, t) in meter_breaker_texts(doc).into_iter().enumerate() {
                    let y = Y_SUPPLY + 20.0 + 15.0 * i as f32;
                    match framed_first.filter(|_| i == 0) {
                        Some(k) => framed(&mut s, bx + 8.0, y, k),
                        None => text(&mut s, bx + 8.0, y, t, "start", false, false),
                    }
                }
                wire(
                    &mut s,
                    bx + 35.0,
                    Y_SUPPLY,
                    x0 + geo.meter + 7.0,
                    Y_SUPPLY,
                    "wire",
                );
            }
            let xe = x0 + geo.x_earth;
            // The earth and its earthing switch (B6): from the main bus, left of the first circuit, or from the
            // supply line. The surge arrester joins the earth wire on the bus side of the switch when there is one
            // (`junction`), under the switch when the earth hangs from the supply line itself.
            let (top, switch_y, junction, earth_y) = if inline.is_some() {
                (
                    Y_BUS_HEAD,
                    Y_BUS_HEAD + 18.0,
                    Y_BUS_HEAD + 10.0,
                    Y_BUS_HEAD + 54.0,
                )
            } else {
                (Y_SUPPLY, Y_SUPPLY + 4.0, Y_SUPPLY + 40.0, Y_SUPPLY + 46.0)
            };
            wire(&mut s, xe, top, xe, switch_y, "wire");
            symbol(&mut s, xe - 16.0, switch_y, 0.8, "earth_switch");
            wire(&mut s, xe, switch_y + 32.0, xe, earth_y, "wire");
            symbol(&mut s, xe - 20.0, earth_y - 4.0, 1.0, "earth");
            if let Some(r) = doc.supply.earth_ohm_x10 {
                text(
                    &mut s,
                    xe - 14.0,
                    earth_y + 22.0,
                    earth_text(r),
                    "end",
                    false,
                    false,
                );
            }
            if doc.supply.common_earth {
                // 5.4.2.1 c.2 7°: the diagram mentions the shared earth and where its common disconnector stands.
                s.texts.push(Text {
                    x: xe - 14.0,
                    y: earth_y + 36.0,
                    text: String::new(),
                    anchor: "end",
                    vertical: false,
                    bold: false,
                    page_ref: None,
                    key: Some("diagram.common_earth"),
                });
                if !doc.supply.common_earth_switch.is_empty() {
                    text(
                        &mut s,
                        xe - 14.0,
                        earth_y + 48.0,
                        doc.supply.common_earth_switch.clone(),
                        "end",
                        false,
                        false,
                    );
                }
            }
            let earth_hit_top = if inline.is_some() {
                switch_y - 4.0
            } else {
                switch_y - 2.0
            };
            let earth_hit_right = if inline.is_some() {
                xe + 15.0
            } else {
                xe + 12.0
            };
            let earth_hit_left = match doc.supply.earth_ohm_x10 {
                Some(r) if inline.is_some() => {
                    (xe - 16.0).min(xe - 14.0 - text_w(&earth_text(r)) - 6.0)
                }
                Some(r) if !geo.text_below => (xe - 16.0)
                    .min(xe - 14.0 - text_w(&earth_text(r)) - 6.0)
                    .max(x0 + geo.meter + 54.0),
                _ => xe - 16.0,
            };
            s.hits.push(Hit {
                x: earth_hit_left,
                y: earth_hit_top,
                w: earth_hit_right - earth_hit_left,
                h: earth_y + 30.0 - earth_hit_top,
                target: Target { t: "earth", id: 0 },
            });
            if inline.is_some() {
                // The main bus runs on to the earth wire.
                wire(
                    &mut s,
                    xe - 6.0,
                    Y_BUS_HEAD,
                    xs[block.first] - 8.0,
                    Y_BUS_HEAD,
                    "bus",
                );
            }
            if let Some(xa) = geo.x_surge.map(|v| x0 + v) {
                // Surge arrester: between the supply line and the earth.
                wire(&mut s, xa, Y_SUPPLY, xa, Y_SUPPLY + 13.6, "wire");
                wire(&mut s, xa, Y_SUPPLY + 30.4, xa, junction, "wire");
                wire(&mut s, xa, junction, xe, junction, "wire");
                symbol(&mut s, xa - 12.0, Y_SUPPLY + 10.0, 0.6, "surge_arrester");
                s.hits.push(Hit {
                    x: xa - 16.0,
                    y: Y_SUPPLY + 6.0,
                    w: 32.0,
                    h: 46.0,
                    target: Target { t: "surge", id: 0 },
                });
            }
            text(
                &mut s,
                x0 + geo.meter + 20.0,
                Y_SUPPLY + 32.0,
                doc.network.text().to_string(),
                "middle",
                false,
                false,
            );
            // The rating goes with the operator's breaker when it is drawn.
            if let (Some(amps), None) = (doc.supply.meter_a, &geo.operator) {
                text(
                    &mut s,
                    x0 + 36.0,
                    Y_SUPPLY + 45.0,
                    format!("In={amps}A"),
                    "middle",
                    false,
                    false,
                );
            }
            // The cable from the meter to the board (3.1.2.2 a) with its laying marks (family C), the text on the
            // other side of the line.
            if let Some((marks, _)) =
                catalog::laying_marks(&doc.supply.laying, doc.supply.in_conduit)
            {
                s.symbols.push(Symbol {
                    x: x0 + SUPPLY_LAYING_X + geo.after,
                    y: Y_SUPPLY - 26.0,
                    scale: 1.0,
                    kind: format!("laying_{marks}"),
                    inline: false,
                    per_box: 1,
                    vertical: false,
                    opts: String::new(),
                });
            }
            let text_y = if geo.text_below {
                Y_SUPPLY + 14.0
            } else {
                Y_SUPPLY - 6.0
            };
            text(
                &mut s,
                x0 + SUPPLY_TEXT_X + geo.after,
                text_y,
                supply_text(doc),
                "start",
                false,
                false,
            );
            s.hits.push(Hit {
                x: x0 + 4.0,
                y: Y_SUPPLY - 24.0,
                w: geo.meter + 48.0,
                h: 66.0,
                target: supply_target,
            });
            if let (Some(id), Some(cx)) = (inline, geo.x_contact.map(|v| x0 + v)) {
                // The general differential on the supply line: its contact, its texts under it, then down to the bus.
                let d = doc.differential(id).expect("inline head exists");
                let [rating, kind] = differential_texts(doc, d);
                let x = xs[block.first];
                symbol(&mut s, cx - 5.0, Y_SUPPLY - 20.0, 1.0, "contact");
                text(&mut s, cx, Y_SUPPLY + 20.0, rating, "start", false, false);
                text(&mut s, cx, Y_SUPPLY + 33.0, kind, "start", false, false);
                if !d.name.is_empty() {
                    text(
                        &mut s,
                        cx,
                        Y_SUPPLY + 46.0,
                        d.name.clone(),
                        "start",
                        true,
                        false,
                    );
                }
                s.hits.push(Hit {
                    x: cx - 6.0,
                    y: Y_SUPPLY - 18.0,
                    w: x + 20.0 - (cx - 6.0),
                    h: Y_BUS_HEAD - Y_SUPPLY + 16.0,
                    target: Target {
                        t: "differential",
                        id,
                    },
                });
            }
            if heads_here.is_empty() {
                // No differential yet: the line still reaches the earth.
                wire(
                    &mut s,
                    x0 + geo.meter + 33.0,
                    Y_SUPPLY,
                    xe,
                    Y_SUPPLY,
                    "wire",
                );
            }
        } else if block_start {
            // A sub-board: its symbol and name, and the circuit that feeds it.
            let feed = block.board.feed.and_then(|f| doc.circuit(f));
            symbol(&mut s, x0 + 16.0, Y_SUPPLY - 20.0, 1.0, "board");
            // Written from the left edge: a board name is longer than the voltage under the meter.
            text(
                &mut s,
                x0 + 4.0,
                Y_SUPPLY + 26.0,
                block.board.name.clone(),
                "start",
                false,
                true,
            );
            if let Some(f) = feed {
                let letter = labels.circuits.get(&f.id).cloned().unwrap_or_default();
                if interactive {
                    text(
                        &mut s,
                        x0 + 4.0,
                        Y_SUPPLY + 40.0,
                        format!("<- {letter}"),
                        "start",
                        false,
                        false,
                    );
                } else {
                    page_ref(
                        &mut s,
                        x0 + 4.0,
                        Y_SUPPLY + 42.0,
                        false,
                        col_of(f.id).map_or(0, sheet_of) as u32 + 1,
                        letter,
                        "start",
                        Some("ref.feed"),
                    );
                }
            }
            s.hits.push(Hit {
                x: x0 + 4.0,
                y: Y_SUPPLY - 24.0,
                w: 64.0,
                h: 70.0,
                target: supply_target,
            });
        } else if !heads_here.is_empty() {
            page_ref(
                &mut s,
                x0 + 20.0,
                Y_SUPPLY - 8.0,
                false,
                index as u32,
                String::new(),
                "start",
                None,
            );
        }
        if let Some(last) = heads_here.last() {
            let x_end = if more_heads {
                x_right + 10.0
            } else {
                xs[last.first]
            };
            let x_start = x0
                + if block_start && block.board.id == main {
                    geo.meter + 33.0
                } else if block_start {
                    49.0
                } else {
                    20.0
                };
            match geo
                .x_contact
                .filter(|_| block_start && block.board.id == main && inline.is_some())
            {
                // The line stops at the general differential's contact and goes on after it.
                Some(cx) => {
                    wire(&mut s, x_start, Y_SUPPLY, x0 + cx, Y_SUPPLY, "wire");
                    wire(&mut s, x0 + cx + 30.0, Y_SUPPLY, x_end, Y_SUPPLY, "wire");
                }
                None => wire(&mut s, x_start, Y_SUPPLY, x_end, Y_SUPPLY, "wire"),
            }
            if more_heads {
                page_ref(
                    &mut s,
                    x_right + 10.0,
                    Y_SUPPLY - 8.0,
                    true,
                    index as u32 + 2,
                    String::new(),
                    "end",
                    None,
                );
            }
        }
        if interactive && !block.heads.is_empty() {
            let block_end = ends[block.last];
            let last_head_x = block.heads.last().map_or(xs[block.first], |h| xs[h.first]);
            wire(
                &mut s,
                last_head_x,
                Y_SUPPLY,
                block_end - 26.0,
                Y_SUPPLY,
                "ghost",
            );
            // A new differential: down from the supply line to the start of its bus.
            let mut preview = column_preview(block_end - 14.0, Y_SUPPLY, 12.0, Y_BUS_HEAD);
            let xn = block_end - 14.0 + PREVIEW_STEP;
            preview.push(ghost(xn - 8.0, Y_BUS_HEAD, xn + 30.0, Y_BUS_HEAD));
            s.plus.push(Plus {
                x: block_end - 14.0,
                y: Y_SUPPLY,
                r: 12.0,
                target: supply_target,
                preview,
            });
        }
    }

    let span_bus = |s: &mut Scene, span: &Span, y_top: f32, y_bus: f32| {
        if span.last.min(b) < span.first.max(a) {
            return; // nothing of this bus on this sheet
        }
        let (x, here) = (xs[span.first], in_range(span.first));
        let target = match span.diff {
            Some(d) => Target {
                t: "differential",
                id: d.id,
            },
            None => Target {
                t: "board",
                id: span.holder,
            },
        };
        let [rating, kind] = span.diff.map_or([String::new(), String::new()], |d| {
            differential_texts(doc, d)
        });
        // The general differential drawn in line: the supply line comes down to its bus, the rest is drawn with
        // the meter.
        let in_line = here && span.diff.is_some_and(|d| Some(d.id) == inline);
        if in_line {
            wire(s, x, y_top, x, y_bus, "wire");
        } else if here {
            match span.diff {
                Some(d) => {
                    // Its name above its rating, as figure 3.1 writes "DIFF 1" by its differentials (format 20).
                    if !d.name.is_empty() {
                        text(
                            s,
                            x + 8.0,
                            y_top + 7.0,
                            d.name.clone(),
                            "start",
                            true,
                            false,
                        );
                    }
                    wire(s, x, y_top, x, y_top + 8.0, "wire");
                    s.contacts.push(Contact { x, y: y_top + 8.0 });
                    wire(s, x, y_top + 38.0, x, y_bus, "wire");
                    text(
                        s,
                        x + 8.0,
                        y_top + 20.0,
                        rating.clone(),
                        "start",
                        false,
                        false,
                    );
                    text(
                        s,
                        x + 8.0,
                        y_top + 33.0,
                        kind.clone(),
                        "start",
                        false,
                        false,
                    );
                }
                // Right on the feed of a sub-board: no device of its own.
                None => wire(s, x, y_top, x, y_bus, "wire"),
            }
        }
        let continues = span.last > b;
        let x_left = if here {
            x - 8.0
        } else {
            xs[span.first.max(a)] - 60.0
        };
        let x_bus_end = if continues {
            x_right + 10.0
        } else {
            xs[span.last] + 8.0
        };
        wire(s, x_left, y_bus, x_bus_end, y_bus, "bus");
        if in_line {
            // Its hit is with its contact, on the supply line.
        } else if here {
            s.hits.push(Hit {
                x: x - 26.0,
                y: y_top - 2.0,
                w: 150.0,
                h: y_bus - y_top + 2.0,
                target,
            });
        } else {
            page_ref(
                s,
                x_left,
                y_bus - 6.0,
                false,
                sheet_of(span.first) as u32 + 1,
                rating,
                "start",
                None,
            );
        }
        if continues {
            page_ref(
                s,
                x_bus_end,
                y_bus - 6.0,
                true,
                index as u32 + 2,
                String::new(),
                "end",
                None,
            );
        } else if interactive {
            s.plus.push(Plus {
                x: xs[span.last] + 24.0,
                y: y_bus,
                r: 11.0,
                target,
                preview: column_preview(xs[span.last] + 24.0, y_bus, 11.0, preview_bottom),
            });
        }
    };
    for block in &blocks {
        // Every bus of the board, a head (level 1) before those under it.
        let mut spans: Vec<(&Span, usize)> = Vec::new();
        fn walk<'s, 'a>(span: &'s Span<'a>, level: usize, out: &mut Vec<(&'s Span<'a>, usize)>) {
            out.push((span, level));
            for c in &span.children {
                walk(c, level + 1, out);
            }
        }
        for head in &block.heads {
            walk(head, 1, &mut spans);
        }
        for &(span, level) in &spans {
            let y_bus = bus_y(level);
            let y_top = if level == 1 {
                Y_SUPPLY
            } else {
                bus_y(level - 1)
            };
            span_bus(&mut s, span, y_top, y_bus);
            if !interactive {
                continue;
            }
            // Before each differential under this one, on its bus; the last place is the bus "+". None on the
            // last level.
            if let Some(d) = span
                .diff
                .filter(|_| level < crate::command::MAX_DIFFERENTIAL_DEPTH)
            {
                let n = span.children.len();
                for (k, child) in span.children.iter().enumerate() {
                    s.differential_inserts.push(DifferentialInsert {
                        x: xs[child.first] - BAY_X,
                        y: y_bus,
                        board: block.board.id,
                        parent: Some(d.id),
                        at: k as u32,
                        end: false,
                    });
                }
                s.differential_inserts.push(DifferentialInsert {
                    x: xs[span.last] + 24.0,
                    y: y_bus,
                    board: block.board.id,
                    parent: Some(d.id),
                    at: n as u32,
                    end: true,
                });
            }
            // Its own circuits stop where the first differential under it starts.
            let own_end = span.children.first().map_or(span.last + 1, |c| c.first);
            circuit_inserts(
                &mut s,
                &cols,
                &xs,
                span,
                own_end,
                (y_bus, y_breaker),
                block.board.id,
            );
        }
    }

    if interactive {
        // Before each head differential, on the supply line; the last place is the supply line's "+" (or, in an
        // empty sub-board, its only "+").
        for (b_k, block) in blocks.iter().enumerate() {
            let heads: Vec<&Span> = block.heads.iter().filter(|h| h.diff.is_some()).collect();
            for (k, h) in heads.iter().enumerate() {
                // Before the general differential drawn in line: on the line, before its contact.
                let x = match geo
                    .x_contact
                    .filter(|_| inline.is_some() && h.diff.map(|d| d.id) == inline)
                {
                    Some(cx) => starts[b_k] + cx - 12.0,
                    None => xs[h.first] - BAY_X,
                };
                s.differential_inserts.push(DifferentialInsert {
                    x,
                    y: Y_SUPPLY,
                    board: block.board.id,
                    parent: None,
                    at: k as u32,
                    end: false,
                });
            }
            let (x, y) = if block.heads.is_empty() {
                (xs[block.first], y_breaker + 30.0)
            } else {
                (ends[block.last] - 14.0, Y_SUPPLY)
            };
            s.differential_inserts.push(DifferentialInsert {
                x,
                y,
                board: block.board.id,
                parent: None,
                at: heads.len() as u32,
                end: true,
            });
        }
    }

    // A sub-board's feed has the bus of a head.
    let y_bus_of = |holder: Id| bus_y(doc.differential_depth(holder).max(1));
    for (i, col) in cols.iter().enumerate() {
        if !in_range(i) {
            continue;
        }
        let (x, cw) = (xs[i], xs[i + 1] - xs[i]);
        let c = match col {
            Col::Empty(holder) => {
                if interactive {
                    let is_diff = doc.differential(*holder).is_some();
                    let target = if is_diff {
                        Target {
                            t: "differential",
                            id: *holder,
                        }
                    } else {
                        Target {
                            t: "board",
                            id: *holder,
                        }
                    };
                    // An empty sub-board: its feed line leads to the only place offered.
                    let y_from = if is_diff { y_bus_of(*holder) } else { Y_SUPPLY };
                    if !is_diff {
                        wire(&mut s, x - X0 + 49.0, Y_SUPPLY, x, Y_SUPPLY, "ghost");
                    }
                    wire(&mut s, x, y_from, x, y_breaker + 16.0, "ghost");
                    // The column is already there: the wire goes on below the "+", down to where a circuit ends.
                    let preview = vec![ghost(x, y_breaker + 44.0, x, preview_bottom)];
                    s.plus.push(Plus {
                        x,
                        y: y_breaker + 30.0,
                        r: 14.0,
                        target,
                        preview,
                    });
                }
                continue;
            }
            Col::Circuit(c) => *c,
        };
        let target = Target {
            t: "circuit",
            id: c.id,
        };
        let fed = doc.fed_board(c.id);
        // An empty circuit still runs past its laying marks and cable name; its "+" then sits where the first point
        // will go. A feed runs down to the board it feeds.
        // The wire ends on the line of the last branch (the first line of a branch with two).
        let spans = branch_lines(c);
        let lines: Vec<usize> = spans.iter().map(|&(at, _)| at).collect();
        let y_end = if fed.is_some() {
            y_points - 20.0
        } else {
            lines
                .last()
                .map_or(y_points - 34.0, |l| y_points + *l as f32 * ROW_H)
        };
        wire(&mut s, x, y_bus_of(c.differential), x, y_breaker, "wire");
        s.contacts.push(Contact { x, y: y_breaker });
        wire(&mut s, x, y_breaker + 30.0, x, y_end, "wire");
        text(
            &mut s,
            x - 14.0,
            y_breaker + 44.0,
            labels.circuits.get(&c.id).cloned().unwrap_or_default(),
            "end",
            false,
            true,
        );
        let rating = format!("{:?}{}", c.curve, c.breaker_a);
        // The breaking capacity framed beside the rating, as Trikker shows it (user's request, 13 December 2026).
        framed(
            &mut s,
            x + 6.0 + text_w(&rating) + 6.0,
            y_breaker + 14.0,
            c.breaking_ka_x10,
        );
        text(
            &mut s,
            x + 6.0,
            y_breaker + 14.0,
            rating,
            "start",
            false,
            false,
        );
        if let Some(r) = c.rcd {
            // A combined breaker: its residual current function under the rating (D6 and D5 together, table 2.23 D).
            text(
                &mut s,
                x + 6.0,
                y_breaker + 40.0,
                format!(
                    "{} type {:?}",
                    sensitivity_text(doc, r.sensitivity_ma),
                    r.kind
                ),
                "start",
                false,
                false,
            );
        }
        text(
            &mut s,
            x + 6.0,
            y_breaker + 26.0,
            format!("{}P", doc.breaker_poles(c)),
            "start",
            false,
            false,
        );
        if c.old_part {
            // RGIE 3.1.2.1 a (p. 62): a part started before 1/10/1981 carries the mention "partie ancienne".
            s.texts.push(Text {
                x: x + 6.0,
                y: y_breaker + if c.rcd.is_some() { 52.0 } else { 38.0 },
                text: String::new(),
                anchor: "start",
                vertical: false,
                bold: false,
                page_ref: None,
                key: Some("diagram.old_part"),
            });
        }
        // No oblique stroke with the number of conductors (C12): the cable name already gives it ("3G2,5").
        // Laying marks (family C) on one side of the wire, cable name on the other.
        let laying = catalog::laying(&c.laying);
        if let Some((marks, _)) = catalog::laying_marks(&c.laying, c.in_conduit) {
            // Turned along the wire, the marks span 16 units on each side of `y`.
            s.symbols.push(Symbol {
                x,
                y: y_cable,
                scale: 1.0,
                kind: format!("laying_{marks}"),
                inline: false,
                per_box: 1,
                vertical: true,
                opts: String::new(),
            });
        }
        let below = laying.is_some_and(|l| l.below);
        text(
            &mut s,
            if below { x - 6.0 } else { x + 14.0 },
            y_cable,
            cable_text(doc, c),
            "middle",
            true,
            false,
        );
        s.hits.push(Hit {
            x: x - 30.0,
            y: y_breaker - 6.0,
            w: cw - 8.0,
            h: y_points - y_breaker - 22.0,
            target,
        });

        if let Some(board) = fed {
            // The feed ends on the board it feeds; the board itself is drawn on its own sheet.
            symbol(&mut s, x - 20.0, y_end - 12.0, 1.0, "board");
            text(
                &mut s,
                x,
                y_end + 30.0,
                board.name.clone(),
                "middle",
                false,
                true,
            );
            let first = blocks
                .iter()
                .find(|bl| bl.board.id == board.id)
                .map_or(0, |bl| bl.first);
            if !interactive {
                page_ref(
                    &mut s,
                    x,
                    y_end + 44.0,
                    true,
                    sheet_of(first) as u32 + 1,
                    board.name.clone(),
                    "middle",
                    Some("ref.board"),
                );
            }
            s.hits.push(Hit {
                x: x - 26.0,
                y: y_end - 14.0,
                w: 52.0,
                h: 52.0,
                target: Target {
                    t: "board",
                    id: board.id,
                },
            });
            continue;
        }

        let numbers = labels::numbers(c);
        for (bi, br) in c.branches.iter().enumerate() {
            let y = y_points + lines[bi] as f32 * ROW_H;
            let (geo, _) = branch_geo(br);
            let off = device_w(br);
            let groups = br.groups();
            let mut out = [0.0f32, 0.0f32];
            let mut row_y = [y, y + ROW_H];
            let mut started = [true, false];
            // The branch above wrote something under its elements: this branch's hits start a little lower.
            let under_above = bi > 0
                && c.branches[bi - 1]
                    .items
                    .iter()
                    .any(|q| q.transformer_text().is_some() || !q.note.is_empty());
            for (p, g) in br.items.iter().zip(&geo) {
                let (gx, yy) = (x + g.x, row_y[g.row]);
                // The symbol, centred in its cell when its note is wider; `gx` stays the cell's left edge.
                let (sx, gxs) = (g.x + g.dx, gx + g.dx);
                if g.row == 1 && !started[1] {
                    // The second output of a double switch leaves it downwards, then runs along the second line.
                    let from = out[0];
                    wire(&mut s, x + from, y, x + from, yy, "wire");
                    out[1] = from;
                    started[1] = true;
                }
                let lead = out[g.row];
                if p.is_control() {
                    // The wire runs through the contacts of the switches.
                    wire(&mut s, x + lead, yy, gxs + g.w, yy, "wire");
                    item_symbols(&mut s.symbols, p, gxs, yy);
                    let under = gxs + g.w / 2.0;
                    let served = groups
                        .iter()
                        .find(|gr| gr.controls.contains(&p.id))
                        .map_or(0, |gr| gr.served().count());
                    if served >= 2 {
                        // A switch that switches several points says which.
                        text(
                            &mut s,
                            under,
                            yy + 24.0,
                            labels.points.get(&p.id).cloned().unwrap_or_default(),
                            "middle",
                            false,
                            false,
                        );
                    }
                    out[g.row] = sx + g.w;
                    // A double switch: its second output leaves from its middle.
                    if p.kind == "control_double" {
                        out[1] = sx + g.w / 2.0;
                        started[1] = false;
                        row_y[1] = yy + ROW_H;
                    }
                } else {
                    let (count, advance, extra) = span_of(p);
                    let inline = catalog::kind(&p.kind).is_some_and(|k| k.socket);
                    // A socket continues the wire: the wire reaches its stem and runs through the sockets of the row.
                    let (into, from) = load_attach(&p.kind);
                    let feed = if inline {
                        (count - 1) as f32 * advance + 5.1
                    } else {
                        into
                    };
                    wire(&mut s, x + lead, yy, gxs + feed, yy, "wire");
                    item_symbols(&mut s.symbols, p, gxs, yy);
                    if p.quantity > 1 && count == 1 {
                        text(
                            &mut s,
                            gxs + 30.0 + extra + waterproof_qty_shift(p),
                            yy - 12.0,
                            format!("x{}", p.quantity),
                            "start",
                            false,
                            false,
                        );
                    }
                    if let Some(key) = catalog::mention(&p.kind) {
                        s.texts.push(Text {
                            x: gxs + 17.0,
                            y: yy + 28.0,
                            text: String::new(),
                            anchor: "middle",
                            vertical: false,
                            bold: false,
                            page_ref: None,
                            key: Some(key),
                        });
                    }
                    // The next element is fed from the symbol, not from the end of its slot: no gap in the wire.
                    // A socket keeps feeding from the end of its row (`g.w`), as before.
                    out[g.row] = if inline {
                        sx + g.w
                    } else {
                        sx + (count - 1) as f32 * advance + from
                    };
                }
                // Under the symbol: the values of a transformer, then the note, from its left edge.
                if let Some(values) = p.transformer_text() {
                    text(&mut s, gx, yy + UNDER_VALUES, values, "start", false, false);
                }
                if !p.note.is_empty() {
                    text(
                        &mut s,
                        gx,
                        yy + UNDER_NOTE,
                        p.note.clone(),
                        "start",
                        false,
                        false,
                    );
                }
                // The hit covers what is written under the element (its values, its note), so a click on the text picks
                // its element; the next branch's hits start lower when this one writes under them, so they never overlap.
                let under = p.transformer_text().is_some() || !p.note.is_empty();
                let (top, bottom) = (
                    if under_above { yy - 14.0 } else { yy - 25.0 },
                    if under { yy + 45.0 } else { yy + 25.0 },
                );
                s.hits.push(Hit {
                    x: gx - 2.0,
                    y: top,
                    w: g.reach + 4.0,
                    h: bottom - top,
                    target: Target {
                        t: "point",
                        id: p.id,
                    },
                });
            }
            if let Some(dev) = br.device.as_deref().and_then(catalog::device) {
                // The board device sits on the branch, between the circuit and its first element.
                s.masks.push(Mask {
                    x: x + 2.25,
                    y: y - 6.0,
                    w: 25.5,
                    h: 12.0,
                });
                s.symbols.push(Symbol {
                    x,
                    y: y - 15.0,
                    scale: 0.75,
                    kind: format!("device_{}", dev.key),
                    inline: false,
                    per_box: 1,
                    vertical: false,
                    opts: String::new(),
                });
                if br.has_buttons() && br.buttons > 0 {
                    // Its push-buttons (E13) in parallel: a short wire up from the teleswitch to a line above the
                    // branch, the buttons standing on it side by side.
                    let (bx, bus) = (x + DEVICE_MID, y - BUTTON_BUS);
                    let last = bx + (br.buttons - 1) as f32 * BUTTON_PITCH;
                    wire(&mut s, bx, y - DEVICE_TOP, bx, bus, "wire");
                    if last > bx {
                        wire(&mut s, bx, bus, last, bus, "wire");
                    }
                    let half = 20.0 * BUTTON_SCALE;
                    for k in 0..br.buttons {
                        let cx = bx + k as f32 * BUTTON_PITCH;
                        // The bottom of the circle (32 in its box) on the line.
                        s.symbols.push(Symbol {
                            x: cx - half,
                            y: bus - 32.0 * BUTTON_SCALE,
                            scale: BUTTON_SCALE,
                            kind: String::from("control_pushbutton"),
                            inline: false,
                            per_box: 1,
                            vertical: false,
                            opts: String::new(),
                        });
                    }
                    s.hits.push(Hit {
                        x: bx - half,
                        y: bus - 32.0 * BUTTON_SCALE,
                        w: last - bx + 2.0 * half,
                        h: 32.0 * BUTTON_SCALE - 8.0 * BUTTON_SCALE + 2.0,
                        target: Target {
                            t: "device",
                            id: br.id,
                        },
                    });
                }
            }
            // The number of the branch, left of the circuit's wire, when the circuit has more than one point.
            if labels::count(c) > 1 {
                // One number per branch (`labels::numbers`).
                if let Some(n) = br.loads().find_map(|p| numbers.get(&p.id)) {
                    text(&mut s, x - 6.0, y + 4.0, n.to_string(), "end", false, false);
                }
            }
            let end = geo
                .iter()
                .filter(|g| g.row == 0)
                .map(|g| g.x + g.dx + g.w)
                .fold(BRANCH_START + off, f32::max);
            if let Some(seg) = &br.segment {
                // Its own cable, written after its elements.
                text(
                    &mut s,
                    x + end + 8.0,
                    y + 4.0,
                    segment_text(doc, c, seg),
                    "start",
                    false,
                    false,
                );
            }
            // The branch itself: the stretch between the circuit's wire and its first element.
            s.hits.push(Hit {
                x: x - 30.0,
                y: y - 25.0,
                w: 30.0 + BRANCH_START + off,
                h: 50.0,
                target: Target {
                    t: "branch",
                    id: br.id,
                },
            });
            if br.device.as_deref().and_then(catalog::device).is_some() {
                // Its board device, over the branch's stretch: a click on it chooses the device, not the branch
                // (15 December 2026: removing a time switch took the whole branch with it).
                s.hits.push(Hit {
                    x: x + 1.0,
                    y: y - 16.0,
                    w: 28.0,
                    h: 32.0,
                    target: Target {
                        t: "device",
                        id: br.id,
                    },
                });
            }
            if interactive {
                // Places between its elements, on their own line; the last one where its "+" stands. An element
                // added before another takes the left end of its cell.
                for (k, g) in geo.iter().enumerate() {
                    let row = if g.row == 0 { y } else { y + ROW_H };
                    s.item_inserts.push(ItemInsert {
                        x: x + g.x - ITEM_GAP / 2.0,
                        y: row,
                        branch: br.id,
                        at: k as u32,
                        end: false,
                        would_control: br.would_control(k),
                        ghost: Ghost {
                            x: x + g.x,
                            y: row,
                            lines: vec![],
                        },
                    });
                }
                let x_plus = x + end + 14.0 + segment_w(doc, c, br);
                // An element added at the end starts after the last one of the first line and what is written
                // under it; the wire goes on to it.
                let next = geo
                    .iter()
                    .filter(|g| g.row == 0)
                    .map(|g| g.x + g.reach + ITEM_GAP)
                    .fold(BRANCH_START + off, f32::max);
                // A switch added at the end of a branch switches nothing yet.
                s.item_inserts.push(ItemInsert {
                    x: x_plus,
                    y,
                    branch: br.id,
                    at: br.items.len() as u32,
                    end: true,
                    would_control: vec![],
                    ghost: Ghost {
                        x: x + next,
                        y,
                        lines: vec![ghost(x + end, y, x + next, y)],
                    },
                });
                if br.items.len() < MAX_ITEMS {
                    s.plus.push(Plus {
                        x: x_plus,
                        y,
                        r: 9.0,
                        target: Target {
                            t: "branch",
                            id: br.id,
                        },
                        preview: vec![ghost(x + end, y, x_plus - 9.0, y)],
                    });
                }
            }
        }
        if interactive {
            wire(&mut s, x, y_end, x, y_end + 22.0, "ghost");
            // The new branch takes the next line: the wire goes on below the "+" and turns towards its symbol.
            let total = circuit_rows(c);
            let (y_plus, y_new) = (y_end + 34.0, y_points + total as f32 * ROW_H);
            let mut preview = Vec::new();
            if y_new > y_plus + 12.0 {
                preview.push(ghost(x, y_plus + 12.0, x, y_new));
            }
            preview.push(ghost(
                x + if y_new > y_plus + 12.0 { 0.0 } else { 12.0 },
                y_new,
                x + 30.0,
                y_new,
            ));
            s.plus.push(Plus {
                x,
                y: y_plus,
                r: 12.0,
                target,
                preview,
            });
            let n = c.branches.len();
            // A branch added before another takes the line right under the branch above it; after the last one,
            // the next line, where the wire goes on to it.
            let mut free = 0;
            for (j, line) in lines.iter().map(Some).chain([None]).enumerate() {
                // Before the first branch: on the wire just above its line, clear of the cable name written higher up.
                let y = match line {
                    None => y_end + 34.0,
                    Some(_) if j == 0 => y_points - 26.0,
                    Some(l) => y_points + (*l as f32 - 0.5) * ROW_H,
                };
                let y_ghost = y_points + free as f32 * ROW_H;
                let mut leads = Vec::new();
                if j == n {
                    if y_ghost > y_end {
                        leads.push(ghost(x, y_end, x, y_ghost));
                    }
                    leads.push(ghost(x, y_ghost, x + BRANCH_START, y_ghost));
                }
                s.inserts.push(Insert {
                    x,
                    y,
                    circuit: c.id,
                    at: j as u32,
                    end: j == n,
                    ghost: Ghost {
                        x: x + BRANCH_START,
                        y: y_ghost,
                        lines: leads,
                    },
                });
                if let Some(l) = line {
                    free = *l + spans[j].1;
                }
            }
        }
    }

    // Symbols outside table 2.23 drawn on this sheet, in order of appearance.
    let mut legend: Vec<String> = Vec::new();
    let mut note = |key: String| {
        if !legend.contains(&key) {
            legend.push(key);
        }
    };
    // Marks of a laying in a conduit that table 2.23 does not draw (format 21).
    let ours = |laying: &str, in_conduit: bool| match catalog::laying_marks(laying, in_conduit) {
        Some((key, false)) => Some(format!("laying_{key}")),
        _ => None,
    };
    if a == 0 {
        let street = doc
            .supply
            .street
            .as_ref()
            .and_then(|st| ours(&st.laying, st.in_conduit));
        for key in street
            .into_iter()
            .chain(ours(&doc.supply.laying, doc.supply.in_conduit))
        {
            note(key);
        }
    }
    if a == 0 && doc.surge {
        note(String::from("surge_arrester"));
    }
    // Writings of ours, defined in the legend (3.1.2.1 a; advice of the RGIE expert, 13 December 2026): the framed
    // breaking capacity, and "40A Δ0,3A" in the unit the project chose.
    let circuits_here = cols
        .iter()
        .enumerate()
        .any(|(i, col)| in_range(i) && matches!(col, Col::Circuit(_)));
    if circuits_here
        || (a == 0 && doc.supply.meter_breaking_ka_x10.is_some() && doc.supply.operator_drawn())
    {
        note(String::from("breaking_capacity"));
    }
    if !doc.differentials.is_empty() {
        note(String::from(if doc.meta.milliamps {
            "differential_text_ma"
        } else {
            "differential_text"
        }));
    }
    for (i, col) in cols.iter().enumerate() {
        let Col::Circuit(c) = col else { continue };
        if !in_range(i) {
            continue;
        }
        if c.rcd.is_some() {
            note(String::from("rcbo"));
        }
        for d in c
            .branches
            .iter()
            .filter_map(|b| b.device.as_deref().and_then(catalog::device))
            .filter(|d| d.official.is_none())
        {
            note(format!("device_{}", d.key));
        }
        if let Some(key) = ours(&c.laying, c.in_conduit) {
            note(key);
        }
        if let Some(key) = c
            .conduit
            .as_deref()
            .and_then(catalog::conduit)
            .and_then(|m| m.legend_key)
        {
            note(key.to_string());
        }
        for p in c.items() {
            if catalog::kind(&p.kind).is_some_and(|k| k.official.is_none()) {
                note(p.kind.clone());
            }
            // A socket combining options the table only shows alone is a symbol of ours.
            if catalog::kind(&p.kind).is_some_and(|k| k.socket)
                && !crate::symbols::official_socket(&p.socket_flags())
            {
                note(crate::symbols::socket_legend_key(&p.socket_flags()));
            }
            // A waterproof light carries the "h" that the table keeps for sockets (format 20).
            if p.waterproof && p.is_light() {
                note(crate::symbols::name(
                    &p.kind,
                    false,
                    1,
                    crate::symbols::WATERPROOF,
                ));
            }
        }
    }
    s.legend = legend;
    if interactive {
        let all = sheets(doc);
        for (j, sheet) in all.iter().enumerate().take(all.len().saturating_sub(1)) {
            s.breaks.push(Break {
                x: ends[sheet.last] - 40.0,
                page: j as u32 + 1,
            });
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::labels;

    #[test]
    fn an_empty_differential_keeps_its_texts_clear_of_the_next_one() {
        let mut doc = Document::new();
        let head = doc.differentials[0].id;
        let main = doc.main_board();
        doc.differentials.insert(
            1,
            Differential {
                id: 50,
                sensitivity_ma: 30,
                kind: DifferentialType::A,
                rating_a: 40,
                parent: Some(head),
                board: main,
                name: String::new(),
            },
        );
        let scene = unifilaire(&doc, &labels::compute(&doc));
        let x = |id: Id| {
            scene
                .hits
                .iter()
                .find(|h| {
                    h.target
                        == Target {
                            t: "differential",
                            id,
                        }
                })
                .unwrap()
                .x
                + 26.0
        };
        let next = x(doc.differentials[2].id);
        // "Type A · 4P", measured at 63 units on screen: its end stays well before the next contact (9 units left).
        let end = x(50) + 8.0 + text_w("Type A · 4P");
        assert!(
            (63.0..=70.0).contains(&text_w("Type A · 4P")),
            "never below what the screen measures: {}",
            text_w("Type A · 4P")
        );
        assert!(
            next - 12.0 - end >= 32.0,
            "only {} between the texts and the next contact",
            next - 12.0 - end
        );
    }

    #[test]
    fn a_long_cable_name_stays_clear_of_the_breaker_texts_without_a_lone_count() {
        let mut doc = Document::new();
        let mut c = Circuit::new(10, doc.differentials[0].id);
        c.cable = "EXVB".into();
        c.section_x10 = 160;
        c.conductors = Some(5);
        c.fire_class = Some("B2ca".into());
        c.in_conduit = true;
        c.conduit = Some("rigid".into());
        c.rcd = Some(Rcd {
            sensitivity_ma: 30,
            kind: DifferentialType::A,
        });
        c.push_alone(Point::new(11, "socket"));
        doc.circuits.push(c);
        let scene = unifilaire(&doc, &labels::compute(&doc));
        let name = scene
            .texts
            .iter()
            .find(|t| t.vertical && t.text == "RIG - EXVB 5G16 B2ca")
            .unwrap();
        // Written upwards, centred on `y`: its top stays below the last text under the breaker (combined RCD at
        // +40), its foot above the first point.
        let (top, foot) = (
            name.y - text_w(&name.text) / 2.0,
            name.y + text_w(&name.text) / 2.0,
        );
        assert!(
            top >= Y_BREAKER + 52.0,
            "cable name reaches {top}, into the breaker texts"
        );
        assert!(
            foot <= Y_POINTS - 20.0,
            "cable name reaches {foot}, onto the first point"
        );
        assert_eq!(
            name.anchor, "middle",
            "a short name is centred too: no gap under the breaker"
        );
        // The number of conductors is in the name only, not repeated beside an oblique stroke (C12).
        assert!(
            !scene.texts.iter().any(|t| t.text == "5"),
            "a lone count is redundant with \"5G16\""
        );
    }

    #[test]
    fn breaking_capacities_are_framed_and_sensitivities_follow_the_chosen_unit() {
        let mut doc = Document::new();
        let mut c = Circuit::new(10, doc.differentials[1].id);
        c.breaking_ka_x10 = 45;
        c.rcd = Some(Rcd {
            sensitivity_ma: 30,
            kind: DifferentialType::A,
        });
        c.push_alone(Point::new(11, "socket"));
        doc.circuits.push(c);
        doc.supply.meter_breaking_ka_x10 = Some(100);
        let scene = unifilaire(&doc, &labels::compute(&doc));
        // "4500" beside "C20", "10000" under the operator's breaker, each in a frame of four thin lines.
        for t in ["4500", "10000"] {
            let at = scene
                .texts
                .iter()
                .find(|x| x.text == t)
                .unwrap_or_else(|| panic!("{t}"));
            let around = scene
                .lines
                .iter()
                .filter(|l| {
                    l.class == "frame"
                        && l.x1.min(l.x2) <= at.x
                        && l.x1.max(l.x2) >= at.x + text_w(t)
                        && l.y1 == l.y2
                        && (at.y - 12.0..=at.y + 4.0).contains(&l.y1)
                })
                .count();
            assert_eq!(around, 2, "{t} framed: a line above, a line below");
        }
        let rating = scene.texts.iter().find(|x| x.text == "C20").unwrap();
        let box_ = scene.texts.iter().find(|x| x.text == "4500").unwrap();
        assert!(
            box_.x > rating.x + text_w("C20") && box_.y == rating.y,
            "on the rating's line, after it"
        );
        assert!(
            scene.texts.iter().any(|t| t.text == "40A Δ0,3A")
                && scene.texts.iter().any(|t| t.text == "Δ0,03A type A")
        );
        // In milliamperes when the project says so.
        doc.meta.milliamps = true;
        let scene = unifilaire(&doc, &labels::compute(&doc));
        assert!(
            scene.texts.iter().any(|t| t.text == "40A Δ300mA")
                && scene.texts.iter().any(|t| t.text == "Δ30mA type A")
        );
        assert!(
            scene.legend.contains(&"differential_text_ma".to_string())
                && scene.legend.contains(&"breaking_capacity".to_string()),
            "defined in the legend"
        );
    }

    #[test]
    fn decimal_comma_without_trailing_zero() {
        assert_eq!(fr(2.5), "2,5");
        assert_eq!(fr(0.03), "0,03");
        assert_eq!(fr(4.0), "4");
    }

    #[test]
    fn a_new_document_shows_two_differentials_and_a_place_for_a_circuit() {
        let doc = Document::new();
        let scene = unifilaire(&doc, &labels::compute(&doc));
        // The general differential, alone in head, stands on the supply line (a `contact` symbol); the other one
        // hangs from its bus.
        assert_eq!(scene.contacts.len(), 1);
        assert_eq!(
            scene.symbols.iter().filter(|s| s.kind == "contact").count(),
            1
        );
        // "+" after the meter, at the end of each bus, and in the empty column.
        assert_eq!(scene.plus.len(), 4);
        assert!(scene.texts.iter().any(|t| t.text == "40A Δ0,3A"));
        assert!(scene.texts.iter().any(|t| t.text == "40A Δ0,03A"));
    }

    #[test]
    fn each_plus_shows_where_the_new_element_hangs() {
        let mut doc = Document::new();
        let child = doc.differentials[1].id;
        let mut circuit = Circuit::new(10, child);
        circuit.push_alone(Point::new(11, "socket"));
        doc.circuits.push(circuit);
        let scene = unifilaire(&doc, &labels::compute(&doc));
        assert!(scene
            .plus
            .iter()
            .all(|p| !p.preview.is_empty() && p.preview.iter().all(|l| l.class == "ghost")));
        assert!(
            scene
                .plus
                .iter()
                .flat_map(|p| &p.preview)
                .all(|l| l.x1.max(l.x2) <= scene.width),
            "inside the drawing"
        );
        // A point: the wire goes on from under the "+" to the next row, then towards the symbol.
        let c = scene.plus.iter().find(|p| p.target.t == "circuit").unwrap();
        let row = Y_POINTS + ROW_H;
        assert!(c
            .preview
            .iter()
            .any(|l| l.x1 == c.x && l.x2 == c.x && l.y1 >= c.y + c.r && l.y2 == row));
        assert!(c
            .preview
            .iter()
            .any(|l| l.y1 == row && l.y2 == row && l.x2 > c.x));
        // A circuit: a new wire right of the bus "+", clear of the next column, down to where a new circuit ends.
        let bus = scene
            .plus
            .iter()
            .find(|p| p.target.t == "differential" && p.target.id == child)
            .unwrap();
        let down = bus.preview.iter().find(|l| l.x1 == l.x2).unwrap();
        assert!(down.x1 > bus.x + bus.r && down.x1 < c.x + COL_W - 30.0);
        assert_eq!((down.y1, down.y2), (bus.y, Y_POINTS - 34.0));
    }

    #[test]
    fn a_wide_diagram_is_cut_between_differentials_with_cross_references() {
        let mut doc = Document::new();
        let (head, child) = (doc.differentials[0].id, doc.differentials[1].id);
        doc.differentials.push(Differential {
            id: 50,
            sensitivity_ma: 30,
            kind: DifferentialType::A,
            rating_a: 40,
            parent: Some(head),
            board: doc.main_board(),
            name: String::new(),
        });
        for i in 0..8 {
            doc.circuits.push(Circuit::new(100 + i, child));
            doc.circuits.push(Circuit::new(200 + i, 50));
        }
        let labels = labels::compute(&doc);
        assert_eq!(
            sheets(&doc),
            vec![Sheet { first: 0, last: 7 }, Sheet { first: 8, last: 15 }]
        );
        let pages = printed(&doc, &labels);
        assert_eq!(pages.len(), 2);
        assert!(pages.iter().all(|p| p.plus.is_empty()), "no \"+\" on paper");
        assert!(
            pages.iter().all(|p| p.inserts.is_empty()),
            "no insertion marks on paper"
        );
        // Sheet 1 says the head bus goes on; sheet 2 says where the supply and the bus come from.
        assert!(pages[0]
            .texts
            .iter()
            .any(|t| t.page_ref.as_ref().is_some_and(|r| r.to && r.page == 2)));
        assert!(pages[1].texts.iter().any(|t| t
            .page_ref
            .as_ref()
            .is_some_and(|r| !r.to && r.page == 1 && r.detail == "40A Δ0,3A")));
        assert!(pages[1].symbols.iter().all(|sym| sym.kind != "meter"));
        // While editing, the break is shown; on A3 everything fits on one sheet.
        assert_eq!(unifilaire(&doc, &labels).breaks.len(), 1);
        doc.meta.a3 = true;
        assert_eq!(sheets(&doc).len(), 1);
    }

    #[test]
    fn sockets_side_by_side_widen_their_column() {
        let mut doc = Document::new();
        let child = doc.differentials[1].id;
        let mut circuit = Circuit::new(10, child);
        circuit.push_alone(Point {
            quantity: 3,
            ..Point::new(11, "socket")
        });
        doc.circuits.push(circuit);
        let narrow = unifilaire(&doc, &labels::compute(&doc));
        doc.circuits[0].branches[0].items[0].side_by_side = true;
        let wide = unifilaire(&doc, &labels::compute(&doc));
        assert_eq!(
            narrow.symbols.iter().filter(|s| s.kind == "socket").count(),
            1
        );
        assert_eq!(
            wide.symbols.iter().filter(|s| s.kind == "socket").count(),
            3
        );
        assert_eq!(wide.width - narrow.width, 2.0 * SOCKET_PITCH);
        assert!(
            narrow.texts.iter().any(|t| t.text == "x3")
                && !wide.texts.iter().any(|t| t.text == "x3")
        );
    }

    #[test]
    fn an_empty_circuit_reaches_its_laying_marks_and_offers_its_first_point_below() {
        let mut doc = Document::new();
        let child = doc.differentials[1].id;
        doc.circuits.push(Circuit::new(10, child));
        let scene = unifilaire(&doc, &labels::compute(&doc));
        let lowest_wire = scene
            .lines
            .iter()
            .filter(|l| l.class == "wire" && l.x1 == l.x2)
            .map(|l| l.y2.max(l.y1))
            .fold(0.0, f32::max);
        let marks = scene
            .symbols
            .iter()
            .find(|s| s.kind.starts_with("laying_"))
            .unwrap();
        assert!(
            lowest_wire >= marks.y + 26.0,
            "the wire stops at {lowest_wire}, above its laying marks"
        );
        let plus = scene.plus.iter().find(|p| p.target.t == "circuit").unwrap();
        assert_eq!(
            plus.y, Y_POINTS,
            "the \"+\" stands where the first point will be drawn"
        );
    }

    #[test]
    fn points_can_be_inserted_between_each_pair_and_not_on_paper() {
        let mut doc = Document::new();
        let child = doc.differentials[1].id;
        let mut circuit = Circuit::new(10, child);
        for id in 11..14 {
            circuit.push_alone(Point::new(id, "socket"));
        }
        doc.circuits.push(circuit);
        let scene = unifilaire(&doc, &labels::compute(&doc));
        let at: Vec<(u32, bool)> = scene.inserts.iter().map(|i| (i.at, i.end)).collect();
        assert_eq!(at, [(0, false), (1, false), (2, false), (3, true)]);
        // Each mark sits on the wire: above the first row, halfway between two rows, and where the "+" stands.
        let rows: Vec<f32> = scene
            .hits
            .iter()
            .filter(|h| h.target.t == "point")
            .map(|h| h.y + 25.0)
            .collect();
        assert!(scene.inserts[0].y < rows[0]);
        assert_eq!(scene.inserts[1].y, (rows[0] + rows[1]) / 2.0);
        let plus = scene.plus.iter().find(|p| p.target.t == "circuit").unwrap();
        assert_eq!((scene.inserts[3].x, scene.inserts[3].y), (plus.x, plus.y));
    }

    #[test]
    fn circuits_can_be_inserted_on_each_bus_and_not_on_paper() {
        let mut doc = Document::new();
        let (head, child) = (doc.differentials[0].id, doc.differentials[1].id);
        doc.circuits.push(Circuit::new(10, head));
        doc.circuits.push(Circuit::new(20, child));
        doc.circuits.push(Circuit::new(21, child));
        let scene = unifilaire(&doc, &labels::compute(&doc));
        let of = |holder: Id| {
            scene
                .circuit_inserts
                .iter()
                .filter(|b| b.holder == holder)
                .map(|b| (b.at, b.end))
                .collect::<Vec<_>>()
        };
        assert_eq!(of(head), [(0, false), (1, true)]);
        assert_eq!(of(child), [(0, false), (1, false), (2, true)]);
        assert!(scene
            .circuit_inserts
            .iter()
            .all(|b| b.board == doc.main_board()));
        // Before a circuit: on its bus, left of its wire. After the head's own circuit: before the child differential.
        let wire = |id: Id| {
            scene
                .hits
                .iter()
                .find(|h| h.target == Target { t: "circuit", id })
                .unwrap()
                .x
                + 30.0
        };
        let bay = |holder: Id, at: u32| {
            scene
                .circuit_inserts
                .iter()
                .find(|b| b.holder == holder && b.at == at)
                .unwrap()
        };
        assert_eq!(
            (bay(child, 1).x, bay(child, 1).y),
            (wire(21) - BAY_X, Y_BUS_CHILD)
        );
        assert_eq!(
            (bay(head, 1).x, bay(head, 1).y),
            (wire(20) - BAY_X, Y_BUS_HEAD)
        );
        // The end of the child's bus is its "+".
        let plus = scene
            .plus
            .iter()
            .find(|p| {
                p.target
                    == Target {
                        t: "differential",
                        id: child,
                    }
            })
            .unwrap();
        assert_eq!((bay(child, 2).x, bay(child, 2).y), (plus.x, plus.y));
        assert!(printed(&doc, &labels::compute(&doc))
            .iter()
            .all(|p| p.circuit_inserts.is_empty()));
    }

    #[test]
    fn differentials_can_be_inserted_on_the_supply_line_and_on_a_head_bus_and_not_on_paper() {
        let mut doc = Document::new();
        let (head, child) = (doc.differentials[0].id, doc.differentials[1].id);
        doc.circuits.push(Circuit::new(10, head));
        doc.circuits.push(Circuit::new(20, child));
        let scene = unifilaire(&doc, &labels::compute(&doc));
        let of = |parent: Option<Id>| {
            scene
                .differential_inserts
                .iter()
                .filter(|m| m.parent == parent)
                .map(|m| (m.at, m.end))
                .collect::<Vec<_>>()
        };
        assert_eq!(of(None), [(0, false), (1, true)]);
        assert_eq!(of(Some(head)), [(0, false), (1, true)]);
        let at = |parent: Option<Id>, k: u32| {
            scene
                .differential_inserts
                .iter()
                .find(|m| m.parent == parent && m.at == k)
                .map(|m| (m.x, m.y))
                .unwrap()
        };
        let wire = |id: Id| {
            scene
                .hits
                .iter()
                .find(|h| h.target == Target { t: "circuit", id })
                .unwrap()
                .x
                + 30.0
        };
        // The only head stands on the supply line: the place before it is on the line, before its contact.
        let contact = scene.symbols.iter().find(|s| s.kind == "contact").unwrap();
        assert_eq!(
            at(None, 0),
            (contact.x + 5.0 - 12.0, Y_SUPPLY),
            "before the head, on the supply line"
        );
        assert_eq!(
            at(Some(head), 0),
            (wire(20) - BAY_X, Y_BUS_HEAD),
            "before the child, on the head's bus"
        );
        // The last places are the "+" of the supply line and of the head's bus.
        let plus = |t: Target| {
            scene
                .plus
                .iter()
                .find(|p| p.target == t)
                .map(|p| (p.x, p.y))
                .unwrap()
        };
        assert_eq!(at(None, 1), plus(Target { t: "meter", id: 0 }));
        assert_eq!(
            at(Some(head), 1),
            plus(Target {
                t: "differential",
                id: head
            })
        );
        assert!(printed(&doc, &labels::compute(&doc))
            .iter()
            .all(|p| p.differential_inserts.is_empty()));
    }

    #[test]
    fn a_switch_before_its_light_widens_its_column_so_the_next_circuit_stays_clear() {
        let mut doc = Document::new();
        let child = doc.differentials[1].id;
        let mut circuit = Circuit::new(10, child);
        circuit.push_alone(Point::new(11, "light"));
        doc.circuits.push(circuit);
        doc.circuits.push(Circuit::new(20, child));
        let plain = unifilaire(&doc, &labels::compute(&doc));
        doc.circuits[0].branches[0]
            .items
            .insert(0, Point::new(12, "control_switch"));
        let switched = unifilaire(&doc, &labels::compute(&doc));
        assert_eq!(switched.width - plain.width, CONTROL_W + ITEM_GAP);
        // The switch comes first on the branch, its contact on the wire; the light after it.
        let switch = switched
            .symbols
            .iter()
            .find(|s| s.kind == "control_switch")
            .unwrap();
        let light = switched.symbols.iter().find(|s| s.kind == "light").unwrap();
        assert!(switch.x < light.x);
        let y_branch = switched
            .hits
            .iter()
            .find(|h| h.target == Target { t: "point", id: 11 })
            .unwrap()
            .y
            + 25.0;
        assert_eq!(switch.y + 28.0 * CONTROL_SCALE, y_branch);
        // The light ends before the next circuit's wire, with room for its row numbers.
        let next = switched
            .hits
            .iter()
            .find(|h| h.target.t == "circuit" && h.target.id == 20)
            .unwrap()
            .x
            + 30.0;
        assert!(
            light.x + 34.0 + 24.0 <= next,
            "light at {} too close to the next wire at {next}",
            light.x
        );
    }

    #[test]
    fn a_branch_draws_its_elements_one_after_the_other_with_places_between_them() {
        let mut doc = Document::new();
        let child = doc.differentials[1].id;
        let mut c = Circuit::new(10, child);
        c.branches.push(Branch::new(
            30,
            vec![
                Point::new(11, "control_switch"),
                Point::new(12, "light"),
                Point::new(13, "light"),
            ],
        ));
        c.push_alone(Point::new(14, "socket"));
        doc.circuits.push(c);
        let scene = unifilaire(&doc, &labels::compute(&doc));
        let hit = |id: Id| {
            scene
                .hits
                .iter()
                .find(|h| h.target == Target { t: "point", id })
                .unwrap()
                .clone()
        };
        let (s, a, b, p) = (hit(11), hit(12), hit(13), hit(14));
        assert!(
            s.x + s.w <= a.x + 4.0 && a.x + a.w <= b.x + 4.0,
            "in the order they are wired"
        );
        assert_eq!(
            (s.y, a.y, b.y, p.y - s.y),
            (s.y, s.y, s.y, ROW_H),
            "one line per branch"
        );
        // The number of each branch, left of the circuit's wire: one per branch, the switch carries it.
        assert!(scene
            .texts
            .iter()
            .any(|t| t.text == "1" && t.anchor == "end"));
        assert!(scene.texts.iter().any(|t| t.text == "2"));
        assert!(!scene.texts.iter().any(|t| t.text.contains(", ")));
        assert!(scene.texts.iter().any(|t| t.text == "A1"));
        // A "+" at the end of each branch, places between its elements, one per branch on the circuit's wire.
        assert_eq!(
            scene.plus.iter().filter(|p| p.target.t == "branch").count(),
            2
        );
        assert_eq!(
            scene
                .item_inserts
                .iter()
                .filter(|i| i.branch == 30)
                .map(|i| i.at)
                .collect::<Vec<_>>(),
            [0, 1, 2, 3]
        );
        assert_eq!(
            scene.inserts.iter().map(|i| i.at).collect::<Vec<_>>(),
            [0, 1, 2]
        );
        assert!(scene.hits.iter().any(|h| h.target
            == Target {
                t: "branch",
                id: 30
            }));
        // Nothing of it on paper.
        let page = &printed(&doc, &labels::compute(&doc))[0];
        assert!(page.plus.is_empty() && page.item_inserts.is_empty());
    }

    #[test]
    fn lights_in_a_row_are_joined_by_one_wire_and_a_chain_of_switches_is_spaced() {
        let mut doc = Document::new();
        let child = doc.differentials[1].id;
        let mut c = Circuit::new(10, child);
        let mut two_way = Point::new(11, "control_two_way");
        two_way.intermediates = 1;
        c.branches.push(Branch::new(
            30,
            vec![two_way, Point::new(12, "light"), Point::new(13, "spot")],
        ));
        doc.circuits.push(c);
        let scene = unifilaire(&doc, &labels::compute(&doc));
        let lamp = |id: Id| {
            scene
                .hits
                .iter()
                .find(|h| h.target == Target { t: "point", id })
                .unwrap()
                .clone()
        };
        let (a, b) = (lamp(12), lamp(13));
        // Hits start 2 left of the symbol: the centre of a cross is 17 right of the symbol's edge.
        let (ca, cb) = (a.x + 2.0 + 20.0 * SYM_SCALE, b.x + 2.0 + 20.0 * SYM_SCALE);
        let y = a.y + 25.0;
        assert!(
            scene.lines.iter().any(|l| l.y1 == y
                && l.y2 == y
                && l.x1.min(l.x2) <= ca + 0.01
                && l.x1.max(l.x2) >= cb - 0.01),
            "one wire from the centre of the first cross to the centre of the next"
        );
        // E7, E9, E7: spaced, not touching.
        let xs: Vec<f32> = scene
            .symbols
            .iter()
            .filter(|s| s.kind.starts_with("control_"))
            .map(|s| s.x)
            .collect();
        assert_eq!(xs.len(), 3);
        assert!(xs
            .windows(2)
            .all(|w| w[1] - w[0] >= CONTROL_W + CONTROL_SPACING - 0.01));
    }

    #[test]
    fn ten_push_buttons_widen_their_column_and_stay_clear_of_the_next_one() {
        let mut doc = Document::new();
        let child = doc.differentials[1].id;
        let mut c = Circuit::new(10, child);
        let mut b = Branch::new(30, vec![Point::new(11, "light")]);
        (b.device, b.buttons) = (Some("teleswitch".into()), MAX_BUTTONS);
        c.branches.push(b);
        doc.circuits.push(c);
        doc.circuits.push(Circuit::new(20, child));
        let scene = unifilaire(&doc, &labels::compute(&doc));
        let next = scene
            .hits
            .iter()
            .find(|h| {
                h.target
                    == Target {
                        t: "circuit",
                        id: 20,
                    }
            })
            .unwrap()
            .x
            + 30.0;
        let last = scene
            .symbols
            .iter()
            .filter(|s| s.kind == "control_pushbutton")
            .map(|s| s.x + 40.0 * s.scale)
            .fold(0.0, f32::max);
        assert_eq!(
            scene
                .symbols
                .iter()
                .filter(|s| s.kind == "control_pushbutton")
                .count(),
            10
        );
        assert!(
            last + 20.0 <= next,
            "last button ends at {last}, the next wire is at {next}"
        );
        // Two buttons widen nothing: the column of a lone light.
        doc.circuits[0].branches[0].buttons = 2;
        let two = col_width(&doc, &Col::Circuit(&doc.circuits[0]));
        doc.circuits[0].branches[0].device = None;
        doc.circuits[0].branches[0].buttons = 0;
        assert_eq!(
            two,
            col_width(&doc, &Col::Circuit(&doc.circuits[0])) + DEVICE_W
        );
    }

    #[test]
    fn a_board_device_is_chosen_apart_from_its_branch() {
        let mut doc = Document::new();
        let child = doc.differentials[1].id;
        let mut c = Circuit::new(10, child);
        let mut b = Branch::new(30, vec![Point::new(11, "light")]);
        (b.device, b.buttons) = (Some("time_switch".into()), 0);
        c.branches.push(b);
        c.branches
            .push(Branch::new(31, vec![Point::new(12, "light")]));
        doc.circuits.push(c);
        let scene = unifilaire(&doc, &labels::compute(&doc));
        let at = |t: &str, id| {
            scene
                .hits
                .iter()
                .position(|h| h.target.t == t && h.target.id == id)
        };
        let (branch, device) = (at("branch", 30).unwrap(), at("device", 30).unwrap());
        // Over the branch's stretch and after it: the topmost hit, so a click on the device picks the device.
        assert!(device > branch);
        let (d, s) = (&scene.hits[device], &scene.hits[branch]);
        assert!(d.x >= s.x && d.x + d.w <= s.x + s.w && d.y >= s.y && d.y + d.h <= s.y + s.h);
        // A branch without a device has none.
        assert_eq!(at("device", 31), None);
    }

    #[test]
    fn the_push_buttons_of_a_timer_stay_clear_of_the_note_of_the_branch_above() {
        let mut doc = Document::new();
        let child = doc.differentials[1].id;
        let mut c = Circuit::new(10, child);
        c.branches.push(Branch::new(
            30,
            vec![
                Point::new(11, "control_switch"),
                Point {
                    note: "appliques LED hall".into(),
                    ..Point::new(12, "wall_light")
                },
            ],
        ));
        let mut timer = Branch::new(31, vec![Point::new(13, "light")]);
        (timer.device, timer.buttons) = (Some("timer".into()), 1);
        c.branches.push(timer);
        doc.circuits.push(c);
        let scene = unifilaire(&doc, &labels::compute(&doc));
        let note = scene
            .texts
            .iter()
            .find(|t| t.text == "appliques LED hall")
            .unwrap()
            .y;
        let button = scene
            .symbols
            .iter()
            .find(|s| s.kind == "control_pushbutton")
            .unwrap();
        assert!(
            button.y >= note + 2.0,
            "button top {} under the note at {note}",
            button.y
        );
        // Without a note above, the branches keep their usual spacing.
        doc.circuits[0].branches[0].items[1].note.clear();
        assert_eq!(circuit_rows(&doc.circuits[0]), 2);
    }

    #[test]
    fn a_transformer_writes_its_values_and_a_note_goes_under_its_element_without_overlapping_the_next_one(
    ) {
        let mut doc = Document::new();
        let child = doc.differentials[1].id;
        let mut c = Circuit::new(10, child);
        let tr = Point {
            note: "alimentation du ruban de la cuisine".into(),
            ..Point::new(11, "transformer")
        };
        c.branches.push(Branch::new(
            30,
            vec![
                tr,
                Point {
                    note: "ruban".into(),
                    ..Point::new(12, "led_strip")
                },
                Point::new(13, "bell"),
            ],
        ));
        c.push_alone(Point {
            note: "<b>lave-linge</b>".into(),
            ..Point::new(14, "socket")
        });
        doc.circuits.push(c);
        let l = labels::compute(&doc);
        let scene = unifilaire(&doc, &l);
        let text = |t: &str| {
            scene
                .texts
                .iter()
                .find(|x| x.text == t)
                .unwrap_or_else(|| panic!("no text {t}"))
        };
        // The values under the symbol, the note under them, both from the left edge of the element.
        let hit = |id: Id| {
            scene
                .hits
                .iter()
                .find(|h| h.target == Target { t: "point", id })
                .unwrap()
                .clone()
        };
        let (values, note) = (
            text("230/12 V · 60 W"),
            text("alimentation du ruban de la cuisine"),
        );
        assert_eq!((values.anchor, note.anchor), ("start", "start"));
        assert_eq!((values.x, note.x), (hit(11).x + 2.0, hit(11).x + 2.0));
        assert!(values.y < note.y && note.y - values.y >= 10.0, "two lines");
        let y = hit(11).y + 25.0;
        assert_eq!((values.y, note.y), (y + UNDER_VALUES, y + UNDER_NOTE));
        // The H1 symbol, one for the transformer, where it stands.
        assert_eq!(
            scene
                .symbols
                .iter()
                .filter(|s| s.kind == "transformer")
                .count(),
            1
        );
        // A note wider than its symbol: the symbol stands in the middle of the note, the cell's whole width.
        let g = &branch_geo(&doc.circuits[0].branches[0]).0[0];
        let sym = scene
            .symbols
            .iter()
            .find(|s| s.kind == "transformer")
            .unwrap();
        let mid = note.x + text_w(&note.text) / 2.0;
        assert!(
            g.reach > g.w && (sym.x + g.w / 2.0 - mid).abs() < 0.01,
            "{} vs {mid}",
            sym.x + g.w / 2.0
        );
        // A note shorter than its symbol moves nothing: the symbol starts at the left edge of its cell.
        let short = branch_geo(&Branch::new(
            31,
            vec![Point {
                note: "a".into(),
                ..Point::new(15, "light")
            }],
        ))
        .0;
        assert_eq!(short[0].dx, 0.0);
        // The next element starts after the end of the note: two notes never overlap, nor the note a symbol.
        let note_end = note.x + text_w(&note.text);
        assert!(
            hit(12).x >= note_end,
            "the strip starts at {} before the note ends at {note_end}",
            hit(12).x
        );
        let strip = text("ruban");
        assert!(strip.x >= note_end);
        assert!(hit(13).x >= strip.x + text_w("ruban"));
        // The column holds its widest branch: it ends after the last element and what is written under it.
        let col = col_width(&doc, &Col::Circuit(&doc.circuits[0]));
        assert!(
            col >= BRANCH_START + 34.0 + 5.0 && col > COL_W + note_end - hit(11).x - 60.0,
            "{col}"
        );
        // Markup is text: written as typed. The same notes on paper.
        assert!(scene.texts.iter().any(|t| t.text == "<b>lave-linge</b>"));
        let page = &printed(&doc, &l)[0];
        assert!(
            page.texts.iter().any(|t| t.text == "230/12 V · 60 W")
                && page.texts.iter().any(|t| t.text == "ruban")
        );
        // Without a note, nothing more than before: a lone light is as wide as ever.
        let mut bare = doc.clone();
        bare.circuits[0].branches[0]
            .items
            .iter_mut()
            .for_each(|p| p.note.clear());
        bare.circuits[0].branches[0].items[0] = Point::new(11, "light");
        assert!(
            col_width(&bare, &Col::Circuit(&bare.circuits[0]))
                < col_width(&doc, &Col::Circuit(&doc.circuits[0]))
        );
    }

    #[test]
    fn the_hit_of_an_element_covers_its_note_and_never_overlaps_the_next_branch() {
        let mut doc = Document::new();
        let child = doc.differentials[1].id;
        let mut c = Circuit::new(10, child);
        let mut first = Point::new(11, "socket");
        first.note = String::from("lave-linge");
        c.push_alone(first);
        c.push_alone(Point::new(12, "socket"));
        doc.circuits.push(c);
        let scene = unifilaire(&doc, &labels::compute(&doc));
        let hit = |id: Id| {
            scene
                .hits
                .iter()
                .find(|h| h.target == Target { t: "point", id })
                .unwrap()
                .clone()
        };
        let (a, b) = (hit(11), hit(12));
        let note = scene.texts.iter().find(|t| t.text == "lave-linge").unwrap();
        assert!(
            a.y <= note.y - 11.0 && a.y + a.h >= note.y + 2.0,
            "the note is inside its element's hit"
        );
        assert!(
            a.y + a.h <= b.y + 0.01,
            "the next element's hit starts below it: {} vs {}",
            a.y + a.h,
            b.y
        );
    }

    #[test]
    fn forty_characters_of_note_widen_a_column_by_about_two_hundred_and_fifty_units_at_most() {
        let mut doc = Document::new();
        let child = doc.differentials[1].id;
        let mut c = Circuit::new(10, child);
        c.push_alone(Point::new(11, "light"));
        doc.circuits.push(c);
        let plain = col_width(&doc, &Col::Circuit(&doc.circuits[0]));
        doc.circuits[0].branches[0].items[0].note = "W".repeat(MAX_NOTE_CHARS);
        let wide = col_width(&doc, &Col::Circuit(&doc.circuits[0]));
        // Capital Ws are the widest letters: a longer note in the same face does not exist.
        assert!(
            wide > plain && wide - plain <= 40.0 * 11.5 * 1.1 * 0.944 + 1.0,
            "{} wider",
            wide - plain
        );
    }

    #[test]
    fn the_longest_branch_still_fits_a_sheet() {
        let mut doc = Document::new();
        let child = doc.differentials[1].id;
        let mut c = Circuit::new(10, child);
        // A two-way chain with four intermediates, then lights side by side: far more than a real branch.
        let items: Vec<Point> = (0..MAX_ITEMS as Id)
            .map(|i| Point {
                quantity: 2,
                side_by_side: true,
                ..Point::new(11 + i, "light")
            })
            .collect();
        let mut b = Branch::new(30, items);
        b.items[0] = Point {
            intermediates: 4,
            ..Point::new(11, "control_two_way")
        };
        b.segment = Some(Segment {
            cable: "XVB".into(),
            section_x10: 25,
            laying: "embedded".into(),
            in_conduit: false,
            length_m: None,
        });
        b.device = Some("contactor".into());
        c.branches.push(b);
        doc.circuits.push(c);
        let w = col_width(&doc, &Col::Circuit(&doc.circuits[0]));
        assert!(
            w <= PAGE_W / MIN_SCALE - supply_geo(&doc).lead - 40.0,
            "a column of {w} could not be printed"
        );
    }

    /// Where an earth symbol takes its wire (top of its stem).
    fn earth_point(scene: &Scene) -> (f32, f32) {
        let e = scene
            .symbols
            .iter()
            .find(|s| s.kind == "earth")
            .expect("an earth");
        (e.x + 20.0, e.y + 4.0)
    }

    fn has_wire(scene: &Scene, x1: f32, y1: f32, x2: f32, y2: f32) -> bool {
        let close = |a: f32, b: f32| (a - b).abs() < 0.01;
        scene.lines.iter().any(|l| {
            (close(l.x1, x1) && close(l.y1, y1) && close(l.x2, x2) && close(l.y2, y2))
                || (close(l.x1, x2) && close(l.y1, y2) && close(l.x2, x1) && close(l.y2, y1))
        })
    }

    #[test]
    fn the_only_head_differential_stands_on_the_supply_line_in_line_with_the_meter() {
        let mut doc = Document::new();
        let head = doc.differentials[0].id;
        doc.circuits.push(Circuit::new(10, head));
        let labels = labels::compute(&doc);
        for scene in [unifilaire(&doc, &labels), printed(&doc, &labels).remove(0)] {
            let meter = scene.symbols.iter().find(|s| s.kind == "meter").unwrap();
            let contact = scene
                .symbols
                .iter()
                .find(|s| s.kind == "contact")
                .expect("the head on the supply line");
            assert_eq!(
                contact.y,
                Y_SUPPLY - 20.0,
                "on the line, in line with the meter"
            );
            assert_eq!(meter.y, contact.y);
            let cable = scene
                .texts
                .iter()
                .find(|t| t.text == supply_text(&doc))
                .unwrap();
            assert!(
                contact.x + 5.0 > cable.x + text_w(&cable.text),
                "after the cable text"
            );
            // The line stops at the contact, goes on after it, then down to the head's bus.
            let (cx, x) = (
                contact.x + 5.0,
                scene
                    .hits
                    .iter()
                    .find(|h| {
                        h.target
                            == Target {
                                t: "circuit",
                                id: 10,
                            }
                    })
                    .unwrap()
                    .x
                    + 30.0,
            );
            assert!(
                has_wire(&scene, 49.0, Y_SUPPLY, cx, Y_SUPPLY)
                    || scene
                        .lines
                        .iter()
                        .any(|l| l.y1 == Y_SUPPLY && l.y2 == Y_SUPPLY && l.x2 == cx)
            );
            assert!(has_wire(&scene, cx + 30.0, Y_SUPPLY, x, Y_SUPPLY));
            assert!(has_wire(&scene, x, Y_SUPPLY, x, Y_BUS_HEAD));
            // Its texts under the contact, nowhere else.
            assert!(scene
                .texts
                .iter()
                .any(|t| t.text == "40A Δ0,3A" && t.x == cx && t.y > Y_SUPPLY && t.y < Y_BUS_HEAD));
            assert!(
                scene.contacts.iter().all(|c| c.y != Y_SUPPLY + 8.0),
                "no contact hanging from the supply line"
            );
            assert!(scene.hits.iter().any(|h| h.target
                == Target {
                    t: "differential",
                    id: head
                }
                && h.x <= cx
                && h.y <= Y_SUPPLY));
        }
    }

    #[test]
    fn several_heads_still_hang_from_the_supply_line() {
        let mut doc = Document::new();
        crate::command::apply(
            &mut doc,
            &crate::command::Command::AddDifferential {
                parent: None,
                board: None,
            },
        )
        .unwrap();
        let scene = unifilaire(&doc, &labels::compute(&doc));
        assert!(scene.symbols.iter().all(|s| s.kind != "contact"));
        assert_eq!(
            scene
                .contacts
                .iter()
                .filter(|c| c.y == Y_SUPPLY + 8.0)
                .count(),
            2
        );
    }

    #[test]
    fn only_the_added_symbols_outside_the_table_go_to_the_legend() {
        let mut doc = Document::new();
        let child = doc.differentials[1].id;
        let mut c = crate::model::Circuit::new(10, child);
        for (i, kind) in [
            "floodlight",
            "led_strip",
            "bell",
            "smoke_detector",
            "battery",
            "freezer",
        ]
        .iter()
        .enumerate()
        {
            c.push_alone(crate::model::Point::new(11 + i as u32, kind));
        }
        doc.circuits.push(c);
        let scene = unifilaire(&doc, &labels::compute(&doc));
        for kind in ["led_strip", "smoke_detector", "battery"] {
            assert!(scene.legend.contains(&kind.to_string()), "{kind}");
        }
        for kind in ["floodlight", "bell", "freezer"] {
            assert!(
                !scene.legend.contains(&kind.to_string()),
                "{kind} is in table 2.23"
            );
        }
    }

    #[test]
    fn the_earth_is_linked_through_its_earthing_switch() {
        // One head: the earth hangs from the main bus, run on to the left of the first circuit.
        let mut doc = Document::new();
        let scene = unifilaire(&doc, &labels::compute(&doc));
        let (xe, ye) = earth_point(&scene);
        let switch = scene
            .symbols
            .iter()
            .find(|s| s.kind == "earth_switch")
            .expect("the earthing switch (B6)");
        let (sx, top, bottom) = (
            switch.x + 20.0 * switch.scale,
            switch.y,
            switch.y + 40.0 * switch.scale,
        );
        assert_eq!(sx, xe);
        assert!(has_wire(&scene, xe, bottom, xe, ye), "switch to earth");
        assert!(has_wire(&scene, xe, Y_BUS_HEAD, xe, top), "bus to switch");
        assert!(
            scene.lines.iter().any(|l| l.class == "bus"
                && l.y1 == Y_BUS_HEAD
                && l.x1.min(l.x2) <= xe
                && l.x1.max(l.x2) > xe),
            "the bus reaches the earth wire"
        );
        assert!(
            !scene.legend.contains(&String::from("earth_switch")),
            "B6 is in table 2.23"
        );
        // Several heads: from the supply line.
        crate::command::apply(
            &mut doc,
            &crate::command::Command::AddDifferential {
                parent: None,
                board: None,
            },
        )
        .unwrap();
        let scene = unifilaire(&doc, &labels::compute(&doc));
        let (xe, _) = earth_point(&scene);
        let switch = scene
            .symbols
            .iter()
            .find(|s| s.kind == "earth_switch")
            .unwrap();
        assert!(has_wire(&scene, xe, Y_SUPPLY, xe, switch.y));
        assert!(
            scene.lines.iter().any(|l| l.y1 == Y_SUPPLY
                && l.y2 == Y_SUPPLY
                && l.x1.min(l.x2) < xe
                && l.x1.max(l.x2) > xe),
            "on the supply line"
        );
    }

    #[test]
    fn the_surge_arrester_joins_the_earth_wire() {
        for heads in [1, 2] {
            let mut doc = Document::new();
            doc.surge = true;
            if heads == 2 {
                crate::command::apply(
                    &mut doc,
                    &crate::command::Command::AddDifferential {
                        parent: None,
                        board: None,
                    },
                )
                .unwrap();
            }
            let scene = unifilaire(&doc, &labels::compute(&doc));
            let (xe, _) = earth_point(&scene);
            let hit = scene.hits.iter().find(|h| h.target.t == "surge").unwrap();
            let xa = hit.x + 16.0;
            assert!(
                scene
                    .lines
                    .iter()
                    .any(|l| l.y1 == l.y2 && l.x1 == xa && l.x2 == xe),
                "{heads} head(s): across to the earth wire"
            );
            // Clear of the texts of the general differential, and of the cable text.
            let cable = scene
                .texts
                .iter()
                .find(|t| t.text == supply_text(&doc))
                .unwrap();
            assert!(xa - 6.0 > cable.x + text_w(&cable.text));
            if let Some(c) = scene.symbols.iter().find(|s| s.kind == "contact") {
                assert!(c.x + 5.0 >= xa + 12.0);
            }
        }
    }

    #[test]
    fn the_supply_cable_shows_its_laying_marks_with_its_text_on_the_other_side() {
        let mut doc = Document::new();
        doc.supply.laying = String::from("buried");
        let scene = unifilaire(&doc, &labels::compute(&doc));
        let marks = scene
            .symbols
            .iter()
            .find(|s| s.kind == "laying_buried")
            .expect("C2 on the supply cable");
        assert_eq!((marks.y, marks.vertical), (Y_SUPPLY - 26.0, false));
        let cable = scene
            .texts
            .iter()
            .find(|t| t.text == supply_text(&doc))
            .unwrap();
        assert!(cable.y > Y_SUPPLY, "marks over the line, text under it");
        // Marks under the line: the text goes over it.
        doc.supply.laying = String::from("surface");
        let scene = unifilaire(&doc, &labels::compute(&doc));
        assert!(
            scene
                .texts
                .iter()
                .find(|t| t.text == supply_text(&doc))
                .unwrap()
                .y
                < Y_SUPPLY
        );
    }

    /// The whole supply of a single-phase dwelling, as on a real dossier: "EXVB 4X10" buried from the street, the
    /// operator's breaker 10000 / 2P-40A and the meter in a dashed frame, then "XVB 4X10 Cca".
    fn full_supply() -> Document {
        let mut doc = Document::new();
        doc.network = Network::Mono230;
        doc.supply = Supply {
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
        doc
    }

    #[test]
    fn nothing_stated_of_the_operator_leaves_the_meter_alone() {
        let mut doc = Document::new();
        doc.supply.meter_a = Some(40);
        let scene = unifilaire(&doc, &labels::compute(&doc));
        let meter = scene.symbols.iter().find(|s| s.kind == "meter").unwrap();
        assert_eq!(meter.x, METER_X);
        assert!(scene.texts.iter().any(|t| t.text == "In=40A"));
        assert_eq!(
            scene.symbols.iter().filter(|s| s.kind == "contact").count(),
            1,
            "the general differential only"
        );
        assert!(!scene.legend.contains(&String::from("operator")));
        assert_eq!(supply_geo(&doc).lead, supply_geo(&Document::new()).lead);
        // The supply cable follows the network unless its conductors are set.
        doc.network = Network::Mono230;
        assert_eq!(supply_text(&doc), "XVB 2X10");
    }

    #[test]
    fn the_whole_supply_is_drawn_left_to_right_with_the_operators_part_framed() {
        let doc = full_supply();
        let scene = unifilaire(&doc, &labels::compute(&doc));
        let text = |t: &str| {
            scene
                .texts
                .iter()
                .find(|x| x.text == t)
                .unwrap_or_else(|| panic!("{t}"))
        };
        let (street, capacity, poles, cable) = (
            text("EXVB 4X10"),
            text("10000"),
            text("2P-40A"),
            text("XVB 4X10 Cca"),
        );
        assert!(
            scene.texts.iter().all(|t| t.text != "In=40A"),
            "the rating goes with the breaker"
        );
        let meter = scene.symbols.iter().find(|s| s.kind == "meter").unwrap();
        let mut contacts: Vec<&Symbol> = scene
            .symbols
            .iter()
            .filter(|s| s.kind == "contact")
            .collect();
        contacts.sort_by(|a, b| a.x.total_cmp(&b.x));
        let (breaker, head) = (contacts[0], contacts[1]);
        // Street cable, breaker, meter, supply cable, general differential.
        assert!(street.x + text_w(&street.text) < breaker.x + 5.0);
        assert!(
            breaker.x + 35.0 <= meter.x + 7.0
                && poles.x + text_w(&poles.text) < meter.x + 7.0
                && capacity.y < poles.y
        );
        assert!(meter.x + 33.0 < cable.x && cable.x + text_w(&cable.text) < head.x);
        assert!(
            scene
                .symbols
                .iter()
                .any(|s| s.kind == "laying_buried" && s.x < breaker.x),
            "the street cable's laying marks"
        );
        // No dashed frame around the operator's part (removed on 22 November 2026), and so nothing in the legend.
        assert!(
            !scene
                .lines
                .iter()
                .any(|l| l.y1 == Y_SUPPLY - 22.0 && l.y2 == Y_SUPPLY - 22.0),
            "no frame"
        );
        assert!(!scene.legend.contains(&String::from("operator")));
        // The network, under the meter, clear of the breaker's texts and before the supply cable, whatever the network.
        for network in [Network::Mono230, Network::Tri400N] {
            let doc = Document {
                network,
                ..full_supply()
            };
            let scene = unifilaire(&doc, &labels::compute(&doc));
            let text = |t: &str| {
                scene
                    .texts
                    .iter()
                    .find(|x| x.text == t)
                    .unwrap_or_else(|| panic!("{t}"))
                    .clone()
            };
            let net = text(network.text());
            let poles = text(&format!("{}P-40A", network.poles()));
            let half = text_w(&net.text) / 2.0;
            let cable = text(&supply_text(&doc));
            assert!(
                net.x - half > poles.x + text_w(&poles.text) && net.x + half < cable.x,
                "{network:?}"
            );
        }
        // The line is unbroken from the street to the breaker, and from the breaker to the meter.
        assert!(scene
            .lines
            .iter()
            .any(|l| l.y1 == Y_SUPPLY && l.y2 == Y_SUPPLY && l.x2 == breaker.x + 5.0));
        assert!(scene
            .lines
            .iter()
            .any(|l| l.y1 == Y_SUPPLY && l.x1 == breaker.x + 35.0 && l.x2 == meter.x + 7.0));
        // The earth's resistance under it, at the tenth.
        let (xe, _) = earth_point(&scene);
        let r = text("R = 30,4 Ω");
        assert!(r.anchor == "end" && r.x < xe);
        // The meter's target covers the whole of it.
        let hit = scene.hits.iter().find(|h| h.target.t == "meter").unwrap();
        assert!(hit.x <= street.x && hit.x + hit.w >= meter.x + 33.0);
    }

    #[test]
    fn a_street_cable_alone_or_a_breaking_capacity_alone_draws_the_operators_part() {
        let mut doc = Document::new();
        doc.supply.street = Some(StreetCable {
            cable: "EXVB".into(),
            section_x10: 160,
            conductors: None,
            laying: "buried".into(),
            in_conduit: false,
        });
        let scene = unifilaire(&doc, &labels::compute(&doc));
        assert!(
            scene.texts.iter().any(|t| t.text == "EXVB 4X16")
                && scene.texts.iter().any(|t| t.text == "4P")
        );
        let mut doc = Document::new();
        doc.supply.meter_breaking_ka_x10 = Some(60);
        let scene = unifilaire(&doc, &labels::compute(&doc));
        assert!(
            scene.texts.iter().any(|t| t.text == "6000")
                && scene.texts.iter().any(|t| t.text == "4P")
        );
        assert!(
            !scene.legend.contains(&String::from("operator")),
            "no frame, nothing to explain"
        );
        // The page width the diagram may take shrinks by the room the operator's part takes.
        assert!(supply_geo(&doc).lead > supply_geo(&Document::new()).lead);
    }

    #[test]
    fn the_operators_part_is_drawn_whatever_the_heads_and_on_the_printed_sheet() {
        let mut doc = full_supply();
        crate::command::apply(
            &mut doc,
            &crate::command::Command::AddDifferential {
                parent: None,
                board: None,
            },
        )
        .unwrap();
        doc.surge = true;
        let l = labels::compute(&doc);
        for scene in [unifilaire(&doc, &l), printed(&doc, &l).remove(0)] {
            let meter = scene.symbols.iter().find(|s| s.kind == "meter").unwrap();
            let cable = scene
                .texts
                .iter()
                .find(|t| t.text == supply_text(&doc))
                .unwrap();
            assert!(meter.x + 33.0 < cable.x);
            assert!(scene.texts.iter().any(|t| t.text == "R = 30,4 Ω"));
            let hit = scene.hits.iter().find(|h| h.target.t == "surge");
            if let Some(h) = hit {
                assert!(h.x > cable.x + text_w(&cable.text) - 16.0);
            }
        }
    }

    #[test]
    fn the_earth_and_its_switch_are_clickable_without_overlapping_neighbours() {
        let overlaps = |a: &Hit, b: &Hit| {
            a.x < b.x + b.w && a.x + a.w > b.x && a.y < b.y + b.h && a.y + a.h > b.y
        };
        for heads in [1, 2] {
            for surge in [false, true] {
                for ohm in [None, Some(304)] {
                    let mut doc = full_supply();
                    let child = doc.differentials[1].id;
                    doc.circuits.push(Circuit::new(100, child));
                    if heads == 2 {
                        crate::command::apply(
                            &mut doc,
                            &crate::command::Command::AddDifferential {
                                parent: None,
                                board: None,
                            },
                        )
                        .unwrap();
                    }
                    doc.surge = surge;
                    doc.supply.earth_ohm_x10 = ohm;
                    let scene = unifilaire(&doc, &labels::compute(&doc));
                    let hit = scene
                        .hits
                        .iter()
                        .find(|h| h.target == Target { t: "earth", id: 0 })
                        .expect("earth hit");
                    let sw = scene
                        .symbols
                        .iter()
                        .find(|s| s.kind == "earth_switch")
                        .unwrap();
                    let (xe, ye) = earth_point(&scene);
                    // Covers the earthing switch (B6) and the earth symbol.
                    assert!(
                        hit.x <= xe - 12.0 && hit.x + hit.w >= xe + 12.0,
                        "heads={heads} surge={surge} ohm={ohm:?}"
                    );
                    assert!(
                        hit.y <= sw.y && hit.y + hit.h >= ye + 26.0,
                        "heads={heads} surge={surge} ohm={ohm:?}"
                    );
                    // With an inline head, the resistance text sits inside the hit too.
                    if heads == 1 && ohm.is_some() {
                        let r = scene.texts.iter().find(|t| t.text == "R = 30,4 Ω").unwrap();
                        assert!(hit.x <= r.x - text_w(&r.text));
                    }
                    // Never overlaps the meter, surge arrester, differentials or circuits.
                    for other in scene.hits.iter().filter(|h| h.target.t != "earth") {
                        assert!(
                            !overlaps(hit, other),
                            "earth hit {hit:?} overlaps {:?} (heads={heads}, surge={surge}, ohm={ohm:?})",
                            other
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn a_waterproof_light_keeps_its_quantity_clear_of_the_h_and_of_the_next_symbol() {
        let mut doc = Document::new();
        let child = doc.differentials[1].id;
        let mut circuit = Circuit::new(10, child);
        circuit.branches.push(Branch::new(
            20,
            vec![
                Point {
                    quantity: 4,
                    waterproof: true,
                    ..Point::new(11, "spot")
                },
                Point::new(12, "spot"),
            ],
        ));
        circuit.push_alone(Point {
            quantity: 4,
            ..Point::new(13, "spot")
        });
        circuit.push_alone(Point {
            quantity: 4,
            waterproof: true,
            ..Point::new(14, "socket")
        });
        doc.circuits.push(circuit);
        let scene = unifilaire(&doc, &labels::compute(&doc));
        let spots: Vec<&Symbol> = scene.symbols.iter().filter(|s| s.kind == "spot").collect();
        let (wet, next, dry) = (spots[0], spots[1], spots[2]);
        let qty_at = |sym: &Symbol| {
            scene
                .texts
                .iter()
                .find(|t| t.text == "x4" && (t.y - (sym.y + 5.0)).abs() < 0.01)
                .expect("quantity text")
        };
        let wet_qty = qty_at(wet);
        let dry_qty = qty_at(dry);
        // The "h" of a waterproof light is centred at x = 35 in its 40 box (right edge ~32.5 at SYM_SCALE).
        let h_right = wet.x + 35.0 * SYM_SCALE + 2.7;
        assert!(
            wet_qty.x >= h_right + 3.0,
            "x4 at {} is too close to h ending at {h_right}",
            wet_qty.x
        );
        assert!(
            next.x >= wet_qty.x + text_w("x4"),
            "next symbol at {} overlaps x4 ending at {}",
            next.x,
            wet_qty.x + text_w("x4")
        );
        assert_eq!(dry_qty.x, dry.x + 30.0);
        // A waterproof socket draws its "h" above the stem on the left, so its x4 stays at +30.
        let sock = scene.symbols.iter().find(|s| s.kind == "socket").unwrap();
        assert_eq!(qty_at(sock).x, sock.x + 30.0);
    }

    /// A circuit to try the ghosts on: a switch and its lights, a socket and what is plugged into it, a noted light
    /// behind a board device, a two-way chain; then an empty circuit.
    fn ghost_document() -> Document {
        use crate::command::{apply, Command};
        let mut doc = Document::new();
        let child = doc.differentials[1].id;
        let run = |doc: &mut Document, c: Command| apply(doc, &c).expect("command");
        run(
            &mut doc,
            Command::AddCircuit {
                differential: child,
            },
        );
        let c = doc.circuits[0].id;
        for kind in ["control_switch", "socket", "light", "control_two_way"] {
            let kind = kind.to_string();
            run(&mut doc, Command::AddBranch { circuit: c, kind });
        }
        let branches: Vec<Id> = doc.circuits[0].branches.iter().map(|b| b.id).collect();
        for (branch, kind) in [
            (branches[0], "light"),
            (branches[0], "light"),
            (branches[1], "washing_machine"),
            (branches[2], "socket"),
            (branches[3], "light"),
        ] {
            let kind = kind.to_string();
            run(&mut doc, Command::AddItem { branch, kind });
        }
        // What is written under an element widens its cell; a board device moves the branch to the right.
        let point = doc.circuits[0].branches[2].items[0].id;
        let note = String::from("Plan de travail, sous le meuble");
        run(&mut doc, Command::SetNote { point, note });
        let device = Some(String::from("teleswitch"));
        run(
            &mut doc,
            Command::SetDevice {
                branch: branches[2],
                device,
            },
        );
        run(
            &mut doc,
            Command::AddCircuit {
                differential: child,
            },
        );
        doc
    }

    #[test]
    fn the_ghost_of_a_mark_is_where_an_element_added_there_is_drawn() {
        use crate::command::{apply, Command};
        let doc = ghost_document();
        let scene = unifilaire(&doc, &labels::compute(&doc));
        let before: Vec<Id> = doc
            .circuits
            .iter()
            .flat_map(|c| c.items())
            .map(|p| p.id)
            .collect();
        // After `command`, the new element is drawn as the stand of its kind, from the ghost of the mark.
        let check = |command: Command, ghost: &Ghost, kind: &str| {
            let mut after = doc.clone();
            apply(&mut after, &command).unwrap_or_else(|e| panic!("{command:?}: {e:?}"));
            let drawn = unifilaire(&after, &labels::compute(&after));
            let added = after
                .circuits
                .iter()
                .flat_map(|c| c.items())
                .find(|p| !before.contains(&p.id))
                .expect("a new element")
                .id;
            let target = Target {
                t: "point",
                id: added,
            };
            let hit = drawn.hits.iter().find(|h| h.target == target).unwrap();
            assert!(
                (hit.x + 2.0 - ghost.x).abs() < 0.01,
                "{command:?}: its cell starts at {}, the ghost at {}",
                hit.x + 2.0,
                ghost.x
            );
            let stand = scene.stands.iter().find(|s| s.kind == kind).unwrap();
            assert!(!stand.symbols.is_empty());
            for s in &stand.symbols {
                let (x, y) = (ghost.x + s.x, ghost.y + s.y);
                assert!(
                    drawn.symbols.iter().any(|d| {
                        (d.x - x).abs() < 0.01
                            && (d.y - y).abs() < 0.01
                            && Symbol {
                                x: s.x,
                                y: s.y,
                                ..d.clone()
                            } == *s
                    }),
                    "{command:?}: no {} drawn at ({x}, {y})",
                    s.kind
                );
            }
        };
        let kinds = [
            "socket",
            "light",
            "hood",
            "control_switch",
            "control_two_way",
        ];
        assert!(scene.item_inserts.len() > 10 && scene.inserts.len() > 5);
        for m in &scene.item_inserts {
            for kind in kinds {
                let command = Command::InsertItem {
                    branch: m.branch,
                    kind: kind.into(),
                    at: m.at,
                };
                check(command, &m.ghost, kind);
            }
        }
        for m in &scene.inserts {
            for kind in kinds {
                let command = Command::InsertBranch {
                    circuit: m.circuit,
                    kind: kind.into(),
                    at: m.at,
                };
                check(command, &m.ghost, kind);
            }
        }
    }

    #[test]
    fn after_a_double_switch_the_ghost_of_the_end_stays_on_the_first_line() {
        use crate::command::{apply, Command};
        let mut doc = Document::new();
        let child = doc.differentials[1].id;
        let mut c = Circuit::new(10, child);
        c.branches.push(Branch::new(
            30,
            vec![
                Point::new(11, "control_double"),
                Point::new(12, "light"),
                Point::new(13, "light"),
            ],
        ));
        doc.circuits.push(c);
        doc.next_id = 100;
        let scene = unifilaire(&doc, &labels::compute(&doc));
        let marks: Vec<&ItemInsert> = scene.item_inserts.iter().collect();
        let row = marks[0].y;
        // Its second light is on its second line, and so is the place before it.
        assert_eq!(
            marks.iter().map(|m| m.ghost.y - row).collect::<Vec<_>>(),
            [0.0, 0.0, ROW_H, 0.0]
        );
        // A socket added at the end is drawn on the first line, where the ghost is; a light joins the second
        // output of the switch, one line lower: the mark cannot tell, since it does not know what is dropped.
        let line_of = |kind: &str| {
            let mut after = doc.clone();
            let command = Command::AddItem {
                branch: 30,
                kind: kind.into(),
            };
            apply(&mut after, &command).unwrap();
            let drawn = unifilaire(&after, &labels::compute(&after));
            let target = Target {
                t: "point",
                id: 100,
            };
            let hit = drawn.hits.iter().find(|h| h.target == target).unwrap();
            (hit.x + 2.0, hit.y + 25.0 - row)
        };
        assert_eq!(line_of("socket"), (marks[3].ghost.x, 0.0));
        assert_eq!(line_of("light"), (marks[3].ghost.x, ROW_H));
    }

    #[test]
    fn a_ghost_at_the_end_is_led_by_a_wire_and_nothing_of_it_goes_on_paper() {
        let doc = ghost_document();
        let labels = labels::compute(&doc);
        let scene = unifilaire(&doc, &labels);
        // Every kind of the catalogue has a stand; a two-way switch stands as its pair.
        assert_eq!(scene.stands.len(), catalog::KINDS.len());
        assert!(scene.stands.iter().all(|s| !s.symbols.is_empty()));
        let stand = |kind: &str| scene.stands.iter().find(|s| s.kind == kind).unwrap();
        assert_eq!(stand("control_two_way").symbols.len(), 2);
        assert!(stand("socket").symbols[0].inline);
        // At the end of a branch and after the last branch, a ghost wire reaches the ghost; elsewhere the wire is
        // already there.
        for g in scene
            .item_inserts
            .iter()
            .map(|m| (m.end, &m.ghost))
            .chain(scene.inserts.iter().map(|m| (m.end, &m.ghost)))
        {
            let (end, ghost) = g;
            assert_eq!(end, !ghost.lines.is_empty());
            assert!(ghost.lines.iter().all(|l| l.class == "ghost"));
            if let Some(last) = ghost.lines.last() {
                assert_eq!((last.x2, last.y2), (ghost.x, ghost.y));
            }
            assert!(ghost.x + SYM_W <= scene.width && ghost.y + 17.0 <= scene.height);
        }
        // An empty circuit: its first element goes where its "+" stands.
        let empty = doc.circuits[1].id;
        let first = scene.inserts.iter().find(|m| m.circuit == empty).unwrap();
        assert_eq!((first.ghost.y, first.at, first.end), (Y_POINTS, 0, true));
        let json = serde_json::to_string(&scene.item_inserts[0]).unwrap();
        assert!(
            json.contains("\"ghost\":{") && !json.contains("lines"),
            "{json}"
        );
        assert!(printed(&doc, &labels).iter().all(|p| p.stands.is_empty()));
    }

    #[test]
    fn a_third_level_hangs_on_its_own_bus_and_takes_the_circuits_one_level_lower() {
        use crate::command::{apply, Command};
        let mut doc = Document::new();
        let (head, child) = (doc.differentials[0].id, doc.differentials[1].id);
        let add_circuit = |doc: &mut Document, d: Id| {
            apply(doc, &Command::AddCircuit { differential: d }).unwrap();
            doc.circuits.last().unwrap().id
        };
        let a = add_circuit(&mut doc, head);
        let b = add_circuit(&mut doc, child);
        let breakers = |scene: &Scene| {
            scene
                .contacts
                .iter()
                .filter(|c| c.y >= Y_BREAKER)
                .map(|c| c.y)
                .collect::<Vec<_>>()
        };
        let two = unifilaire(&doc, &labels::compute(&doc));
        assert_eq!(breakers(&two), [Y_BREAKER, Y_BREAKER]);
        // A 10 mA under the 30 mA, with its circuit, then a second 30 mA under the head.
        apply(
            &mut doc,
            &Command::AddDifferential {
                parent: Some(child),
                board: None,
            },
        )
        .unwrap();
        let third = doc.differentials.last().unwrap().id;
        let c = add_circuit(&mut doc, third);
        apply(
            &mut doc,
            &Command::AddDifferential {
                parent: Some(head),
                board: None,
            },
        )
        .unwrap();
        let other = doc.differentials.last().unwrap().id;
        let d = add_circuit(&mut doc, other);
        let labels = labels::compute(&doc);
        assert_eq!(
            [a, b, c, d].map(|x| labels.circuits[&x].clone()),
            ["A", "B", "C", "D"],
            "letters follow the drawing, depth first"
        );
        let scene = unifilaire(&doc, &labels);
        // Its contact under the 30 mA's bus, its own bus one level lower, every breaker lower too.
        assert!(scene.contacts.iter().any(|k| k.y == Y_BUS_CHILD + 8.0));
        assert!(scene
            .lines
            .iter()
            .any(|l| l.class == "bus" && l.y1 == Y_BUS_GRAND && l.y2 == Y_BUS_GRAND));
        assert_eq!(breakers(&scene), [Y_BREAKER + LEVEL_H; 4]);
        assert_eq!(scene.height, two.height + LEVEL_H);
        // A differential can be put under the 30 mA (on its bus), never under the third level.
        assert!(scene
            .differential_inserts
            .iter()
            .any(|m| m.parent == Some(child) && m.y == Y_BUS_CHILD));
        assert!(!scene
            .differential_inserts
            .iter()
            .any(|m| m.parent == Some(third)));
        assert!(scene
            .circuit_inserts
            .iter()
            .any(|m| m.holder == third && m.y == Y_BUS_GRAND));
        // On paper as on screen.
        let sheets = printed(&doc, &labels);
        assert_eq!(sheets.len(), 1);
        assert_eq!(breakers(&sheets[0]), [Y_BREAKER + LEVEL_H; 4]);
    }
}
