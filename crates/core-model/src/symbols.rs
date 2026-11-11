//! Drawings of the symbols, after table 2.23 of the RGIE: the single source for the screen and the PDF.
//! Each symbol fits a 40 x 40 box and is a small SVG fragment (path, circle, rect, text, g), drawn with the
//! stroke of its context. `circle.fill` is filled with the ink. Text is never rotated.
//! Ported from `maquette/symbols.js` through `ui/src/lib/symbols.ts`.

use std::collections::BTreeMap;

use crate::catalog;

/// A number as written in a drawing: at most two decimals, no trailing zero.
fn n(v: f64) -> String {
    let s = format!("{v:.2}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

const BOX: &str = r#"<rect x="7" y="7" width="26" height="26"/>"#;

fn dot(x: f64, y: f64, r: f64) -> String {
    format!(r#"<circle class="fill" cx="{}" cy="{}" r="{}"/>"#, n(x), n(y), n(r))
}

fn txt(t: &str, x: f64, y: f64, size: f64) -> String {
    format!(r#"<text x="{}" y="{}" font-size="{}" font-weight="700" text-anchor="middle">{t}</text>"#, n(x), n(y), n(size))
}

fn lab(t: &str) -> String {
    format!("{BOX}{}", txt(t, 20.0, 24.0, if t.chars().count() > 2 { 8.5 } else { 11.0 }))
}

fn ast(x: f64, y: f64, r: f64) -> String {
    let (a, b) = (r * 0.87, r / 2.0);
    format!(r#"<path d="M{} {} V{} M{} {} L{} {} M{} {} L{} {}"/>"#, n(x), n(y - r), n(y + r), n(x - a), n(y - b), n(x + a), n(y + b), n(x + a), n(y - b), n(x - a), n(y + b))
}

fn vlines(x0: f64, x1: f64, y0: f64, y1: f64) -> String {
    let mut d = String::new();
    let mut x = x0;
    while x <= x1 {
        d += &format!("M{} {} V{} ", n(x), n(y0), n(y1));
        x += 4.0;
    }
    format!(r#"<path d="{d}"/>"#)
}

fn hatch_circle(cx: f64, cy: f64, r: f64) -> String {
    let mut d = String::new();
    let mut x = cx - r + 4.0;
    while x < cx + r {
        let h = (r * r - (x - cx) * (x - cx)).sqrt();
        d += &format!("M{} {:.1} V{:.1} ", n(x), cy - h, cy + h);
        x += 4.0;
    }
    format!(r#"<circle cx="{}" cy="{}" r="{}"/><path d="{d}"/>"#, n(cx), n(cy), n(r))
}

// Socket: geometry taken from the official table (p. 54). The stem reaches the earth bar, tangent to the top
// of the arc; several outlets on one box repeat the pattern.
const STEM: f64 = 6.0;
const BAR: f64 = 21.0;
const HALF: f64 = 9.0;
const RX: f64 = 7.5;
const RY: f64 = 7.0;
const TICK: f64 = 2.5;
const PITCH: f64 = 10.0;

fn socket_path(per_box: u8) -> String {
    let mut d = format!("M20 {} V{}", n(STEM), n(BAR));
    for k in 0..per_box.clamp(1, 4) {
        let b = BAR + PITCH * k as f64;
        let e = b + RY;
        d += &format!(
            " M{} {} H{} M{} {} A{} {} 0 0 1 {} {} M{} {} H{} M{} {} H{}",
            n(20.0 - HALF), n(b), n(20.0 + HALF),
            n(20.0 - RX), n(e), n(RX), n(RY), n(20.0 + RX), n(e),
            n(20.0 - RX - TICK), n(e), n(20.0 - RX),
            n(20.0 + RX), n(e), n(20.0 + RX + TICK)
        );
    }
    format!(r#"<path d="{d}" style="stroke-linecap:butt"/>"#)
}

const INTER: &str = r#"<circle cx="14" cy="28" r="4"/><path d="M17 25 L29 8"/>"#;
const LONG: &str = r#"<rect x="3" y="12" width="34" height="16"/>"#;

fn comb(x: f64, y: f64) -> String {
    format!(r#"<path d="M{} {} V{} H{} V{} M{} {} V{}"/>"#, n(x), n(y + 7.0), n(y), n(x + 10.0), n(y + 7.0), n(x + 5.0), n(y), n(y + 7.0))
}

/// The drawing of a symbol that does not depend on the number of outlets. `None` for an unknown key.
fn fixed(key: &str) -> Option<String> {
    let s = match key {
        "meter" => format!(r#"{BOX}<path d="M7 12 H33"/><text x="20" y="27" font-size="9" text-anchor="middle">kWh</text>"#),
        "earth" => r#"<path d="M20 4 V20 M8 20 H32 M12 25 H28 M16 30 H24"/>"#.into(),
        "differential" => format!(r#"<path d="M16 4 V10 M16 36 V30 L7 10"/>{}{}"#, dot(7.0, 10.0, 2.6), txt("ΔI", 29.0, 24.0, 11.0)),
        "circuit" => format!(r#"<path d="M16 4 V10 M16 36 V30 L7 10"/>{}{}"#, dot(7.0, 10.0, 2.6), txt("C", 29.0, 24.0, 11.0)),
        "data_socket" => r#"<path d="M6 20 H18 M27 10 H18 V30 H27"/>"#.into(),
        "light" => r#"<path d="M10 10 L30 30 M30 10 L10 30"/>"#.into(),
        "wall_light" => r#"<path d="M8 12 L24 28 M24 12 L8 28 M32 6 V34"/>"#.into(),
        "fluorescent" => r#"<path d="M6 20 H34 M6 13 V27 M34 13 V27"/>"#.into(),
        "cooker" => format!("{BOX}{}{}{}", dot(14.0, 14.0, 2.6), dot(26.0, 14.0, 2.6), dot(26.0, 26.0, 2.6)),
        "oven" => format!(r#"{BOX}<path d="M7 12 H33"/>{}"#, dot(20.0, 24.0, 3.0)),
        "microwave" => format!(r#"{BOX}<path d="M12 14 q4 -4 8 0 t8 0 M12 20 q4 -4 8 0 t8 0 M12 26 q4 -4 8 0 t8 0"/>"#),
        "hood" => lab("HO"),
        "dishwasher" => format!(r##"{BOX}<path d="M7 7 L33 33 M33 7 L7 33"/><circle cx="20" cy="20" r="5" fill="#fff"/>"##),
        "fridge" => format!("{BOX}{}", ast(20.0, 20.0, 9.0)),
        "washing_machine" => format!(r#"{BOX}<circle cx="20" cy="20" r="9"/>{}"#, dot(20.0, 20.0, 3.0)),
        "dryer" => format!(r#"{BOX}<circle cx="16" cy="15" r="3.6"/><circle cx="24" cy="15" r="3.6"/>{}"#, dot(20.0, 26.0, 3.0)),
        "heater" => format!(r#"<rect x="8" y="8" width="24" height="24"/>{}"#, vlines(12.0, 28.0, 8.0, 32.0)),
        "water_heater" => hatch_circle(20.0, 20.0, 13.0),
        "boiler" => format!(r#"<circle cx="20" cy="20" r="15"/>{}"#, hatch_circle(20.0, 20.0, 10.0)),
        "heat_pump" => lab("PAC"),
        "charger" => r#"<rect x="9" y="5" width="17" height="27"/><rect x="12" y="8" width="11" height="7"/><path d="M6 35 H29 V32 M6 35 V32 H9 M26 14 H31 V30"/><text x="12.5" y="26" font-size="7">VE</text>"#.into(),
        "solar_panels" => r#"<path d="M9 6 H31 V34 H9 Z M9 6 L20 19 L31 6"/>"#.into(),
        "inverter" => format!(r#"{BOX}<path d="M7 33 L33 7 M10 12 H19 M10 15.5 h2 m1.5 0 h2 m1.5 0 h2 M20 28 q2.5 -5 5 0 t5 0"/>"#),
        "fan" => format!(r#"{BOX}<circle cx="15" cy="20" r="5"/><circle cx="25" cy="20" r="5"/>"#),
        "motor" => format!(r#"<circle cx="20" cy="20" r="13"/>{}"#, txt("M", 20.0, 25.0, 14.0)),
        "junction_box" => format!(r#"<circle cx="20" cy="20" r="12"/>{}"#, dot(20.0, 20.0, 3.5)),
        "appliance" => BOX.into(),
        // Switches and controls (family E), board devices, surge arrester.
        "control_switch" => INTER.into(),
        "control_bipolar" => format!(r#"{INTER}<path d="M29 8 L34 11 M27 11 L32 14"/>"#),
        "control_double" => r#"<circle cx="20" cy="30" r="4"/><path d="M18 26.5 L11 10 L6 12 M22 26.5 L29 10 L34 12"/>"#.into(),
        "control_two_way" => r#"<circle cx="20" cy="20" r="4"/><path d="M22.5 17 L30 7 L35 10 M17.5 23 L10 33 L5 30"/>"#.into(),
        "control_intermediate" => r#"<circle cx="20" cy="20" r="4"/><path d="M22.5 17 L30 7 L35 10 M17.5 23 L10 33 L5 30 M17.5 17 L10 7 L5 10 M22.5 23 L30 33 L35 30"/>"#.into(),
        "control_dimmer" => r#"<circle cx="14" cy="28" r="4"/><path d="M17 25 L26 12 M26 12 L35 7 V16 Z"/>"#.into(),
        "control_pushbutton" => r#"<circle cx="20" cy="20" r="12"/><circle cx="20" cy="20" r="4"/>"#.into(),
        "control_detector" => format!(r#"<rect x="10" y="4" width="20" height="32"/><path d="M10 26 H30 M16 10 A6 6 0 0 1 16 20 M21 8 A8.5 8.5 0 0 1 21 22"/>{}"#, txt("IR", 20.0, 34.0, 7.0)),
        "device_teleswitch" => format!(r#"{LONG}<path d="M9 23 H14 V18 M26 18 V23 H31"/>"#),
        "device_timer" => format!("{LONG}{}", txt("t", 20.0, 24.0, 11.0)),
        "device_time_switch" => format!(r#"{LONG}<circle cx="11" cy="20" r="4.5"/><path d="M11 17 V20 H13.5 M18 21 H23 L29 17.5 M30 21 H34"/>"#),
        "device_contactor" => format!("{LONG}{}", txt("CT", 20.0, 24.0, 9.0)),
        "device_relay" => format!("{LONG}{}", txt("R", 20.0, 24.0, 10.0)),
        "device_twilight_switch" => format!("{LONG}{}", txt("LUX", 20.0, 24.0, 8.5)),
        "device_load_shedder" => format!("{LONG}{}", txt("DL", 20.0, 24.0, 9.0)),
        "surge_arrester" => r#"<rect x="11" y="6" width="18" height="28"/><path d="M20 11 V27 M15.5 22 L20 28 L24.5 22"/>"#.into(),
        // Laying marks (family C): added to the cable's stroke, drawn for a horizontal stroke at y = 26.
        "laying_embedded" => format!("{}{}", comb(5.0, 15.0), comb(25.0, 15.0)),
        "laying_conduit_embedded" => format!(r#"{}<circle cx="29" cy="18" r="3.2"/>"#, comb(5.0, 15.0)),
        "laying_surface" => format!("{}{}", comb(5.0, 30.0), comb(25.0, 30.0)),
        "laying_conduit" => r#"<circle cx="20" cy="18" r="3.2"/>"#.into(),
        "laying_overhead" => r#"<circle cx="20" cy="26" r="4"/>"#.into(),
        "laying_buried" => r#"<path d="M13 14 H27 M16 17.5 H24 M18.5 21 H21.5"/>"#.into(),
        _ => return None,
    };
    Some(s)
}

/// An upright symbol centred in its box (library, legend). A socket shrinks to fit its outlets.
pub fn upright(kind: &str, per_box: u8) -> String {
    if kind != "socket" {
        return fixed(kind).or_else(|| fixed("appliance")).unwrap_or_default();
    }
    let h = BAR + RY + PITCH * (per_box.clamp(1, 4) - 1) as f64 - STEM;
    let f = (30.0 / h).min(1.0);
    format!(r#"<g transform="translate({:.2} {:.2}) scale({:.3})">{}</g>"#, 20.0 * (1.0 - f), (40.0 - h * f) / 2.0 - STEM * f, f, socket_path(per_box))
}

/// A symbol on the single-line diagram: a socket follows the wire, turned a quarter turn.
pub fn on_diagram(kind: &str, inline: bool, per_box: u8) -> String {
    if inline {
        format!(r#"<g transform="rotate(-90 20 20)">{}</g>"#, socket_path(per_box))
    } else {
        upright(kind, per_box)
    }
}

/// Icon of a laying mode: its marks on a horizontal stroke.
pub fn laying_icon(key: &str) -> String {
    format!(r#"<path d="M4 26 H36"/>{}"#, fixed(&format!("laying_{key}")).unwrap_or_default())
}

/// Every drawing the interface needs, by name: `kind`, `kind/2`…`kind/4` (sockets with several outlets),
/// `inline:socket/n` (socket along the wire), `icon:laying` (laying buttons).
pub fn all() -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let mut keys: Vec<String> = ["meter", "earth", "differential", "circuit", "surge_arrester"].iter().map(|k| k.to_string()).collect();
    keys.extend(catalog::KINDS.iter().map(|k| k.key.to_string()));
    keys.extend(catalog::CONTROLS.iter().map(|c| format!("control_{}", c.key)));
    keys.extend(catalog::DEVICES.iter().map(|d| format!("device_{}", d.key)));
    keys.extend(catalog::LAYINGS.iter().map(|l| format!("laying_{}", l.key)));
    for key in keys {
        out.insert(key.clone(), upright(&key, 1));
    }
    for per_box in 1..=4u8 {
        if per_box > 1 {
            out.insert(format!("socket/{per_box}"), upright("socket", per_box));
        }
        out.insert(format!("inline:socket/{per_box}"), on_diagram("socket", true, per_box));
    }
    for l in catalog::LAYINGS {
        out.insert(format!("icon:{}", l.key), laying_icon(l.key));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_catalogue_entry_has_its_own_drawing() {
        for k in catalog::KINDS.iter().filter(|k| k.key != "socket") {
            assert!(fixed(k.key).is_some(), "{}", k.key);
        }
        for c in catalog::CONTROLS {
            assert!(fixed(&format!("control_{}", c.key)).is_some(), "{}", c.key);
        }
        for d in catalog::DEVICES {
            assert!(fixed(&format!("device_{}", d.key)).is_some(), "{}", d.key);
        }
        for l in catalog::LAYINGS {
            assert!(fixed(&format!("laying_{}", l.key)).is_some(), "{}", l.key);
        }
    }

    #[test]
    fn drawings_match_the_former_interface_output() {
        // Same strings as ui/src/lib/symbols.ts produced, so the screen does not change.
        assert_eq!(fixed("hood").unwrap(), r#"<rect x="7" y="7" width="26" height="26"/><text x="20" y="24" font-size="11" font-weight="700" text-anchor="middle">HO</text>"#);
        assert_eq!(socket_path(1), r#"<path d="M20 6 V21 M11 21 H29 M12.5 28 A7.5 7 0 0 1 27.5 28 M10 28 H12.5 M27.5 28 H30" style="stroke-linecap:butt"/>"#);
        assert_eq!(upright("socket", 1), format!(r#"<g transform="translate(0.00 3.00) scale(1.000)">{}</g>"#, socket_path(1)));
        assert_eq!(upright("toaster", 1), BOX);
    }
}
