//! Drawings of the symbols, after table 2.23 of the RGIE: the single source for the screen and the PDF.
//! Each symbol fits a 40 x 40 box and is a small SVG fragment (path, circle, rect, text, g), drawn with the
//! stroke of its context. `circle.fill` is filled with the ink. Text is never rotated.
//! Ported from `maquette/symbols.js` through `ui/src/lib/symbols.ts`.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use crate::catalog;

/// A number as written in a drawing: at most two decimals, no trailing zero.
fn n(v: f64) -> String {
    let s = format!("{v:.2}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

const BOX: &str = r#"<rect x="7" y="7" width="26" height="26"/>"#;
/// Frame of the security symbols of ours (alarm and detection).
const DIAMOND: &str = r#"<path d="M20 3 L37 20 L20 37 L3 20 Z"/>"#;
/// Frame of the door-call symbols of ours (intercom, video, camera).
const ROUND: &str = r#"<path d="M11 5 H29 A4 4 0 0 1 33 9 V31 A4 4 0 0 1 29 35 H11 A4 4 0 0 1 7 31 V9 A4 4 0 0 1 11 5 Z"/>"#;

fn dot(x: f64, y: f64, r: f64) -> String {
    format!(
        r#"<circle class="fill" cx="{}" cy="{}" r="{}"/>"#,
        n(x),
        n(y),
        n(r)
    )
}

fn txt(t: &str, x: f64, y: f64, size: f64) -> String {
    format!(
        r#"<text x="{}" y="{}" font-size="{}" font-weight="700" text-anchor="middle">{t}</text>"#,
        n(x),
        n(y),
        n(size)
    )
}

fn lab(t: &str) -> String {
    format!(
        "{BOX}{}",
        txt(
            t,
            20.0,
            24.0,
            if t.chars().count() > 2 { 8.5 } else { 11.0 }
        )
    )
}

fn ast(x: f64, y: f64, r: f64) -> String {
    let (a, b) = (r * 0.87, r / 2.0);
    format!(
        r#"<path d="M{} {} V{} M{} {} L{} {} M{} {} L{} {}"/>"#,
        n(x),
        n(y - r),
        n(y + r),
        n(x - a),
        n(y - b),
        n(x + a),
        n(y + b),
        n(x + a),
        n(y - b),
        n(x - a),
        n(y + b)
    )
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
    format!(
        r#"<circle cx="{}" cy="{}" r="{}"/><path d="{d}"/>"#,
        n(cx),
        n(cy),
        n(r)
    )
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
/// From one socket of a row to the next: their feet touch, so that they read as one base.
const ROW_PITCH: f64 = 2.0 * (RX + TICK);

/// Options of a new socket: earth contact and child protection (symbol F6).
pub const DEFAULT_SOCKET: &str = "ec";

/// The options of a waterproof light (format 20): its drawing carries the "h" of F3. The table 2.23 has no
/// waterproof light, so the drawing is explained in the legend.
pub const WATERPROOF: &str = "w";

/// What a point puts after its kind in the name of its drawing: a socket its options, a waterproof light `w`,
/// anything else nothing (the default socket options, which name no variant).
pub fn opts_of(p: &crate::model::Point) -> String {
    if p.kind == "socket" {
        p.socket_flags()
    } else if p.waterproof && p.is_light() {
        WATERPROOF.into()
    } else {
        DEFAULT_SOCKET.into()
    }
}

/// The socket for `per_box` outlets and the options in `opts` (`Point::socket_flags`): `e` draws the earth
/// bar (F4), `c` the child-protection ticks (F5), `s` the lever of a built-in two-pole switch (F7).
/// The watertight letter (F3) is text and is added by the callers, so that it is never rotated.
fn socket_path(per_box: u8, opts: &str) -> String {
    let (earth, child, switch) = (opts.contains('e'), opts.contains('c'), opts.contains('s'));
    let mut d = format!("M20 {} V{}", n(STEM), n(BAR));
    for k in 0..per_box.clamp(1, 4) {
        let b = BAR + PITCH * k as f64;
        let e = b + RY;
        if earth {
            d += &format!(" M{} {} H{}", n(20.0 - HALF), n(b), n(20.0 + HALF));
        }
        d += &format!(
            " M{} {} A{} {} 0 0 1 {} {}",
            n(20.0 - RX),
            n(e),
            n(RX),
            n(RY),
            n(20.0 + RX),
            n(e)
        );
        if child {
            d += &format!(
                " M{} {} H{} M{} {} H{}",
                n(20.0 - RX - TICK),
                n(e),
                n(20.0 - RX),
                n(20.0 + RX),
                n(e),
                n(20.0 + RX + TICK)
            );
        }
    }
    if switch {
        // Lever from the top of the socket, with its two barbs (geometry of the validated mock-up).
        d += &format!(" M20 {} L30 6 M30 6 l3.7 2.5 M28.3 8.5 l3.7 2.5", n(BAR));
    }
    format!(r#"<path d="{d}" style="stroke-linecap:butt"/>"#)
}

// Projector (G5 to G7): a crossed circle inside an arc open to the right.
const FLOOD: &str = r#"<circle cx="18" cy="20" r="7"/><path d="M14.4 14 L21.6 26 M21.6 14 L14.4 26 M10.3 10.8 A12 12 0 0 0 10.3 29.2"/>"#;

const INTER: &str = r#"<circle cx="14" cy="28" r="4"/><path d="M17 25 L29 8"/>"#;
const LONG: &str = r#"<rect x="3" y="12" width="34" height="16"/>"#;

fn comb(x: f64, y: f64) -> String {
    format!(
        r#"<path d="M{} {} V{} H{} V{} M{} {} V{}"/>"#,
        n(x),
        n(y + 7.0),
        n(y),
        n(x + 10.0),
        n(y + 7.0),
        n(x + 5.0),
        n(y),
        n(y + 7.0)
    )
}

/// The drawing of a symbol that does not depend on the number of outlets. `None` for an unknown key.
fn fixed(key: &str) -> Option<String> {
    let s = match key {
        "meter" => format!(r#"{BOX}<path d="M7 12 H33"/><text x="20" y="27" font-size="9" text-anchor="middle">kWh</text>"#),
        "earth" => r#"<path d="M20 4 V20 M8 20 H32 M12 25 H28 M16 30 H24"/>"#.into(),
        // Earthing switch (B6, table 2.23): the earth wire, along x = 20, broken between two pairs of bars.
        "earth_switch" => r#"<path d="M20 0 V10 M12 10 H28 M12 14 H28 M12 26 H28 M12 30 H28 M20 30 V40"/>"#.into(),
        // Open contact of a differential on a horizontal wire (the supply line), from x = 5 to 35 along y = 20:
        // the contacts of the columns, drawn upright, turned a quarter turn.
        "contact" => format!(r#"<path d="M5 20 H11 M35 20 L13 11"/>{}"#, dot(13.0, 11.0, 2.6)),
        "differential" => format!(r#"<path d="M16 4 V10 M16 36 V30 L7 10"/>{}{}"#, dot(7.0, 10.0, 2.6), txt("ΔI", 29.0, 24.0, 11.0)),
        "circuit" => format!(r#"<path d="M16 4 V10 M16 36 V30 L7 10"/>{}{}"#, dot(7.0, 10.0, 2.6), txt("C", 29.0, 24.0, 11.0)),
        // Breaker with a residual current function (table 2.23 D): both marks on one device. Explained in the legend.
        // Legend entries for writings of ours (advice of the RGIE expert, 13 December 2026): a breaking capacity in
        // its frame, and a differential's rating and sensitivity after Δ, drawn by the differential's symbol.
        "breaking_capacity" => format!(r#"<rect x="4" y="13" width="32" height="14"/>{}"#, txt("3000", 20.0, 24.0, 9.0)),
        "differential_text" | "differential_text_ma" => return fixed("differential"),
        "rcbo" => format!(r#"<path d="M16 4 V10 M16 36 V30 L7 10"/>{}{}{}"#, dot(7.0, 10.0, 2.6), txt("C", 29.0, 17.0, 10.0), txt("ΔI", 29.0, 30.0, 10.0)),
        "data_socket" => r#"<path d="M6 20 H18 M27 10 H18 V30 H27"/>"#.into(),
        // A spot is drawn as a light point (G1); the word "spot" is written by it (`catalog::mention`).
        // A beacon too (G1), with the word "balise" (advice of the RGIE expert, 13 December 2026).
        "light" | "spot" | "beacon" => r#"<path d="M10 10 L30 30 M30 10 L10 30"/>"#.into(),
        "fluorescent_triple" => r#"<path d="M6 12 V28 M34 12 V28 M6 16 H34 M6 20 H34 M6 24 H34"/>"#.into(),
        // No official symbol (legend): the tube of G3 as a thin strip with its diodes.
        "led_strip" => format!(r#"<rect x="5" y="15" width="30" height="10"/>{}{}{}"#, dot(11.0, 20.0, 2.0), dot(20.0, 20.0, 2.0), dot(29.0, 20.0, 2.0)),
        "floodlight" => FLOOD.into(),
        // The beam as two arrows: parallel (G6), spreading (G7).
        "floodlight_narrow" => format!(r#"{FLOOD}<path d="M27 14 H35 M32.5 12 L35 14 L32.5 16 M27 26 H35 M32.5 24 L35 26 L32.5 28"/>"#),
        "floodlight_wide" => format!(r#"{FLOOD}<path d="M27 17 L35 11 M31 11.5 L35 11 L33.4 14.7 M27 23 L35 29 M31 28.5 L35 29 L33.4 25.3"/>"#),
        "emergency_light" => format!(r#"<path d="M10 10 L30 30 M30 10 L10 30"/>{}"#, dot(20.0, 20.0, 3.4)),
        "emergency_block" => format!(r#"{BOX}<path d="M12 12 L28 28 M28 12 L12 28"/>{}"#, dot(20.0, 20.0, 3.0)),
        "storage_heater" => format!(r#"<rect x="5" y="8" width="30" height="24"/><rect x="10" y="12" width="20" height="16"/>{}"#, vlines(14.0, 26.0, 12.0, 28.0)),
        "storage_heater_fan" => format!(r#"<rect x="4" y="11" width="32" height="18"/><rect x="8" y="14" width="12" height="12"/>{}<circle cx="25" cy="20" r="3"/><circle cx="31" cy="20" r="3"/>"#, vlines(11.0, 17.0, 14.0, 26.0)),
        "freezer" => format!(r#"<rect x="3" y="11" width="34" height="18"/>{}{}{}"#, ast(11.0, 20.0, 5.0), ast(20.0, 20.0, 5.0), ast(29.0, 20.0, 5.0)),
        // Low current and signalling. G12 to G15: the wire reaches the side of the shape at x = 7.
        "bell" => r#"<path d="M7 11 H21 A9 9 0 0 1 21 29 H7 Z"/>"#.into(),
        "buzzer" => r#"<path d="M33 11 H19 A9 9 0 0 0 19 29 H33 Z"/>"#.into(),
        "horn" => r#"<rect x="7" y="13" width="12" height="14"/><path d="M19 16 L33 11 V29 L19 24"/>"#.into(),
        "siren" => r#"<path d="M7 9 V31 L33 20 Z"/>"#.into(),
        "clock" => format!(r#"<circle cx="20" cy="20" r="13"/><path d="M20 10 V20 H11"/>{}"#, dot(20.0, 20.0, 1.8)),
        "master_clock" => format!(r#"<circle cx="20" cy="20" r="15"/><circle cx="20" cy="20" r="10"/><path d="M20 13 V20 H14"/>{}"#, dot(20.0, 20.0, 1.6)),
        "door_strike" => r#"<rect x="7" y="13" width="16" height="16"/><path d="M15 7 V13 M9 22 q1.5 -4 3 0 t3 0 t3 0 t3 0 M23 13 H26 L33 29 H23"/>"#.into(),
        // Not in table 2.23 (legend): kept simple and sober.
        "tv_socket" => lab("TV"),
        "speaker" => r#"<path d="M7 16 H13 L21 9 V31 L13 24 H7 Z M26 15 A7 7 0 0 1 26 25 M29 11 A12 12 0 0 1 29 29"/>"#.into(),
        "intercom" => format!(r#"{BOX}<path d="M12 13 H28 M12 18 H28 M12 23 H28"/>{}"#, dot(20.0, 29.0, 1.8)),
        "smoke_detector" => r#"<circle cx="20" cy="20" r="13"/><path d="M11 20 q3 -5 6 0 t6 0 t6 0"/>"#.into(),
        "alarm" => format!(r#"<path d="M20 6 L35 33 H5 Z"/>{}"#, txt("!", 20.0, 30.0, 13.0)),
        "alarm_panel" => format!(r#"{BOX}<path d="M12 13 H28"/>{}{}{}{}{}{}"#, dot(14.0, 21.0, 1.6), dot(20.0, 21.0, 1.6), dot(26.0, 21.0, 1.6), dot(14.0, 28.0, 1.6), dot(20.0, 28.0, 1.6), dot(26.0, 28.0, 1.6)),
        // Symbols of ours added on 15 December 2026 (legend, 3.1.2.1 a): a frame per family, never the square of
        // G25 nor a word of one language. Security in a diamond, door calls in a rounded box.
        "alarm_keypad" => format!("{DIAMOND}{}{}{}{}{}{}{}{}{}", dot(15.0, 15.0, 1.5), dot(20.0, 15.0, 1.5), dot(25.0, 15.0, 1.5), dot(15.0, 20.0, 1.5), dot(20.0, 20.0, 1.5), dot(25.0, 20.0, 1.5), dot(15.0, 25.0, 1.5), dot(20.0, 25.0, 1.5), dot(25.0, 25.0, 1.5)),
        "alarm_detector" => format!(r#"{DIAMOND}<path d="M17 15 A6 6 0 0 1 17 25 M21 12 A9.5 9.5 0 0 1 21 28"/>{}"#, dot(13.0, 20.0, 2.0)),
        "opening_contact" => format!(r#"{DIAMOND}<rect x="11" y="15" width="7" height="10"/><rect x="22" y="15" width="7" height="10"/>"#),
        "gas_detector" => format!("{DIAMOND}{}", txt("CO", 20.0, 23.5, 9.0)),
        "video_intercom" => format!(r#"{ROUND}<rect x="11" y="10" width="18" height="13"/><path d="M14 29 H26"/>"#),
        "door_panel" => format!(r#"{ROUND}<path d="M12 11 H28 M12 15 H28 M12 19 H28"/><circle cx="20" cy="28" r="3.5"/>"#),
        "camera" => format!(r#"{ROUND}<rect x="10" y="15" width="10" height="10"/><path d="M20 20 L30 12 M20 20 L30 28"/>"#),
        // A doorbell push-button is E13; the transformer of a bell is H1.
        "doorbell_button" => return fixed("control_pushbutton"),
        "bell_transformer" => return fixed("transformer"),
        "pump" => format!(r#"<circle cx="20" cy="20" r="13"/>{}"#, txt("P", 20.0, 25.0, 14.0)),
        "valve" => r#"<path d="M8 11 V29 L32 11 V29 Z"/>"#.into(),
        // Transformer (H1): two interlaced circles on the wire, which reaches the outer edge of each.
        "transformer" => r#"<circle cx="15" cy="20" r="8"/><circle cx="25" cy="20" r="8"/>"#.into(),
        "battery" => r#"<path d="M5 20 H13 M13 9 V31 M19 14 V26 M25 9 V31 M31 14 V26 M31 20 H35"/>"#.into(),
        "wall_light" => r#"<path d="M8 12 L24 28 M24 12 L8 28 M32 6 V34"/>"#.into(),
        "fluorescent" => r#"<path d="M6 20 H34 M6 13 V27 M34 13 V27"/>"#.into(),
        "cooker" | "hob" => format!("{BOX}{}{}{}", dot(14.0, 14.0, 2.6), dot(26.0, 14.0, 2.6), dot(26.0, 26.0, 2.6)),
        "oven" => format!(r#"{BOX}<path d="M7 12 H33"/>{}"#, dot(20.0, 24.0, 3.0)),
        "microwave" => format!(r#"{BOX}<path d="M12 14 q4 -4 8 0 t8 0 M12 20 q4 -4 8 0 t8 0 M12 26 q4 -4 8 0 t8 0"/>"#),
        "hood" => lab("HO"),
        // The code of a rigid conduit written before a cable, explained in the legend (`catalog::CONDUITS`).
        "conduit_rigid" => lab("RIG"),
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
        // A whirlpool bath is drawn as the fixed appliance (G25); its name is written by it (`catalog::mention`).
        "appliance" | "whirlpool" => BOX.into(),
        // Distribution board: the elongated rectangle of B1, with a row of breakers inside so that it is recognised
        // at a glance. B1 is empty in the table 2.23: the legend explains ours (3.1.2.1 a). Only the plan draws it.
        // Its back stays at y = 12, where it touches the wall (`plan::mount_sized`): it grows into the room.
        "board" => concat!(
            r#"<rect x="1" y="12" width="38" height="22"/>"#,
            r#"<path d="M8 17 V29 M16 17 V29 M24 17 V29 M32 17 V29" style="stroke-width:4.5;stroke-linecap:butt"/>"#
        )
        .into(),
        // Switches and controls (family E), board devices, surge arrester.
        "control_switch" => INTER.into(),
        // Pull-cord switch (E11): E1 with a barb, and the cord as a small arrow pointing down.
        "control_pull" => format!(r#"{INTER}<path d="M29 8 L34 10.5 M34 10.5 V20 M32 17 L34 20.5 L36 17"/>"#),
        "control_bipolar" => format!(r#"{INTER}<path d="M29 8 L34 11 M27 11 L32 14"/>"#),
        "control_double" => r#"<circle cx="20" cy="30" r="4"/><path d="M18 26.5 L11 10 L6 12 M22 26.5 L29 10 L34 12"/>"#.into(),
        "control_two_way" => r#"<circle cx="20" cy="20" r="4"/><path d="M22.5 17 L30 7 L35 10 M17.5 23 L10 33 L5 30"/>"#.into(),
        "control_intermediate" => r#"<circle cx="20" cy="20" r="4"/><path d="M22.5 17 L30 7 L35 10 M17.5 23 L10 33 L5 30 M17.5 17 L10 7 L5 10 M22.5 23 L30 33 L35 30"/>"#.into(),
        "control_dimmer" => r#"<circle cx="14" cy="28" r="4"/><path d="M17 25 L26 12 M26 12 L35 7 V16 Z"/>"#.into(),
        // Bipolar dimmer: not in table 2.23 (legend). The triangle of E10 at the end of the stroke, the two barbs of
        // E4 just below it on the same stroke (advice of the RGIE expert, 13 December 2026).
        "control_dimmer_bipolar" => r#"<circle cx="14" cy="28" r="4"/><path d="M17 25 L26 12 M26 12 L35 7 V16 Z M23.2 16 L28.2 19 M21.2 19 L26.2 22"/>"#.into(),
        "control_pushbutton" => r#"<circle cx="20" cy="20" r="12"/><circle cx="20" cy="20" r="4"/>"#.into(),
        "control_detector" => format!(r#"<rect x="10" y="4" width="20" height="32"/><path d="M10 26 H30 M16 10 A6 6 0 0 1 16 20 M21 8 A8.5 8.5 0 0 1 21 22"/>{}"#, txt("IR", 20.0, 34.0, 7.0)),
        // Motion detectors in the shape of a cone, apex at (20, 32) opening upwards, with two wave arcs echoing E21:
        // wide beam (~96°) and narrow/concentrated beam (~36°). Drawn upwards so the plan's rotate handle sits ahead
        // of the beam and wall-mounting (`turn = 180`) points into the room; not in table 2.23 (legend, format 27).
        "control_detector_wide" => format!(r#"<path d="M20 32 L2.2 15.9 A24 24 0 0 1 37.8 15.9 Z M8.1 21.3 A16 16 0 0 1 31.9 21.3 M13.3 26 A9 9 0 0 1 26.7 26"/>{}"#, dot(20.0, 32.0, 2.6)),
        "control_detector_narrow" => format!(r#"<path d="M20 32 L12 7.3 A26 26 0 0 1 28 7.3 Z M14.8 15.8 A17.1 17.1 0 0 1 25.2 15.8 M16.9 22.5 A10 10 0 0 1 23.1 22.5"/>{}"#, dot(20.0, 32.0, 2.6)),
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
        // A laying in a conduit with no symbol of its own (format 21): its marks and the circle of C4 beside them,
        // on their stroke so that the legend shows them as drawn (the stroke lies on the wire in the diagram).
        // Apparent: the circle on the side of the combs, the cable's text being written on the other one.
        "laying_conduit_surface" => format!(r#"<path d="M4 26 H36"/>{}<circle cx="29" cy="34" r="3.2"/>"#, comb(5.0, 30.0)),
        "laying_conduit_buried" => r#"<path d="M4 26 H36 M5 14 H19 M8 17.5 H16 M10.5 21 H13.5"/><circle cx="29" cy="18" r="3.2"/>"#.into(),
        "laying_overhead" => r#"<circle cx="20" cy="26" r="4"/>"#.into(),
        "laying_buried" => r#"<path d="M13 14 H27 M16 17.5 H24 M18.5 21 H21.5"/>"#.into(),
        _ => return None,
    };
    Some(s)
}

/// An upright symbol centred in its box (library, legend). A socket shrinks to fit its outlets.
pub fn upright(kind: &str, per_box: u8) -> String {
    upright_with(kind, per_box, DEFAULT_SOCKET)
}

/// `upright`, with the socket options of a point.
pub fn upright_with(kind: &str, per_box: u8, opts: &str) -> String {
    if kind != "socket" {
        let drawing = fixed(kind)
            .or_else(|| fixed("appliance"))
            .unwrap_or_default();
        // A waterproof light: the "h" of F3 at the same place, top right (legend, 3.1.2.1 a).
        return if opts == WATERPROOF {
            format!("{drawing}{}", txt("h", 35.0, 9.0, 10.0))
        } else {
            drawing
        };
    }
    let h = BAR + RY + PITCH * (per_box.clamp(1, 4) - 1) as f64 - STEM;
    let f = (30.0 / h).min(1.0);
    let letter = if opts.contains('w') {
        txt("h", 33.0, 16.0, 10.0)
    } else {
        String::new()
    };
    format!(
        r#"<g transform="translate({:.2} {:.2}) scale({:.3})">{}</g>{letter}"#,
        20.0 * (1.0 - f),
        (40.0 - h * f) / 2.0 - STEM * f,
        f,
        socket_path(per_box, opts)
    )
}

/// Scale of each socket of a row of `n` boxes of `per_box` outlets: whole for two, which fill the usual square, a
/// little smaller beyond so that the row stays short.
fn row_scale(n: u32, per_box: u8) -> f64 {
    let h = BAR + RY + PITCH * (per_box.clamp(1, 4) - 1) as f64 - STEM;
    (30.0 / h).min(if n > 2 { 0.8 } else { 1.0 })
}

/// Width of a row of sockets, in sides of the usual square (1 at least).
pub fn row_wide(n: u32, per_box: u8) -> f32 {
    (n as f64 * ROW_PITCH * row_scale(n, per_box) / 40.0).max(1.0) as f32
}

/// Sockets side by side on one base, on the position plan: a row centred on x = 20, wider than the square, each
/// stem reaching the wall like that of a single socket. Every one is the official symbol of its options.
pub fn row(n: u32, per_box: u8, opts: &str) -> String {
    let f = row_scale(n, per_box);
    let top = (40.0 - (BAR + RY - STEM)) / 2.0;
    let mut out = String::new();
    for i in 0..n {
        let x = 20.0 + (i as f64 - (n as f64 - 1.0) / 2.0) * ROW_PITCH * f;
        let y = top - STEM * f;
        out += &format!(
            r#"<g transform="translate({:.2} {:.2}) scale({:.3})">{}</g>"#,
            x - 20.0 * f,
            y,
            f,
            socket_path(per_box, opts)
        );
        if opts.contains('w') {
            out += &txt("h", x + 10.0 * f, y + 14.0 * f, 10.0 * f);
        }
    }
    out
}

/// Name of the drawing `row`.
pub fn row_name(n: u32, per_box: u8, opts: &str) -> String {
    let variant = if opts == DEFAULT_SOCKET {
        String::new()
    } else {
        format!(":{opts}")
    };
    format!("socket/{}x{n}{variant}", per_box.clamp(1, 4))
}

/// A symbol on the single-line diagram: a socket follows the wire, turned a quarter turn. Its watertight
/// letter stays upright, above the stem, or below it when the switch lever is in the way.
pub fn on_diagram(kind: &str, inline: bool, per_box: u8, opts: &str) -> String {
    if !inline {
        return upright_with(kind, per_box, opts);
    }
    let letter = if opts.contains('w') {
        txt(
            "h",
            13.0,
            if opts.contains('s') { 35.0 } else { 13.0 },
            10.0,
        )
    } else {
        String::new()
    };
    format!(
        r#"<g transform="rotate(-90 20 20)">{}</g>{letter}"#,
        socket_path(per_box, opts)
    )
}

/// Icon of a laying mode: its marks on a horizontal stroke.
pub fn laying_icon(key: &str) -> String {
    format!(
        r#"<path d="M4 26 H36"/>{}"#,
        fixed(&format!("laying_{key}")).unwrap_or_default()
    )
}

/// The socket symbols of table 2.23: general (F1), earth contact (F4), child protection (F5), both (F6),
/// watertight (F3) and two-pole switch (F7), each drawn alone. The table has no remark on combining them, so
/// any other combination is a symbol of ours and must be explained in the legend (3.1.2.1 a).
pub fn official_socket(opts: &str) -> bool {
    matches!(opts, "" | "e" | "c" | "ec" | "w" | "s")
}

/// The legend key of a socket whose combination of options is not in the table: the name of its upright drawing.
pub fn socket_legend_key(opts: &str) -> String {
    name("socket", false, 1, opts)
}

/// The kind behind the legend key of a waterproof light (`light:w`), if `key` is one.
pub fn waterproof_legend_kind(key: &str) -> Option<&str> {
    key.strip_suffix(":w").filter(|k| !k.starts_with("socket"))
}

/// The options behind a `socket_legend_key`, if `key` is one.
pub fn socket_legend_opts(key: &str) -> Option<&str> {
    key.strip_prefix("socket/1:")
}

/// The upright drawing behind a name (`name` with `inline` false): a symbol of the catalogue, or a socket with
/// its outlets and its options (`socket/2`, `socket/1:ecw`), or a row of boxes (`socket/1x4`). Used by the legend and by the position plan.
pub fn for_legend(key: &str) -> String {
    match key.strip_prefix("socket/") {
        Some(rest) => {
            let (outlets, opts) = rest.split_once(':').unwrap_or((rest, DEFAULT_SOCKET));
            match outlets.split_once('x') {
                Some((per_box, n)) => {
                    let n = n.parse().unwrap_or(1).clamp(1, 8);
                    row(n, per_box.parse().unwrap_or(1), opts)
                }
                None => upright_with("socket", outlets.parse().unwrap_or(1), opts),
            }
        }
        None => match waterproof_legend_kind(key) {
            Some(kind) => upright_with(kind, 1, WATERPROOF),
            None => upright(key, 1),
        },
    }
}

/// The name of a drawing in the table sent to the interface: `kind`; for a socket `socket/2`…`socket/4` and
/// `inline:socket/n` (along the wire); with `:flags` appended when its options are not the default ones.
pub fn name(kind: &str, inline: bool, per_box: u8, opts: &str) -> String {
    if kind != "socket" {
        return if opts == WATERPROOF {
            format!("{kind}:{WATERPROOF}")
        } else {
            kind.to_string()
        };
    }
    let n = per_box.clamp(1, 4);
    let variant = if opts == DEFAULT_SOCKET {
        String::new()
    } else {
        format!(":{opts}")
    };
    match (inline, n, variant.is_empty()) {
        (true, _, _) => format!("inline:socket/{n}{variant}"),
        (false, 1, true) => String::from("socket"),
        (false, _, _) => format!("socket/{n}{variant}"),
    }
}

/// The upright drawing of a shortcut of the library: what an element added from it looks like.
pub fn preset_drawing(p: &catalog::Preset) -> String {
    let point = crate::model::Point {
        per_box: p.per_box,
        waterproof: p.waterproof,
        switched: p.switched,
        ..crate::model::Point::new(0, p.kind)
    };
    upright_with(p.kind, p.per_box, &opts_of(&point))
}

/// Every drawing the interface needs whatever the document, built once and cached for the whole process.
fn base() -> &'static BTreeMap<String, String> {
    static BASE: OnceLock<BTreeMap<String, String>> = OnceLock::new();
    BASE.get_or_init(build_all)
}

/// Every drawing the interface needs whatever the document, by `name`; plus `icon:laying` (laying buttons).
pub fn all() -> BTreeMap<String, String> {
    base().clone()
}

fn build_all() -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let mut keys: Vec<String> = [
        "meter",
        "earth",
        "earth_switch",
        "contact",
        "differential",
        "circuit",
        "rcbo",
        "surge_arrester",
        "board",
        "control_intermediate",
        "control_pushbutton",
        "breaking_capacity",
        "differential_text",
        "differential_text_ma",
    ]
    .iter()
    .map(|k| k.to_string())
    .collect();
    keys.extend(catalog::KINDS.iter().map(|k| k.key.to_string()));
    keys.extend(catalog::DEVICES.iter().map(|d| format!("device_{}", d.key)));
    keys.extend(
        catalog::LAYINGS
            .iter()
            .flat_map(|l| [Some(l.key), l.conduit.map(|m| m.key)])
            .flatten()
            .map(|k| format!("laying_{k}")),
    );
    for key in keys {
        out.insert(key.clone(), upright(&key, 1));
    }
    // Shortcuts of the library, by their key: the socket with the options they set.
    for p in catalog::PRESETS {
        out.insert(p.key.to_string(), preset_drawing(p));
    }
    for per_box in 1..=4u8 {
        out.insert(
            name("socket", false, per_box, DEFAULT_SOCKET),
            upright("socket", per_box),
        );
        out.insert(
            name("socket", true, per_box, DEFAULT_SOCKET),
            on_diagram("socket", true, per_box, DEFAULT_SOCKET),
        );
    }
    for key in catalog::LAYINGS
        .iter()
        .flat_map(|l| [Some(l.key), l.conduit.map(|m| m.key)])
        .flatten()
    {
        out.insert(format!("icon:{key}"), laying_icon(key));
    }
    out
}

/// `all`, plus the sockets of this document whose options are not the default ones: the table stays small,
/// whatever the number of possible combinations.
pub fn for_document(doc: &crate::model::Document) -> BTreeMap<String, String> {
    let mut out = base().clone();
    // Sockets on one base: their symbol on the plan.
    for p in doc
        .circuits
        .iter()
        .flat_map(|c| c.items())
        .filter(|p| p.grouped())
    {
        let opts = p.socket_flags();
        out.entry(row_name(p.quantity, p.per_box, &opts))
            .or_insert_with(|| row(p.quantity, p.per_box, &opts));
    }
    for p in doc
        .circuits
        .iter()
        .flat_map(|c| c.items())
        .filter(|p| p.kind == "socket" && !p.default_socket_options())
    {
        let opts = p.socket_flags();
        out.entry(name("socket", true, p.per_box, &opts))
            .or_insert_with(|| on_diagram("socket", true, p.per_box, &opts));
        out.entry(name("socket", false, p.per_box, &opts))
            .or_insert_with(|| upright_with("socket", p.per_box, &opts));
        out.entry(socket_legend_key(&opts))
            .or_insert_with(|| upright_with("socket", 1, &opts));
    }
    for p in doc
        .circuits
        .iter()
        .flat_map(|c| c.items())
        .filter(|p| p.waterproof && p.is_light())
    {
        out.entry(name(&p.kind, false, 1, WATERPROOF))
            .or_insert_with(|| upright_with(&p.kind, 1, WATERPROOF));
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
        assert!(fixed("control_intermediate").is_some());
        for d in catalog::DEVICES {
            assert!(fixed(&format!("device_{}", d.key)).is_some(), "{}", d.key);
        }
        for key in catalog::LAYINGS
            .iter()
            .flat_map(|l| [Some(l.key), l.conduit.map(|m| m.key)])
            .flatten()
        {
            assert!(fixed(&format!("laying_{key}")).is_some(), "{key}");
        }
    }

    #[test]
    fn every_drawing_only_uses_what_the_pdf_reads() {
        // pdf.rs reads path, circle, rect, text and g; a path only M L H V Q T A Z (either case).
        for (key, svg) in all() {
            let mut rest = svg.as_str();
            while let Some(i) = rest.find('<') {
                rest = &rest[i + 1..];
                let tag: String = rest
                    .chars()
                    .take_while(|c| c.is_ascii_alphabetic())
                    .collect();
                assert!(
                    ["path", "circle", "rect", "text", "g"].contains(&tag.as_str())
                        || rest.starts_with('/'),
                    "{key}: <{tag}>"
                );
            }
            for d in svg.split(" d=\"").skip(1) {
                let d = &d[..d.find('"').unwrap()];
                assert!(
                    d.chars()
                        .filter(|c| c.is_ascii_alphabetic())
                        .all(|c| "MLHVQTAZmlhvqtaz".contains(c)),
                    "{key}: {d}"
                );
            }
        }
    }

    #[test]
    fn the_added_symbols_are_drawn_and_distinct() {
        let keys = [
            "fluorescent_triple",
            "led_strip",
            "floodlight",
            "floodlight_narrow",
            "floodlight_wide",
            "emergency_light",
            "emergency_block",
            "bell",
            "buzzer",
            "horn",
            "siren",
            "clock",
            "master_clock",
            "door_strike",
            "tv_socket",
            "speaker",
            "intercom",
            "smoke_detector",
            "alarm",
            "alarm_panel",
            "storage_heater",
            "storage_heater_fan",
            "freezer",
            "pump",
            "valve",
            "battery",
            "transformer",
            "control_detector",
            "control_detector_wide",
            "control_detector_narrow",
            "alarm_keypad",
            "alarm_detector",
            "opening_contact",
            "gas_detector",
            "video_intercom",
            "door_panel",
            "camera",
        ];
        let drawings: Vec<String> = keys.iter().map(|k| upright(k, 1)).collect();
        for (i, a) in drawings.iter().enumerate() {
            assert!(!a.is_empty() && *a != BOX, "{}", keys[i]);
            assert!(
                drawings.iter().skip(i + 1).all(|b| b != a),
                "{} is drawn like another",
                keys[i]
            );
        }
    }

    #[test]
    fn official_symbols_used_again_keep_their_drawing() {
        assert_eq!(
            upright("doorbell_button", 1),
            upright("control_pushbutton", 1)
        );
        assert_eq!(upright("bell_transformer", 1), upright("transformer", 1));
    }

    #[test]
    fn a_shortcut_is_drawn_like_the_socket_it_adds() {
        let drawings = all();
        for (p, opts) in catalog::PRESETS.iter().zip(["ec", "ec", "ecw", "ecs"]) {
            assert_eq!(
                drawings[p.key],
                upright_with("socket", p.per_box, opts),
                "{}",
                p.key
            );
        }
    }

    #[test]
    fn drawings_match_the_former_interface_output() {
        // Same strings as ui/src/lib/symbols.ts produced, so the screen does not change.
        assert_eq!(
            fixed("hood").unwrap(),
            r#"<rect x="7" y="7" width="26" height="26"/><text x="20" y="24" font-size="11" font-weight="700" text-anchor="middle">HO</text>"#
        );
        assert_eq!(
            socket_path(1, DEFAULT_SOCKET),
            r#"<path d="M20 6 V21 M11 21 H29 M12.5 28 A7.5 7 0 0 1 27.5 28 M10 28 H12.5 M27.5 28 H30" style="stroke-linecap:butt"/>"#
        );
        assert_eq!(
            upright("socket", 1),
            format!(
                r#"<g transform="translate(0.00 3.00) scale(1.000)">{}</g>"#,
                socket_path(1, DEFAULT_SOCKET)
            )
        );
        assert_eq!(upright("toaster", 1), BOX);
    }

    #[test]
    fn each_socket_option_changes_the_drawing() {
        let base = socket_path(2, DEFAULT_SOCKET);
        // No earth: no bar; no child protection: no ticks; on every outlet of the box.
        assert_eq!(socket_path(2, "c").matches(" H29").count(), 0);
        assert_eq!(base.matches(" H29").count(), 2);
        assert_eq!(socket_path(2, "e").matches("H30").count(), 0);
        assert_eq!(base.matches("H30").count(), 2);
        assert!(socket_path(1, "ecs").contains("L30 6") && !base.contains("L30 6"));
        // The watertight letter is text outside the rotated group: it stays upright on the diagram.
        let wet = on_diagram("socket", true, 1, "ecw");
        assert!(
            wet.ends_with(r#"text-anchor="middle">h</text>"#)
                && wet.contains(r#"</g><text x="13" y="13""#)
        );
        assert!(on_diagram("socket", true, 1, "ecws").contains(r#"</g><text x="13" y="35""#));
        assert!(!on_diagram("socket", true, 1, DEFAULT_SOCKET).contains("<text"));
    }

    #[test]
    fn drawings_are_named_and_only_the_variants_in_use_are_sent() {
        assert_eq!(name("socket", false, 1, "ec"), "socket");
        assert_eq!(name("socket", false, 2, "ec"), "socket/2");
        assert_eq!(name("socket", true, 1, "ec"), "inline:socket/1");
        assert_eq!(name("socket", true, 3, "ew"), "inline:socket/3:ew");
        assert_eq!(name("socket", false, 1, ""), "socket/1:");
        assert_eq!(name("light", false, 1, ""), "light");
        let mut doc = crate::model::Document::new();
        let base = for_document(&doc).len();
        let child = doc.differentials[1].id;
        let mut c = crate::model::Circuit::new(10, child);
        let wet = || crate::model::Point {
            waterproof: true,
            ..crate::model::Point::new(11, "socket")
        };
        c.branches.push(crate::model::Branch::new(
            14,
            vec![wet(), crate::model::Point { id: 12, ..wet() }],
        ));
        c.branches.push(crate::model::Branch::new(
            15,
            vec![crate::model::Point::new(13, "socket")],
        ));
        doc.circuits.push(c);
        let table = for_document(&doc);
        assert_eq!(
            table.len(),
            base + 2,
            "one variant, upright (also its legend drawing) and along the wire"
        );
        assert!(
            official_socket("ec")
                && official_socket("w")
                && official_socket("s")
                && !official_socket("ecw")
                && !official_socket("es")
        );
        assert_eq!(socket_legend_opts(&socket_legend_key("ecw")), Some("ecw"));
        assert_eq!(for_legend("socket/1:ecw"), upright_with("socket", 1, "ecw"));
        assert_eq!(for_legend("hood"), upright("hood", 1));
        // The position plan names its drawings the same way, whatever the outlets and the options.
        assert_eq!(for_legend("socket/3"), upright("socket", 3));
        assert_eq!(for_legend("socket/2:ew"), upright_with("socket", 2, "ew"));
        assert_eq!(for_legend("socket/1:"), upright_with("socket", 1, ""));
        assert!(all().contains_key("board"));
        assert!(table.contains_key("inline:socket/1:ecw") && table.contains_key("socket/1:ecw"));
    }
}
