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

pub type Texts = BTreeMap<String, String>;

pub const W: f32 = 1123.0;
pub const H: f32 = 794.0;
/// Top of the title block.
const CY: f32 = 650.0;
const AREA_W: f32 = W - 60.0;
const ROWS_PER_PAGE: usize = 22;
const ROW_H: f32 = 22.0;
const COLS: [f32; 7] = [0.0, 55.0, 270.0, 420.0, 510.0, 625.0, 730.0];
const HEAD: [&str; 7] = ["list.letter", "list.circuit", "list.differential", "list.breaker", "list.cable", "list.laying", "list.content"];

pub const INK: &str = "#1b2330";
const CAPTION: &str = "#5d6878";
const SIGN_LINE: &str = "#9aa3af";
const HEAD_FILL: &str = "#eef1f5";
const ROW_LINE: &str = "#c9ced6";
const WATERMARK: &str = "#b3261e";

/// One printed sheet.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Sheet {
    pub width: f32,
    pub height: f32,
    /// Where the diagram of `View::pages[page]` goes on this sheet, if it carries one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub diagram: Option<Placement>,
    pub items: Vec<Item>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Placement {
    pub page: usize,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// What a sheet is made of, besides the diagram. Colours are `#rrggbb`.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum Item {
    Rect { x: f32, y: f32, w: f32, h: f32, stroke: Option<&'static str>, fill: Option<&'static str>, width: f32 },
    Line { x1: f32, y1: f32, x2: f32, y2: f32, color: &'static str, width: f32 },
    /// `rotate` in degrees around (x, y); `alpha` below 1 for the watermark.
    Text { x: f32, y: f32, text: String, size: f32, bold: bool, anchor: &'static str, color: &'static str, rotate: f32, alpha: f32 },
    /// A drawing of `symbols::upright`, its 40 x 40 box placed at (x, y).
    Symbol { x: f32, y: f32, scale: f32, key: String },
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
        self.items.push(Item::Text { x, y, text, size, bold, anchor: "start", color, rotate: 0.0, alpha: 1.0 });
    }
    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, stroke: Option<&'static str>, fill: Option<&'static str>, width: f32) {
        self.items.push(Item::Rect { x, y, w, h, stroke, fill, width });
    }
    fn line(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, color: &'static str) {
        self.items.push(Item::Line { x1, y1, x2, y2, color, width: 1.0 });
    }
    fn t(&self, key: &str, params: &[(&str, String)]) -> String {
        tr(self.texts, key, params)
    }
}

/// All the sheets of the dossier: the diagram sheets, then the list of circuits.
pub fn sheets(doc: &Document, pages: &[Scene], rows: &[Row], watermark: bool, texts: &Texts) -> Vec<Sheet> {
    let lists: Vec<&[Row]> = if rows.is_empty() { vec![&[]] } else { rows.chunks(ROWS_PER_PAGE).collect() };
    let total = pages.len() + lists.len();
    let mut out = Vec::with_capacity(total);

    for (i, scene) in pages.iter().enumerate() {
        let mut p = Page { items: Vec::new(), texts };
        let title = if pages.len() > 1 { p.t("dossier.diagramN", &[("n", (i + 1).to_string()), ("total", pages.len().to_string())]) } else { p.t("dossier.diagram", &[]) };
        p.text(34.0, 46.0, title, 17.0, true, INK);
        let legend = legend_rows(&scene.legend, texts);
        let lh = if legend.is_empty() { 0.0 } else { legend.len() as f32 * 24.0 + 8.0 };
        if !legend.is_empty() {
            let y0 = CY - lh;
            let head = p.t("dossier.legend", &[]);
            p.text(34.0, y0 + 15.0, head, 13.0, true, INK);
            for (r, row) in legend.iter().enumerate() {
                for (key, name, x) in row {
                    let y = y0 + r as f32 * 24.0;
                    p.items.push(Item::Symbol { x: *x, y, scale: 0.55, key: key.clone() });
                    p.text(x + 27.0, y + 15.0, name.clone(), 11.5, false, INK);
                }
            }
        }
        // The diagram fills the space between the title and the legend, never enlarged more than 1.25 times.
        let area_h = CY - 80.0 - lh;
        let k = (AREA_W / scene.width).min(area_h / scene.height).min(1.25);
        let diagram = Placement { page: i, x: 30.0 + (AREA_W - scene.width * k) / 2.0, y: 62.0 + (area_h - scene.height * k) / 2.0, w: scene.width * k, h: scene.height * k };
        title_block(&mut p, doc, i + 1, total, watermark);
        out.push(Sheet { width: W, height: H, diagram: Some(diagram), items: p.items });
    }

    for (i, rows) in lists.iter().enumerate() {
        let mut p = Page { items: Vec::new(), texts };
        let title = if lists.len() > 1 { p.t("dossier.listN", &[("n", (i + 1).to_string()), ("total", lists.len().to_string())]) } else { p.t("dossier.list", &[]) };
        p.text(34.0, 46.0, title, 17.0, true, INK);
        let (x0, y0) = (30.0, 62.0);
        p.rect(x0, y0, AREA_W, ROW_H, None, Some(HEAD_FILL), 1.0);
        for (j, head) in HEAD.iter().enumerate() {
            let text = fit(&p.t(head, &[]), 11.0, Style::Bold, column_w(j));
            p.text(x0 + COLS[j] + 6.0, y0 + 15.0, text, 11.0, true, INK);
        }
        for (k, row) in rows.iter().enumerate() {
            let y = y0 + ROW_H * (k + 1) as f32;
            p.line(x0, y, x0 + AREA_W, y, ROW_LINE);
            for (j, cell) in cells(row, texts).into_iter().enumerate() {
                let (size, bold) = if j == 0 { (11.5, true) } else { (11.5, false) };
                let text = fit(&cell, size, if bold { Style::Bold } else { Style::Regular }, column_w(j));
                p.text(x0 + COLS[j] + 6.0, y + 15.0, text, size, bold, INK);
            }
        }
        p.rect(x0, y0, AREA_W, ROW_H * (rows.len() + 1) as f32, Some(INK), None, 1.0);
        title_block(&mut p, doc, pages.len() + i + 1, total, watermark);
        out.push(Sheet { width: W, height: H, diagram: None, items: p.items });
    }
    out
}

/// Room for the text of column `j` of the list.
fn column_w(j: usize) -> f32 {
    let right = if j + 1 < COLS.len() { COLS[j + 1] } else { AREA_W };
    right - COLS[j] - 12.0
}

fn cells(row: &Row, texts: &Texts) -> Vec<String> {
    let content = row.content.iter()
        .map(|(key, n)| {
            let name = tr(texts, &format!("kind.{key}"), &[]);
            if *n > 1 { format!("{n} × {name}") } else { name }
        })
        .collect::<Vec<_>>()
        .join(", ");
    vec![
        row.letter.clone(),
        row.name.clone(),
        format!("{} mA · {:?}", row.sensitivity_ma, row.differential_type),
        format!("{} A · {}P", row.breaker_a, row.poles),
        row.cable.clone(),
        tr(texts, &format!("laying.{}", row.laying), &[]),
        if content.is_empty() { tr(texts, "list.empty", &[]) } else { content },
    ]
}

/// Legend items `(key, name, x)` in rows above the title block, for the symbols outside the official table.
fn legend_rows(keys: &[String], texts: &Texts) -> Vec<Vec<(String, String, f32)>> {
    let mut rows: Vec<Vec<(String, String, f32)>> = Vec::new();
    let mut x = 100.0;
    for key in keys {
        let name = tr(texts, &format!("kind.{key}"), &[]);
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
/// approved body, document; with the watermark of the free offer.
fn title_block(p: &mut Page, doc: &Document, n: usize, total: usize, watermark: bool) {
    let meta = &doc.meta;
    p.rect(20.0, 20.0, W - 40.0, H - 40.0, Some(INK), None, 1.5);
    let date = meta.date.split('-').rev().collect::<Vec<_>>().join("/");
    let voltage = format!("{} : {}", p.t("block.voltage", &[]), p.t(&format!("network.short.{}", network_key(doc)), &[]));
    let client = if meta.client.is_empty() { String::new() } else { format!("{} : {}", p.t("meta.client", &[]), meta.client) };
    let vat = if meta.vat.is_empty() { String::new() } else { format!("{} : {}", p.t("meta.vat", &[]), meta.vat) };
    let installation = p.t("block.installation", &[]);
    let responsible = p.t("block.responsible", &[]);
    let organism = p.t("block.organism", &[]);
    let document = p.t("block.document", &[]);
    cell(p, 20.0, 290.0, installation, vec![meta.address.clone(), voltage, client]);
    cell(p, 310.0, 290.0, responsible, vec![meta.responsible.clone(), meta.quality.clone(), vat]);
    sign(p, 310.0, 290.0);
    cell(p, 600.0, 290.0, organism, vec![meta.organism.clone()]);
    sign(p, 600.0, 290.0);
    let version = format!("{} {}", p.t("meta.version", &[]), meta.version);
    let dated = format!("{} : {date}", p.t("meta.date", &[]));
    let page = p.t("block.page", &[("n", n.to_string()), ("total", total.to_string())]);
    cell(p, 890.0, 213.0, document, vec![format!("N° {}", meta.number), version, dated, page]);
    if watermark {
        let text = p.t("block.watermark", &[]);
        p.items.push(Item::Text { x: W / 2.0, y: H / 2.0, text, size: 54.0, bold: true, anchor: "middle", color: WATERMARK, rotate: -24.0, alpha: 0.13 });
    }
}

fn network_key(doc: &Document) -> &'static str {
    match doc.network {
        crate::model::Network::Mono230 => "mono230",
        crate::model::Network::Tri230 => "tri230",
        crate::model::Network::Tri400N => "tri400_n",
    }
}

fn cell(p: &mut Page, x: f32, w: f32, head: String, lines: Vec<String>) {
    p.rect(x, CY, w, 114.0, Some(INK), None, 1.0);
    let head = fit(&head.to_uppercase(), 9.5, Style::Regular, w - 16.0);
    p.text(x + 8.0, CY + 16.0, head, 9.5, false, CAPTION);
    for (i, line) in lines.into_iter().enumerate() {
        let (size, style) = if i == 0 { (13.0, Style::Bold) } else { (11.5, Style::Regular) };
        let line = fit(&line, size, style, w - 16.0);
        p.text(x + 8.0, CY + 36.0 + i as f32 * 17.0, line, size, i == 0, INK);
    }
}

fn sign(p: &mut Page, x: f32, w: f32) {
    let head = fit(&p.t("block.sign", &[]).to_uppercase(), 9.5, Style::Regular, w - 60.0);
    // The line starts after the caption, whatever its length in the chosen language.
    let start = x + 8.0 + pdf::text_width(&head, 9.5, Style::Regular) + 8.0;
    p.text(x + 8.0, CY + 106.0, head, 9.5, false, CAPTION);
    p.line(start, CY + 106.0, x + w - 10.0, CY + 106.0, SIGN_LINE);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts() -> Texts {
        [("dossier.diagram", "Schéma unifilaire"), ("block.page", "Page {n} / {total}"), ("kind.hood", "Hotte"), ("block.watermark", "Non valable")]
            .into_iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    #[test]
    fn a_translation_fills_its_parameters_and_a_missing_one_shows_its_key() {
        assert_eq!(tr(&texts(), "block.page", &[("n", "2".into()), ("total", "3".into())]), "Page 2 / 3");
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
        let sheets = sheets(&doc, &pages, &rows, true, &texts());
        assert_eq!(sheets.len(), pages.len() + 1);
        assert!(sheets[0].diagram.is_some() && sheets.last().unwrap().diagram.is_none());
        let has = |s: &Sheet, text: &str| s.items.iter().any(|i| matches!(i, Item::Text { text: t, .. } if t == text));
        assert!(has(&sheets[0], "Schéma unifilaire"));
        assert!(has(&sheets[0], &format!("Page 1 / {}", sheets.len())));
        assert!(has(&sheets[0], "Non valable"), "the free offer prints its watermark");
    }

    #[test]
    fn the_legend_explains_symbols_outside_the_official_table() {
        let mut doc = Document::new();
        let child = doc.differentials[1].id;
        let mut c = crate::model::Circuit::new(10, child);
        c.points.push(crate::model::Point::new(11, "hood"));
        doc.circuits.push(c);
        let labels = crate::labels::compute(&doc);
        let pages = crate::layout::printed(&doc, &labels);
        let sheets = sheets(&doc, &pages, &crate::listing::rows(&doc, &labels), false, &texts());
        assert!(sheets[0].items.iter().any(|i| matches!(i, Item::Symbol { key, .. } if key == "hood")));
        assert!(sheets[0].items.iter().any(|i| matches!(i, Item::Text { text, .. } if text == "Hotte")));
    }
}
