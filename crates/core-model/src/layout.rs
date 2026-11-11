//! Layout of the single-line diagram. The core computes one scene of plain primitives; the screen
//! (SVG) and, later, the PDF both draw that same scene, so they cannot disagree.
//! Geometry ported from the validated mock-up (`maquette/app.js`).

use serde::Serialize;

use crate::catalog;
use crate::labels::Labels;
use crate::model::*;

/// Width of a circuit column with plain points: room for the symbol and, before the next wire, for its row numbers.
const COL_W: f32 = 104.0;
const X0: f32 = 170.0;
const Y_SUPPLY: f32 = 30.0;
const Y_BUS_HEAD: f32 = 95.0;
const Y_BUS_CHILD: f32 = 150.0;
const Y_BREAKER: f32 = 162.0;
const Y_POINTS: f32 = 318.0;
/// Pitch between two points of a circuit: leaves room for the "x3" of a pushbutton under its symbol.
const ROW_H: f32 = 60.0;
/// Extra width of a row whose light has its switch drawn after it (symbol at scale 0.5).
const CONTROL_W: f32 = 18.0;
/// Advance between two identical symbols drawn side by side.
const SYM_W: f32 = 36.0;
/// Extra length of a socket symbol per additional outlet in the same box (symbol pitch 10 x scale 0.85).
const BOX_PITCH: f32 = 8.5;
const SYM_SCALE: f32 = 0.85;
/// Room taken on a point's feed by a board device.
const DEVICE_W: f32 = 28.0;

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Target {
    /// "meter", "differential", "circuit", "point" or "surge".
    pub t: &'static str,
    pub id: Id,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Line {
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
    /// "wire", "bus" or "ghost" (dashed lead to a "+").
    pub class: &'static str,
}

/// Open contact of a breaker or differential, drawn from `y` (top) over 30 units.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Contact {
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Text {
    pub x: f32,
    pub y: f32,
    pub text: String,
    /// "start", "middle" or "end".
    pub anchor: &'static str,
    /// Written along a vertical wire, reading upwards.
    pub vertical: bool,
    pub bold: bool,
    /// Set instead of `text` for a cross-reference between sheets: the UI writes the translated sentence.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_ref: Option<PageRef>,
}

/// "Continued on sheet n" (`to`) or "continued from sheet n"; `detail` names what continues (a differential).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PageRef {
    pub to: bool,
    pub page: u32,
    pub detail: String,
}

/// Where a sheet ends, shown as a dashed line while editing.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Break {
    pub x: f32,
    /// Number of the sheet that ends here.
    pub page: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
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
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Mask {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Hit {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub target: Target,
}

/// A "+" where something can be connected.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Plus {
    pub x: f32,
    pub y: f32,
    pub r: f32,
    pub target: Target,
}

/// A place between two points of a circuit where a new point can be inserted (`Command::InsertPoint`).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Insert {
    pub x: f32,
    pub y: f32,
    pub circuit: Id,
    /// Position the new point takes in the circuit.
    pub at: u32,
}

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
    /// Places between two points, while editing only.
    pub inserts: Vec<Insert>,
    /// Symbols drawn here that are not in table 2.23: the sheet's legend must explain them (3.1.2.1 a).
    pub legend: Vec<String>,
    pub breaks: Vec<Break>,
    /// Sheet number and count, starting at 1.
    pub page: u32,
    pub pages: u32,
}

enum Col<'a> {
    Circuit(&'a Circuit),
    /// Placeholder under a differential that has no circuit yet.
    Empty(Id),
}

struct Span<'a> {
    diff: &'a Differential,
    first: usize,
    last: usize,
    children: Vec<Span<'a>>,
}

fn columns(doc: &Document) -> (Vec<Col<'_>>, Vec<Span<'_>>) {
    let mut cols = Vec::new();
    let mut heads = Vec::new();
    for head in doc.differentials.iter().filter(|d| d.parent.is_none()) {
        let first = cols.len();
        cols.extend(doc.circuits.iter().filter(|c| c.differential == head.id).map(Col::Circuit));
        let mut children = Vec::new();
        for child in doc.differentials.iter().filter(|d| d.parent == Some(head.id)) {
            let c_first = cols.len();
            cols.extend(doc.circuits.iter().filter(|c| c.differential == child.id).map(Col::Circuit));
            if cols.len() == c_first {
                cols.push(Col::Empty(child.id));
            }
            children.push(Span { diff: child, first: c_first, last: cols.len() - 1, children: vec![] });
        }
        if cols.len() == first {
            cols.push(Col::Empty(head.id));
        }
        heads.push(Span { diff: head, first, last: cols.len() - 1, children });
    }
    (cols, heads)
}

/// Symbols drawn for this point on its row, and the advance between them.
fn device_w(p: &Point) -> f32 {
    if p.device.as_deref().and_then(catalog::device).is_some() { DEVICE_W } else { 0.0 }
}

fn control_w(p: &Point) -> f32 {
    if p.control.as_deref().and_then(catalog::control).is_some() { CONTROL_W } else { 0.0 }
}

fn span_of(p: &Point) -> (u32, f32, f32) {
    let socket = catalog::kind(&p.kind).is_some_and(|k| k.socket);
    let extra = if socket { (p.per_box.clamp(1, 4) - 1) as f32 * BOX_PITCH } else { 0.0 };
    let count = if p.side_by_side { p.quantity.max(1) } else { 1 };
    (count, SYM_W + extra, extra)
}

fn col_width(col: &Col) -> f32 {
    match col {
        Col::Empty(_) => COL_W,
        Col::Circuit(c) => {
            let widest = c.points.iter().map(|p| { let (n, adv, extra) = span_of(p); device_w(p) + (n - 1) as f32 * adv + extra + control_w(p) }).fold(0.0, f32::max);
            COL_W + widest
        }
    }
}

/// Decimal comma, no trailing zero: 25 tenths -> "2,5", 30 mA -> "0,03".
fn fr(value: f32) -> String {
    let s = format!("{:.3}", value);
    s.trim_end_matches('0').trim_end_matches('.').replace('.', ",")
}

pub fn cable_text(doc: &Document, c: &Circuit) -> String {
    let conductors = if c.three_phase { doc.network.three_phase_conductors() } else { 3 };
    format!("{} {}G{}", c.cable, conductors, fr(c.section_x10 as f32 / 10.0))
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

/// Splits the diagram into sheets: a head differential stays whole if it fits, otherwise the cut falls
/// between its child differentials, and between two circuits only as a last resort.
pub fn sheets(doc: &Document) -> Vec<Sheet> {
    let (cols, heads) = columns(doc);
    let w: Vec<f32> = cols.iter().map(col_width).collect();
    let min_scale = if doc.meta.a3 { MIN_SCALE / 1.414 } else { MIN_SCALE };
    let max_w = PAGE_W / min_scale - X0 - 40.0;
    let width = |a: usize, b: usize| w[a..=b].iter().sum::<f32>();
    let mut units: Vec<(usize, usize)> = Vec::new();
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
    for h in &heads {
        if width(h.first, h.last) <= max_w {
            units.push((h.first, h.last));
            continue;
        }
        let first_child = h.children.first().map_or(h.last + 1, |c| c.first);
        if first_child > h.first {
            split(&mut units, h.first, first_child - 1);
        }
        for c in &h.children {
            split(&mut units, c.first, c.last);
        }
    }
    let mut out: Vec<Sheet> = Vec::new();
    for (a, b) in units {
        match out.last_mut() {
            Some(last) if width(last.first, b) <= max_w => last.last = b,
            _ => out.push(Sheet { first: a, last: b }),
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
    (0..all.len()).map(|i| build(doc, labels, Some((i, &all)))).collect()
}

fn build(doc: &Document, labels: &Labels, page: Option<(usize, &[Sheet])>) -> Scene {
    let (cols, heads) = columns(doc);
    let interactive = page.is_none();
    let (a, b) = match page {
        Some((i, all)) => (all[i].first, all[i].last),
        None => (0, cols.len().saturating_sub(1)),
    };
    let index = page.map_or(0, |(i, _)| i);
    let first_sheet = index == 0;
    let in_range = |i: usize| i >= a && i <= b;
    // Only the columns of this sheet take room.
    let mut xs = Vec::with_capacity(cols.len() + 1);
    let mut acc = X0;
    for (i, col) in cols.iter().enumerate() {
        xs.push(acc);
        if in_range(i) {
            acc += col_width(col);
        }
    }
    xs.push(acc);
    let x_right = acc;
    let rows = cols.iter().enumerate().filter(|(i, _)| in_range(*i)).map(|(_, c)| match c { Col::Circuit(c) => c.points.len(), Col::Empty(_) => 0 }).max().unwrap_or(0).max(1);
    let mut s = Scene {
        width: x_right + 20.0,
        height: Y_POINTS + rows as f32 * ROW_H + if interactive { 40.0 } else { 0.0 },
        page: index as u32 + 1,
        pages: page.map_or(1, |(_, all)| all.len() as u32),
        ..Scene::default()
    };

    let wire = |s: &mut Scene, x1: f32, y1: f32, x2: f32, y2: f32, class: &'static str| s.lines.push(Line { x1, y1, x2, y2, class });
    let text = |s: &mut Scene, x: f32, y: f32, t: String, anchor: &'static str, vertical: bool, bold: bool| s.texts.push(Text { x, y, text: t, anchor, vertical, bold, page_ref: None });
    let page_ref = |s: &mut Scene, x: f32, y: f32, to: bool, page: u32, detail: String, anchor: &'static str| {
        s.texts.push(Text { x, y, text: String::new(), anchor, vertical: false, bold: false, page_ref: Some(PageRef { to, page, detail }) })
    };
    let poles = doc.network.poles();

    // Supply: meter, earth and surge arrester on the first sheet; a cross-reference on the others.
    let meter = Target { t: "meter", id: 0 };
    let heads_here: Vec<&Span> = heads.iter().filter(|h| in_range(h.first)).collect();
    let more_heads = heads.iter().any(|h| h.first > b);
    if first_sheet {
        s.symbols.push(Symbol { x: 16.0, y: Y_SUPPLY - 20.0, scale: 1.0, kind: "meter".into(), inline: false, per_box: 1, vertical: false, opts: String::new() });
        s.symbols.push(Symbol { x: 76.0, y: Y_SUPPLY + 36.0, scale: 1.0, kind: "earth".into(), inline: false, per_box: 1, vertical: false, opts: String::new() });
        if doc.surge {
            // Surge arrester: between the supply line and the earth.
            wire(&mut s, 128.0, Y_SUPPLY, 128.0, Y_SUPPLY + 13.6, "wire");
            wire(&mut s, 128.0, Y_SUPPLY + 30.4, 128.0, Y_SUPPLY + 46.0, "wire");
            wire(&mut s, 128.0, Y_SUPPLY + 46.0, 96.0, Y_SUPPLY + 46.0, "wire");
            s.symbols.push(Symbol { x: 116.0, y: Y_SUPPLY + 10.0, scale: 0.6, kind: "surge_arrester".into(), inline: false, per_box: 1, vertical: false, opts: String::new() });
            s.hits.push(Hit { x: 112.0, y: Y_SUPPLY + 6.0, w: 32.0, h: 46.0, target: Target { t: "surge", id: 0 } });
        }
        text(&mut s, 36.0, Y_SUPPLY + 32.0, doc.network.text().to_string(), "middle", false, false);
        s.hits.push(Hit { x: 4.0, y: Y_SUPPLY - 24.0, w: 64.0, h: 66.0, target: meter });
    } else if !heads_here.is_empty() {
        page_ref(&mut s, 20.0, Y_SUPPLY - 8.0, false, index as u32, String::new(), "start");
    }
    if let Some(last) = heads_here.last() {
        let x_end = if more_heads { x_right + 10.0 } else { xs[last.first] };
        wire(&mut s, if first_sheet { 49.0 } else { 20.0 }, Y_SUPPLY, x_end, Y_SUPPLY, "wire");
        if more_heads {
            page_ref(&mut s, x_right + 10.0, Y_SUPPLY - 8.0, true, index as u32 + 2, String::new(), "end");
        }
    }
    if interactive {
        let last_head_x = heads.last().map_or(X0, |h| xs[h.first]);
        wire(&mut s, last_head_x, Y_SUPPLY, x_right - 26.0, Y_SUPPLY, "ghost");
        s.plus.push(Plus { x: x_right - 14.0, y: Y_SUPPLY, r: 12.0, target: meter });
    }

    let sheet_of = |col: usize| page.map_or(0, |(_, all)| all.iter().position(|sh| col >= sh.first && col <= sh.last).unwrap_or(0));
    let differential = |s: &mut Scene, span: &Span, y_top: f32, y_bus: f32| {
        if span.last.min(b) < span.first.max(a) {
            return; // nothing of this differential on this sheet
        }
        let (d, x, here) = (span.diff, xs[span.first], in_range(span.first));
        let target = Target { t: "differential", id: d.id };
        let rating = format!("{}/{}A", d.rating_a, fr(d.sensitivity_ma as f32 / 1000.0));
        if here {
            wire(s, x, y_top, x, y_top + 8.0, "wire");
            s.contacts.push(Contact { x, y: y_top + 8.0 });
            wire(s, x, y_top + 38.0, x, y_bus, "wire");
            text(s, x + 8.0, y_top + 20.0, rating.clone(), "start", false, false);
            text(s, x + 8.0, y_top + 33.0, format!("Type {:?} · {}P", d.kind, poles), "start", false, false);
        }
        let continues = span.last > b;
        let x_left = if here { x - 8.0 } else { X0 - 60.0 };
        let x_bus_end = if continues { x_right + 10.0 } else { xs[span.last] + 8.0 };
        wire(s, x_left, y_bus, x_bus_end, y_bus, "bus");
        if here {
            s.hits.push(Hit { x: x - 26.0, y: y_top - 2.0, w: 150.0, h: y_bus - y_top + 2.0, target });
        } else {
            page_ref(s, x_left, y_bus - 6.0, false, sheet_of(span.first) as u32 + 1, rating, "start");
        }
        if continues {
            page_ref(s, x_bus_end, y_bus - 6.0, true, index as u32 + 2, String::new(), "end");
        } else if interactive {
            s.plus.push(Plus { x: xs[span.last] + 24.0, y: y_bus, r: 11.0, target });
        }
    };
    for head in &heads {
        differential(&mut s, head, Y_SUPPLY, Y_BUS_HEAD);
        for child in &head.children {
            differential(&mut s, child, Y_BUS_HEAD, Y_BUS_CHILD);
        }
    }

    for (i, col) in cols.iter().enumerate() {
        if !in_range(i) {
            continue;
        }
        let (x, cw) = (xs[i], xs[i + 1] - xs[i]);
        let c = match col {
            Col::Empty(diff) => {
                let y_bus = if doc.differential(*diff).is_some_and(|d| d.parent.is_some()) { Y_BUS_CHILD } else { Y_BUS_HEAD };
                if interactive {
                    wire(&mut s, x, y_bus, x, Y_BREAKER + 16.0, "ghost");
                    s.plus.push(Plus { x, y: Y_BREAKER + 30.0, r: 14.0, target: Target { t: "differential", id: *diff } });
                }
                continue;
            }
            Col::Circuit(c) => *c,
        };
        let target = Target { t: "circuit", id: c.id };
        let y_bus = if doc.differential(c.differential).is_some_and(|d| d.parent.is_some()) { Y_BUS_CHILD } else { Y_BUS_HEAD };
        // An empty circuit still runs past its laying marks and cable name; its "+" then sits where the first point will go.
        let y_end = if c.points.is_empty() { Y_POINTS - 34.0 } else { Y_POINTS + (c.points.len() - 1) as f32 * ROW_H };
        wire(&mut s, x, y_bus, x, Y_BREAKER, "wire");
        s.contacts.push(Contact { x, y: Y_BREAKER });
        wire(&mut s, x, Y_BREAKER + 30.0, x, y_end, "wire");
        text(&mut s, x - 14.0, Y_BREAKER + 44.0, labels.circuits.get(&c.id).cloned().unwrap_or_default(), "end", false, true);
        text(&mut s, x + 6.0, Y_BREAKER + 14.0, format!("C{}", c.breaker_a), "start", false, false);
        text(&mut s, x + 6.0, Y_BREAKER + 26.0, format!("{}P", if c.three_phase { poles } else { 2 }), "start", false, false);
        // Number of conductors (C12): an oblique stroke across the wire with the count.
        wire(&mut s, x - 5.0, Y_BREAKER + 62.0, x + 5.0, Y_BREAKER + 54.0, "wire");
        let conductors = if c.three_phase { doc.network.three_phase_conductors() } else { 3 };
        text(&mut s, x + 8.0, Y_BREAKER + 57.0, conductors.to_string(), "start", false, false);
        // Laying marks (family C) on one side of the wire, cable name on the other.
        let laying = catalog::laying(&c.laying);
        if let Some(l) = laying {
            s.symbols.push(Symbol { x, y: Y_POINTS - 62.0, scale: 1.0, kind: format!("laying_{}", l.key), inline: false, per_box: 1, vertical: true, opts: String::new() });
        }
        let below = laying.is_some_and(|l| l.below);
        text(&mut s, if below { x - 6.0 } else { x + 14.0 }, Y_POINTS - 34.0, cable_text(doc, c), "start", true, false);
        s.hits.push(Hit { x: x - 30.0, y: Y_BREAKER - 6.0, w: cw - 8.0, h: Y_POINTS - Y_BREAKER - 22.0, target });

        for (j, p) in c.points.iter().enumerate() {
            let y = Y_POINTS + j as f32 * ROW_H;
            let (count, advance, extra) = span_of(p);
            let inline = catalog::kind(&p.kind).is_some_and(|k| k.socket);
            // A socket continues the wire: the stub reaches its stem and runs through the sockets of the row.
            let feed = if inline { (count - 1) as f32 * advance + 5.1 } else { 0.0 };
            let off = device_w(p);
            wire(&mut s, x, y, x + 12.0 + off + feed, y, "wire");
            for r in 0..count {
                s.symbols.push(Symbol { x: x + 12.0 + off + r as f32 * advance, y: y - 17.0, scale: SYM_SCALE, kind: p.kind.clone(), inline, per_box: p.per_box.clamp(1, 4), vertical: false, opts: if inline { p.socket_flags() } else { String::new() } });
            }
            if let Some(dev) = p.device.as_deref().and_then(catalog::device) {
                // The board device sits on the feed, between the circuit and the symbol.
                s.masks.push(Mask { x: x + 2.25, y: y - 6.0, w: 25.5, h: 12.0 });
                s.symbols.push(Symbol { x, y: y - 15.0, scale: 0.75, kind: format!("device_{}", dev.key), inline: false, per_box: 1, vertical: false, opts: String::new() });
            }
            if let Some(ctl) = p.control.as_deref().and_then(catalog::control) {
                let wide = (count - 1) as f32 * advance;
                s.symbols.push(Symbol { x: x + 40.0 + off + wide, y: y - 6.0, scale: 0.5, kind: format!("control_{}", ctl.key), inline: false, per_box: 1, vertical: false, opts: String::new() });
                if ctl.key == "pushbutton" && p.buttons > 1 {
                    text(&mut s, x + 50.0 + off + wide, y + 24.0, format!("x{}", p.buttons), "middle", false, false);
                }
            }
            if c.points.len() > 1 {
                text(&mut s, x - 6.0, y + 4.0, (j + 1).to_string(), "end", false, false);
            }
            if p.quantity > 1 && count == 1 {
                text(&mut s, x + 42.0 + off + extra, y - 12.0, format!("x{}", p.quantity), "start", false, false);
            }
            s.hits.push(Hit { x: x - 30.0, y: y - 25.0, w: cw - 8.0, h: 50.0, target: Target { t: "point", id: p.id } });
        }
        if interactive {
            wire(&mut s, x, y_end, x, y_end + 22.0, "ghost");
            s.plus.push(Plus { x, y: y_end + 34.0, r: 12.0, target });
            for j in 1..c.points.len() {
                s.inserts.push(Insert { x, y: Y_POINTS + (j as f32 - 0.5) * ROW_H, circuit: c.id, at: j as u32 });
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
    if first_sheet && doc.surge {
        note(String::from("surge_arrester"));
    }
    for (i, col) in cols.iter().enumerate() {
        let Col::Circuit(c) = col else { continue };
        if !in_range(i) {
            continue;
        }
        for p in &c.points {
            if catalog::kind(&p.kind).is_some_and(|k| k.official.is_none()) {
                note(p.kind.clone());
            }
            // A socket combining options the table only shows alone is a symbol of ours.
            if catalog::kind(&p.kind).is_some_and(|k| k.socket) && !crate::symbols::official_socket(&p.socket_flags()) {
                note(crate::symbols::socket_legend_key(&p.socket_flags()));
            }
            if let Some(d) = p.device.as_deref().and_then(catalog::device).filter(|d| d.official.is_none()) {
                note(format!("device_{}", d.key));
            }
        }
    }
    s.legend = legend;
    if interactive {
        let all = sheets(doc);
        for (j, sheet) in all.iter().enumerate().take(all.len().saturating_sub(1)) {
            s.breaks.push(Break { x: xs[sheet.last + 1] - 40.0, page: j as u32 + 1 });
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::labels;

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
        assert_eq!(scene.contacts.len(), 2);
        // "+" after the meter, at the end of each bus, and in the empty column.
        assert_eq!(scene.plus.len(), 4);
        assert!(scene.texts.iter().any(|t| t.text == "40/0,3A"));
        assert!(scene.texts.iter().any(|t| t.text == "40/0,03A"));
    }

    #[test]
    fn a_wide_diagram_is_cut_between_differentials_with_cross_references() {
        let mut doc = Document::new();
        let (head, child) = (doc.differentials[0].id, doc.differentials[1].id);
        doc.differentials.push(Differential { id: 50, sensitivity_ma: 30, kind: DifferentialType::A, rating_a: 40, parent: Some(head) });
        for i in 0..8 {
            doc.circuits.push(Circuit::new(100 + i, child));
            doc.circuits.push(Circuit::new(200 + i, 50));
        }
        let labels = labels::compute(&doc);
        assert_eq!(sheets(&doc), vec![Sheet { first: 0, last: 7 }, Sheet { first: 8, last: 15 }]);
        let pages = printed(&doc, &labels);
        assert_eq!(pages.len(), 2);
        assert!(pages.iter().all(|p| p.plus.is_empty()), "no \"+\" on paper");
        assert!(pages.iter().all(|p| p.inserts.is_empty()), "no insertion marks on paper");
        // Sheet 1 says the head bus goes on; sheet 2 says where the supply and the bus come from.
        assert!(pages[0].texts.iter().any(|t| t.page_ref.as_ref().is_some_and(|r| r.to && r.page == 2)));
        assert!(pages[1].texts.iter().any(|t| t.page_ref.as_ref().is_some_and(|r| !r.to && r.page == 1 && r.detail == "40/0,3A")));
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
        circuit.points.push(Point { quantity: 3, ..Point::new(11, "socket") });
        doc.circuits.push(circuit);
        let narrow = unifilaire(&doc, &labels::compute(&doc));
        doc.circuits[0].points[0].side_by_side = true;
        let wide = unifilaire(&doc, &labels::compute(&doc));
        assert_eq!(narrow.symbols.iter().filter(|s| s.kind == "socket").count(), 1);
        assert_eq!(wide.symbols.iter().filter(|s| s.kind == "socket").count(), 3);
        assert_eq!(wide.width - narrow.width, 2.0 * SYM_W);
        assert!(narrow.texts.iter().any(|t| t.text == "x3") && !wide.texts.iter().any(|t| t.text == "x3"));
    }

    #[test]
    fn an_empty_circuit_reaches_its_laying_marks_and_offers_its_first_point_below() {
        let mut doc = Document::new();
        let child = doc.differentials[1].id;
        doc.circuits.push(Circuit::new(10, child));
        let scene = unifilaire(&doc, &labels::compute(&doc));
        let lowest_wire = scene.lines.iter().filter(|l| l.class == "wire" && l.x1 == l.x2).map(|l| l.y2.max(l.y1)).fold(0.0, f32::max);
        let marks = scene.symbols.iter().find(|s| s.kind.starts_with("laying_")).unwrap();
        assert!(lowest_wire >= marks.y + 26.0, "the wire stops at {lowest_wire}, above its laying marks");
        let plus = scene.plus.iter().find(|p| p.target.t == "circuit").unwrap();
        assert_eq!(plus.y, Y_POINTS, "the \"+\" stands where the first point will be drawn");
    }

    #[test]
    fn points_can_be_inserted_between_each_pair_and_not_on_paper() {
        let mut doc = Document::new();
        let child = doc.differentials[1].id;
        let mut circuit = Circuit::new(10, child);
        for id in 11..14 {
            circuit.points.push(Point::new(id, "socket"));
        }
        doc.circuits.push(circuit);
        let scene = unifilaire(&doc, &labels::compute(&doc));
        let at: Vec<u32> = scene.inserts.iter().map(|i| i.at).collect();
        assert_eq!(at, [1, 2]);
        // Each mark sits on the wire, halfway between the two rows it separates.
        let rows: Vec<f32> = scene.hits.iter().filter(|h| h.target.t == "point").map(|h| h.y + 25.0).collect();
        assert_eq!(scene.inserts[0].y, (rows[0] + rows[1]) / 2.0);
    }

    #[test]
    fn a_switched_light_widens_its_column_so_the_next_circuit_stays_clear() {
        let mut doc = Document::new();
        let child = doc.differentials[1].id;
        let mut circuit = Circuit::new(10, child);
        circuit.points.push(Point::new(11, "light"));
        doc.circuits.push(circuit);
        doc.circuits.push(Circuit::new(20, child));
        let plain = unifilaire(&doc, &labels::compute(&doc));
        doc.circuits[0].points[0].control = Some("switch".into());
        let switched = unifilaire(&doc, &labels::compute(&doc));
        assert_eq!(switched.width - plain.width, CONTROL_W);
        // The switch ends before the next circuit's wire, with room for its row numbers.
        let next = switched.hits.iter().find(|h| h.target.t == "circuit" && h.target.id == 20).unwrap().x + 30.0;
        let switch = switched.symbols.iter().find(|s| s.kind == "control_switch").unwrap();
        assert!(switch.x + 20.0 + 24.0 <= next, "switch at {} too close to the next wire at {next}", switch.x);
    }
}
