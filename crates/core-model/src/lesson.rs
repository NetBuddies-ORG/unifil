//! The sheets shown by the section "Apprendre" of the home screen, and where each step and each word is found on them
//! (`Request::Lesson`). They are real sheets of the example project (`templates::EXAMPLE`), composed like any dossier
//! in the language of the interface; every frame is found in what the layout drew, never written for this project.
//! The open document is not read.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use crate::catalog;
use crate::command::CoreError;
use crate::dossier::{self, Item, Sheet, SheetPart, Texts};
use crate::labels::{self, Labels};
use crate::layout::{self, Scene};
use crate::listing;
use crate::model::{Circuit, Document, Id};
use crate::pdf::{self, Style};
use crate::symbols;
use crate::templates;

/// The keys of the frames, in the order of the screen: the steps, the check of the board, then the words.
pub const KEYS: [&str; 23] = [
    "step.1",
    "step.2",
    "step.3",
    "step.4",
    "step.5",
    "step.6",
    "step.7",
    "check",
    "unifilaire",
    "plan",
    "board",
    "circuit",
    "point",
    "light",
    "socket",
    "differential",
    "breaker",
    "rating",
    "section",
    "laying",
    "dedicated",
    "organism",
    "titleblock",
];

#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Lesson {
    /// The first sheet of the diagram, of the plan and of the board.
    pub sheets: Vec<Sheet>,
    /// The diagrams of these sheets (`Sheet::diagram`).
    pub pages: Vec<Scene>,
    pub symbols: BTreeMap<String, String>,
    /// One for each of `KEYS`; two for a step that compares two sheets.
    pub frames: Vec<Frame>,
}

/// A rectangle of `sheets[sheet]`, in its units. A frame as large as the sheet shows it whole.
#[cfg_attr(test, derive(ts_rs::TS))]
#[cfg_attr(test, ts(rename = "LessonFrame"))]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Frame {
    pub key: &'static str,
    pub sheet: usize,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// Left, top, right, bottom.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Area(f32, f32, f32, f32);

impl Area {
    fn sized(x: f32, y: f32, w: f32, h: f32) -> Area {
        Area(x, y, x + w, y + h)
    }
    fn with(self, o: Area) -> Area {
        Area(
            self.0.min(o.0),
            self.1.min(o.1),
            self.2.max(o.2),
            self.3.max(o.3),
        )
    }
    fn holds(&self, x: f32, y: f32) -> bool {
        x >= self.0 && x <= self.2 && y >= self.1 && y <= self.3
    }
}

fn around(areas: impl IntoIterator<Item = Area>) -> Option<Area> {
    areas.into_iter().reduce(Area::with)
}

/// Room left around what is framed, in units of the sheet.
const MARGIN: f32 = 3.0;
/// Size of the texts of a printed diagram, as `Unifilaire.svelte` and `pdf.rs` write them.
const TEXT: f32 = 11.0;

/// The area of a horizontal text of the diagram.
fn text_area(t: &layout::Text) -> Area {
    let w = pdf::text_width(&t.text, TEXT, Style::Regular);
    let x = match t.anchor {
        "middle" => t.x - w / 2.0,
        "end" => t.x - w,
        _ => t.x,
    };
    Area(x, t.y - TEXT * 0.8, x + w, t.y + TEXT * 0.25)
}

/// What the diagram draws of one circuit, in the units of the scene.
struct Column<'a> {
    circuit: &'a Circuit,
    /// From its breaker down to its last point.
    whole: Area,
    /// Its first numbered branch.
    point: Option<Area>,
    breaker: Option<Area>,
    rating: Option<Area>,
    section: Option<Area>,
    laying: Option<Area>,
}

fn column<'a>(scene: &Scene, circuit: &'a Circuit) -> Option<Column<'a>> {
    let hits = |t: &'static str| scene.hits.iter().filter(move |h| h.target.t == t);
    let area = |h: &layout::Hit| Area::sized(h.x, h.y, h.w, h.h);
    let own = area(hits("circuit").find(|h| h.target.id == circuit.id)?);
    let of_branch = |id: Id| {
        let branch = circuit.branches.iter().find(|b| b.id == id);
        around(
            hits("branch")
                .chain(hits("device"))
                .filter(|h| h.target.id == id)
                .chain(hits("point").filter(|h| {
                    branch.is_some_and(|b| b.items.iter().any(|p| p.id == h.target.id))
                }))
                .map(area),
        )
    };
    let whole = around(
        circuit
            .branches
            .iter()
            .filter_map(|b| of_branch(b.id))
            .chain([own]),
    )?;
    let contact = scene
        .symbols
        .iter()
        .filter(|s| s.kind == "contact")
        .map(|s| (s.x + 20.0, s.y))
        .chain(scene.contacts.iter().map(|c| (c.x, c.y)))
        .find(|(x, y)| own.holds(*x, *y + 10.0));
    let beside = |t: &&layout::Text| {
        !t.vertical
            && contact.is_some_and(|(x, y)| own.holds(t.x, t.y) && t.x > x && t.y <= y + 32.0)
    };
    let rated = format!("{:?}{}", circuit.curve, circuit.breaker_a);
    let rating = scene
        .texts
        .iter()
        .filter(beside)
        .find(|t| t.text == rated)
        .map(text_area);
    let breaker = contact.and_then(|(x, y)| {
        around(
            scene
                .texts
                .iter()
                .filter(beside)
                .map(text_area)
                .chain([Area(x - 12.0, y, x + 2.0, y + 30.0)]),
        )
    });
    let section = scene
        .texts
        .iter()
        .find(|t| t.vertical && own.holds(t.x, t.y))
        .map(|t| {
            let half = pdf::text_width(&t.text, TEXT, Style::Regular) / 2.0;
            Area(t.x - TEXT * 0.8, t.y - half, t.x + TEXT * 0.25, t.y + half)
        });
    // The marks are drawn for a horizontal wire, 40 long, and turned a quarter turn: they stand left of the wire.
    let laying = scene
        .symbols
        .iter()
        .find(|s| s.vertical && s.kind.starts_with("laying_") && own.holds(s.x, s.y))
        .map(|s| Area(s.x - 16.0, s.y - 20.0, s.x, s.y + 20.0));
    Some(Column {
        circuit,
        whole,
        point: circuit
            .branches
            .iter()
            .find(|b| b.loads().next().is_some())
            .and_then(|b| of_branch(b.id)),
        breaker,
        rating,
        section,
        laying,
    })
}

/// A symbol of the plan sheet and its label.
struct Mark<'a> {
    key: &'a str,
    label: &'a str,
    area: Area,
}

/// The labelled symbols of the plan sheet: each symbol is followed by its label (`dossier::plan_drawing`); those of
/// the legend are followed by a name.
fn marks<'a>(sheet: &'a Sheet, labels: &'a Labels) -> Vec<Mark<'a>> {
    let known: BTreeSet<&str> = labels.points.values().map(String::as_str).collect();
    sheet
        .items
        .windows(2)
        .filter_map(|pair| match pair {
            [Item::Symbol {
                x, y, scale, key, ..
            }, Item::Text {
                x: lx,
                y: ly,
                text,
                size,
                anchor,
                ..
            }] if !text.is_empty() && known.contains(text.as_str()) => {
                let w = pdf::text_width(text, *size, Style::Bold);
                let left = match *anchor {
                    "middle" => lx - w / 2.0,
                    "end" => lx - w,
                    _ => *lx,
                };
                Some(Mark {
                    key: key.split([':', '/']).next().unwrap_or(key),
                    label: text,
                    area: Area::sized(*x, *y, 40.0 * scale, 40.0 * scale).with(Area(
                        left,
                        ly - size * 0.8,
                        left + w,
                        ly + size * 0.25,
                    )),
                })
            }
            _ => None,
        })
        .collect()
}

pub fn lesson(texts: &Texts) -> Result<Lesson, CoreError> {
    let mut doc = Document::new();
    templates::build(&mut doc, templates::EXAMPLE, texts)?;
    // The board sheet is printed only on request.
    doc.meta.dossier_labels = true;
    let labels = labels::compute(&doc);
    let mut pages = layout::printed(&doc, &labels);
    let rows = listing::rows(&doc, &labels);
    let all = dossier::sheets(&doc, &pages, &rows, texts);
    let first = |part| {
        all.iter()
            .find(|s| s.part == part)
            .cloned()
            .ok_or(CoreError::InvalidValue)
    };
    let sheets = vec![
        first(SheetPart::Diagram)?,
        first(SheetPart::Plan)?,
        first(SheetPart::Boards)?,
    ];
    pages.truncate(1);
    let frames = frames(&doc, &labels, &sheets, &pages[0]);
    Ok(Lesson {
        sheets,
        pages,
        symbols: symbols::for_document(&doc),
        frames,
    })
}

fn frames(doc: &Document, labels: &Labels, sheets: &[Sheet], scene: &Scene) -> Vec<Frame> {
    const DIAGRAM: usize = 0;
    const PLAN: usize = 1;
    const BOARD: usize = 2;
    let mut out: Vec<Frame> = Vec::new();
    let mut put = |key: &'static str, sheet: usize, area: Option<Area>| {
        let Some(Area(x0, y0, x1, y1)) = area else {
            return;
        };
        let (w, h) = (sheets[sheet].width, sheets[sheet].height);
        let (x0, y0) = ((x0 - MARGIN).clamp(0.0, w), (y0 - MARGIN).clamp(0.0, h));
        let (x1, y1) = ((x1 + MARGIN).clamp(0.0, w), (y1 + MARGIN).clamp(0.0, h));
        out.push(Frame {
            key,
            sheet,
            x: x0,
            y: y0,
            w: x1 - x0,
            h: y1 - y0,
        });
    };
    let whole = |sheet: usize| Some(Area(0.0, 0.0, sheets[sheet].width, sheets[sheet].height));
    // From the scene to its sheet.
    let on_sheet = |a: Area| {
        sheets[DIAGRAM].diagram.map(|p| {
            let (kx, ky) = (p.w / scene.width, p.h / scene.height);
            Area(
                p.x + a.0 * kx,
                p.y + a.1 * ky,
                p.x + a.2 * kx,
                p.y + a.3 * ky,
            )
        })
    };
    let marks = marks(&sheets[PLAN], labels);
    let columns: Vec<Column> = doc
        .ordered_circuits()
        .into_iter()
        .filter_map(|c| column(scene, c))
        .collect();
    let on_plan = |c: &Circuit| {
        let own: BTreeSet<&str> = c
            .branches
            .iter()
            .flat_map(|b| b.loads())
            .filter_map(|p| labels.points.get(&p.id).map(String::as_str))
            .collect();
        let found: Vec<&Mark> = marks.iter().filter(|m| own.contains(m.label)).collect();
        let shown: BTreeSet<&str> = found.iter().map(|m| m.label).collect();
        (shown.len(), around(found.iter().map(|m| m.area)))
    };
    // The circuit shown: the one with the most numbers on both sheets, the first of them.
    let shown = columns
        .iter()
        .map(|c| (on_plan(c.circuit), c))
        .reduce(|best, next| if next.0 .0 > best.0 .0 { next } else { best });
    let part = |of: fn(&Column) -> Option<Area>| {
        shown.as_ref().and_then(|(_, c)| of(c)).and_then(on_sheet)
    };
    // A kind of element: on the diagram if it is there, else on the plan.
    let kind = |is: fn(&catalog::Kind) -> bool| {
        let found = scene.hits.iter().find(|h| {
            h.target.t == "point"
                && doc
                    .point(h.target.id)
                    .and_then(|p| catalog::kind(&p.kind))
                    .is_some_and(is)
        });
        match found {
            Some(h) => (DIAGRAM, on_sheet(Area::sized(h.x, h.y, h.w, h.h))),
            None => (
                PLAN,
                marks
                    .iter()
                    .find(|m| catalog::kind(m.key).is_some_and(is))
                    .map(|m| m.area),
            ),
        }
    };
    let cells = dossier::title_cells(&sheets[DIAGRAM]);
    let cell = |i: usize| cells.get(i).map(|&(x, y, w, h)| Area::sized(x, y, w, h));
    let block = around((0..cells.len()).filter_map(cell));

    put("step.1", DIAGRAM, whole(DIAGRAM));
    put("step.2", DIAGRAM, part(|c| Some(c.whole)));
    put("step.3", PLAN, whole(PLAN));
    put("step.4", DIAGRAM, part(|c| Some(c.whole)));
    put(
        "step.4",
        PLAN,
        shown.as_ref().and_then(|((_, area), _)| *area),
    );
    put("step.5", DIAGRAM, block);
    // The person in charge of the works, then the inspection body: each has a line to sign on.
    put(
        "step.6",
        DIAGRAM,
        around([cell(1), cell(2)].into_iter().flatten()),
    );
    put("step.7", DIAGRAM, cell(3));
    put("check", BOARD, whole(BOARD));
    put("unifilaire", DIAGRAM, whole(DIAGRAM));
    put("plan", PLAN, whole(PLAN));
    put("board", BOARD, whole(BOARD));
    put("circuit", DIAGRAM, part(|c| Some(c.whole)));
    put("point", DIAGRAM, part(|c| c.point));
    let (sheet, area) = kind(|k| k.light);
    put("light", sheet, area);
    let (sheet, area) = kind(|k| k.socket);
    put("socket", sheet, area);
    let differential = scene.hits.iter().find(|h| h.target.t == "differential");
    put(
        "differential",
        DIAGRAM,
        differential.and_then(|h| on_sheet(Area::sized(h.x, h.y, h.w, h.h))),
    );
    put("breaker", DIAGRAM, part(|c| c.breaker));
    put("rating", DIAGRAM, part(|c| c.rating));
    put("section", DIAGRAM, part(|c| c.section));
    put("laying", DIAGRAM, part(|c| c.laying));
    let dedicated = columns.iter().find(|c| {
        c.circuit
            .items()
            .any(|p| catalog::kind(&p.kind).is_some_and(|k| k.dedicated))
    });
    put(
        "dedicated",
        DIAGRAM,
        dedicated.and_then(|c| on_sheet(c.whole)),
    );
    put("organism", DIAGRAM, cell(2));
    put("titleblock", DIAGRAM, block);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one<'a>(l: &'a Lesson, key: &str) -> &'a Frame {
        l.frames.iter().find(|f| f.key == key).unwrap()
    }
    fn inside(a: &Frame, b: &Frame) -> bool {
        a.sheet == b.sheet
            && a.x >= b.x - 0.1
            && a.y >= b.y - 0.1
            && a.x + a.w <= b.x + b.w + 0.1
            && a.y + a.h <= b.y + b.h + 0.1
    }

    #[test]
    fn every_step_and_word_is_found_on_its_sheet() {
        let l = lesson(&Texts::new()).unwrap();
        assert_eq!(
            l.sheets.iter().map(|s| s.part).collect::<Vec<_>>(),
            [SheetPart::Diagram, SheetPart::Plan, SheetPart::Boards]
        );
        assert_eq!(l.sheets[0].diagram.unwrap().page, 0);
        for key in KEYS {
            let n = l.frames.iter().filter(|f| f.key == key).count();
            assert_eq!(n, if key == "step.4" { 2 } else { 1 }, "{key}");
        }
        assert_eq!(l.frames.len(), KEYS.len() + 1);
        for f in &l.frames {
            let s = &l.sheets[f.sheet];
            assert!(f.w > 8.0 && f.h > 8.0, "{f:?}");
            assert!(
                f.x >= 0.0 && f.y >= 0.0 && f.x + f.w <= s.width && f.y + f.h <= s.height,
                "{f:?}"
            );
        }
        // No picture: the screen has none to show for a project that is not open.
        assert!(!l
            .sheets
            .iter()
            .any(|s| s.items.iter().any(|i| matches!(i, Item::Image { .. }))));
    }

    #[test]
    fn a_word_is_framed_inside_what_it_is_a_part_of() {
        let l = lesson(&Texts::new()).unwrap();
        let circuit = one(&l, "circuit");
        for key in ["point", "breaker", "section", "laying"] {
            assert!(inside(one(&l, key), circuit), "{key}");
        }
        assert!(inside(one(&l, "rating"), one(&l, "breaker")));
        for key in ["organism", "step.6", "step.7"] {
            assert!(inside(one(&l, key), one(&l, "titleblock")), "{key}");
        }
        assert!(one(&l, "step.6").w > one(&l, "organism").w);
        // The two frames of the comparison: the same circuit on the diagram and on the plan.
        let both: Vec<_> = l.frames.iter().filter(|f| f.key == "step.4").collect();
        assert_eq!((both[0].sheet, both[1].sheet), (0, 1));
        assert!(both[1].w < l.sheets[1].width / 2.0, "a look, not the plan");
    }
}
