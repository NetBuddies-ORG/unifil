//! A small picture of the single-line diagram (first printed sheet), for the home screen and the templates.
//! A standalone SVG with its own style, meant for an `<img>`: it holds no text typed by the user (labels,
//! cable names and the title block are left out), only lines and symbol drawings.

use std::fmt::Write as _;

use crate::labels;
use crate::layout;
use crate::model::Document;
use crate::symbols;

const STYLE: &str = ".w{stroke:#1b2330;stroke-width:1.6;fill:none}.b{stroke:#1b2330;stroke-width:3}.k{fill:#1b2330}\
.sy{fill:none;stroke:#1b2330;stroke-width:1.6;stroke-linecap:round;stroke-linejoin:round}.sy .fill{fill:#1b2330}\
.sy text{fill:#1b2330;stroke:none;font-family:Helvetica,Arial,sans-serif}";

fn n(v: f32) -> String {
    let s = format!("{v:.1}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

pub fn svg(doc: &Document) -> String {
    let labels = labels::compute(doc);
    let pages = layout::printed(doc, &labels);
    let Some(scene) = pages.first() else {
        return String::new();
    };
    let mut out = String::with_capacity(8 * 1024);
    let _ = write!(
        out,
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {} {}"><style>{STYLE}</style>"#,
        n(scene.width),
        n(scene.height)
    );
    out.push_str(r##"<rect width="100%" height="100%" fill="#fff"/>"##);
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

#[cfg(test)]
mod tests {
    use super::*;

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
}
