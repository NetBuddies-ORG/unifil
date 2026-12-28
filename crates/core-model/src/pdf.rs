//! Vector PDF of the dossier, written without a dependency (docs/adr/0004-pdf-vectoriel.md).
//!
//! - It draws the same sheets (`dossier::sheets`) and scenes (`layout::printed`) as the preview on screen.
//! - Text uses the PDF standard fonts (Helvetica, Helvetica-Bold, Helvetica-Oblique; Symbol for "Δ" and "Ω"),
//!   in WinAnsi encoding: selectable, nothing to embed, widths known exactly (`metrics.rs`).
//! - The file is plain ASCII (content streams are not compressed), so it travels as a JSON string.
//!
//! Symbols are SVG fragments (`symbols.rs`); this module reads the small subset they use:
//! `path` (M L H V Q T A Z, absolute or relative), `circle`, `rect`, `text` and `g transform`.

use std::f32::consts::PI;
use std::fmt::Write as _;

use crate::dossier::{self, Item, Sheet, Texts, INK};
use crate::layout::Scene;
use crate::metrics;
use crate::picture::Pictures;
use crate::symbols;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Regular,
    Bold,
    /// Cross-references between sheets.
    Oblique,
}

impl Style {
    fn font(self) -> &'static str {
        match self {
            Style::Regular => "F1",
            Style::Bold => "F2",
            Style::Oblique => "F3",
        }
    }
}

const SYMBOL_FONT: &str = "F4";
/// Advance of "Ω" (code "W") in the Symbol font, in thousandths of an em (Adobe's metrics of Symbol).
const SYMBOL_OMEGA: u16 = 768;
/// Ink of the drawings and texts, as in the preview.
const STROKE: f32 = 1.6;

/// A character's advance in thousandths of an em. Characters outside WinAnsi print as "?".
fn advance(ch: char, style: Style) -> u16 {
    if ch == 'Δ' {
        return metrics::SYMBOL_DELTA;
    }
    if ch == 'Ω' {
        return SYMBOL_OMEGA;
    }
    let table = if style == Style::Bold {
        &metrics::HELVETICA_BOLD
    } else {
        &metrics::HELVETICA
    };
    let code = metrics::winansi(ch).unwrap_or(b'?');
    match table[(code - 32) as usize] {
        0 => table[(b'?' - 32) as usize],
        w => w,
    }
}

/// Width of `text` at `size`, in the units of the drawing.
pub fn text_width(text: &str, size: f32, style: Style) -> f32 {
    text.chars().map(|c| advance(c, style) as f32).sum::<f32>() * size / 1000.0
}

/// A number as written in a content stream.
fn num(v: f32) -> String {
    let s = format!("{v:.3}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" {
        String::from("0")
    } else {
        s.to_string()
    }
}

/// A PDF literal string: printable ASCII as is, everything else escaped, so the file stays ASCII.
fn literal(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() + 2);
    out.push('(');
    for &b in bytes {
        match b {
            b'(' | b')' | b'\\' => {
                out.push('\\');
                out.push(b as char);
            }
            0x20..=0x7E => out.push(b as char),
            _ => {
                let _ = write!(out, "\\{b:03o}");
            }
        }
    }
    out.push(')');
    out
}

fn rgb(hex: &str) -> (f32, f32, f32) {
    let v = u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap_or(0);
    (
        ((v >> 16) & 255) as f32 / 255.0,
        ((v >> 8) & 255) as f32 / 255.0,
        (v & 255) as f32 / 255.0,
    )
}

/// A content stream being written. Coordinates are those of the drawing: y grows downwards.
#[derive(Default)]
struct Canvas {
    out: String,
    /// Current point and start of the subpath, for relative commands and `Z`.
    cur: (f32, f32),
    start: (f32, f32),
}

impl Canvas {
    fn op(&mut self, s: &str) {
        self.out.push_str(s);
        self.out.push('\n');
    }
    fn save(&mut self) {
        self.op("q");
    }
    fn restore(&mut self) {
        self.op("Q");
    }
    fn cm(&mut self, m: [f32; 6]) {
        let s = format!(
            "{} {} {} {} {} {} cm",
            num(m[0]),
            num(m[1]),
            num(m[2]),
            num(m[3]),
            num(m[4]),
            num(m[5])
        );
        self.op(&s);
    }
    fn translate(&mut self, x: f32, y: f32) {
        if x != 0.0 || y != 0.0 {
            self.cm([1.0, 0.0, 0.0, 1.0, x, y]);
        }
    }
    fn scale(&mut self, sx: f32, sy: f32) {
        if sx != 1.0 || sy != 1.0 {
            self.cm([sx, 0.0, 0.0, sy, 0.0, 0.0]);
        }
    }
    fn rotate(&mut self, deg: f32) {
        let (s, c) = (deg * PI / 180.0).sin_cos();
        self.cm([c, s, -s, c, 0.0, 0.0]);
    }
    fn stroke_color(&mut self, hex: &str) {
        let (r, g, b) = rgb(hex);
        self.op(&format!("{} {} {} RG", num(r), num(g), num(b)));
    }
    fn fill_color(&mut self, hex: &str) {
        let (r, g, b) = rgb(hex);
        self.op(&format!("{} {} {} rg", num(r), num(g), num(b)));
    }
    fn line_width(&mut self, w: f32) {
        self.op(&format!("{} w", num(w)));
    }
    /// 0 butt, 1 round.
    fn caps(&mut self, cap: u8, join: u8) {
        self.op(&format!("{cap} J {join} j"));
    }
    fn move_to(&mut self, x: f32, y: f32) {
        self.op(&format!("{} {} m", num(x), num(y)));
        self.cur = (x, y);
        self.start = (x, y);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.op(&format!("{} {} l", num(x), num(y)));
        self.cur = (x, y);
    }
    fn curve_to(&mut self, c1: (f32, f32), c2: (f32, f32), p: (f32, f32)) {
        self.op(&format!(
            "{} {} {} {} {} {} c",
            num(c1.0),
            num(c1.1),
            num(c2.0),
            num(c2.1),
            num(p.0),
            num(p.1)
        ));
        self.cur = p;
    }
    fn close(&mut self) {
        self.op("h");
        self.cur = self.start;
    }
    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.op(&format!("{} {} {} {} re", num(x), num(y), num(w), num(h)));
    }
    fn circle(&mut self, cx: f32, cy: f32, r: f32) {
        let k = 0.552_284_8 * r;
        self.move_to(cx + r, cy);
        self.curve_to((cx + r, cy + k), (cx + k, cy + r), (cx, cy + r));
        self.curve_to((cx - k, cy + r), (cx - r, cy + k), (cx - r, cy));
        self.curve_to((cx - r, cy - k), (cx - k, cy - r), (cx, cy - r));
        self.curve_to((cx + k, cy - r), (cx + r, cy - k), (cx + r, cy));
        self.close();
    }

    /// Writes `text` with its baseline at (x, y), turned by `rotate` degrees (clockwise, as in SVG).
    fn text(
        &mut self,
        position: (f32, f32),
        text: &str,
        size: f32,
        style: Style,
        anchor: &str,
        rotate: f32,
    ) {
        if text.is_empty() {
            return;
        }
        let (x, y) = position;
        let (s, c) = (rotate * PI / 180.0).sin_cos();
        let shift = match anchor {
            "middle" => -text_width(text, size, style) / 2.0,
            "end" => -text_width(text, size, style),
            _ => 0.0,
        };
        let (x, y) = (x + shift * c, y + shift * s);
        // The drawing is flipped (y down): the text matrix flips it back.
        self.op(&format!(
            "BT {} {} {} {} {} {} Tm",
            num(c),
            num(s),
            num(s),
            num(-c),
            num(x),
            num(y)
        ));
        // Runs of one font: "Δ" and "Ω" come from the Symbol font, everything else from Helvetica.
        let mut run: Vec<u8> = Vec::new();
        let mut font = "";
        let flush = |canvas: &mut Canvas, font: &str, run: &mut Vec<u8>| {
            if !run.is_empty() {
                let op = format!("/{font} {} Tf {} Tj", num(size), literal(run));
                canvas.op(&op);
                run.clear();
            }
        };
        for ch in text.chars() {
            let (f, byte) = match ch {
                'Δ' => (SYMBOL_FONT, b'D'),
                'Ω' => (SYMBOL_FONT, b'W'),
                _ => (style.font(), metrics::winansi(ch).unwrap_or(b'?')),
            };
            if f != font {
                flush(self, font, &mut run);
                font = f;
            }
            run.push(byte);
        }
        flush(self, font, &mut run);
        self.op("ET");
    }

    /// An SVG path `d`, relative commands included. Quadratic curves and arcs become cubic curves.
    fn path(&mut self, d: &str) {
        let tokens = tokenize(d);
        let mut i = 0;
        let mut cmd = 'M';
        let mut ctrl: Option<(f32, f32)> = None;
        let nums = |i: &mut usize, n: usize| -> Option<Vec<f32>> {
            let out: Vec<f32> = tokens[*i..]
                .iter()
                .take(n)
                .map_while(|t| if let Tok::Num(v) = t { Some(*v) } else { None })
                .collect();
            if out.len() == n {
                *i += n;
                Some(out)
            } else {
                None
            }
        };
        while i < tokens.len() {
            if let Tok::Cmd(c) = tokens[i] {
                cmd = c;
                i += 1;
                if c == 'Z' || c == 'z' {
                    self.close();
                    ctrl = None;
                    continue;
                }
            }
            let rel = cmd.is_ascii_lowercase();
            let (ox, oy) = if rel { self.cur } else { (0.0, 0.0) };
            let quad_ctrl = ctrl.take();
            match cmd.to_ascii_uppercase() {
                'M' => {
                    let Some(v) = nums(&mut i, 2) else { break };
                    self.move_to(ox + v[0], oy + v[1]);
                    cmd = if rel { 'l' } else { 'L' }; // following pairs are lines
                }
                'L' => {
                    let Some(v) = nums(&mut i, 2) else { break };
                    self.line_to(ox + v[0], oy + v[1]);
                }
                'H' => {
                    let Some(v) = nums(&mut i, 1) else { break };
                    let y = self.cur.1;
                    self.line_to(ox + v[0], y);
                }
                'V' => {
                    let Some(v) = nums(&mut i, 1) else { break };
                    let x = self.cur.0;
                    self.line_to(x, oy + v[0]);
                }
                'Q' | 'T' => {
                    let q = if cmd.eq_ignore_ascii_case(&'Q') {
                        let Some(v) = nums(&mut i, 4) else { break };
                        (ox + v[0], oy + v[1], ox + v[2], oy + v[3])
                    } else {
                        let Some(v) = nums(&mut i, 2) else { break };
                        // The control point mirrors the previous one.
                        let (qx, qy) = quad_ctrl.map_or(self.cur, |(px, py)| {
                            (2.0 * self.cur.0 - px, 2.0 * self.cur.1 - py)
                        });
                        (qx, qy, ox + v[0], oy + v[1])
                    };
                    let p0 = self.cur;
                    let c1 = (
                        p0.0 + 2.0 / 3.0 * (q.0 - p0.0),
                        p0.1 + 2.0 / 3.0 * (q.1 - p0.1),
                    );
                    let c2 = (q.2 + 2.0 / 3.0 * (q.0 - q.2), q.3 + 2.0 / 3.0 * (q.1 - q.3));
                    self.curve_to(c1, c2, (q.2, q.3));
                    ctrl = Some((q.0, q.1));
                }
                'A' => {
                    let Some(v) = nums(&mut i, 7) else { break };
                    self.arc(
                        v[0],
                        v[1],
                        v[2],
                        v[3] != 0.0,
                        v[4] != 0.0,
                        (ox + v[5], oy + v[6]),
                    );
                }
                _ => break, // not used by the symbols
            }
        }
    }

    /// SVG elliptical arc from the current point to `to` (SVG 1.1, appendix F.6.5).
    fn arc(&mut self, rx: f32, ry: f32, phi_deg: f32, large: bool, sweep: bool, to: (f32, f32)) {
        let (x1, y1) = self.cur;
        let (x2, y2) = to;
        let (mut rx, mut ry) = (rx.abs(), ry.abs());
        if rx == 0.0 || ry == 0.0 || (x1 == x2 && y1 == y2) {
            self.line_to(x2, y2);
            return;
        }
        let (sp, cp) = (phi_deg * PI / 180.0).sin_cos();
        let (dx, dy) = ((x1 - x2) / 2.0, (y1 - y2) / 2.0);
        let (x1p, y1p) = (cp * dx + sp * dy, -sp * dx + cp * dy);
        let lambda = x1p * x1p / (rx * rx) + y1p * y1p / (ry * ry);
        if lambda > 1.0 {
            rx *= lambda.sqrt();
            ry *= lambda.sqrt();
        }
        let num_ = rx * rx * ry * ry - rx * rx * y1p * y1p - ry * ry * x1p * x1p;
        let den = rx * rx * y1p * y1p + ry * ry * x1p * x1p;
        let coef = (num_ / den).max(0.0).sqrt() * if large == sweep { -1.0 } else { 1.0 };
        let (cxp, cyp) = (coef * rx * y1p / ry, -coef * ry * x1p / rx);
        let (cx, cy) = (
            cp * cxp - sp * cyp + (x1 + x2) / 2.0,
            sp * cxp + cp * cyp + (y1 + y2) / 2.0,
        );
        let angle =
            |u: (f32, f32), v: (f32, f32)| (u.0 * v.1 - u.1 * v.0).atan2(u.0 * v.0 + u.1 * v.1);
        let theta = angle((1.0, 0.0), ((x1p - cxp) / rx, (y1p - cyp) / ry));
        let mut delta = angle(
            ((x1p - cxp) / rx, (y1p - cyp) / ry),
            ((-x1p - cxp) / rx, (-y1p - cyp) / ry),
        );
        if !sweep && delta > 0.0 {
            delta -= 2.0 * PI;
        } else if sweep && delta < 0.0 {
            delta += 2.0 * PI;
        }
        let parts = (delta.abs() / (PI / 2.0)).ceil().max(1.0) as usize;
        let step = delta / parts as f32;
        let alpha = 4.0 / 3.0 * (step / 4.0).tan();
        let point = |t: f32| {
            (
                cx + rx * t.cos() * cp - ry * t.sin() * sp,
                cy + rx * t.cos() * sp + ry * t.sin() * cp,
            )
        };
        let tangent = |t: f32| {
            (
                -rx * t.sin() * cp - ry * t.cos() * sp,
                -rx * t.sin() * sp + ry * t.cos() * cp,
            )
        };
        for k in 0..parts {
            let (t1, t2) = (theta + step * k as f32, theta + step * (k + 1) as f32);
            let (p1, d1, p2, d2) = (point(t1), tangent(t1), point(t2), tangent(t2));
            let end = if k + 1 == parts { (x2, y2) } else { p2 };
            self.curve_to(
                (p1.0 + alpha * d1.0, p1.1 + alpha * d1.1),
                (p2.0 - alpha * d2.0, p2.1 - alpha * d2.1),
                end,
            );
        }
    }

    /// Draws a symbol fragment with the current transform: stroked in ink, `circle.fill` filled.
    fn fragment(&mut self, svg: &str) {
        self.save();
        self.stroke_color(INK);
        self.fill_color(INK);
        self.line_width(STROKE);
        self.caps(1, 1);
        let mut rest = svg;
        while let Some(open) = rest.find('<') {
            rest = &rest[open + 1..];
            let Some(close) = rest.find('>') else { break };
            let tag = &rest[..close];
            rest = &rest[close + 1..];
            if let Some(name) = tag.strip_prefix('/') {
                if name.trim() == "g" {
                    self.restore();
                }
                continue;
            }
            let name = tag
                .split_whitespace()
                .next()
                .unwrap_or("")
                .trim_end_matches('/');
            let attr = |key: &str| attribute(tag, key);
            let f = |key: &str| attr(key).and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0);
            match name {
                "g" => {
                    self.save();
                    self.transform(attr("transform").unwrap_or(""));
                }
                "path" => {
                    let butt = attr("style").is_some_and(|s| s.contains("stroke-linecap:butt"));
                    if butt {
                        self.save();
                        self.caps(0, 1);
                    }
                    self.path(attr("d").unwrap_or(""));
                    self.op("S");
                    if butt {
                        self.restore();
                    }
                }
                "circle" => {
                    self.circle(f("cx"), f("cy"), f("r"));
                    if attr("class") == Some("fill") {
                        self.op("B");
                    } else if attr("fill") == Some("#fff") {
                        self.save();
                        self.fill_color("#ffffff");
                        self.op("B");
                        self.restore();
                    } else {
                        self.op("S");
                    }
                }
                "rect" => {
                    self.rect(f("x"), f("y"), f("width"), f("height"));
                    self.op("S");
                }
                "text" => {
                    let end = rest.find("</text>").unwrap_or(rest.len());
                    let content = rest[..end].to_string();
                    rest = &rest[(end + "</text>".len()).min(rest.len())..];
                    let style = if attr("font-weight") == Some("700") {
                        Style::Bold
                    } else {
                        Style::Regular
                    };
                    let size = attr("font-size")
                        .and_then(|v| v.parse().ok())
                        .unwrap_or(11.0);
                    self.text(
                        (f("x"), f("y")),
                        &content,
                        size,
                        style,
                        attr("text-anchor").unwrap_or("start"),
                        0.0,
                    );
                }
                _ => {}
            }
        }
        self.restore();
    }

    /// `translate(x y)`, `scale(s)`, `rotate(a cx cy)`, applied left to right as in SVG.
    fn transform(&mut self, list: &str) {
        for part in list.split(')') {
            let Some((name, args)) = part.split_once('(') else {
                continue;
            };
            let v: Vec<f32> = args
                .split([' ', ','])
                .filter_map(|a| a.trim().parse().ok())
                .collect();
            match (name.trim(), v.as_slice()) {
                ("translate", [x, y]) => self.translate(*x, *y),
                ("translate", [x]) => self.translate(*x, 0.0),
                ("scale", [s]) => self.scale(*s, *s),
                ("scale", [sx, sy]) => self.scale(*sx, *sy),
                ("rotate", [a]) => self.rotate(*a),
                ("rotate", [a, cx, cy]) => {
                    self.translate(*cx, *cy);
                    self.rotate(*a);
                    self.translate(-cx, -cy);
                }
                _ => {}
            }
        }
    }
}

fn attribute<'a>(tag: &'a str, key: &str) -> Option<&'a str> {
    let pattern = format!(" {key}=\"");
    let start = tag.find(&pattern)? + pattern.len();
    let len = tag[start..].find('"')?;
    Some(&tag[start..start + len])
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Tok {
    Cmd(char),
    Num(f32),
}

fn tokenize(d: &str) -> Vec<Tok> {
    let mut out = Vec::new();
    let mut number = String::new();
    let push = |number: &mut String, out: &mut Vec<Tok>| {
        if let Ok(v) = number.parse::<f32>() {
            out.push(Tok::Num(v));
        }
        number.clear();
    };
    for ch in d.chars() {
        match ch {
            '0'..='9' => number.push(ch),
            '.' if number.contains('.') => {
                push(&mut number, &mut out);
                number.push('.');
            }
            '.' => number.push('.'),
            '-' | '+' => {
                push(&mut number, &mut out);
                number.push(ch);
            }
            c if c.is_ascii_alphabetic() => {
                push(&mut number, &mut out);
                out.push(Tok::Cmd(c));
            }
            _ => push(&mut number, &mut out),
        }
    }
    push(&mut number, &mut out);
    out
}

/// One scene of the diagram, as `ui/src/lib/Unifilaire.svelte` draws it on paper.
fn scene(c: &mut Canvas, scene: &Scene, texts: &Texts) {
    c.save();
    c.stroke_color(INK);
    c.fill_color(INK);
    c.caps(0, 0);
    for l in scene.lines.iter().filter(|l| l.class != "ghost") {
        c.line_width(match l.class {
            "bus" => 3.0,
            "frame" => 0.8,
            _ => STROKE,
        });
        c.move_to(l.x1, l.y1);
        c.line_to(l.x2, l.y2);
        c.op("S");
    }
    c.line_width(STROKE);
    for k in &scene.contacts {
        c.path(&format!(
            "M{} {} V{} M{} {} L{} {}",
            k.x,
            k.y,
            k.y + 6.0,
            k.x,
            k.y + 30.0,
            k.x - 9.0,
            k.y + 8.0
        ));
        c.op("S");
        c.circle(k.x - 9.0, k.y + 8.0, 2.6);
        c.op("f");
    }
    if !scene.masks.is_empty() {
        c.save();
        c.fill_color("#ffffff");
        for m in &scene.masks {
            c.rect(m.x, m.y, m.w, m.h);
            c.op("f");
        }
        c.restore();
    }
    for s in &scene.symbols {
        c.save();
        c.translate(s.x, s.y);
        if s.vertical {
            // Laying marks are drawn for a horizontal wire: turned along the vertical feed.
            c.rotate(-90.0);
            c.translate(-20.0, -26.0);
        } else {
            c.scale(s.scale, s.scale);
        }
        c.fragment(&symbols::on_diagram(&s.kind, s.inline, s.per_box, &s.opts));
        c.restore();
    }
    for t in &scene.texts {
        let (text, style) = match &t.page_ref {
            Some(r) => {
                let key = r.key.unwrap_or(if r.to {
                    "ref.to"
                } else if r.detail.is_empty() {
                    "ref.from"
                } else {
                    "ref.fromDetail"
                });
                (
                    dossier::tr(
                        texts,
                        key,
                        &[("page", r.page.to_string()), ("detail", r.detail.clone())],
                    ),
                    Style::Oblique,
                )
            }
            None => match t.key {
                Some(key) => (dossier::tr(texts, key, &[]), Style::Regular),
                None => (
                    t.text.clone(),
                    if t.bold { Style::Bold } else { Style::Regular },
                ),
            },
        };
        let size = if t.bold { 13.0 } else { 11.0 };
        c.text(
            (t.x, t.y),
            &text,
            size,
            style,
            t.anchor,
            if t.vertical { -90.0 } else { 0.0 },
        );
    }
    c.restore();
}

/// The JPEG pictures of the plans, each written once into the file as an image (`/Im1`…), as they are: the PDF
/// reads JPEG itself (DCTDecode), in hexadecimal so that the file stays ASCII (`crates/AGENTS.md`).
struct Images<'a> {
    pictures: &'a Pictures,
    used: Vec<String>,
}

impl Images<'_> {
    /// The name of a picture in the page resources, once it is known to be a JPEG the PDF can carry.
    fn name(&mut self, key: &str) -> Option<String> {
        let p = self.pictures.get(key)?;
        let bytes = crate::picture::decode(&p.data)?;
        if p.mime != "image/jpeg"
            || !matches!(crate::picture::jpeg_frame(&bytes), Some((_, _, 1 | 3 | 4)))
        {
            return None;
        }
        let i = match self.used.iter().position(|k| k == key) {
            Some(i) => i,
            None => {
                self.used.push(key.to_string());
                self.used.len() - 1
            }
        };
        Some(format!("Im{}", i + 1))
    }
}

/// An image object for a JPEG: its size and colours from its frame header, its bytes in hexadecimal.
fn image_object(data: &str) -> String {
    let bytes = crate::picture::decode(data).unwrap_or_default();
    let (w, h, n) = crate::picture::jpeg_frame(&bytes).unwrap_or((1, 1, 3));
    let space = match n {
        1 => "/DeviceGray",
        4 => "/DeviceCMYK",
        _ => "/DeviceRGB",
    };
    let mut hex = String::with_capacity(bytes.len() * 2 + bytes.len() / 64 + 2);
    for (i, b) in bytes.iter().enumerate() {
        if i > 0 && i % 64 == 0 {
            hex.push('\n');
        }
        let _ = write!(hex, "{b:02x}");
    }
    hex.push('>');
    // An Adobe CMYK JPEG stores its inks inverted.
    let decode = if n == 4 {
        " /Decode [1 0 1 0 1 0 1 0]"
    } else {
        ""
    };
    format!("<< /Type /XObject /Subtype /Image /Width {w} /Height {h} /ColorSpace {space} /BitsPerComponent 8{decode} /Filter [/ASCIIHexDecode /DCTDecode] /Length {} >>\nstream\n{hex}\nendstream", hex.len())
}

fn sheet(c: &mut Canvas, sheet: &Sheet, scenes: &[Scene], texts: &Texts, images: &mut Images) {
    if let Some(p) = sheet.diagram {
        if let Some(s) = scenes.get(p.page) {
            c.save();
            c.translate(p.x, p.y);
            c.scale(p.w / s.width, p.h / s.height);
            self::scene(c, s, texts);
            c.restore();
        }
    }
    for item in &sheet.items {
        match item {
            Item::Rect {
                x,
                y,
                w,
                h,
                stroke,
                fill,
                width,
            } => {
                c.save();
                if let Some(f) = fill {
                    c.fill_color(f);
                }
                if let Some(s) = stroke {
                    c.stroke_color(s);
                    c.line_width(*width);
                }
                c.rect(*x, *y, *w, *h);
                c.op(match (stroke, fill) {
                    (Some(_), Some(_)) => "B",
                    (None, Some(_)) => "f",
                    (Some(_), None) => "S",
                    (None, None) => "n",
                });
                c.restore();
            }
            Item::Line {
                x1,
                y1,
                x2,
                y2,
                color,
                width,
            } => {
                c.save();
                c.stroke_color(color);
                c.line_width(*width);
                c.move_to(*x1, *y1);
                c.line_to(*x2, *y2);
                c.op("S");
                c.restore();
            }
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
                c.save();
                c.fill_color(color);
                c.text(
                    (*x, *y),
                    text,
                    *size,
                    if *bold { Style::Bold } else { Style::Regular },
                    anchor,
                    *rotate,
                );
                c.restore();
            }
            Item::Symbol {
                x,
                y,
                scale,
                key,
                rotate,
            } => {
                c.save();
                c.translate(*x, *y);
                c.scale(*scale, *scale);
                if *rotate != 0.0 {
                    c.translate(20.0, 20.0);
                    c.rotate(*rotate);
                    c.translate(-20.0, -20.0);
                }
                c.fragment(&symbols::for_legend(key));
                c.restore();
            }
            Item::Zone { points, fill } => {
                c.save();
                c.op("/GZ gs");
                c.fill_color(fill);
                let mut corners = points.iter();
                if let Some(first) = corners.next() {
                    c.move_to(first[0], first[1]);
                    corners.for_each(|p| c.line_to(p[0], p[1]));
                    c.close();
                }
                c.op("f");
                c.restore();
            }
            Item::Image {
                x,
                y,
                w,
                h,
                rotate,
                mirror,
                picture,
            } => {
                // Only a picture written into the file (a JPEG, `Images`) is drawn; another one is left out.
                if let Some(name) = images.name(picture) {
                    c.save();
                    c.translate(*x, *y);
                    if *rotate != 0.0 {
                        c.rotate(*rotate);
                    }
                    if *mirror {
                        c.scale(-1.0, 1.0);
                    }
                    // The unit square of the picture, its first row at the top: y runs downwards here.
                    c.cm([*w, 0.0, 0.0, -*h, -*w / 2.0, *h / 2.0]);
                    c.op(&format!("/{name} Do"));
                    c.restore();
                }
            }
            Item::Strokes {
                lines,
                color,
                width,
                dashed,
            } => {
                c.save();
                c.stroke_color(color);
                c.line_width(*width);
                c.op("1 J 1 j");
                if *dashed {
                    c.op("[3 2.5] 0 d");
                }
                for line in lines {
                    let mut points = line.iter();
                    if let Some(first) = points.next() {
                        c.move_to(first[0], first[1]);
                        points.for_each(|p| c.line_to(p[0], p[1]));
                    }
                }
                c.op("S");
                c.restore();
            }
        }
    }
}

/// The whole dossier as a PDF file: one page per sheet, A4 or A3, landscape or upright like the sheet.
pub fn document(
    sheets: &[Sheet],
    scenes: &[Scene],
    texts: &Texts,
    a3: bool,
    title: &str,
    pictures: &Pictures,
) -> String {
    // A4 is 297 x 210 mm, A3 420 x 297 mm, in points (1/72 inch).
    let (pw, ph) = if a3 {
        (1190.55, 841.89)
    } else {
        (841.89, 595.28)
    };
    let k = pw / dossier::W;

    let mut objects: Vec<String> = vec![
        String::new(), // 1: catalog, written once the pages are numbered
        String::new(), // 2: page tree
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".into(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>"
            .into(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Oblique /Encoding /WinAnsiEncoding >>"
            .into(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Symbol >>".into(),
        format!(
            "<< /Title {} /Producer (Unifil) >>",
            literal(
                &title
                    .chars()
                    .map(|ch| metrics::winansi(ch).unwrap_or(b'?'))
                    .collect::<Vec<u8>>()
            )
        ),
    ];
    // Pages first; the images and the transparency they use are written after them, and the pages name them by
    // the numbers they will have.
    let mut images = Images {
        pictures,
        used: Vec::new(),
    };
    let page_size = |s: &Sheet| {
        if s.height > s.width {
            (ph, pw)
        } else {
            (pw, ph)
        }
    };
    let mut contents = Vec::new();
    for s in sheets {
        let mut c = Canvas::default();
        // Drawing units to points, y downwards like the preview.
        c.cm([k, 0.0, 0.0, -k, 0.0, page_size(s).1]);
        sheet(&mut c, s, scenes, texts, &mut images);
        contents.push(c.out);
    }
    let zones = sheets
        .iter()
        .any(|s| s.items.iter().any(|i| matches!(i, Item::Zone { .. })));
    let after_pages = objects.len() + 2 * sheets.len() + 1;
    let mut resources = String::from("<< /Font << /F1 3 0 R /F2 4 0 R /F3 5 0 R /F4 6 0 R >>");
    if zones {
        let _ = write!(resources, " /ExtGState << /GZ {after_pages} 0 R >>");
    }
    if !images.used.is_empty() {
        let first = after_pages + usize::from(zones);
        let names: Vec<String> = (0..images.used.len())
            .map(|i| format!("/Im{} {} 0 R", i + 1, first + i))
            .collect();
        let _ = write!(resources, " /XObject << {} >>", names.join(" "));
    }
    resources.push_str(" >>");
    let mut kids = Vec::new();
    for (out, s) in contents.into_iter().zip(sheets) {
        let (pw, ph) = page_size(s);
        let page_id = objects.len() + 1;
        objects.push(format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {} {}] /Resources {resources} /Contents {} 0 R >>", num(pw), num(ph), page_id + 1));
        objects.push(format!(
            "<< /Length {} >>\nstream\n{}\nendstream",
            out.len(),
            out
        ));
        kids.push(format!("{page_id} 0 R"));
    }
    // Zones are half-transparent (format 20).
    if zones {
        objects.push(String::from("<< /Type /ExtGState /ca 0.5 >>"));
    }
    for key in &images.used {
        objects.push(image_object(&pictures[key].data));
    }
    objects[0] = String::from("<< /Type /Catalog /Pages 2 0 R >>");
    objects[1] = format!(
        "<< /Type /Pages /Kids [{}] /Count {} >>",
        kids.join(" "),
        kids.len()
    );

    let mut out = String::from("%PDF-1.4\n");
    let mut offsets = Vec::with_capacity(objects.len());
    for (i, body) in objects.iter().enumerate() {
        offsets.push(out.len());
        let _ = write!(out, "{} 0 obj\n{body}\nendobj\n", i + 1);
    }
    let xref = out.len();
    let _ = write!(out, "xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1);
    for o in offsets {
        let _ = writeln!(out, "{o:010} 00000 n ");
    }
    let _ = write!(
        out,
        "trailer\n<< /Size {} /Root 1 0 R /Info 7 0 R >>\nstartxref\n{xref}\n%%EOF\n",
        objects.len() + 1
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widths_come_from_the_adobe_metrics() {
        // Helvetica: "H" 722, "e" 556; bold "W" 944; "Δ" from Symbol 612.
        assert_eq!(text_width("He", 1000.0, Style::Regular), 1278.0);
        assert_eq!(text_width("W", 10.0, Style::Bold), 9.44);
        assert_eq!(text_width("ΔI", 1000.0, Style::Bold), 612.0 + 278.0);
        assert_eq!(
            text_width("é", 1000.0, Style::Regular),
            text_width("e", 1000.0, Style::Regular)
        );
    }

    #[test]
    fn strings_stay_ascii_and_escaped() {
        assert_eq!(literal(b"a(b)\\"), "(a\\(b\\)\\\\)");
        assert_eq!(literal(&[b'L', 0xE9, b'g']), "(L\\351g)");
    }

    #[test]
    fn relative_and_curved_paths_end_where_svg_ends_them() {
        let mut c = Canvas::default();
        c.path("M12 14 q4 -4 8 0 t8 0");
        assert_eq!(c.cur, (28.0, 14.0));
        c.path("M10 15.5 h2 m1.5 0 h2");
        assert_eq!(c.cur, (15.5, 15.5));
        c.path("M12.5 28 A7.5 7 0 0 1 27.5 28");
        assert_eq!(c.cur, (27.5, 28.0));
        assert!(
            c.out.lines().filter(|l| l.ends_with(" c")).count() >= 4,
            "curves, not straight lines"
        );
        // The arc passes through its top (y down): the upper half of the socket.
        assert!(c.out.contains("20 21 c"), "{}", c.out);
    }

    #[test]
    fn a_delta_is_taken_from_the_symbol_font() {
        let mut c = Canvas::default();
        c.text((0.0, 0.0), "ΔI", 11.0, Style::Bold, "start", 0.0);
        assert!(c.out.contains("/F4 11 Tf (D) Tj") && c.out.contains("/F2 11 Tf (I) Tj"));
    }

    #[test]
    fn an_omega_is_taken_from_the_symbol_font() {
        let mut c = Canvas::default();
        c.text((0.0, 0.0), "R = 25 Ω", 11.0, Style::Regular, "start", 0.0);
        assert!(c.out.contains("/F4 11 Tf (W) Tj"), "{}", c.out);
        assert_eq!(text_width("Ω", 1000.0, Style::Regular), 768.0);
    }

    #[test]
    fn the_file_is_a_well_formed_ascii_pdf() {
        let mut doc = crate::model::Document::new();
        doc.meta.street = String::from("Rue de l'Église");
        doc.meta.house = String::from("3");
        doc.meta.postcode = String::from("4000");
        doc.meta.city = String::from("Liège");
        let child = doc.differentials[1].id;
        let mut circuit = crate::model::Circuit::new(10, child);
        for (id, kind) in [
            (11, "socket"),
            (12, "light"),
            (13, "microwave"),
            (14, "hood"),
        ] {
            circuit.push_alone(crate::model::Point::new(id, kind));
        }
        doc.circuits.push(circuit);
        let labels = crate::labels::compute(&doc);
        let scenes = crate::layout::printed(&doc, &labels);
        let rows = crate::listing::rows(&doc, &labels);
        let texts = Texts::new();
        let sheets = dossier::sheets(&doc, &scenes, &rows, &texts);
        let pdf = document(
            &sheets,
            &scenes,
            &texts,
            false,
            &doc.meta.address_line(),
            &Pictures::new(),
        );
        assert!(pdf.is_ascii());
        assert!(pdf.starts_with("%PDF-1.4\n") && pdf.ends_with("%%EOF\n"));
        assert_eq!(pdf.matches("/Type /Page ").count(), sheets.len());
        // Every cross-reference offset points at its object.
        let mut checked = 0;
        let xref = pdf.find("\nxref\n").unwrap() + 1; // not the "xref" of "startxref"
        for (i, line) in pdf[xref..]
            .lines()
            .skip(3)
            .take_while(|l| l.ends_with(" n "))
            .enumerate()
        {
            checked = i + 1;
            let offset: usize = line[..10].parse().unwrap();
            assert!(
                pdf[offset..].starts_with(&format!("{} 0 obj", i + 1)),
                "object {}",
                i + 1
            );
        }
        assert_eq!(checked, 7 + 2 * sheets.len());
        let startxref: usize = pdf
            .rsplit("startxref\n")
            .next()
            .unwrap()
            .lines()
            .next()
            .unwrap()
            .parse()
            .unwrap();
        assert_eq!(startxref, xref);
        // Each stream declares its exact length.
        for part in pdf.split("<< /Length ").skip(1) {
            let (len, rest) = part.split_once(" >>\nstream\n").unwrap();
            let len: usize = len.parse().unwrap();
            assert!(rest[len..].starts_with("\nendstream"));
        }
        // Every dossier is complete: no mention of an offer, no transparency.
        assert!(
            !pdf.contains("NON VALABLE")
                && !pdf.contains("Version gratuite")
                && !pdf.contains("ExtGState")
        );
        // The address on two lines in the title block of every sheet.
        assert_eq!(
            pdf.matches("(Rue de l'\\311glise 3) Tj").count(),
            sheets.len()
        );
        assert_eq!(pdf.matches("(4000 Li\\350ge) Tj").count(), sheets.len());
    }

    #[test]
    fn dashed_opening_strokes_emit_pdf_dash_pattern() {
        let mut c = Canvas::default();
        let s = Sheet {
            part: dossier::SheetPart::Plan,
            width: dossier::W,
            height: dossier::H,
            diagram: None,
            items: vec![Item::Strokes {
                lines: vec![vec![[10.0, 20.0], [50.0, 20.0]]],
                color: "#7b8594",
                width: 0.55,
                dashed: true,
            }],
        };
        let mut images = Images {
            pictures: &Pictures::new(),
            used: Vec::new(),
        };
        sheet(&mut c, &s, &[], &Texts::new(), &mut images);
        assert!(c.out.contains("[3 2.5] 0 d"), "{}", c.out);
    }
}
