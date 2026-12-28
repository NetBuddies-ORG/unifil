//! The printed dossier, sheet by sheet: frame, title, diagram placement, legend, list of circuits and
//! title block. The preview on screen and the PDF both draw these sheets, so they cannot disagree.
//! Geometry ported from `ui/src/lib/Dossier.svelte`. Units: 1123 x 794 per sheet (A4 or A3 landscape).
//!
//! Texts come from the interface (`Request::Texts`): the core never writes a sentence itself, it only
//! fills in the translations it was given, so that it can measure them and cut what does not fit.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::album::Kept;
use crate::layout::Scene;
use crate::listing::Row;
use crate::model::Document;
use crate::pdf::{self, Style};
use crate::plan;

pub type Texts = BTreeMap<String, String>;

pub const W: f32 = 1123.0;
pub const H: f32 = 794.0;
/// Top of the title block.
const CY: f32 = 650.0;
const AREA_W: f32 = W - 60.0;
const ROWS_PER_PAGE: usize = 22;
const ROW_H: f32 = 22.0;
const COLS: [f32; 7] = [0.0, 55.0, 270.0, 420.0, 510.0, 625.0, 730.0];
const HEAD: [&str; 7] = [
    "list.letter",
    "list.circuit",
    "list.differential",
    "list.breaker",
    "list.cable",
    "list.laying",
    "list.content",
];

pub const INK: &str = "#1b2330";
const PAPER: &str = "#ffffff";
const CAPTION: &str = "#5d6878";
/// Walls, doors, windows and stairs on the plan sheet: a landmark, grey so that the electrical symbols stand out
/// (12 November 2026, `docs/04-ux.md`). Furniture, lighter still.
const BUILDING: &str = CAPTION;
/// Inside of a wall: its two faces are fine lines, not a solid block (23 December 2026).
const WALL_FILL: &str = "#e3e7ec";
const WALL_LINE: f32 = 0.8;
const OPENING_DASH: &str = "#7b8594";
const FURNITURE: &str = "#9aa3b0";
const SIGN_LINE: &str = "#9aa3af";
const HEAD_FILL: &str = "#eef1f5";
const ROW_LINE: &str = "#c9ced6";

/// The part of the dossier a sheet belongs to, for its table of contents on the screen.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SheetPart {
    Diagram,
    List,
    Plan,
    Boards,
    Pictures,
}

/// One printed sheet.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Sheet {
    pub part: SheetPart,
    pub width: f32,
    pub height: f32,
    /// Where the diagram of `View::pages[page]` goes on this sheet, if it carries one.
    #[cfg_attr(test, ts(optional))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub diagram: Option<Placement>,
    pub items: Vec<Item>,
}

#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(test, ts(rename = "DossierPlacement"))]
pub struct Placement {
    pub page: usize,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// What a sheet is made of, besides the diagram. Colours are `#rrggbb`.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum Item {
    Rect {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        stroke: Option<&'static str>,
        fill: Option<&'static str>,
        width: f32,
    },
    Line {
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        color: &'static str,
        width: f32,
    },
    /// `rotate` in degrees around (x, y).
    Text {
        x: f32,
        y: f32,
        text: String,
        size: f32,
        bold: bool,
        #[cfg_attr(test, ts(type = "'start' | 'middle' | 'end'"))]
        anchor: &'static str,
        color: &'static str,
        rotate: f32,
    },
    /// A drawing of `symbols::upright`, its 40 x 40 box placed at (x, y), turned by `rotate` degrees (clockwise)
    /// around its centre.
    Symbol {
        x: f32,
        y: f32,
        scale: f32,
        key: String,
        rotate: f32,
    },
    /// Polylines drawn with one pen: the furniture and the thin walls of a position plan.
    Strokes {
        lines: Vec<Vec<[f32; 2]>>,
        color: &'static str,
        width: f32,
        dashed: bool,
    },
    /// A coloured zone of a position plan: a polygon filled half-transparent (format 20).
    Zone {
        points: Vec<[f32; 2]>,
        fill: &'static str,
    },
    /// A picture laid on a position plan, by its key (format 20): centred on (x, y), `w` by `h`, turned by `rotate`
    /// degrees clockwise, drawn the other way round when `mirror`.
    Image {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        rotate: f32,
        mirror: bool,
        picture: String,
    },
}

/// The translation of `key` with `{name}` replaced, or the key itself when the interface did not give it.
pub fn tr(texts: &Texts, key: &str, params: &[(&str, String)]) -> String {
    let mut s = texts.get(key).cloned().unwrap_or_else(|| key.to_string());
    for (name, value) in params {
        s = s.replace(&format!("{{{name}}}"), value);
    }
    s
}

/// Cuts `text` with an ellipsis so that it fits `max` units at this size.
pub fn fit(text: &str, size: f32, style: Style, max: f32) -> String {
    if pdf::text_width(text, size, style) <= max {
        return text.to_string();
    }
    let mut chars: Vec<char> = text.chars().collect();
    while !chars.is_empty() {
        chars.pop();
        let candidate: String = chars.iter().collect::<String>().trim_end().to_string() + "…";
        if pdf::text_width(&candidate, size, style) <= max {
            return candidate;
        }
    }
    String::new()
}

struct Page<'a> {
    items: Vec<Item>,
    texts: &'a Texts,
}

impl Page<'_> {
    fn text(&mut self, x: f32, y: f32, text: String, size: f32, bold: bool, color: &'static str) {
        self.items.push(Item::Text {
            x,
            y,
            text,
            size,
            bold,
            anchor: "start",
            color,
            rotate: 0.0,
        });
    }
    fn rect(
        &mut self,
        bounds: (f32, f32, f32, f32),
        stroke: Option<&'static str>,
        fill: Option<&'static str>,
        width: f32,
    ) {
        let (x, y, w, h) = bounds;
        self.items.push(Item::Rect {
            x,
            y,
            w,
            h,
            stroke,
            fill,
            width,
        });
    }
    fn line(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, color: &'static str) {
        self.items.push(Item::Line {
            x1,
            y1,
            x2,
            y2,
            color,
            width: 1.0,
        });
    }
    fn t(&self, key: &str, params: &[(&str, String)]) -> String {
        tr(self.texts, key, params)
    }
}

/// All the sheets of the dossier: the diagram sheets, the list of circuits, then the position plan of each
/// level that has something placed (an installation whose plan is not started prints as before).
pub fn sheets(doc: &Document, pages: &[Scene], rows: &[Row], texts: &Texts) -> Vec<Sheet> {
    sheets_with(doc, pages, rows, texts, &[])
}

/// The same sheets, ended by the pictures of the 3D view (`album`) when there are some.
pub fn sheets_with(
    doc: &Document,
    pages: &[Scene],
    rows: &[Row],
    texts: &Texts,
    shots: &[Kept],
) -> Vec<Sheet> {
    let lists: Vec<&[Row]> = if rows.is_empty() {
        vec![&[]]
    } else {
        rows.chunks(ROWS_PER_PAGE).collect()
    };
    let labels = crate::labels::compute(doc);
    let plans: Vec<(&crate::model::Floor, plan::PlanScene)> = doc
        .floors
        .iter()
        .filter(|f| !f.placements.is_empty())
        .map(|f| (f, plan::scene(doc, &labels, f, texts)))
        .collect();
    // One sheet per level, or two when lighting is printed apart and the level has both: each keeps the scale of
    // the whole level, so that the two sheets lie one on the other.
    let plan_sheets: Vec<(&crate::model::Floor, &plan::PlanScene, Option<Part>)> = plans
        .iter()
        .flat_map(|(f, s)| {
            // A level split only when each sheet has something of its own; else one sheet, as before.
            let parts = if doc.meta.dossier_split_lights {
                let only = |part: Part| {
                    f.placements
                        .iter()
                        .any(|p| part.keeps(doc, p.what) && !part.other().keeps(doc, p.what))
                };
                if only(Part::Rest) && only(Part::Lighting) {
                    vec![Some(Part::Lighting), Some(Part::Rest)]
                } else {
                    vec![None]
                }
            } else {
                vec![None]
            };
            parts.into_iter().map(move |part| (*f, s, part))
        })
        .collect();
    let boards = if doc.meta.board_sheets() {
        boards(doc, &labels, texts)
    } else {
        Vec::new()
    };
    let board_count: usize = boards.iter().map(|(_, pages)| pages.len()).sum();
    let views = album_views(doc, shots);
    let before = pages.len() + lists.len() + plan_sheets.len() + board_count;
    let total = before + views.len();
    let mut out = Vec::with_capacity(total);

    for (i, scene) in pages.iter().enumerate() {
        let mut p = Page {
            items: Vec::new(),
            texts,
        };
        let mut title = if pages.len() > 1 {
            p.t(
                "dossier.diagramN",
                &[
                    ("n", (i + 1).to_string()),
                    ("total", pages.len().to_string()),
                ],
            )
        } else {
            p.t("dossier.diagram", &[])
        };
        if !pages[i].board.is_empty() {
            title = format!("{title} · {}", pages[i].board);
        }
        p.text(34.0, 46.0, title, 17.0, true, INK);
        let legend = legend_rows(&scene.legend, texts);
        let lh = legend_block(&mut p, &legend);
        // The diagram fills the space between the title and the legend, never enlarged more than 1.25 times.
        let area_h = CY - 80.0 - lh;
        let k = (AREA_W / scene.width).min(area_h / scene.height).min(1.25);
        let diagram = Placement {
            page: i,
            x: 30.0 + (AREA_W - scene.width * k) / 2.0,
            y: 62.0 + (area_h - scene.height * k) / 2.0,
            w: scene.width * k,
            h: scene.height * k,
        };
        title_block(&mut p, doc, i + 1, total);
        out.push(Sheet {
            part: SheetPart::Diagram,
            width: W,
            height: H,
            diagram: Some(diagram),
            items: p.items,
        });
    }

    for (i, rows) in lists.iter().enumerate() {
        let mut p = Page {
            items: Vec::new(),
            texts,
        };
        let title = if lists.len() > 1 {
            p.t(
                "dossier.listN",
                &[
                    ("n", (i + 1).to_string()),
                    ("total", lists.len().to_string()),
                ],
            )
        } else {
            p.t("dossier.list", &[])
        };
        p.text(34.0, 46.0, title, 17.0, true, INK);
        let (x0, y0) = (30.0, 62.0);
        p.rect((x0, y0, AREA_W, ROW_H), None, Some(HEAD_FILL), 1.0);
        for (j, head) in HEAD.iter().enumerate() {
            let text = fit(&p.t(head, &[]), 11.0, Style::Bold, column_w(j));
            p.text(x0 + COLS[j] + 6.0, y0 + 15.0, text, 11.0, true, INK);
        }
        for (k, row) in rows.iter().enumerate() {
            let y = y0 + ROW_H * (k + 1) as f32;
            p.line(x0, y, x0 + AREA_W, y, ROW_LINE);
            for (j, cell) in cells(row, texts).into_iter().enumerate() {
                let (size, bold) = if j == 0 { (11.5, true) } else { (11.5, false) };
                let text = fit(
                    &cell,
                    size,
                    if bold { Style::Bold } else { Style::Regular },
                    column_w(j),
                );
                p.text(x0 + COLS[j] + 6.0, y + 15.0, text, size, bold, INK);
            }
        }
        p.rect(
            (x0, y0, AREA_W, ROW_H * (rows.len() + 1) as f32),
            Some(INK),
            None,
            1.0,
        );
        title_block(&mut p, doc, pages.len() + i + 1, total);
        out.push(Sheet {
            part: SheetPart::List,
            width: W,
            height: H,
            diagram: None,
            items: p.items,
        });
    }

    for (i, (floor, scene, part)) in plan_sheets.iter().enumerate() {
        let mut p = Page {
            items: Vec::new(),
            texts,
        };
        // A level never named is the ground floor, said only once there are several levels to tell apart.
        let name = if floor.name.is_empty() && doc.floors.len() > 1 {
            p.t("floor.default", &[])
        } else {
            floor.name.clone()
        };
        let mut title = if name.is_empty() {
            p.t("dossier.plan", &[])
        } else {
            format!("{} · {}", p.t("dossier.plan", &[]), name)
        };
        // Each of the two sheets says what it shows and that the level has two: one alone is never taken for the
        // whole plan (avis de l'expert RGIE du 14 décembre 2026).
        if let Some(part) = part {
            let n = if *part == Part::Lighting { 1 } else { 2 };
            title = format!("{title} · {} ({n}/2)", p.t(part.title(), &[]));
        }
        p.text(34.0, 46.0, title, 17.0, true, INK);
        let keep = |w: crate::model::Placed| part.is_none_or(|part| part.keeps(doc, w));
        let legend = legend_rows(&plan::legend_where(doc, floor, keep), texts);
        legend_block(&mut p, &legend);
        plan_drawing(&mut p, scene, &keep, false);
        common_earth_note(&mut p, doc);
        title_block(&mut p, doc, pages.len() + lists.len() + i + 1, total);
        out.push(Sheet {
            part: SheetPart::Plan,
            width: W,
            height: H,
            diagram: None,
            items: p.items,
        });
    }

    push_boards(&mut out, doc, texts, &boards, total);
    for (i, view) in views.iter().enumerate() {
        out.push(album_sheet(doc, view, texts, before + i + 1, total));
    }
    out
}

type BoardSheets = Vec<(crate::board_view::BoardFace, Vec<Vec<LabelStrip>>)>;

/// Every board, with the strips of each of its sheets.
fn boards(doc: &Document, labels: &crate::labels::Labels, texts: &Texts) -> BoardSheets {
    crate::board_view::faces(doc, labels)
        .into_iter()
        .map(|f| {
            let pages = board_pages(&f, texts, doc.meta.a3);
            (f, pages)
        })
        .collect()
}

fn push_boards(
    out: &mut Vec<Sheet>,
    doc: &Document,
    texts: &Texts,
    boards: &BoardSheets,
    total: usize,
) {
    for (face, pages) in boards {
        for (k, strips) in pages.iter().enumerate() {
            let mut p = Page {
                items: Vec::new(),
                texts,
            };
            board_sheet(&mut p, face, strips, doc.meta.a3, (k + 1, pages.len()));
            title_block(&mut p, doc, out.len() + 1, total);
            out.push(Sheet {
                part: SheetPart::Boards,
                width: W,
                height: H,
                diagram: None,
                items: p.items,
            });
        }
    }
}

/// The labels of the boards alone, numbered on their own: what one prints again after moving a breaker.
pub fn label_sheets(doc: &Document, texts: &Texts) -> Vec<Sheet> {
    let boards = boards(doc, &crate::labels::compute(doc), texts);
    let total = boards.iter().map(|(_, pages)| pages.len()).sum();
    let mut out = Vec::with_capacity(total);
    push_boards(&mut out, doc, texts, &boards, total);
    out
}

/// One page of the pictures at the end of the dossier: a level by day, or a room by day and, with a lamp, by night.
struct AlbumView<'a> {
    floor: &'a crate::model::Floor,
    room: Option<&'a crate::model::Room>,
    day: &'a Kept,
    night: Option<&'a Kept>,
}

/// The pages of the pictures, in the order of the levels and of their rooms. A picture of something that is no longer
/// there has no page.
fn album_views<'a>(doc: &'a Document, shots: &'a [Kept]) -> Vec<AlbumView<'a>> {
    let mut views = Vec::new();
    for floor in &doc.floors {
        for room in std::iter::once(None).chain(floor.rooms.iter().map(Some)) {
            let find = |night: bool| {
                shots.iter().find(|s| {
                    s.floor == floor.id && s.room == room.map(|r| r.id) && s.night == night
                })
            };
            if let Some(day) = find(false) {
                views.push(AlbumView {
                    floor,
                    room,
                    day,
                    night: find(true),
                });
            }
        }
    }
    views
}

/// Upright when the page carries two pictures, one above the other; lying down with only one. No title block nor
/// signature: these pages are a bonus for the client, not part of what the inspection body signs.
fn album_sheet(doc: &Document, view: &AlbumView, texts: &Texts, n: usize, total: usize) -> Sheet {
    let (w, h) = if view.night.is_some() { (H, W) } else { (W, H) };
    let mut p = Page {
        items: Vec::new(),
        texts,
    };
    let margin = 50.0;
    let area_w = w - 2.0 * margin;
    let level = if view.floor.name.is_empty() && doc.floors.len() > 1 {
        p.t("floor.default", &[])
    } else {
        view.floor.name.clone()
    };
    let album = p.t("dossier.album", &[]);
    let (title, under) = match view.room {
        Some(room) if !room.name.is_empty() => (room.name.clone(), level),
        Some(_) => (album, level),
        None => (album, level),
    };
    let title = fit(&title, 24.0, Style::Bold, area_w);
    p.text(margin, 58.0, title, 24.0, true, INK);
    let under = fit(&under, 13.0, Style::Regular, area_w);
    p.text(margin, 78.0, under, 13.0, false, CAPTION);
    let foot = h - 40.0;
    // A room without a window has one picture, its lamps lit: its caption says so.
    let by_day = if view.day.lit {
        "dossier.albumDayLit"
    } else {
        "dossier.albumDay"
    };
    let shots: Vec<(&Kept, Option<&str>)> = match (view.room, view.night) {
        (None, _) => vec![(view.day, None)],
        (Some(_), None) => vec![(view.day, Some(by_day))],
        (Some(_), Some(night)) => vec![
            (view.day, Some(by_day)),
            (night, Some("dossier.albumNight")),
        ],
    };
    // Each picture as large as its share of the page allows, its caption under it.
    let (top, caption) = (94.0, 34.0);
    let share = (foot - 16.0 - top) / shots.len() as f32;
    for (i, (shot, says)) in shots.into_iter().enumerate() {
        let (pw, ph) = (shot.width as f32, shot.height as f32);
        let k = (area_w / pw).min((share - caption) / ph);
        let y = top + share * i as f32;
        p.items.push(Item::Image {
            x: w / 2.0,
            y: y + ph * k / 2.0,
            w: pw * k,
            h: ph * k,
            rotate: 0.0,
            mirror: false,
            picture: shot.picture.clone(),
        });
        if let Some(says) = says {
            let text = p.t(says, &[]);
            p.text(
                (w - pw * k) / 2.0,
                y + ph * k + 18.0,
                text,
                13.0,
                false,
                INK,
            );
        }
    }
    let note = p.t("dossier.albumNote", &[]);
    p.text(margin, foot, note, 11.0, false, CAPTION);
    let page = p.t(
        "block.page",
        &[("n", n.to_string()), ("total", total.to_string())],
    );
    p.items.push(Item::Text {
        x: w - margin,
        y: foot,
        text: page,
        size: 11.0,
        bold: false,
        anchor: "end",
        color: CAPTION,
        rotate: 0.0,
    });
    Sheet {
        part: SheetPart::Pictures,
        width: w,
        height: h,
        diagram: None,
        items: p.items,
    }
}

/// Writes the legend rows above the title block and answers the height they take.
fn legend_block(p: &mut Page, legend: &[Vec<(String, String, f32)>]) -> f32 {
    if legend.is_empty() {
        return 0.0;
    }
    let lh = legend.len() as f32 * 24.0 + 8.0;
    let y0 = CY - lh;
    let head = p.t("dossier.legend", &[]);
    p.text(34.0, y0 + 15.0, head, 13.0, true, INK);
    for (r, row) in legend.iter().enumerate() {
        for (key, name, x) in row {
            let y = y0 + r as f32 * 24.0;
            p.items.push(Item::Symbol {
                x: *x,
                y,
                scale: 0.55,
                key: key.clone(),
                rotate: 0.0,
            });
            p.text(x + 27.0, y + 15.0, name.clone(), 11.5, false, INK);
        }
    }
    lh
}

/// Scales a plan may be printed at: the largest drawing that fits is chosen, so the sheet can state its scale
/// (a plan is drawn "à l'échelle", chapter 2.12; the text fixes none).
const SCALES: [u32; 12] = [20, 25, 50, 75, 100, 125, 150, 200, 250, 300, 400, 500];
/// One of the two sheets of a level whose lighting is printed apart (`Meta::dossier_split_lights`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    Lighting,
    Rest,
}

impl Part {
    fn keeps(self, doc: &Document, what: crate::model::Placed) -> bool {
        let (lighting, rest) = plan::on_sheets(doc, what);
        match self {
            Part::Lighting => lighting,
            Part::Rest => rest,
        }
    }

    fn other(self) -> Part {
        match self {
            Part::Lighting => Part::Rest,
            Part::Rest => Part::Lighting,
        }
    }

    fn title(self) -> &'static str {
        match self {
            Part::Lighting => "dossier.planLighting",
            Part::Rest => "dossier.planRest",
        }
    }
}

/// Size of a label written by a symbol, in sheet units; larger symbols get a slightly larger label.
const PLAN_LABEL: f32 = 9.5;
/// Size of a room name, in sheet units.
const PLAN_ROOM: f32 = 11.5;
const PLAN_MARGIN_CM: i32 = 40;

/// Height of the legend rows above the title block.
fn legend_height(rows: usize) -> f32 {
    if rows == 0 {
        0.0
    } else {
        rows as f32 * 24.0 + 8.0
    }
}

/// How `floor` is printed, and the size on the plan of what keeps one size on paper: the screen shows the plan
/// at these sizes (`docs/adr/0040-plan-a-l-echelle-du-papier.md`). The sheet is framed with symbols of
/// `SymbolSize::cm`, so that the scale does not depend on the size it sets.
pub fn plan_print(
    doc: &Document,
    floor: &crate::model::Floor,
    texts: &Texts,
) -> (plan::PrintLayout, plan::PlanSizes) {
    let a3 = doc.meta.a3;
    let area_h = CY - 80.0 - legend_height(legend_rows(&plan::legend(doc, floor), texts).len());
    let b = plan::bounds_with(floor, PLAN_MARGIN_CM, doc.meta.symbol_size.cm());
    let (bw, bh) = (b.w.max(1) as f32, b.h.max(1) as f32);
    // Sheet units per centimetre of paper: the sheet is 29.7 cm wide on A4, 42 cm on A3.
    let per_cm = W / if a3 { 42.0 } else { 29.7 };
    let fits = |k: f32| bw * k <= AREA_W && bh * k <= area_h;
    let (k, scale) = match SCALES.iter().find(|n| fits(per_cm / **n as f32)) {
        Some(n) => (per_cm / *n as f32, Some(*n)),
        // Larger than 1 : 500 would allow: fitted, without a round scale to state.
        None => ((AREA_W / bw).min(area_h / bh), None),
    };
    let (cx, cy) = (b.x as f32 + bw / 2.0, b.y as f32 + bh / 2.0);
    let (sw, sh) = (AREA_W / k, area_h / k);
    // The labels follow the symbols: `PLAN_LABEL` for a symbol of 7 mm, in proportion for the others.
    let label = PLAN_LABEL * doc.meta.symbol_size.paper_mm() / 7.0;
    (
        plan::PrintLayout {
            scale,
            paper: if a3 { "A3" } else { "A4" },
            k,
            sheet: [cx - sw / 2.0, cy - sh / 2.0, sw, sh],
            drawing: b,
        },
        plan::PlanSizes {
            symbol: doc.meta.symbol_size.paper_mm() * per_cm / 10.0 / k,
            label: label / k,
            room: PLAN_ROOM / k,
            room_dy: 4.0 / k,
        },
    )
}

/// 5.4.2.1 c.2 7°: the plan mentions a shared earth and where its common disconnector stands, under the scale.
fn common_earth_note(p: &mut Page, doc: &Document) {
    if !doc.supply.common_earth {
        return;
    }
    let mut text = p.t("diagram.common_earth", &[]);
    if !doc.supply.common_earth_switch.is_empty() {
        text = format!("{text} {}", doc.supply.common_earth_switch);
    }
    p.items.push(Item::Text {
        x: W - 34.0,
        y: 58.0,
        text,
        size: 10.0,
        bold: false,
        anchor: "end",
        color: CAPTION,
        rotate: 0.0,
    });
}

/// One level as its sheet draws it, alone, for the picture of the home screen (`thumbnail::plan`): the same
/// drawing as `plan_drawing`, from the corner of what is drawn (`PrintLayout::drawing`), without the scale and
/// without anything the user wrote or brought (the pictures, the room names and the name of a board).
pub(crate) fn plan_thumbnail(scene: &plan::PlanScene) -> Vec<Item> {
    let texts = Texts::new();
    let mut p = Page {
        items: Vec::new(),
        texts: &texts,
    };
    plan_drawing(&mut p, scene, &|_| true, true);
    p.items
}

/// The walls, the room names, the symbols and their labels of one level, centred in the space between the
/// title and the legend, with the scale written under the title. `thumbnail`: see `plan_thumbnail`.
fn plan_drawing(
    p: &mut Page,
    scene: &plan::PlanScene,
    keep: &dyn Fn(crate::model::Placed) -> bool,
    thumbnail: bool,
) {
    let print = &scene.print;
    let k = print.k;
    if let Some(n) = print.scale.filter(|_| !thumbnail) {
        let text = p.t("dossier.scale", &[("n", n.to_string())]);
        p.items.push(Item::Text {
            x: W - 34.0,
            y: 46.0,
            text,
            size: 11.5,
            bold: false,
            anchor: "end",
            color: CAPTION,
            rotate: 0.0,
        });
    }
    // The sheet's area starts 30 units in and 62 down; `print.sheet` is that area on the plan.
    let (ox, oy) = if thumbnail {
        (-(print.drawing.x as f32) * k, -(print.drawing.y as f32) * k)
    } else {
        (30.0 - print.sheet[0] * k, 62.0 - print.sheet[1] * k)
    };
    let at = |x: i32, y: i32| (ox + x as f32 * k, oy + y as f32 * k);

    let on_sheet = |lines: &[plan::Stroke]| {
        lines
            .iter()
            .map(|l| l.iter().map(|[x, y]| [ox + x * k, oy + y * k]).collect())
            .collect::<Vec<Vec<[f32; 2]>>>()
    };
    // Pictures, then coloured zones, under the drawing of the building (format 20).
    for i in scene.images.iter().filter(|_| !thumbnail) {
        let (x, y) = at(i.x, i.y);
        p.items.push(Item::Image {
            x,
            y,
            w: i.width_cm as f32 * k,
            h: i.height_cm as f32 * k,
            rotate: i.angle as f32,
            mirror: i.mirror,
            picture: i.picture.clone(),
        });
    }
    for z in &scene.zones {
        p.items.push(Item::Zone {
            points: z
                .corners
                .iter()
                .map(|[x, y]| [ox + x * k, oy + y * k])
                .collect(),
            fill: z.fill,
        });
    }
    // Furniture, thinner and lighter, under everything else: it only helps to find one's way (format 12).
    let furniture: Vec<Vec<[f32; 2]>> = scene
        .furniture
        .iter()
        .flat_map(|m| on_sheet(&m.lines))
        .collect();
    if !furniture.is_empty() {
        p.items.push(Item::Strokes {
            lines: furniture,
            color: FURNITURE,
            width: 0.5,
            dashed: false,
        });
    }
    // A wall is drawn at the thickness of its kind (format 14) and lengthened by half of it at both ends, so that
    // two walls meeting at a corner close it; a partition ending in an outside wall disappears into it.
    let thick = |cm: i32| (cm as f32 * k).max(1.0);
    // Every outline first, then every inside: walls that meet open into one another, without a line across.
    for (w, inside) in [false, true]
        .into_iter()
        .flat_map(|inside| scene.walls.iter().map(move |w| (w, inside)))
    {
        let ((x1, y1), (x2, y2)) = (at(w.x1, w.y1), at(w.x2, w.y2));
        let mut width = thick(w.thickness_cm);
        if inside {
            width -= 2.0 * WALL_LINE;
            if width <= 0.2 {
                continue; // too thin on this sheet: the outline alone
            }
        }
        let len = (x2 - x1).hypot(y2 - y1).max(0.001);
        let (ux, uy) = ((x2 - x1) / len * width / 2.0, (y2 - y1) / len * width / 2.0);
        p.items.push(Item::Line {
            x1: x1 - ux,
            y1: y1 - uy,
            x2: x2 + ux,
            y2: y2 + uy,
            color: if inside { WALL_FILL } else { BUILDING },
            width,
        });
    }
    // Doors, windows and stairs: the wall is erased where it is open, then the lines of the core are drawn thin.
    for o in &scene.openings {
        p.items.push(Item::Line {
            x1: ox + o.x1 * k,
            y1: oy + o.y1 * k,
            x2: ox + o.x2 * k,
            y2: oy + o.y2 * k,
            color: PAPER,
            width: thick(o.wall_cm) + 0.6,
        });
    }
    let thin: Vec<Vec<[f32; 2]>> = scene
        .openings
        .iter()
        .flat_map(|o| on_sheet(&o.lines))
        .chain(scene.stairs.iter().flat_map(|s| on_sheet(&s.lines)))
        .collect();
    if !thin.is_empty() {
        p.items.push(Item::Strokes {
            lines: thin,
            color: BUILDING,
            width: 0.8,
            dashed: false,
        });
    }
    let opening_dashed: Vec<Vec<[f32; 2]>> = scene
        .openings
        .iter()
        .flat_map(|o| on_sheet(&o.dashed))
        .collect();
    if !opening_dashed.is_empty() {
        p.items.push(Item::Strokes {
            lines: opening_dashed,
            color: OPENING_DASH,
            width: 0.55,
            dashed: true,
        });
    }
    for r in scene.rooms.iter().filter(|_| !thumbnail) {
        let (x, y) = at(r.x + r.at[0], r.y + r.at[1]);
        p.items.push(Item::Text {
            x,
            y: y + scene.sizes.room_dy * k,
            text: r.name.clone(),
            size: scene.sizes.room * k,
            bold: false,
            anchor: "middle",
            color: CAPTION,
            rotate: 0.0,
        });
    }
    let sz = &scene.sizes;
    let size = sz.symbol * k;
    for item in scene.items.iter().filter(|i| keep(i.what)) {
        let (x, y) = at(item.x, item.y);
        let off = |[dx, dy]: [f32; 2]| (x + dx * k, y + dy * k);
        let (sx, sy) = off(item.at);
        p.items.push(Item::Symbol {
            x: sx - size / 2.0,
            y: sy - size / 2.0,
            scale: size / 40.0,
            key: item.drawing.clone(),
            rotate: item.angle as f32,
        });
        // The label of a board is its name as written (`labels.rs`); the others are computed.
        let left_out = thumbnail && matches!(item.what, crate::model::Placed::Board { .. });
        if !item.label.is_empty() && !left_out {
            let (lx, ly) = off(item.label_at);
            p.items.push(Item::Text {
                x: lx,
                y: ly,
                text: item.label.clone(),
                size: sz.label * k,
                bold: true,
                anchor: item.label_anchor,
                color: INK,
                rotate: 0.0,
            });
        }
    }
}

/// Room for the text of column `j` of the list.
fn column_w(j: usize) -> f32 {
    let right = if j + 1 < COLS.len() {
        COLS[j + 1]
    } else {
        AREA_W
    };
    right - COLS[j] - 12.0
}

/// The content of a circuit followed by its notes: "2 × Prise · A2 : lave-linge · A5 : serre". Typed text, written as
/// it is.
fn with_notes(content: String, notes: &[crate::listing::RowNote]) -> String {
    notes.iter().fold(content, |out, n| {
        if n.label.is_empty() {
            format!("{out} · {}", n.note)
        } else {
            format!("{out} · {} : {}", n.label, n.note)
        }
    })
}

fn cells(row: &Row, texts: &Texts) -> Vec<String> {
    let content = row
        .content
        .iter()
        .map(|(key, n)| {
            let name = tr(texts, &format!("kind.{key}"), &[]);
            if *n > 1 {
                format!("{n} × {name}")
            } else {
                name
            }
        })
        .collect::<Vec<_>>()
        .join(", ");
    let name = if row.old_part {
        let tag = tr(texts, "diagram.old_part", &[]);
        if row.name.is_empty() {
            tag
        } else {
            format!("{} ({tag})", row.name)
        }
    } else {
        row.name.clone()
    };
    vec![
        row.letter.clone(),
        name,
        format!("{} mA · {:?}", row.sensitivity_ma, row.differential_type),
        format!(
            "{:?}{} · {}P{}",
            row.curve,
            row.breaker_a,
            row.poles,
            if row.rcbo { " · ΔI" } else { "" }
        ),
        row.cable.clone(),
        tr(texts, &format!("laying.{}", row.laying), &[]),
        if !row.feeds.is_empty() {
            tr(texts, "list.feeds", &[("board", row.feeds.clone())])
        } else if content.is_empty() {
            tr(texts, "list.empty", &[])
        } else {
            with_notes(content, &row.notes)
        },
    ]
}

/// What a legend entry says: the name of the symbol, or for a socket combining options « Prise : » followed by
/// the options that are on (texts `socket.*` of the interface, in lower case).
fn legend_name(key: &str, texts: &Texts) -> String {
    if let Some(kind) = crate::symbols::waterproof_legend_kind(key) {
        return format!(
            "{} : {}",
            tr(texts, &format!("kind.{kind}"), &[]),
            tr(texts, "legend.socket.waterproof", &[])
        );
    }
    if key == "board" {
        return tr(texts, "legend.board", &[]);
    }
    let Some(opts) = crate::symbols::socket_legend_opts(key) else {
        return tr(texts, &format!("kind.{key}"), &[]);
    };
    let options: Vec<String> = [
        ('e', "earth"),
        ('c', "child_safe"),
        ('w', "waterproof"),
        ('s', "switched"),
    ]
    .iter()
    .filter(|(letter, _)| opts.contains(*letter))
    .map(|(_, option)| tr(texts, &format!("legend.socket.{option}"), &[]))
    .collect();
    format!("{} : {}", tr(texts, "kind.socket", &[]), options.join(", "))
}

/// Legend items `(key, name, x)` in rows above the title block, for the symbols outside the official table.
fn legend_rows(keys: &[String], texts: &Texts) -> Vec<Vec<(String, String, f32)>> {
    let mut rows: Vec<Vec<(String, String, f32)>> = Vec::new();
    let mut x = 100.0;
    for key in keys {
        let name = legend_name(key, texts);
        let w = 46.0 + pdf::text_width(&name, 11.5, Style::Regular);
        let room = W - 34.0;
        match rows.last_mut() {
            Some(row) if x + w <= room || row.is_empty() => row.push((key.clone(), name, x)),
            _ => {
                x = 100.0;
                rows.push(vec![(key.clone(), name, x)]);
            }
        }
        x += w;
    }
    rows
}

/// The frame and the title block of every sheet (RGIE 3.1.2.1 a): installation, person responsible,
/// approved body, document.
fn title_block(p: &mut Page, doc: &Document, n: usize, total: usize) {
    let meta = &doc.meta;
    p.rect((20.0, 20.0, W - 40.0, H - 40.0), Some(INK), None, 1.5);
    let date = meta.date.split('-').rev().collect::<Vec<_>>().join("/");
    let voltage = format!(
        "{} : {}",
        p.t("block.voltage", &[]),
        p.t(&format!("network.short.{}", network_key(doc)), &[])
    );
    let client = if meta.client.is_empty() {
        String::new()
    } else {
        format!("{} : {}", p.t("meta.client", &[]), meta.client)
    };
    let vat = if meta.vat.is_empty() {
        String::new()
    } else {
        format!("{} : {}", p.t("meta.vat", &[]), meta.vat)
    };
    let installation = p.t("block.installation", &[]);
    let responsible = p.t("block.responsible", &[]);
    let organism = p.t("block.organism", &[]);
    let document = p.t("block.document", &[]);
    // The address on two lines, as on an envelope; a line with nothing to say leaves no gap.
    let mut lines: Vec<String> = [meta.street_line(), meta.city_line()]
        .into_iter()
        .filter(|l| !l.is_empty())
        .collect();
    if lines.is_empty() {
        lines.push(String::new());
    }
    // The client's own address under its name, only when it is not the address of the installation.
    lines.push(voltage);
    lines.extend(
        [client, meta.client_address_line()]
            .into_iter()
            .filter(|l| !l.is_empty()),
    );
    cell(p, 20.0, 290.0, installation, lines);
    // Four lines at most: a fifth would run into the signature line.
    let mut who = vec![meta.responsible.clone(), meta.quality.clone()];
    who.extend(
        [vat, meta.responsible_address_line()]
            .into_iter()
            .filter(|l| !l.is_empty()),
    );
    if let Some(logo) = &meta.logo {
        cell_narrow(p, 310.0, 290.0, 206.0, responsible, who);
        let (box_w, box_h) = (72.0_f32, 68.0_f32);
        let scale = (box_w / logo.width_px as f32).min(box_h / logo.height_px as f32);
        let lw = logo.width_px as f32 * scale;
        let lh = logo.height_px as f32 * scale;
        p.items.push(Item::Image {
            x: 310.0 + 290.0 - 8.0 - box_w / 2.0,
            y: CY + 18.0 + box_h / 2.0,
            w: lw,
            h: lh,
            rotate: 0.0,
            mirror: false,
            picture: logo.picture.clone(),
        });
    } else {
        cell(p, 310.0, 290.0, responsible, who);
    }
    sign(p, 310.0, 290.0);
    let version = format!("{} {}", p.t("meta.version", &[]), meta.version);
    let dated = format!("{} : {date}", p.t("meta.date", &[]));
    let page = p.t(
        "block.page",
        &[("n", n.to_string()), ("total", total.to_string())],
    );
    cell(p, 600.0, 290.0, organism, vec![meta.organism.clone()]);
    sign(p, 600.0, 290.0);
    cell(
        p,
        890.0,
        213.0,
        document,
        vec![format!("N° {}", meta.number), version, dated, page],
    );
}

/// The four boxes of the title block of a sheet, from left to right: installation, person in charge of the works,
/// inspection body, document (x, y, w, h).
pub fn title_cells(sheet: &Sheet) -> Vec<(f32, f32, f32, f32)> {
    sheet
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Rect { x, y, w, h, .. } if *y == CY => Some((*x, *y, *w, *h)),
            _ => None,
        })
        .collect()
}

fn network_key(doc: &Document) -> &'static str {
    match doc.network {
        crate::model::Network::Mono230 => "mono230",
        crate::model::Network::Bi230 => "bi230",
        crate::model::Network::Tri230 => "tri230",
        crate::model::Network::Tri400N => "tri400_n",
    }
}

fn cell(p: &mut Page, x: f32, w: f32, head: String, lines: Vec<String>) {
    cell_narrow(p, x, w, w, head, lines);
}

fn cell_narrow(p: &mut Page, x: f32, w: f32, text_w: f32, head: String, lines: Vec<String>) {
    p.rect((x, CY, w, 114.0), Some(INK), None, 1.0);
    let head = fit(&head.to_uppercase(), 9.5, Style::Regular, text_w - 16.0);
    p.text(x + 8.0, CY + 16.0, head, 9.5, false, CAPTION);
    for (i, line) in lines.into_iter().enumerate() {
        let (size, style) = if i == 0 {
            (13.0, Style::Bold)
        } else {
            (11.5, Style::Regular)
        };
        let line = fit(&line, size, style, text_w - 16.0);
        p.text(
            x + 8.0,
            CY + 36.0 + i as f32 * 17.0,
            line,
            size,
            i == 0,
            INK,
        );
    }
}

/// One row of a board, or a piece of it, at its true size: a strip to cut out and slide in the label holder.
struct LabelStrip {
    row: u32,
    /// Which piece of the row, and of how many: a row wider than the paper is cut between two devices.
    piece: (usize, usize),
    modules: u32,
    cells: Vec<LabelCell>,
}

struct LabelCell {
    /// First module on its row, and on its strip.
    from: u32,
    start: u32,
    modules: u32,
    differential: bool,
    head: String,
    name: String,
    /// What is written on the front of the device: "40A Δ0,3A", "Type A".
    values: Vec<String>,
}

const DIFFERENTIAL_FILL: &str = "#eaf2ff";
/// Top of the first strip, and its left edge.
const STRIP_Y: f32 = 88.0;
const STRIP_X: f32 = 40.0;
/// Room kept on the right of the strips for the number of their row, in modules.
const STRIP_SIDE: f32 = 1.0;

/// One millimetre of paper, in sheet units (A4 landscape = 297 mm, A3 landscape = 420 mm).
fn millimetre(a3: bool) -> f32 {
    W / if a3 { 420.0 } else { 297.0 }
}

/// A module on a sheet printed at its true size.
fn module_width(a3: bool) -> f32 {
    17.5 * millimetre(a3)
}

/// Whole modules a strip of labels may hold on the paper, its row number beside it.
fn strip_modules(a3: bool) -> u32 {
    ((W - 2.0 * STRIP_X) / module_width(a3) - STRIP_SIDE) as u32
}

/// From one strip to the next: 15 mm of label, and room for the scissors.
fn strip_pitch(a3: bool) -> f32 {
    18.2 * millimetre(a3)
}

fn strips_per_page(a3: bool) -> usize {
    ((CY - STRIP_Y) / strip_pitch(a3)) as usize
}

/// The strips of a board, row after row. A row without a device has no label.
fn label_strips(face: &crate::board_view::BoardFace, texts: &Texts, most: u32) -> Vec<LabelStrip> {
    use crate::board_view::SlotKind;
    let mut strips = Vec::new();
    for r in 0..face.rows {
        let mut pieces: Vec<Vec<LabelCell>> = Vec::new();
        for s in face.slots.iter().filter(|s| s.row == r) {
            let mut cell = LabelCell {
                from: s.start,
                start: 0,
                modules: s.modules,
                differential: s.kind == SlotKind::Differential,
                head: match s.kind {
                    SlotKind::Differential => format!("D{}", s.number),
                    SlotKind::Surge => tr(texts, "boardview.short.surge", &[]),
                    _ => s.letter.clone(),
                },
                name: if s.device.is_empty() {
                    s.name.clone()
                } else {
                    tr(texts, &format!("boardview.short.{}", s.device), &[])
                },
                values: s.lines.clone(),
            };
            match pieces.last_mut() {
                Some(piece) if cell.from + cell.modules - piece[0].from <= most => {
                    cell.start = cell.from - piece[0].from;
                    piece.push(cell);
                }
                _ => pieces.push(vec![cell]),
            }
        }
        let n = pieces.len();
        for (k, cells) in pieces.into_iter().enumerate() {
            let end = cells.last().map_or(0, |c| c.start + c.modules);
            strips.push(LabelStrip {
                row: r + 1,
                piece: (k + 1, n),
                modules: if n == 1 {
                    face.row_modules.clamp(end, most.max(end))
                } else {
                    end
                },
                cells,
            });
        }
    }
    strips
}

/// The strips of each sheet of a board: always one sheet, even for a board still empty.
fn board_pages(
    face: &crate::board_view::BoardFace,
    texts: &Texts,
    a3: bool,
) -> Vec<Vec<LabelStrip>> {
    let mut pages = vec![Vec::new()];
    for strip in label_strips(face, texts, strip_modules(a3)) {
        if pages.last().is_some_and(|p| p.len() == strips_per_page(a3)) {
            pages.push(Vec::new());
        }
        pages.last_mut().unwrap().push(strip);
    }
    pages
}

/// The front of a board as labels to cut out, at their true size when printed at 100 %: a module is 17.5 mm wide,
/// a strip 15 mm high (`docs/adr/0035-vue-tableau.md`). Sheet `part.0` of `part.1` for this board.
fn board_sheet(
    p: &mut Page,
    face: &crate::board_view::BoardFace,
    strips: &[LabelStrip],
    a3: bool,
    part: (usize, usize),
) {
    let mm = millimetre(a3);
    // A line of 5 cm, to be measured on paper: a printer that fits the page to the paper shows here.
    let gauge = 50.0 * mm;
    let (g0, g1) = (W - 34.0 - gauge, W - 34.0);
    p.line(g0, 44.0, g1, 44.0, INK);
    p.line(g0, 39.0, g0, 49.0, INK);
    p.line(g1, 39.0, g1, 49.0, INK);
    // Its caption ends where it ends, and may be longer than it.
    let caption = p.t("dossier.gauge", &[]);
    p.items.push(Item::Text {
        x: g1,
        y: 64.0,
        text: caption.clone(),
        size: 11.0,
        bold: false,
        anchor: "end",
        color: CAPTION,
        rotate: 0.0,
    });
    let room = g0.min(g1 - pdf::text_width(&caption, 11.0, Style::Regular)) - 34.0 - 16.0;

    let name = if face.name.is_empty() {
        p.t("board.main", &[])
    } else {
        face.name.clone()
    };
    let mut title = format!("{} · {name}", p.t("dossier.board", &[]));
    // The number of the sheet is never cut, whatever the name of the board.
    let count = if part.1 > 1 {
        format!(" · {}/{}", part.0, part.1)
    } else {
        String::new()
    };
    let left = room - pdf::text_width(&count, 17.0, Style::Bold);
    title = fit(&title, 17.0, Style::Bold, left) + &count;
    p.text(34.0, 46.0, title, 17.0, true, INK);
    let summary = p.t(
        "dossier.boardSummary",
        &[
            ("rows", face.rows.to_string()),
            ("per", face.row_modules.to_string()),
            ("used", face.used.to_string()),
            ("free", face.free.to_string()),
            ("pct", face.free_percent.to_string()),
        ],
    );
    let summary = fit(&summary, 11.0, Style::Regular, room);
    p.text(34.0, 66.0, summary, 11.0, false, CAPTION);

    let mod_w = module_width(a3);
    let height = 15.0 * mm;
    // The writing keeps its size on paper too: an A3 sheet is not an A4 one enlarged.
    let k = mm / millimetre(false);
    for (i, strip) in strips.iter().enumerate() {
        let y = STRIP_Y + i as f32 * strip_pitch(a3);
        let width = strip.modules as f32 * mod_w;
        p.rect((STRIP_X, y, width, height), Some(INK), Some(PAPER), 0.8);
        for x in [STRIP_X, STRIP_X + width] {
            p.line(x, y - 4.0 * k, x, y, SIGN_LINE);
            p.line(x, y + height, x, y + height + 4.0 * k, SIGN_LINE);
        }
        let mut row = p.t("dossier.row", &[("n", strip.row.to_string())]);
        if strip.piece.1 > 1 {
            row = format!("{row} · {}/{}", strip.piece.0, strip.piece.1);
        }
        p.text(
            STRIP_X + width + 12.0 * k,
            y + 21.0 * k,
            row,
            11.0 * k,
            true,
            INK,
        );
        for cell in &strip.cells {
            let x = STRIP_X + cell.start as f32 * mod_w;
            let w = cell.modules as f32 * mod_w;
            let fill = cell.differential.then_some(DIFFERENTIAL_FILL);
            p.rect((x, y, w, height), Some(INK), fill, 0.8);
            let inside = w - 6.0 * k;
            let mut write = |text: &str, down: f32, size: f32, bold: bool, color| {
                let style = if bold { Style::Bold } else { Style::Regular };
                if !text.is_empty() {
                    p.items.push(Item::Text {
                        x: x + w / 2.0,
                        y: y + down * k,
                        text: fit(text, size * k, style, inside),
                        size: size * k,
                        bold,
                        anchor: "middle",
                        color,
                        rotate: 0.0,
                    });
                }
            };
            write(&cell.head, 15.0, 11.0, true, INK);
            write(&cell.name, 30.0, 8.5, false, INK);
            // All the values when they fit on their line, else the first ones: a value is never cut in two.
            let line = (1..=cell.values.len())
                .rev()
                .map(|n| cell.values[..n].join(" · "))
                .find(|l| pdf::text_width(l, 8.0 * k, Style::Regular) <= inside)
                .unwrap_or_else(|| cell.values.first().cloned().unwrap_or_default());
            write(&line, 49.0, 8.0, false, CAPTION);
        }
    }
}

fn sign(p: &mut Page, x: f32, w: f32) {
    let head = fit(
        &p.t("block.sign", &[]).to_uppercase(),
        9.5,
        Style::Regular,
        w - 60.0,
    );
    // The line starts after the caption, whatever its length in the chosen language.
    let start = x + 8.0 + pdf::text_width(&head, 9.5, Style::Regular) + 8.0;
    p.text(x + 8.0, CY + 106.0, head, 9.5, false, CAPTION);
    p.line(start, CY + 106.0, x + w - 10.0, CY + 106.0, SIGN_LINE);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts() -> Texts {
        [
            ("dossier.diagram", "Schéma unifilaire"),
            ("block.page", "Page {n} / {total}"),
            ("kind.hood", "Hotte"),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
    }

    #[test]
    fn a_translation_fills_its_parameters_and_a_missing_one_shows_its_key() {
        assert_eq!(
            tr(
                &texts(),
                "block.page",
                &[("n", "2".into()), ("total", "3".into())]
            ),
            "Page 2 / 3"
        );
        assert_eq!(tr(&texts(), "list.empty", &[]), "list.empty");
    }

    #[test]
    fn a_long_text_is_cut_to_fit_its_cell() {
        let long = "Rue de la Station de Pompage Désaffectée 1234, 4000 Liège, Belgique";
        let cut = fit(long, 13.0, Style::Bold, 274.0);
        assert!(cut.ends_with('…') && pdf::text_width(&cut, 13.0, Style::Bold) <= 274.0);
        assert_eq!(fit("Court", 13.0, Style::Bold, 274.0), "Court");
    }

    #[test]
    fn an_empty_installation_still_gives_a_diagram_sheet_and_a_list_sheet() {
        let doc = Document::new();
        let labels = crate::labels::compute(&doc);
        let pages = crate::layout::printed(&doc, &labels);
        let rows = crate::listing::rows(&doc, &labels);
        let sheets = sheets(&doc, &pages, &rows, &texts());
        assert_eq!(sheets.len(), pages.len() + 1);
        assert!(sheets[0].diagram.is_some() && sheets.last().unwrap().diagram.is_none());
        let has = |s: &Sheet, text: &str| {
            s.items
                .iter()
                .any(|i| matches!(i, Item::Text { text: t, .. } if t == text))
        };
        assert!(has(&sheets[0], "Schéma unifilaire"));
        assert!(has(&sheets[0], &format!("Page 1 / {}", sheets.len())));
    }

    #[test]
    fn every_sheet_leaves_the_approved_body_its_name_and_a_place_to_sign() {
        let mut doc = Document::new();
        doc.meta.organism = String::from("Vinçotte");
        let labels = crate::labels::compute(&doc);
        let pages = crate::layout::printed(&doc, &labels);
        let mut texts = texts();
        texts.insert("block.sign".into(), "Signature".into());
        let sheets = sheets(&doc, &pages, &crate::listing::rows(&doc, &labels), &texts);
        for sheet in &sheets {
            let texts: Vec<&str> = sheet
                .items
                .iter()
                .filter_map(|i| match i {
                    Item::Text { text, .. } => Some(text.as_str()),
                    _ => None,
                })
                .collect();
            assert!(texts.contains(&"Vinçotte"));
            assert_eq!(
                texts.iter().filter(|t| **t == "SIGNATURE").count(),
                2,
                "the person responsible and the approved body"
            );
            assert!(!texts.iter().any(|t| t.contains("NON VALABLE")
                || t.contains("gratuite")
                || t.starts_with("Licence")));
        }
    }

    #[test]
    fn a_socket_combining_options_is_explained_in_the_legend() {
        let mut doc = Document::new();
        let child = doc.differentials[1].id;
        let mut c = crate::model::Circuit::new(10, child);
        c.push_alone(crate::model::Point::new(11, "socket")); // F6: official, no legend
        c.push_alone(crate::model::Point {
            earth: false,
            child_safe: false,
            waterproof: true,
            ..crate::model::Point::new(12, "socket")
        }); // F3 alone
        c.push_alone(crate::model::Point {
            waterproof: true,
            ..crate::model::Point::new(13, "socket")
        }); // earth + child + h: ours
        doc.circuits.push(c);
        let labels = crate::labels::compute(&doc);
        let pages = crate::layout::printed(&doc, &labels);
        // Besides the two writings of ours that every sheet with circuits defines.
        assert_eq!(
            pages[0].legend,
            ["breaking_capacity", "differential_text", "socket/1:ecw"]
                .map(String::from)
                .to_vec()
        );
        let mut texts = texts();
        for (k, v) in [
            ("kind.socket", "Prise"),
            ("legend.socket.earth", "contact de terre"),
            ("legend.socket.child_safe", "sécurité enfant"),
            ("legend.socket.waterproof", "étanche"),
        ] {
            texts.insert(k.into(), v.into());
        }
        let sheets = sheets(&doc, &pages, &crate::listing::rows(&doc, &labels), &texts);
        assert!(sheets[0].items.iter().any(|i| matches!(i, Item::Text { text, .. } if text == "Prise : contact de terre, sécurité enfant, étanche")));
        assert!(sheets[0]
            .items
            .iter()
            .any(|i| matches!(i, Item::Symbol { key, .. } if key == "socket/1:ecw")));
    }

    #[test]
    fn the_plan_gets_its_sheet_once_something_is_placed_at_a_round_scale() {
        use crate::command::{apply, Command};
        use crate::model::Placed;
        let mut doc = Document::new();
        let child = doc.differentials[1].id;
        apply(
            &mut doc,
            &Command::AddCircuit {
                differential: child,
            },
        )
        .unwrap();
        let c = doc.circuits[0].id;
        apply(
            &mut doc,
            &Command::AddBranch {
                circuit: c,
                kind: "hood".into(),
            },
        )
        .unwrap();
        let (floor, point) = (doc.floors[0].id, doc.circuits[0].points()[0].id);
        // A room of 10 m by 8 m.
        for (x1, y1, x2, y2) in [
            (0, 0, 1000, 0),
            (1000, 0, 1000, 800),
            (1000, 800, 0, 800),
            (0, 800, 0, 0),
        ] {
            apply(
                &mut doc,
                &Command::AddWall {
                    floor,
                    x1,
                    y1,
                    x2,
                    y2,
                    kind: crate::model::WallKind::Partition,
                },
            )
            .unwrap();
        }
        apply(
            &mut doc,
            &Command::AddRoom {
                floor,
                name: "Cuisine".into(),
                x: 500,
                y: 400,
            },
        )
        .unwrap();
        let build = |doc: &Document| {
            let labels = crate::labels::compute(doc);
            let pages = crate::layout::printed(doc, &labels);
            let mut texts = texts();
            texts.insert("dossier.plan".into(), "Plan de position".into());
            texts.insert("dossier.scale".into(), "Échelle 1 : {n}".into());
            sheets(doc, &pages, &crate::listing::rows(doc, &labels), &texts)
        };
        let has = |s: &Sheet, text: &str| {
            s.items
                .iter()
                .any(|i| matches!(i, Item::Text { text: t, .. } if t == text))
        };
        let before = build(&doc);
        assert!(
            !before.iter().any(|s| has(s, "Plan de position")),
            "walls alone print no plan"
        );
        apply(
            &mut doc,
            &Command::Place {
                floor,
                what: Placed::Point { point },
                x: 500,
                y: 60,
                angle: 0,
            },
        )
        .unwrap();
        let after = build(&doc);
        assert_eq!(after.len(), before.len() + 1);
        let plan = after.last().unwrap();
        assert!(has(plan, "Plan de position") && has(plan, "Cuisine") && has(plan, "A"));
        assert!(
            has(plan, &format!("Page {n} / {n}", n = after.len()))
                && has(&after[0], &format!("Page 1 / {}", after.len()))
        );
        // 10.8 m by 8.8 m with the margin: 1 : 50 is too large for an A4 sheet, 1 : 75 fits.
        assert!(has(plan, "Échelle 1 : 75"));
        // The hood is not in the official table: explained on this sheet too.
        assert_eq!(
            plan.items
                .iter()
                .filter(|i| matches!(i, Item::Symbol { key, .. } if key == "hood"))
                .count(),
            2
        );
        assert!(has(plan, "Hotte"));
        // The walls stay inside the frame, above the title block.
        for item in &plan.items {
            if let Item::Line {
                x1,
                y1,
                x2,
                y2,
                color: BUILDING,
                ..
            } = item
            {
                assert!(
                    [*x1, *x2].iter().all(|x| (30.0..=W - 30.0).contains(x))
                        && [*y1, *y2].iter().all(|y| (62.0..=CY).contains(y)),
                    "{item:?}"
                );
            }
        }
        // The walls are grey, the electrical symbols' labels stay black.
        assert!(plan.items.iter().any(|i| matches!(
            i,
            Item::Line {
                color: BUILDING,
                ..
            }
        )));
        assert!(
            !plan
                .items
                .iter()
                .any(|i| matches!(i, Item::Line { color: INK, .. })),
            "no wall in black any more"
        );
        // Furniture prints thin and lighter still, never in the legend.
        let thin = |s: &Sheet| {
            s.items.iter().any(|i| {
                matches!(
                    i,
                    Item::Strokes {
                        color: FURNITURE,
                        ..
                    }
                )
            })
        };
        assert!(!thin(plan));
        apply(
            &mut doc,
            &Command::AddFurniture {
                floor,
                kind: "table".into(),
                x: 500,
                y: 600,
                angle: 0,
            },
        )
        .unwrap();
        let with_table = build(&doc);
        assert!(
            thin(with_table.last().unwrap()) && !has(with_table.last().unwrap(), "furniture.table")
        );
        doc.meta.a3 = true;
        assert!(
            has(build(&doc).last().unwrap(), "Échelle 1 : 50"),
            "a larger sheet takes a larger scale"
        );
    }

    #[test]
    fn the_legend_explains_symbols_outside_the_official_table() {
        let mut doc = Document::new();
        let child = doc.differentials[1].id;
        let mut c = crate::model::Circuit::new(10, child);
        c.push_alone(crate::model::Point::new(11, "hood"));
        doc.circuits.push(c);
        let labels = crate::labels::compute(&doc);
        let pages = crate::layout::printed(&doc, &labels);
        let sheets = sheets(&doc, &pages, &crate::listing::rows(&doc, &labels), &texts());
        assert!(sheets[0]
            .items
            .iter()
            .any(|i| matches!(i, Item::Symbol { key, .. } if key == "hood")));
        assert!(sheets[0]
            .items
            .iter()
            .any(|i| matches!(i, Item::Text { text, .. } if text == "Hotte")));
    }

    #[test]
    fn the_symbols_of_alarm_and_door_calls_are_printed_and_explained() {
        // Added on 15 December 2026: each is drawn on the diagram sheet; those of ours also in its legend.
        let added = [
            "alarm_keypad",
            "alarm_detector",
            "opening_contact",
            "gas_detector",
            "video_intercom",
            "door_panel",
            "camera",
            "doorbell_button",
            "bell_transformer",
        ];
        let mut doc = Document::new();
        let child = doc.differentials[1].id;
        for (i, kind) in added.iter().enumerate() {
            let mut c = crate::model::Circuit::new(100 + i as u32 * 2, child);
            c.push_alone(crate::model::Point::new(101 + i as u32 * 2, kind));
            doc.circuits.push(c);
        }
        let labels = crate::labels::compute(&doc);
        let pages = crate::layout::printed(&doc, &labels);
        let sheets = sheets(&doc, &pages, &crate::listing::rows(&doc, &labels), &texts());
        let in_legend = |key: &str| {
            sheets
                .iter()
                .flat_map(|s| s.items.iter())
                .any(|i| matches!(i, Item::Symbol { key: k, .. } if k == key))
        };
        for kind in added {
            let official = crate::catalog::kind(kind).unwrap().official.is_some();
            assert!(
                pages
                    .iter()
                    .flat_map(|s| s.symbols.iter())
                    .any(|s| s.kind == kind),
                "{kind} on the diagram"
            );
            assert_eq!(in_legend(kind), !official, "{kind} in the legend");
            assert_ne!(
                crate::symbols::for_legend(kind),
                crate::symbols::for_legend("appliance"),
                "{kind}"
            );
        }
        let pdf = crate::pdf::document(&sheets, &pages, &texts(), false, "", &Default::default());
        assert!(pdf.starts_with("%PDF") && pdf.trim_end().ends_with("%%EOF"));
    }

    #[test]
    fn a_note_is_written_on_the_diagram_and_the_list_never_on_the_plan() {
        use crate::command::{apply, Command};
        use crate::model::Placed;
        let mut doc = Document::new();
        let child = doc.differentials[1].id;
        apply(
            &mut doc,
            &Command::AddCircuit {
                differential: child,
            },
        )
        .unwrap();
        let c = doc.circuits[0].id;
        apply(
            &mut doc,
            &Command::AddBranch {
                circuit: c,
                kind: "socket".into(),
            },
        )
        .unwrap();
        apply(
            &mut doc,
            &Command::AddBranch {
                circuit: c,
                kind: "transformer".into(),
            },
        )
        .unwrap();
        let (socket, tr) = (
            doc.circuits[0].points()[0].id,
            doc.circuits[0].points()[1].id,
        );
        apply(
            &mut doc,
            &Command::SetNote {
                point: socket,
                note: "lave-linge & <i>séchoir</i>".into(),
            },
        )
        .unwrap();
        apply(
            &mut doc,
            &Command::SetNote {
                point: tr,
                note: "ruban cuisine".into(),
            },
        )
        .unwrap();
        let floor = doc.floors[0].id;
        apply(
            &mut doc,
            &Command::Place {
                floor,
                what: Placed::Point { point: socket },
                x: 100,
                y: 100,
                angle: 0,
            },
        )
        .unwrap();
        let labels = crate::labels::compute(&doc);
        let pages = crate::layout::printed(&doc, &labels);
        let rows = crate::listing::rows(&doc, &labels);
        assert_eq!(
            rows[0]
                .notes
                .iter()
                .map(|n| (n.label.as_str(), n.note.as_str()))
                .collect::<Vec<_>>(),
            [
                ("A1", "lave-linge & <i>séchoir</i>"),
                ("A2", "ruban cuisine")
            ]
        );
        let sheets = sheets(&doc, &pages, &rows, &texts());
        let has = |s: &Sheet, f: &dyn Fn(&str) -> bool| {
            s.items
                .iter()
                .any(|i| matches!(i, Item::Text { text, .. } if f(text)))
        };
        // The diagram (drawn from its scene) carries both notes and the values of the transformer.
        let drawn = |t: &str| pages[0].texts.iter().any(|x| x.text == t);
        assert!(
            drawn("lave-linge & <i>séchoir</i>")
                && drawn("ruban cuisine")
                && drawn("230/12 V · 60 W")
        );
        // The list: the content, then the notes with the label of their point.
        assert!(sheets.iter().any(
            |s| has(s, &|t| t.contains("A1 : lave-linge & <i>séchoir</i>")
                || t.contains("A1 : lave-linge"))
        ));
        // The plan writes only the label of each symbol, never a note (demande du 13 décembre 2026).
        let plan = sheets.last().unwrap();
        assert!(has(plan, &|t| t == "A1"));
        assert!(!has(plan, &|t| t.starts_with("lave-linge")
            || t == "ruban cuisine"));
    }

    /// Lighting printed apart (`Meta::dossier_split_lights`, réponses de l'utilisateur du 14 décembre 2026), on the
    /// demonstration project: each level with lights and other things gets two sheets at one scale; a light is only
    /// on the first, a socket only on the second, the board on both; together they show every symbol; unchecked,
    /// the dossier is as before.
    /// 5.4.2.1 c.2 7°: a shared earth is mentioned by the earth of the diagram and on every plan sheet.
    #[test]
    fn a_common_earth_is_mentioned_on_the_diagram_and_the_plan() {
        use crate::command::{apply, Command};
        let mut doc =
            crate::file::read(include_str!("../../../ui/src/lib/demo/demo.unifil")).unwrap();
        let mut supply = doc.supply.clone();
        supply.common_earth = true;
        supply.common_earth_switch = "Local compteurs".into();
        apply(&mut doc, &Command::SetSupply { supply }).unwrap();
        let labels = crate::labels::compute(&doc);
        let pages = crate::layout::printed(&doc, &labels);
        let on_diagram = |key: Option<&str>, text: &str| {
            pages
                .iter()
                .any(|p| p.texts.iter().any(|t| t.key == key && t.text == text))
        };
        assert!(on_diagram(Some("diagram.common_earth"), ""));
        assert!(on_diagram(None, "Local compteurs"));
        let rows = crate::listing::rows(&doc, &labels);
        let texts: Texts = [("diagram.common_earth", "Terre commune, sectionneur :")]
            .into_iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        let noted = sheets(&doc, &pages, &rows, &texts)
            .iter()
            .filter(|s| {
                s.items.iter().any(|i| {
                    matches!(i, Item::Text { text, .. } if text == "Terre commune, sectionneur : Local compteurs")
                })
            })
            .count();
        assert_eq!(noted, doc.floors.len());
    }

    #[test]
    fn lighting_printed_apart_splits_each_level_in_two_sheets_that_cover_it() {
        use crate::command::{apply, Command};
        use crate::model::Placed;
        let mut doc =
            crate::file::read(include_str!("../../../ui/src/lib/demo/demo.unifil")).unwrap();
        let labels = crate::labels::compute(&doc);
        let pages = crate::layout::printed(&doc, &labels);
        let rows = crate::listing::rows(&doc, &labels);
        let before = sheets(&doc, &pages, &rows, &texts());
        apply(&mut doc, &Command::SetDossierSplitLights { on: true }).unwrap();
        let after = sheets(&doc, &pages, &rows, &texts());
        let title = |s: &Sheet| {
            s.items.iter().find_map(|i| match i {
                Item::Text { text, size, .. } if *size == 17.0 => Some(text.clone()),
                _ => None,
            })
        };
        let lighting: Vec<&Sheet> = after
            .iter()
            .filter(|s| title(s).is_some_and(|t| t.ends_with("dossier.planLighting (1/2)")))
            .collect();
        let rest: Vec<&Sheet> = after
            .iter()
            .filter(|s| title(s).is_some_and(|t| t.ends_with("dossier.planRest (2/2)")))
            .collect();
        assert_eq!(lighting.len(), doc.floors.len());
        assert_eq!(rest.len(), doc.floors.len());
        assert_eq!(after.len(), before.len() + doc.floors.len());
        // Page x / y counts the sheets added.
        let total = after.len().to_string();
        assert!(after.iter().all(|s| s.items.iter().any(
            |i| matches!(i, Item::Text { text, .. } if text.ends_with(&format!("/ {total}")))
        )));
        let mut both = 0;
        for f in &doc.floors {
            for p in &f.placements {
                let (l, r) = plan::on_sheets(&doc, p.what);
                assert!(l || r, "{:?} is on no sheet", p.what);
                let kind = match p.what {
                    Placed::Point { point } => doc.point(point).map(|x| x.kind.as_str()),
                    _ => None,
                };
                let k = kind.and_then(crate::catalog::kind);
                if matches!(p.what, Placed::Board { .. }) {
                    assert!(l && r);
                } else if k.is_some_and(|k| k.light) {
                    assert!(l && !r, "{kind:?}");
                } else if k.is_some_and(|k| k.socket) {
                    assert!(!l && r, "{kind:?}");
                }
                both += usize::from(l && r);
            }
        }
        // A transformer counts for what stands behind it: those of the demo feed LED strips, so they and the
        // switches and dimmers before them are lighting only.
        let mut fed = 0;
        for f in &doc.floors {
            for p in &f.placements {
                let (Placed::Point { point } | Placed::Intermediate { point }) = p.what else {
                    continue;
                };
                let Some(b) = doc.branch_of(point) else {
                    continue;
                };
                if b.items.iter().any(|q| q.is_transformer()) {
                    fed += 1;
                    assert_eq!(plan::on_sheets(&doc, p.what), (true, false), "{point:?}");
                }
            }
        }
        assert!(fed > 0, "the demo has transformers");
        // No control of the demo switches a light and something else: only its boards are on both sheets.
        let boards = doc
            .floors
            .iter()
            .flat_map(|f| &f.placements)
            .filter(|p| matches!(p.what, Placed::Board { .. }))
            .count();
        assert_eq!(both, boards);
        // Kept with the project; a format 23 file cannot carry it.
        let file = crate::file::write(&doc);
        assert!(crate::file::read(&file).unwrap().meta.dossier_split_lights);
        let now = format!("\"format\": {}", crate::model::FORMAT_VERSION);
        let old = file.replace(&now, "\"format\": 23");
        assert_ne!(old, file);
        assert!(crate::file::read(&old).is_err());
        // Unchecked: the same dossier, sheet for sheet.
        apply(&mut doc, &Command::SetDossierSplitLights { on: false }).unwrap();
        assert_eq!(sheets(&doc, &pages, &rows, &texts()), before);
    }

    #[test]
    fn each_level_with_something_placed_gets_its_sheet_in_order_under_its_name() {
        use crate::command::{apply, Command};
        use crate::model::Placed;
        let mut doc = Document::new();
        let child = doc.differentials[1].id;
        apply(
            &mut doc,
            &Command::AddCircuit {
                differential: child,
            },
        )
        .unwrap();
        let c = doc.circuits[0].id;
        apply(
            &mut doc,
            &Command::AddBranch {
                circuit: c,
                kind: "socket".into(),
            },
        )
        .unwrap();
        apply(
            &mut doc,
            &Command::AddBranch {
                circuit: c,
                kind: "socket".into(),
            },
        )
        .unwrap();
        let ground = doc.floors[0].id;
        apply(
            &mut doc,
            &Command::AddFloor {
                name: "Cave".into(),
                after: None,
                walls_from: None,
            },
        )
        .unwrap();
        apply(
            &mut doc,
            &Command::AddFloor {
                name: "Grenier".into(),
                after: None,
                walls_from: None,
            },
        )
        .unwrap();
        let (cellar, attic) = (doc.floors[1].id, doc.floors[2].id);
        apply(
            &mut doc,
            &Command::MoveFloor {
                floor: cellar,
                up: false,
            },
        )
        .unwrap();
        apply(
            &mut doc,
            &Command::AddWall {
                floor: attic,
                x1: 0,
                y1: 0,
                x2: 400,
                y2: 0,
                kind: crate::model::WallKind::Partition,
            },
        )
        .unwrap();
        let (a, b) = (
            doc.circuits[0].points()[0].id,
            doc.circuits[0].points()[1].id,
        );
        apply(
            &mut doc,
            &Command::Place {
                floor: ground,
                what: Placed::Point { point: a },
                x: 100,
                y: 100,
                angle: 0,
            },
        )
        .unwrap();
        apply(
            &mut doc,
            &Command::Place {
                floor: cellar,
                what: Placed::Point { point: b },
                x: 100,
                y: 100,
                angle: 0,
            },
        )
        .unwrap();
        let labels = crate::labels::compute(&doc);
        let pages = crate::layout::printed(&doc, &labels);
        let rows = crate::listing::rows(&doc, &labels);
        let texts: Texts = [
            ("dossier.plan", "Plan de position"),
            ("floor.default", "Rez-de-chaussée"),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
        let sheets = sheets(&doc, &pages, &rows, &texts);
        let titles: Vec<String> = sheets
            .iter()
            .flat_map(|s| s.items.iter())
            .filter_map(|i| match i {
                Item::Text { text, .. } if text.starts_with("Plan de position") => {
                    Some(text.clone())
                }
                _ => None,
            })
            .collect();
        // The attic has walls but nothing placed: no sheet. The level never named is the ground floor.
        assert_eq!(
            titles,
            vec![
                "Plan de position · Cave",
                "Plan de position · Rez-de-chaussée"
            ]
        );
    }

    /// The labels of a board are printed once each, at their true size, clear of the title block and of the edge,
    /// whatever the paper and the width of the rows.
    #[test]
    fn a_board_prints_every_label_once_at_its_true_size() {
        use crate::command::{apply, Command};
        let mut doc =
            crate::file::read(include_str!("../../../ui/src/lib/demo/demo.unifil")).unwrap();
        let board = doc.main_board();
        let texts = Texts::new();
        for modules in crate::model::ROW_WIDTHS {
            apply(&mut doc, &Command::SetBoardWidth { board, modules }).unwrap();
            let faces = crate::board_view::faces(&doc, &crate::labels::compute(&doc));
            for a3 in [false, true] {
                // The page is W units for 297 or 420 mm.
                let mm = W / if a3 { 420.0 } else { 297.0 };
                for f in &faces {
                    let pages = board_pages(f, &texts, a3);
                    let strips: Vec<_> = pages.iter().flatten().collect();
                    assert_eq!(
                        strips.iter().map(|s| s.cells.len()).sum::<usize>(),
                        f.slots.len()
                    );
                    for s in &strips {
                        assert!(s.cells.iter().all(|c| c.start + c.modules <= s.modules));
                        assert!(s
                            .cells
                            .windows(2)
                            .all(|c| c[0].start + c[0].modules <= c[1].start));
                    }
                    for (i, page) in pages.iter().enumerate() {
                        let mut p = Page {
                            items: Vec::new(),
                            texts: &texts,
                        };
                        board_sheet(&mut p, f, page, a3, (i + 1, pages.len()));
                        for item in &p.items {
                            match item {
                                Item::Rect { x, y, w, h, .. } => {
                                    assert!(*x >= 0.0 && x + w <= W && y + h <= CY);
                                    assert!((h / mm - 15.0).abs() < 0.01);
                                    let n = w / mm / 17.5;
                                    assert!((n - n.round()).abs() < 0.01 && n >= 0.9);
                                }
                                Item::Text {
                                    x,
                                    text,
                                    size,
                                    bold,
                                    anchor: "start",
                                    ..
                                } => {
                                    let style = if *bold { Style::Bold } else { Style::Regular };
                                    assert!(x + pdf::text_width(text, *size, style) <= W - 20.0);
                                }
                                _ => {}
                            }
                        }
                    }
                }
            }
        }
    }

    /// Files of before 28 December 2026 may ask for the front, for the labels, or for both: one kind of sheet now.
    #[test]
    fn either_former_choice_prints_the_board_sheet_and_the_command_sets_both() {
        use crate::command::{apply, Command};
        let count = |doc: &Document| {
            let labels = crate::labels::compute(doc);
            let pages = crate::layout::printed(doc, &labels);
            let rows = crate::listing::rows(doc, &labels);
            sheets(doc, &pages, &rows, &Texts::new()).len()
        };
        let mut doc = Document::new();
        let without = count(&doc);
        for (boards, labels) in [(true, false), (false, true), (true, true)] {
            doc.meta.dossier_boards = boards;
            doc.meta.dossier_labels = labels;
            assert_eq!(count(&doc), without + 1);
            apply(&mut doc, &Command::SetDossierLabels { on: false }).unwrap();
            assert_eq!(count(&doc), without);
        }
        apply(&mut doc, &Command::SetDossierLabels { on: true }).unwrap();
        assert!(doc.meta.board_sheets());
    }

    /// Every value of the front is on the label; the surge arrester and a board device are named.
    #[test]
    fn a_label_says_what_the_device_is() {
        let mut doc = Document::new();
        doc.surge = true;
        let texts: Texts = [("boardview.short.surge", "Parafoudre")]
            .into_iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        let faces = crate::board_view::faces(&doc, &crate::labels::compute(&doc));
        let mut p = Page {
            items: Vec::new(),
            texts: &texts,
        };
        let pages = board_pages(&faces[0], &texts, false);
        board_sheet(&mut p, &faces[0], &pages[0], false, (1, 1));
        let written: Vec<&str> = p
            .items
            .iter()
            .filter_map(|i| match i {
                Item::Text { text, .. } => Some(text.as_str()),
                _ => None,
            })
            .collect();
        assert!(written.contains(&"Parafoudre"));
        let first = faces[0].slots.iter().find(|s| s.number == 1).unwrap();
        assert!(first.lines.len() > 1);
        assert!(written.contains(&first.lines.join(" · ").as_str()));
    }

    #[test]
    fn board_and_label_sheets_and_old_part_and_presets_render_to_pdf() {
        use crate::command::{apply, CircuitPreset, Command};
        let mut doc = Document::new();
        let child = doc.differentials[1].id;
        for (preset, name) in [
            (CircuitPreset::Sockets20a, "Prises salon"),
            (CircuitPreset::Lighting16a, "Éclairage hall"),
            (CircuitPreset::Dedicated20a, "Lave-linge"),
            (CircuitPreset::Dedicated32a, "Taque"),
        ] {
            apply(
                &mut doc,
                &Command::AddPresetCircuit {
                    differential: child,
                    preset,
                    name: name.into(),
                },
            )
            .unwrap();
        }
        assert_eq!(doc.circuits.len(), 4);
        assert_eq!(doc.circuits[0].breaker_a, 20);
        assert_eq!(doc.circuits[1].breaker_a, 16);
        assert_eq!(doc.circuits[1].section_x10, 15);
        assert_eq!(doc.circuits[3].breaker_a, 32);
        assert_eq!(doc.circuits[3].section_x10, 60);

        let first = doc.circuits[0].id;
        apply(
            &mut doc,
            &Command::SetOldPart {
                circuit: first,
                on: true,
            },
        )
        .unwrap();
        apply(&mut doc, &Command::SetDossierLabels { on: true }).unwrap();

        let labels = crate::labels::compute(&doc);
        let pages = crate::layout::printed(&doc, &labels);
        assert!(pages[0]
            .texts
            .iter()
            .any(|t| t.key == Some("diagram.old_part")));
        let rows = crate::listing::rows(&doc, &labels);
        assert!(rows[0].old_part);

        let texts: Texts = [
            ("dossier.board", "Tableau et étiquettes"),
            ("diagram.old_part", "Partie ancienne"),
            ("block.page", "Page {n} / {total}"),
            ("board.main", "Tableau principal"),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
        let all = sheets(&doc, &pages, &rows, &texts);
        assert_eq!(
            all.iter().map(|s| s.part).collect::<Vec<_>>(),
            [SheetPart::Diagram, SheetPart::List, SheetPart::Boards]
        );
        // The labels alone are the same sheet, numbered on their own.
        let alone = label_sheets(&doc, &texts);
        assert_eq!(alone.len(), 1);
        let differ = alone[0].items.iter().zip(&all[2].items);
        assert_eq!(differ.filter(|(a, b)| a != b).count(), 1);
        let pdf_out = crate::pdf::document(
            &all,
            &pages,
            &texts,
            false,
            "Test",
            &crate::picture::Pictures::new(),
        );
        assert!(pdf_out.starts_with("%PDF-1.4"));
        assert!(pdf_out.contains("/Count 3"));
    }
}
