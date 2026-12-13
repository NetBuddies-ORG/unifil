//! The printed dossier, sheet by sheet: frame, title, diagram placement, legend, list of circuits and
//! title block. The preview on screen and the PDF both draw these sheets, so they cannot disagree.
//! Geometry ported from `ui/src/lib/Dossier.svelte`. Units: 1123 x 794 per sheet (A4 or A3 landscape).
//!
//! Texts come from the interface (`Request::Texts`): the core never writes a sentence itself, it only
//! fills in the translations it was given, so that it can measure them and cut what does not fit.

use std::collections::BTreeMap;

use serde::Serialize;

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
const FURNITURE: &str = "#9aa3b0";
const SIGN_LINE: &str = "#9aa3af";
const HEAD_FILL: &str = "#eef1f5";
const ROW_LINE: &str = "#c9ced6";

/// One printed sheet.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Sheet {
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
        .map(|f| (f, plan::scene(doc, &labels, f)))
        .collect();
    let total = pages.len() + lists.len() + plans.len();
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
            width: W,
            height: H,
            diagram: None,
            items: p.items,
        });
    }

    for (i, (floor, scene)) in plans.iter().enumerate() {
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
        let title = if name.is_empty() {
            p.t("dossier.plan", &[])
        } else {
            format!("{} · {}", p.t("dossier.plan", &[]), name)
        };
        p.text(34.0, 46.0, title, 17.0, true, INK);
        let legend = legend_rows(&plan::legend(doc, floor), texts);
        let lh = legend_block(&mut p, &legend);
        plan_drawing(&mut p, floor, scene, doc.meta.a3, CY - 80.0 - lh);
        title_block(&mut p, doc, pages.len() + lists.len() + i + 1, total);
        out.push(Sheet {
            width: W,
            height: H,
            diagram: None,
            items: p.items,
        });
    }
    out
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
/// A symbol keeps a readable size on paper, whatever the scale: between these two, in sheet units.
const PLAN_SYMBOL: (f32, f32) = (20.0, 34.0);
const PLAN_MARGIN_CM: i32 = 40;

/// The walls, the room names, the symbols and their labels of one level, centred in the space between the
/// title and the legend, with the scale written under the title.
fn plan_drawing(
    p: &mut Page,
    floor: &crate::model::Floor,
    scene: &plan::PlanScene,
    a3: bool,
    area_h: f32,
) {
    let b = plan::bounds_with(floor, PLAN_MARGIN_CM);
    let (bw, bh) = (b.w as f32, b.h as f32);
    // Sheet units per centimetre of paper: the sheet is 29.7 cm wide on A4, 42 cm on A3.
    let per_cm = W / if a3 { 42.0 } else { 29.7 };
    let fits = |k: f32| bw * k <= AREA_W && bh * k <= area_h;
    let (k, scale) = match SCALES.iter().find(|n| fits(per_cm / **n as f32)) {
        Some(n) => (per_cm / *n as f32, Some(*n)),
        // Larger than 1 : 500 would allow: fitted, without a round scale to state.
        None => ((AREA_W / bw).min(area_h / bh), None),
    };
    if let Some(n) = scale {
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
    let (ox, oy) = (
        30.0 + (AREA_W - bw * k) / 2.0 - b.x as f32 * k,
        62.0 + (area_h - bh * k) / 2.0 - b.y as f32 * k,
    );
    let at = |x: i32, y: i32| (ox + x as f32 * k, oy + y as f32 * k);

    let on_sheet = |lines: &[plan::Stroke]| {
        lines
            .iter()
            .map(|l| l.iter().map(|[x, y]| [ox + x * k, oy + y * k]).collect())
            .collect::<Vec<Vec<[f32; 2]>>>()
    };
    // Pictures, then coloured zones, under the drawing of the building (format 20).
    for i in &scene.images {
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
        });
    }
    // A wall is drawn at the thickness of its kind (format 14) and lengthened by half of it at both ends, so that
    // two walls meeting at a corner close it; a partition ending in an outside wall disappears into it.
    let thick = |cm: i32| (cm as f32 * k).max(1.0);
    for w in &scene.walls {
        let ((x1, y1), (x2, y2)) = (at(w.x1, w.y1), at(w.x2, w.y2));
        let width = thick(w.thickness_cm);
        let len = (x2 - x1).hypot(y2 - y1).max(0.001);
        let (ux, uy) = ((x2 - x1) / len * width / 2.0, (y2 - y1) / len * width / 2.0);
        p.items.push(Item::Line {
            x1: x1 - ux,
            y1: y1 - uy,
            x2: x2 + ux,
            y2: y2 + uy,
            color: BUILDING,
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
        });
    }
    for r in &scene.rooms {
        let (x, y) = at(r.x, r.y);
        p.items.push(Item::Text {
            x,
            y: y + 4.0,
            text: r.name.clone(),
            size: 11.5,
            bold: false,
            anchor: "middle",
            color: CAPTION,
            rotate: 0.0,
        });
    }
    let size = (scene.symbol_cm as f32 * k).clamp(PLAN_SYMBOL.0, PLAN_SYMBOL.1);
    for item in &scene.items {
        let (x, y) = at(item.x, item.y);
        p.items.push(Item::Symbol {
            x: x - size / 2.0,
            y: y - size / 2.0,
            scale: size / 40.0,
            key: item.drawing.clone(),
            rotate: item.angle as f32,
        });
        if !item.label.is_empty() {
            let [lx, ly] = item.label_at;
            p.items.push(Item::Text {
                x: x + size * lx,
                y: y + size * ly + 3.3,
                text: item.label.clone(),
                size: 9.5,
                bold: true,
                anchor: item.label_anchor,
                color: INK,
                rotate: 0.0,
            });
        }
        // The free note, under the label, from the same side of the symbol.
        if !item.note.is_empty() {
            let [lx, ly] = item.label_at;
            p.items.push(Item::Text {
                x: x + size * lx,
                y: y + size * ly + 3.3 + 9.5,
                text: item.note.clone(),
                size: 8.5,
                bold: false,
                anchor: item.label_anchor,
                color: INK,
                rotate: 0.0,
            });
        }
        // A word written by a symbol drawn with another kind's symbol: "spot" under its light point.
        if let Some(key) = item.mention {
            p.items.push(Item::Text {
                x,
                y: y + size / 2.0 + 9.0,
                text: tr(p.texts, key, &[]),
                size: 8.5,
                bold: false,
                anchor: "middle",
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
    vec![
        row.letter.clone(),
        row.name.clone(),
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
    cell(p, 310.0, 290.0, responsible, who);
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

fn network_key(doc: &Document) -> &'static str {
    match doc.network {
        crate::model::Network::Mono230 => "mono230",
        crate::model::Network::Bi230 => "bi230",
        crate::model::Network::Tri230 => "tri230",
        crate::model::Network::Tri400N => "tri400_n",
    }
}

fn cell(p: &mut Page, x: f32, w: f32, head: String, lines: Vec<String>) {
    p.rect((x, CY, w, 114.0), Some(INK), None, 1.0);
    let head = fit(&head.to_uppercase(), 9.5, Style::Regular, w - 16.0);
    p.text(x + 8.0, CY + 16.0, head, 9.5, false, CAPTION);
    for (i, line) in lines.into_iter().enumerate() {
        let (size, style) = if i == 0 {
            (13.0, Style::Bold)
        } else {
            (11.5, Style::Regular)
        };
        let line = fit(&line, size, style, w - 16.0);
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
    fn a_note_is_written_on_the_diagram_the_plan_and_the_list_and_nowhere_changed() {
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
        // The plan: under the label of the symbol placed, in smaller type; the one not placed has no symbol.
        let plan = sheets.last().unwrap();
        let note = plan.items.iter().find_map(|i| match i {
            Item::Text {
                text, size, bold, ..
            } if text.starts_with("lave-linge") => Some((*size, *bold)),
            _ => None,
        });
        assert_eq!(note, Some((8.5, false)));
        assert!(!has(plan, &|t| t == "ruban cuisine"));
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
}
