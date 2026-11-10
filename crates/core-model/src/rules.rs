//! RGIE checks. No rule without a reference: each finding cites its article of Livre 1 (version 07)
//! and the verification status recorded in `docs/01-domaine-rgie.md`.

use serde::Serialize;

use crate::catalog::{self, Kind};
use crate::model::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Error,
    Warning,
}

/// A finding carries a stable code and its numbers; the UI builds the translated sentence.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Finding {
    pub severity: Severity,
    pub code: &'static str,
    pub reference: &'static str,
    pub verified: bool,
    pub circuit: Option<Id>,
    pub differential: Option<Id>,
    pub value: u32,
    pub limit: u32,
}

/// Table 4.11 (4.4.1.4): highest breaker rating for a conductor cross-section.
pub fn max_breaker_a(section_x10: u32) -> Option<u32> {
    match section_x10 {
        15 => Some(16),
        25 => Some(20),
        40 => Some(25),
        60 => Some(40),
        100 => Some(63),
        _ => None,
    }
}

fn kinds(c: &Circuit) -> impl Iterator<Item = &'static Kind> + '_ {
    c.points.iter().filter_map(|p| catalog::kind(&p.kind))
}

pub fn check(doc: &Document) -> Vec<Finding> {
    let mut out = Vec::new();
    let mut on_circuit = |code: &'static str, reference: &'static str, c: &Circuit, value: u32, limit: u32| {
        out.push(Finding { severity: Severity::Error, code, reference, verified: true, circuit: Some(c.id), differential: None, value, limit });
    };
    for c in &doc.circuits {
        if let Some(max) = max_breaker_a(c.section_x10) {
            if c.breaker_a > max {
                on_circuit("breaker_too_high", "4.4.1.4, tableau 4.11", c, c.breaker_a, max);
            }
        }
        // 5.3.5.2 b: at most eight socket outlets, single or multiple, per final circuit.
        let sockets: u32 = c.points.iter().filter(|p| catalog::kind(&p.kind).is_some_and(|k| k.socket)).map(|p| p.quantity).sum();
        if sockets > 8 {
            on_circuit("too_many_sockets", "5.3.5.2 b", c, sockets, 8);
        }
        if sockets > 0 && c.section_x10 < 25 {
            on_circuit("socket_section_too_small", "5.2.1.2", c, c.section_x10, 25);
        }
        let diff = doc.differential(c.differential);
        // 4.2.4.3 b: sockets, lighting and water-using machines behind 30 mA at most.
        if kinds(c).any(|k| k.socket || k.light || k.water) && diff.is_some_and(|d| d.sensitivity_ma > 30) {
            on_circuit("needs_30ma", "4.2.4.3 b", c, diff.map_or(0, |d| d.sensitivity_ma), 30);
        }
        // 5.2.1.2: dedicated circuits.
        if c.points.len() > 1 && kinds(c).any(|k| k.dedicated) {
            on_circuit("dedicated_not_alone", "5.2.1.2", c, c.points.len() as u32, 1);
        }
        // 7.22.4.1 b: a charging point has its own differential of 30 mA at most.
        if kinds(c).any(|k| k.charger) {
            let shared = doc.circuits.iter().filter(|x| x.differential == c.differential).count() as u32;
            if shared > 1 || diff.is_some_and(|d| d.sensitivity_ma > 30) {
                on_circuit("charger_own_differential", "7.22.4.1 b", c, shared, 1);
            }
        }
    }
    for d in &doc.differentials {
        let mut on_diff = |code: &'static str, reference: &'static str, value: u32, limit: u32| {
            out.push(Finding { severity: Severity::Error, code, reference, verified: true, circuit: None, differential: Some(d.id), value, limit });
        };
        // 4.2.4.3 b: at most eight final circuits behind a differential of 30 mA or less.
        let n = doc.circuits.iter().filter(|c| c.differential == d.id).count() as u32;
        if d.sensitivity_ma <= 30 && n > 8 {
            on_diff("too_many_circuits", "4.2.4.3 b", n, 8);
        }
        // 5.3.5.3 a: the head differential carries at least 40 A.
        if d.parent.is_none() && d.rating_a < 40 {
            on_diff("head_rating_too_low", "5.3.5.3 a", d.rating_a, 40);
        }
    }
    // Consistency checks of the drawing. They are not RGIE rules: no article, `verified: false`, shown as warnings.
    for c in &doc.circuits {
        let warn = |code: &'static str| Finding { severity: Severity::Warning, code, reference: "", verified: false, circuit: Some(c.id), differential: None, value: 0, limit: 0 };
        if c.points.iter().any(|p| p.device.as_deref().and_then(catalog::device).is_some_and(|d| d.light_only) && p.control.as_deref() != Some("pushbutton")) {
            out.push(warn("device_needs_pushbuttons"));
        }
        if c.cable == "VOB" && !catalog::laying(&c.laying).is_some_and(|l| l.conduit) {
            out.push(warn("wires_need_conduit"));
        }
    }
    // 3.1.2.1 a: what every sheet must state. The VAT number only applies to those who have one: a warning.
    let m = &doc.meta;
    for (value, code, severity) in [
        (&m.address, "missing_address", Severity::Error),
        (&m.responsible, "missing_responsible", Severity::Error),
        (&m.quality, "missing_quality", Severity::Error),
        (&m.number, "missing_number", Severity::Error),
        (&m.version, "missing_version", Severity::Error),
        (&m.date, "missing_date", Severity::Error),
        (&m.vat, "missing_vat", Severity::Warning),
    ] {
        if value.trim().is_empty() {
            out.push(Finding { severity, code, reference: "3.1.2.1 a", verified: true, circuit: None, differential: None, value: 0, limit: 0 });
        }
    }
    // 5.3.5.2 b: at least two separate lighting circuits (dwelling of more than two rooms).
    let lighting = doc.circuits.iter().filter(|c| kinds(c).any(|k| k.light)).count() as u32;
    if lighting == 1 {
        out.push(Finding { severity: Severity::Error, code: "one_lighting_circuit", reference: "5.3.5.2 b", verified: true, circuit: None, differential: None, value: lighting, limit: 2 });
    }
    out
}
