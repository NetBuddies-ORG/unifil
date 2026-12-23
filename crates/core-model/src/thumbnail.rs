//! Pictures of an installation for the home screen and the templates: the single-line diagram (first printed
//! sheet) and the position plan (first level with something placed), and where a visit of them stops (`preview`).
//! Each is a standalone SVG with its own style, meant for an `<img>`: it holds no text typed by the user (labels,
//! cable names and the title block are left out of the diagram; room names, pictures and board names out of the
//! plan), only lines, symbol drawings and, on the plan, the computed labels of the points.

use std::fmt::Write as _;

use serde::Serialize;

use crate::dossier::{self, Item, Texts};
use crate::labels::{self, Labels};
use crate::layout::{self, Hit, Scene};
use crate::model::Document;
use crate::pdf::{self, Style};
use crate::plan;
use crate::symbols;

const STYLE: &str =
    ".w{stroke:#1b2330;stroke-width:1.6;fill:none}.b{stroke:#1b2330;stroke-width:3}.k{fill:#1b2330}";
const SYMBOLS: &str = ".sy{fill:none;stroke:#1b2330;stroke-width:1.6;stroke-linecap:round;stroke-linejoin:round}.sy .fill{fill:#1b2330}\
.sy text{fill:#1b2330;stroke:none;font-family:Helvetica,Arial,sans-serif}";
/// The lines of a plan drawn with one pen (`Item::Strokes`) and its labels, as `Dossier.svelte` draws them.
const PLAN: &str = ".s{fill:none;stroke-linecap:round;stroke-linejoin:round}.l{font-family:Helvetica,Arial,sans-serif}";
/// The paper, right after the style of every picture: the home screen takes this very text out to show its own.
const PAPER: &str = r##"<rect width="100%" height="100%" fill="#fff"/>"##;

/// The pictures of an installation and where a visit of them stops, for the home screen (`Request::Preview`).
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Preview {
    /// `svg`, with its size.
    pub diagram: Drawing,
    /// `plan`: the first level that has something placed; `None` (`null`) when no level has.
    pub plan: Option<Drawing>,
    /// Where a visit stops, in order: on the diagram, then on the plan.
    pub stops: Vec<Stop>,
}

/// A picture: a standalone SVG and the size of its `viewBox`, the units of the stops.
#[cfg_attr(test, derive(ts_rs::TS))]
#[cfg_attr(test, ts(rename = "PreviewDrawing"))]
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Drawing {
    pub svg: String,
    pub width: f32,
    pub height: f32,
}

/// Where a visit stops: a rectangle of the picture `on`, in the units of its `viewBox`. On the diagram: the
/// supply (meter, earth, up to the head differential), the breakers of the circuits under their bus, the points
/// of a few circuits; on the plan: the whole level, then a group of symbols with their labels.
#[cfg_attr(test, derive(ts_rs::TS))]
#[cfg_attr(test, ts(rename = "PreviewStop"))]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Stop {
    #[cfg_attr(test, ts(type = "'diagram' | 'plan'"))]
    pub on: &'static str,
    #[cfg_attr(
        test,
        ts(type = "'supply' | 'breakers' | 'points' | 'floor' | 'labels'")
    )]
    pub key: &'static str,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

fn n(v: f32) -> String {
    let s = format!("{v:.1}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// A scale, a thin pen or the size of a label: three decimals.
fn fine(v: f32) -> String {
    let s = format!("{v:.3}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// One decimal, as the pictures are written.
fn round(v: f32) -> f32 {
    (v * 10.0).round() / 10.0
}

/// Text as the content of an XML element.
fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

pub fn svg(doc: &Document) -> String {
    let labels = labels::compute(doc);
    let pages = layout::printed(doc, &labels);
    pages.first().map(diagram).unwrap_or_default()
}

/// One sheet of the diagram, without its texts.
fn diagram(scene: &Scene) -> String {
    let mut out = String::with_capacity(8 * 1024);
    let _ = write!(
        out,
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {} {}"><style>{STYLE}{SYMBOLS}</style>"#,
        n(scene.width),
        n(scene.height)
    );
    out.push_str(PAPER);
    // No text in a thumbnail: the frame of a breaking capacity would stand empty.
    for l in scene
        .lines
        .iter()
        .filter(|l| l.class != "ghost" && l.class != "frame")
    {
        let class = if l.class == "bus" { "b" } else { "w" };
        let _ = write!(
            out,
            r#"<line class="{class}" x1="{}" y1="{}" x2="{}" y2="{}"/>"#,
            n(l.x1),
            n(l.y1),
            n(l.x2),
            n(l.y2)
        );
    }
    for c in &scene.contacts {
        let _ = write!(
            out,
            r#"<path class="w" d="M{x} {y} V{a} M{x} {b} L{c} {d}"/><circle class="k" cx="{c}" cy="{d}" r="2.6"/>"#,
            x = n(c.x),
            y = n(c.y),
            a = n(c.y + 6.0),
            b = n(c.y + 30.0),
            c = n(c.x - 9.0),
            d = n(c.y + 8.0)
        );
    }
    for m in &scene.masks {
        let _ = write!(
            out,
            r##"<rect x="{}" y="{}" width="{}" height="{}" fill="#fff"/>"##,
            n(m.x),
            n(m.y),
            n(m.w),
            n(m.h)
        );
    }
    for s in &scene.symbols {
        let transform = if s.vertical {
            format!(
                "translate({} {}) rotate(-90) translate(-20 -26)",
                n(s.x),
                n(s.y)
            )
        } else {
            format!("translate({} {}) scale({})", n(s.x), n(s.y), s.scale)
        };
        let _ = write!(
            out,
            r#"<g class="sy" transform="{transform}">{}</g>"#,
            symbols::on_diagram(&s.kind, s.inline, s.per_box, &s.opts)
        );
    }
    out.push_str("</svg>");
    out
}

/// The position plan of the first level that has something placed, as its sheet of the dossier draws it, cropped
/// to the drawing: no room name, no picture, no scale, and no name of a board, which the user wrote.
pub fn plan(doc: &Document) -> Option<Drawing> {
    level(doc, &labels::compute(doc)).map(|(_, picture)| picture)
}

/// What the sheet of that level is made of (`dossier::plan_thumbnail`), and its picture.
fn level(doc: &Document, labels: &Labels) -> Option<(Vec<Item>, Drawing)> {
    let floor = doc.floors.iter().find(|f| !f.placements.is_empty())?;
    let scene = plan::scene(doc, labels, floor, &Texts::new());
    let (b, k) = (scene.print.drawing, scene.print.k);
    let (width, height) = (round(b.w as f32 * k), round(b.h as f32 * k));
    let items = dossier::plan_thumbnail(&scene);
    let svg = plan_svg(doc, &items, width, height);
    Some((items, Drawing { svg, width, height }))
}

/// The items of a level as `Dossier.svelte` draws them on its sheet.
fn plan_svg(doc: &Document, items: &[Item], width: f32, height: f32) -> String {
    let drawings = symbols::for_document(doc);
    let mut out = String::with_capacity(32 * 1024);
    let _ = write!(
        out,
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {} {}"><style>{SYMBOLS}{PLAN}</style>"#,
        n(width),
        n(height)
    );
    out.push_str(PAPER);
    for item in items {
        match item {
            Item::Line {
                x1,
                y1,
                x2,
                y2,
                color,
                width,
            } => {
                let _ = write!(
                    out,
                    r#"<line x1="{}" y1="{}" x2="{}" y2="{}" stroke="{color}" stroke-width="{}"/>"#,
                    n(*x1),
                    n(*y1),
                    n(*x2),
                    n(*y2),
                    fine(*width)
                );
            }
            Item::Strokes {
                lines,
                color,
                width,
                dashed,
            } => {
                out.push_str(r#"<path class="s" d=""#);
                for line in lines {
                    for (i, [x, y]) in line.iter().enumerate() {
                        let _ =
                            write!(out, "{}{} {}", if i == 0 { 'M' } else { 'L' }, n(*x), n(*y));
                    }
                }
                let dash = if *dashed {
                    r#" stroke-dasharray="3 2.5""#
                } else {
                    ""
                };
                let _ = write!(
                    out,
                    r#"" stroke="{color}" stroke-width="{}"{dash}/>"#,
                    fine(*width)
                );
            }
            Item::Zone { points, fill } => {
                let corners: Vec<String> = points
                    .iter()
                    .map(|[x, y]| format!("{},{}", n(*x), n(*y)))
                    .collect();
                let _ = write!(
                    out,
                    r#"<polygon points="{}" fill="{fill}" fill-opacity="0.5"/>"#,
                    corners.join(" ")
                );
            }
            Item::Symbol {
                x,
                y,
                scale,
                key,
                rotate,
            } => {
                let turn = if *rotate == 0.0 {
                    String::new()
                } else {
                    format!(" rotate({} 20 20)", n(*rotate))
                };
                let _ = write!(
                    out,
                    r#"<g class="sy" transform="translate({} {}) scale({}){turn}">{}</g>"#,
                    n(*x),
                    n(*y),
                    fine(*scale),
                    drawings.get(key).map_or("", String::as_str)
                );
            }
            // The label of a point: computed, never typed.
            Item::Text {
                x,
                y,
                text,
                size,
                bold,
                anchor,
                color,
                rotate,
            } => {
                let turn = if *rotate == 0.0 {
                    String::new()
                } else {
                    format!(r#" transform="rotate({} {} {})""#, n(*rotate), n(*x), n(*y))
                };
                let _ = write!(
                    out,
                    r#"<text class="l" x="{}" y="{}" font-size="{}" font-weight="{}" text-anchor="{anchor}" fill="{color}"{turn}>{}</text>"#,
                    n(*x),
                    n(*y),
                    fine(*size),
                    if *bold { 700 } else { 400 },
                    escape(text)
                );
            }
            // No frame in the drawing of a level, and a picture comes from the user.
            Item::Rect { .. } | Item::Image { .. } => {}
        }
    }
    out.push_str("</svg>");
    out
}

/// A rectangle of a picture: left, top, right, bottom.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Area {
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
}

impl Area {
    fn of(h: &Hit) -> Area {
        Area {
            x0: h.x,
            y0: h.y,
            x1: h.x + h.w,
            y1: h.y + h.h,
        }
    }

    fn with(self, o: Area) -> Area {
        Area {
            x0: self.x0.min(o.x0),
            y0: self.y0.min(o.y0),
            x1: self.x1.max(o.x1),
            y1: self.y1.max(o.y1),
        }
    }
}

/// What the areas occupy together.
fn around(areas: impl IntoIterator<Item = Area>) -> Option<Area> {
    areas.into_iter().reduce(Area::with)
}

/// The stop that shows `area` with `margin` around it, kept inside its picture.
fn stop(on: &'static str, key: &'static str, area: Area, margin: f32, picture: &Drawing) -> Stop {
    let (w, h) = (picture.width, picture.height);
    let (x0, y0) = (
        round((area.x0 - margin).clamp(0.0, w)),
        round((area.y0 - margin).clamp(0.0, h)),
    );
    let (x1, y1) = (
        round((area.x1 + margin).clamp(0.0, w)),
        round((area.y1 + margin).clamp(0.0, h)),
    );
    Stop {
        on,
        key,
        x: x0,
        y: y0,
        w: round((x1 - x0).max(0.0)),
        h: round((y1 - y0).max(0.0)),
    }
}

/// Width over height of the frame where the interface shows a stop: about 420 by 220.
const FRAME: f32 = 420.0 / 220.0;
/// Room left around what a stop of the diagram shows.
const MARGIN: f32 = 16.0;
/// The widest and the tallest closer look at the points of the diagram: what the frame shows at about one pixel
/// per unit, where a symbol reads well.
const CLOSE: (f32, f32) = (420.0, 190.0);

/// A circuit of the sheet: the hit of the circuit, from its breaker down to its first point, and those of what
/// hangs under it (its branches alone, then its branches, their points and their board devices).
struct Column {
    breaker: Area,
    branches: Vec<Area>,
    parts: Vec<Area>,
}

fn columns(doc: &Document, scene: &Scene) -> Vec<Column> {
    scene
        .hits
        .iter()
        .filter(|h| h.target.t == "circuit")
        .filter_map(|h| {
            let c = doc.circuit(h.target.id)?;
            let of_branch = |id| c.branches.iter().any(|b| b.id == id);
            let under = |t: &[&str]| -> Vec<Area> {
                scene
                    .hits
                    .iter()
                    .filter(|p| t.contains(&p.target.t))
                    .filter(|p| match p.target.t {
                        "point" => c.items().any(|i| i.id == p.target.id),
                        _ => of_branch(p.target.id),
                    })
                    .map(Area::of)
                    .collect()
            };
            Some(Column {
                breaker: Area::of(h),
                branches: under(&["branch"]),
                parts: under(&["branch", "point", "device"]),
            })
        })
        .collect()
}

/// The stops on a sheet of the diagram, from what the layout says of it (`Scene::hits`, the bus lines): never a
/// place written for one installation.
fn diagram_stops(doc: &Document, scene: &Scene, picture: &Drawing) -> Vec<Stop> {
    let mut out = Vec::new();
    let hits = |t: &'static str| scene.hits.iter().filter(move |h| h.target.t == t);
    // The supply, up to the head differential: the highest one and, of several, the first.
    let head = hits("differential").min_by(|a, b| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)));
    let supply = hits("meter")
        .chain(hits("earth"))
        .chain(hits("surge"))
        .chain(head)
        .map(Area::of);
    if let Some(area) = around(supply) {
        out.push(stop("diagram", "supply", area, MARGIN, picture));
    }
    let columns = columns(doc, scene);
    let Some(first) = columns.first() else {
        return out;
    };
    // The breakers: from the bus down to the first row of points, over as many circuits as the frame shows at
    // that height, the first one at least.
    let buses = || scene.lines.iter().filter(|l| l.class == "bus");
    let top = buses()
        .map(|l| l.y1.min(l.y2))
        .fold(first.breaker.y0, f32::min);
    let left = buses()
        .map(|l| l.x1.min(l.x2))
        .fold(first.breaker.x0, f32::min);
    let row = columns
        .iter()
        .flat_map(|c| &c.branches)
        .map(|a| a.y1)
        .fold(f32::INFINITY, f32::min);
    let bottom = if row.is_finite() {
        row
    } else {
        first.breaker.y1
    };
    let room = (bottom - top + 2.0 * MARGIN) * FRAME - 2.0 * MARGIN;
    let right = columns
        .iter()
        .map(|c| c.breaker.x1)
        .filter(|x| *x <= left + room)
        .fold(first.breaker.x1, f32::max);
    let breakers = Area {
        x0: left,
        y0: top,
        x1: right,
        y1: bottom,
    };
    out.push(stop("diagram", "breakers", breakers, MARGIN, picture));
    // The points: what hangs under the first circuits that have some, as many circuits and rows as a closer look
    // shows, the first circuit at least.
    let high = columns
        .iter()
        .flat_map(|c| &c.parts)
        .map(|a| a.y0)
        .fold(f32::INFINITY, f32::min);
    let mut points: Option<Area> = None;
    for c in &columns {
        let rows = c.parts.iter().filter(|a| a.y1 <= high + CLOSE.1);
        let Some(area) = around(rows.copied()) else {
            continue;
        };
        match points {
            Some(shown) if shown.with(area).x1 - shown.x0 > CLOSE.0 => break,
            Some(shown) => points = Some(shown.with(area)),
            None => points = Some(area),
        }
    }
    if let Some(area) = points {
        out.push(stop("diagram", "points", area, MARGIN, picture));
    }
    out
}

/// A closer look at the plan: at most this many symbols wide, in the proportions of the frame, so that a symbol
/// and its label read well whatever the scale of the level.
const LOOK: f32 = 11.0;
/// Fewer labelled symbols than this in the busiest look are not worth a stop.
const FEW: usize = 3;
/// The labelled symbols among which the busiest look is searched: the search stays short whatever the plan.
const MOST: usize = 400;

/// The stops on the picture of a level: the whole level, then the look that holds the most symbols with their
/// labels.
fn plan_stops(items: &[Item], picture: &Drawing) -> Vec<Stop> {
    let whole = Area {
        x0: 0.0,
        y0: 0.0,
        x1: picture.width,
        y1: picture.height,
    };
    let mut out = vec![stop("plan", "floor", whole, 0.0, picture)];
    let side = items.iter().find_map(|i| match i {
        Item::Symbol { scale, .. } => Some(40.0 * scale),
        _ => None,
    });
    let Some(side) = side else {
        return out;
    };
    // A symbol is followed by its label (`dossier::plan_drawing`).
    let labelled: Vec<Area> = items
        .windows(2)
        .filter_map(|pair| match pair {
            [Item::Symbol { x, y, scale, .. }, Item::Text {
                x: lx,
                y: ly,
                text,
                size,
                anchor,
                ..
            }] => {
                let w = pdf::text_width(text, *size, Style::Bold);
                let left = match *anchor {
                    "middle" => lx - w / 2.0,
                    "end" => lx - w,
                    _ => *lx,
                };
                let symbol = Area {
                    x0: *x,
                    y0: *y,
                    x1: x + 40.0 * scale,
                    y1: y + 40.0 * scale,
                };
                Some(symbol.with(Area {
                    x0: left,
                    y0: ly - size,
                    x1: left + w,
                    y1: ly + size * 0.3,
                }))
            }
            _ => None,
        })
        .take(MOST)
        .collect();
    // Half a symbol of room around them, counted in the look.
    let margin = side / 2.0;
    let (w, h) = (
        LOOK * side - 2.0 * margin,
        LOOK * side / FRAME - 2.0 * margin,
    );
    // The look that holds the most can be moved until its left and its top touch one of them.
    let mut busiest: Option<(usize, Area)> = None;
    for left in &labelled {
        let strip: Vec<Area> = labelled
            .iter()
            .filter(|a| a.x0 >= left.x0 && a.x1 <= left.x0 + w)
            .copied()
            .collect();
        for top in &strip {
            let held = strip
                .iter()
                .filter(|a| a.y0 >= top.y0 && a.y1 <= top.y0 + h);
            let count = held.clone().count();
            if busiest.is_none_or(|(most, _)| count > most) {
                busiest = around(held.copied()).map(|area| (count, area));
            }
        }
    }
    if let Some((_, area)) = busiest.filter(|(count, _)| *count >= FEW) {
        out.push(stop("plan", "labels", area, margin, picture));
    }
    out
}

/// The two pictures of the installation and the stops of a visit of them: on the diagram the supply, the
/// breakers and the points; then, when a level has something placed, the level and its labels. A stop with
/// nothing to show is left out.
pub fn preview(doc: &Document) -> Preview {
    let labels = labels::compute(doc);
    let pages = layout::printed(doc, &labels);
    let scene = pages.first();
    let diagram = scene
        .map(|s| Drawing {
            svg: diagram(s),
            width: round(s.width),
            height: round(s.height),
        })
        .unwrap_or_default();
    let mut stops = scene
        .map(|s| diagram_stops(doc, s, &diagram))
        .unwrap_or_default();
    let (items, plan) = level(doc, &labels).unzip();
    if let (Some(items), Some(picture)) = (&items, &plan) {
        stops.extend(plan_stops(items, picture));
    }
    Preview {
        diagram,
        plan,
        stops,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::{apply, Command};
    use crate::model::Placed;
    use crate::templates;

    #[test]
    fn a_thumbnail_is_a_standalone_svg_without_typed_text() {
        let mut doc = Document::new();
        doc.meta.street = String::from("<script>alert(1)</script>");
        let child = doc.differentials[1].id;
        let mut c = crate::model::Circuit::new(10, child);
        c.name = String::from("<b>Cuisine</b>");
        c.push_alone(crate::model::Point::new(11, "socket"));
        doc.circuits.push(c);
        let svg = svg(&doc);
        assert!(svg.starts_with("<svg xmlns=") && svg.ends_with("</svg>"));
        assert!(!svg.contains("script") && !svg.contains("Cuisine"));
        assert!(svg.contains("stroke-linecap:butt"), "the socket is drawn");
    }

    /// A circuit of three sockets, each placed with the board on the only level, in a named room.
    fn placed() -> Document {
        let mut doc = Document::new();
        let run = |doc: &mut Document, command: Command| apply(doc, &command).unwrap();
        let child = doc.differentials[1].id;
        run(
            &mut doc,
            Command::AddCircuit {
                differential: child,
            },
        );
        let circuit = doc.circuits[0].id;
        run(
            &mut doc,
            Command::RenameCircuit {
                circuit,
                name: "Prises <b>Cuisine</b>".into(),
            },
        );
        let (floor, board) = (doc.floors[0].id, doc.main_board());
        run(
            &mut doc,
            Command::RenameBoard {
                board,
                name: "Tableau <script>cave</script>".into(),
            },
        );
        run(
            &mut doc,
            Command::AddRoom {
                floor,
                name: "Salon <script>".into(),
                x: 300,
                y: 300,
            },
        );
        run(
            &mut doc,
            Command::Place {
                floor,
                what: Placed::Board { board },
                x: 100,
                y: 100,
                angle: 0,
            },
        );
        for i in 0..3 {
            run(
                &mut doc,
                Command::AddBranch {
                    circuit,
                    kind: "socket".into(),
                },
            );
            let point = doc.circuits[0].branches[i].items[0].id;
            run(
                &mut doc,
                Command::Place {
                    floor,
                    what: Placed::Point { point },
                    x: 200 + 60 * i as i32,
                    y: 200,
                    angle: 0,
                },
            );
        }
        doc
    }

    #[test]
    fn the_plan_picture_is_a_standalone_svg_without_typed_text() {
        let doc = placed();
        let picture = plan(&doc).unwrap();
        let svg = &picture.svg;
        let head = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {} {}"><style>"#,
            n(picture.width),
            n(picture.height)
        );
        assert!(svg.starts_with(&head) && svg.ends_with("</svg>"), "{svg}");
        assert!(
            svg.contains(&format!("</style>{PAPER}<")),
            "the paper the home screen takes out"
        );
        assert!(picture.width > 0.0 && picture.height > 0.0);
        // Nothing the user wrote: no room, no board name, no circuit name, no picture.
        for typed in ["script", "Salon", "Tableau", "cave", "Cuisine", "<image"] {
            assert!(!svg.contains(typed), "{typed}");
        }
        // The board is drawn, without its name; each socket with its computed label.
        assert_eq!(svg.matches(r#"<g class="sy""#).count(), 4);
        assert_eq!(svg.matches("<text class=\"l\"").count(), 3);
        for label in ["A1", "A2", "A3"] {
            assert!(svg.contains(&format!(">{label}</text>")), "{label}");
        }
        // The same drawing as the sheet of the dossier, which does write the names.
        let labels = labels::compute(&doc);
        let scene = plan::scene(&doc, &labels, &doc.floors[0], &Texts::new());
        let pages = layout::printed(&doc, &labels);
        let rows = crate::listing::rows(&doc, &labels);
        let sheets = dossier::sheets(&doc, &pages, &rows, &Texts::new());
        let sheet = sheets.last().unwrap();
        let symbols = |items: &[Item]| {
            items
                .iter()
                .filter(|i| matches!(i, Item::Symbol { .. }))
                .count()
        };
        let named = |items: &[Item], name: &str| {
            items
                .iter()
                .any(|i| matches!(i, Item::Text { text, .. } if text.contains(name)))
        };
        let items = dossier::plan_thumbnail(&scene);
        // The sheet also explains the board in its legend.
        assert_eq!(symbols(&items) + 1, symbols(&sheet.items));
        assert!(named(&sheet.items, "Salon") && named(&sheet.items, "Tableau"));
        assert!(!named(&items, "Salon") && !named(&items, "Tableau"));
    }

    #[test]
    fn a_label_is_escaped_and_a_level_with_nothing_placed_has_no_picture() {
        assert_eq!(escape("A1 & <b>"), "A1 &amp; &lt;b&gt;");
        let mut doc = placed();
        assert!(preview(&doc).plan.is_some());
        let ids: Vec<u32> = doc.floors[0].placements.iter().map(|p| p.id).collect();
        for placement in ids {
            apply(&mut doc, &Command::RemovePlacement { placement }).unwrap();
        }
        assert!(doc.floors.iter().all(|f| f.placements.is_empty()));
        assert!(plan(&doc).is_none());
        let p = preview(&doc);
        assert!(p.plan.is_none());
        assert!(p.stops.iter().all(|s| s.on == "diagram"));
        // A document without any circuit still shows its supply, and nothing else.
        let empty = preview(&Document::new());
        assert_eq!(empty.diagram.svg, svg(&Document::new()));
        let keys: Vec<&str> = empty.stops.iter().map(|s| s.key).collect();
        assert_eq!(keys, ["supply"]);
    }

    #[test]
    fn every_template_is_previewed_with_stops_inside_its_pictures_in_order() {
        let demo = crate::file::read(include_str!("../../../ui/src/lib/demo/demo.unifil")).unwrap();
        let mut docs: Vec<(String, Document)> = templates::TEMPLATES
            .iter()
            .map(|t| t.key)
            .chain([templates::EXAMPLE])
            .map(|key| {
                let mut doc = Document::new();
                templates::build(&mut doc, key, &Texts::new()).unwrap();
                (key.to_string(), doc)
            })
            .collect();
        docs.push(("demo".into(), demo));
        const ORDER: [(&str, &str); 5] = [
            ("diagram", "supply"),
            ("diagram", "breakers"),
            ("diagram", "points"),
            ("plan", "floor"),
            ("plan", "labels"),
        ];
        for (key, doc) in &docs {
            let p = preview(doc);
            assert_eq!(p.diagram.svg, svg(doc), "{key}");
            assert_eq!(p.plan, plan(doc), "{key}");
            let picture = p.plan.as_ref().unwrap_or_else(|| panic!("{key}: a plan"));
            assert!(
                picture.svg.contains(&format!(
                    r#"viewBox="0 0 {} {}""#,
                    n(picture.width),
                    n(picture.height)
                )),
                "{key}"
            );
            assert!(
                !picture.svg.contains("template.room."),
                "{key}: a room name"
            );
            let got: Vec<(&str, &str)> = p.stops.iter().map(|s| (s.on, s.key)).collect();
            let expected: Vec<(&str, &str)> =
                ORDER.iter().copied().filter(|o| got.contains(o)).collect();
            assert_eq!(got, expected, "{key}: the documented order, each stop once");
            for stop in &ORDER[..4] {
                assert!(got.contains(stop), "{key}: {stop:?}");
            }
            for s in &p.stops {
                let of = if s.on == "plan" { picture } else { &p.diagram };
                assert!(
                    s.x >= 0.0
                        && s.y >= 0.0
                        && s.w > 0.0
                        && s.h > 0.0
                        && s.x + s.w <= of.width + 0.01
                        && s.y + s.h <= of.height + 0.01,
                    "{key}: {s:?} in {} x {}",
                    of.width,
                    of.height
                );
            }
            // The whole level, then a closer look: never the whole picture again.
            let floor = p.stops.iter().find(|s| s.key == "floor").unwrap();
            assert_eq!(
                (floor.x, floor.y, floor.w, floor.h),
                (0.0, 0.0, picture.width, picture.height),
                "{key}"
            );
            for s in p.stops.iter().filter(|s| s.key != "floor") {
                let of = if s.on == "plan" { picture } else { &p.diagram };
                assert!(s.w * s.h < of.width * of.height, "{key}: {s:?}");
            }
        }
        // The example and the demonstration show the five stops.
        for (key, doc) in docs
            .iter()
            .filter(|(k, _)| k == "demo" || k == templates::EXAMPLE)
        {
            assert_eq!(preview(doc).stops.len(), 5, "{key}");
        }
    }
}
