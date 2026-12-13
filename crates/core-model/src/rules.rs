//! RGIE checks. No rule without a reference: each finding cites its article of Livre 1 (version 07)
//! and the verification status recorded in `docs/01-domaine-rgie.md`.

use serde::Serialize;

use crate::catalog::{self, Kind};
use crate::model::*;
use crate::plan;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Error,
    Warning,
}

/// A finding carries a stable code and its numbers; the UI builds the translated sentence.
#[cfg_attr(test, derive(ts_rs::TS))]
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

/// The reference the rules come from, shown to the user as a mark of trust.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Reference {
    pub book: &'static str,
    pub version: &'static str,
    /// ISO date of that version.
    pub date: &'static str,
    /// The complete official text (French PDF of the SPF Économie), opened in the browser on request.
    pub url: &'static str,
    /// PDF page = printed page + this offset: a rule opens the text at its page (`url#page=…`).
    pub pdf_page_offset: u32,
    pub rules: &'static [Rule],
    /// What changed recently, most recent first: in the RGIE, or in the rules Unifil applies.
    pub changes: &'static [Change],
}

/// One entry of "Nouveautés". Title and summary are text keys (`change.<key>`, `change.<key>.text`).
/// `verified`: read in the official text; otherwise the entry says it is to be checked.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Change {
    pub key: &'static str,
    /// "rgie": a change of the regulation; "unifil": a rule added to or changed in Unifil.
    pub kind: &'static str,
    /// ISO date of publication (Moniteur belge) or of the change in Unifil.
    pub date: &'static str,
    /// ISO date it applies from, when it differs.
    pub in_force: Option<&'static str>,
    pub reference: &'static str,
    /// Where it comes from, as the user can look it up (name, then address).
    pub source: &'static str,
    pub url: &'static str,
    pub verified: bool,
    /// Code of the rule of `REFERENCE.rules` it concerns, if any.
    pub rule: Option<&'static str>,
}

/// One rule the core applies: its code (`finding.*` in the UI, `rule.*` for its short title), its article
/// and whether that article was checked against the official text (`docs/01-domaine-rgie.md`).
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Rule {
    pub code: &'static str,
    pub reference: &'static str,
    pub verified: bool,
    /// ISO date the rule entered Unifil, or last changed in it.
    pub since: &'static str,
    /// Printed page of the article in `REFERENCE.url` (page numbers of `docs/01-domaine-rgie.md`).
    pub page: u32,
}

/// The only sites a source link may lead to (SPF Économie, Moniteur belge). The desktop shell refuses any other
/// address, so the window can never be made to open an arbitrary page.
pub const SOURCE_SITES: &[&str] = &[
    "https://economie.fgov.be/",
    "https://www.ejustice.just.fgov.be/",
];

/// Every rule of `check`, in the order of the RGIE. Keep in step with `check` (a test does).
pub const REFERENCE: Reference = Reference {
    book: "Livre 1",
    version: "07",
    date: "2026-09-15",
    url: "https://economie.fgov.be/sites/default/files/Files/Publications/files/RGIE-Annexe-Livre-1-Installations-a-basse-tenstion-et-a-tres-basse-tension-2026.pdf",
    // Read on the French PDF of version 07 (`docs/01-domaine-rgie.md`, "Méthode").
    pdf_page_offset: 12,
    rules: &[
        Rule { code: "title_block", reference: "3.1.2.1 a", verified: true, since: "2026-11-10", page: 61 },
        Rule { code: "points_to_place", reference: "3.1.2.3 a", verified: true, since: "2026-11-11", page: 65 },
        Rule { code: "needs_30ma", reference: "4.2.4.3 b", verified: true, since: "2026-12-13", page: 101 },
        Rule { code: "too_many_circuits", reference: "4.2.4.3 b", verified: true, since: "2026-11-11", page: 101 },
        Rule { code: "too_many_circuits_downstream", reference: "4.2.4.3 b", verified: false, since: "2026-11-11", page: 101 },
        Rule { code: "earth_above_30_ohm", reference: "4.2.4.3 b", verified: true, since: "2026-12-13", page: 101 },
        Rule { code: "earth_above_100_ohm", reference: "4.2.4.3 b", verified: false, since: "2026-12-13", page: 101 },
        Rule { code: "breaker_too_high", reference: "4.4.1.4, tableau 4.11", verified: true, since: "2026-11-11", page: 117 },
        Rule { code: "pv_reinjection_rating", reference: "4.4.1.4", verified: false, since: "2026-12-13", page: 117 },
        Rule { code: "socket_section_too_small", reference: "5.2.1.2", verified: true, since: "2026-11-11", page: 129 },
        Rule { code: "dedicated_not_alone", reference: "5.2.1.2", verified: true, since: "2026-11-11", page: 129 },
        Rule { code: "heating_not_dedicated", reference: "5.2.1.2", verified: true, since: "2026-11-11", page: 129 },
        Rule { code: "may_need_dedicated", reference: "5.2.1.2", verified: true, since: "2026-11-11", page: 129 },
        Rule { code: "fire_class_fca", reference: "5.2.7.2", verified: true, since: "2026-11-11", page: 141 },
        Rule { code: "too_many_sockets", reference: "5.3.5.2 b", verified: true, since: "2026-11-11", page: 167 },
        // Counting a light point as a socket in a mixed circuit is a reading of the text, not confirmed (docs/01 §7).
        Rule { code: "mixed_too_many_points", reference: "5.3.5.2 b", verified: false, since: "2026-11-11", page: 167 },
        Rule { code: "one_lighting_circuit", reference: "5.3.5.2 b", verified: true, since: "2026-11-11", page: 167 },
        Rule { code: "socket_without_earth", reference: "5.3.5.2 b", verified: true, since: "2026-11-11", page: 167 },
        Rule { code: "head_rating_too_low", reference: "5.3.5.3 a", verified: true, since: "2026-11-10", page: 168 },
        Rule { code: "missing_protective_conductor", reference: "5.4.3.6", verified: true, since: "2026-11-11", page: 181 },
        Rule { code: "charger_own_differential", reference: "7.22.4.1 b", verified: true, since: "2026-11-11", page: 250 },
        Rule { code: "charger_differential_type", reference: "7.22.4.1 b", verified: true, since: "2026-12-13", page: 250 },
    ],
    changes: CHANGES,
};

/// Most recent first. RGIE entries were researched by the `expert-rgie` agent on 11 November 2026: dates and
/// subject read in the official texts (Moniteur belge, "Aperçu des versions" p. 3 of Livre 1 version 07).
/// An entry that was not read in the official text stays `verified: false` and says so on screen; the summaries
/// (`change.*` texts) only say what was read.
pub const CHANGES: &[Change] = &[
    Change { key: "unifil_pro_rgie", kind: "unifil", date: "2026-12-13", in_force: None, reference: "3.1.2.1 a, 4.2.4.3 b, 4.4.1.4, 7.22.4.1 b", source: "Unifil", url: "", verified: true, rule: Some("charger_differential_type") },
    Change { key: "unifil_appliance_socket", kind: "unifil", date: "2026-12-13", in_force: None, reference: "4.2.4.3 b", source: "Unifil", url: "", verified: true, rule: Some("needs_30ma") },
    Change { key: "unifil_timer_controlled_socket", kind: "unifil", date: "2026-11-30", in_force: None, reference: "3.1.2.1 a, 3.1.2.2 a, 4.2.4.3 b, 5.2.1.2, tableau 2.23 E et G", source: "Unifil", url: "", verified: true, rule: None },
    Change { key: "unifil_transformer_note", kind: "unifil", date: "2026-11-22", in_force: None, reference: "3.1.2.1 a, 3.1.2.2 a, tableau 2.23 H", source: "Unifil", url: "", verified: true, rule: None },
    Change { key: "unifil_teleswitch_buttons", kind: "unifil", date: "2026-11-22", in_force: None, reference: "3.1.2.2 a, 3.1.2.3 a, tableau 2.23 E", source: "Unifil", url: "", verified: true, rule: None },
    Change { key: "unifil_controlled_appliances", kind: "unifil", date: "2026-11-20", in_force: None, reference: "5.3.3.1 a.2, 5.3.3.2 d, tableau 2.23 E", source: "Unifil", url: "", verified: true, rule: None },
    Change { key: "unifil_branches", kind: "unifil", date: "2026-11-17", in_force: None, reference: "3.1.2.1 a, 3.1.2.2 a, 5.3.5.2 b, tableau 2.23 E", source: "Unifil", url: "", verified: true, rule: None },
    Change { key: "unifil_address", kind: "unifil", date: "2026-11-11", in_force: None, reference: "3.1.2.1 a", source: "Unifil", url: "", verified: true, rule: Some("title_block") },
    Change { key: "unifil_switches", kind: "unifil", date: "2026-11-11", in_force: None, reference: "3.1.2.1 a, 3.1.2.3 a, tableau 2.23 E", source: "Unifil", url: "", verified: true, rule: None },
    Change { key: "unifil_cables", kind: "unifil", date: "2026-11-11", in_force: None, reference: "4.4.1.4, 5.2.1.2, 5.2.7.2, 5.4.3.6", source: "Unifil", url: "", verified: true, rule: Some("missing_protective_conductor") },
    Change { key: "unifil_boards", kind: "unifil", date: "2026-11-11", in_force: None, reference: "2.6.1, 3.1.2.1 a, 4.2.4.3 b, 4.4.1.4", source: "Unifil", url: "", verified: true, rule: Some("too_many_circuits") },
    Change { key: "unifil_position_plan", kind: "unifil", date: "2026-11-11", in_force: None, reference: "3.1.2.3 a", source: "Unifil", url: "", verified: true, rule: Some("points_to_place") },
    Change { key: "unifil_socket_options", kind: "unifil", date: "2026-11-11", in_force: None, reference: "5.3.5.2 b, tableau 2.23", source: "Unifil", url: "", verified: true, rule: Some("socket_without_earth") },
    Change { key: "unifil_rules_review", kind: "unifil", date: "2026-11-11", in_force: None, reference: "5.2.1.2, 5.3.5.2 b", source: "Unifil", url: "", verified: true, rule: None },
    Change { key: "unifil_rules", kind: "unifil", date: "2026-11-10", in_force: None, reference: "RGIE Livre 1, version 07", source: "Unifil", url: "", verified: true, rule: None },
    Change {
        key: "rgie_no_seals", kind: "rgie", date: "2026-09-15", in_force: Some("2026-11-01"),
        reference: "AR du 13 août 2026 · 4.2.4.3 b, 6.4.6.4 b.6, 6.5.7.2 b.6", source: "Moniteur belge",
        url: "https://www.ejustice.just.fgov.be/cgi/article.pl?language=fr&sum_date=2026-09-15&lg_txt=f&numac_search=2026006432",
        verified: true, rule: None,
    },
    Change {
        key: "rgie_version_07", kind: "rgie", date: "2026-09-15", in_force: Some("2026-11-01"),
        reference: "Livre 1, version 07 · Aperçu des versions, p. 3", source: "SPF Économie",
        url: "https://economie.fgov.be/sites/default/files/Files/Publications/files/RGIE-Annexe-Livre-1-Installations-a-basse-tenstion-et-a-tres-basse-tension-2026.pdf",
        verified: true, rule: None,
    },
    Change {
        key: "rgie_direct_current", kind: "rgie", date: "2025-10-29", in_force: Some("2026-04-01"),
        reference: "AR du 6 octobre 2025", source: "Moniteur belge",
        url: "https://www.ejustice.just.fgov.be/cgi/article.pl?language=fr&sum_date=2025-10-29&lg_txt=f&numac_search=2025007676",
        verified: true, rule: None,
    },
    Change {
        key: "rgie_bathrooms", kind: "rgie", date: "2024-10-28", in_force: Some("2025-03-01"),
        reference: "AR du 3 octobre 2024 · chapitre 7.1, 5.3.5.2 b", source: "Moniteur belge",
        url: "https://www.ejustice.just.fgov.be/cgi/article.pl?language=fr&sum_date=2024-10-28&lg_txt=f&numac_search=2024009613",
        verified: true, rule: None,
    },
    Change {
        key: "rgie_30ma_new_homes", kind: "rgie", date: "2023-03-28", in_force: Some("2023-06-01"),
        reference: "AR du 5 mars 2023 · 4.2.4.3 b, 3.1.2.1, 5.3.5.2 b, 5.3.5.3 a", source: "Moniteur belge",
        url: "https://www.ejustice.just.fgov.be/cgi/article_body.pl?language=fr&pub_date=2023-03-28&caller=summary&numac=2023041114",
        verified: true, rule: Some("needs_30ma"),
    },
    Change {
        key: "rgie_chargers", kind: "rgie", date: "2022-08-16", in_force: Some("2022-11-01"),
        reference: "AR du 10 juillet 2022 · chapitre 7.22, 7.22.4.1 b", source: "Moniteur belge",
        url: "https://www.ejustice.just.fgov.be/cgi/article.pl?language=fr&sum_date=2022-08-16&lg_txt=f&numac_search=2022015445",
        verified: true, rule: Some("charger_own_differential"),
    },
    Change {
        key: "rgie_book_1", kind: "rgie", date: "2019-10-28", in_force: Some("2020-06-01"),
        reference: "AR du 8 septembre 2019 · Livre 1", source: "SPF Économie, Livre 1 version 07, Aperçu des versions (p. 3)",
        url: "https://economie.fgov.be/sites/default/files/Files/Publications/files/RGIE-Annexe-Livre-1-Installations-a-basse-tenstion-et-a-tres-basse-tension-2026.pdf",
        verified: true, rule: None,
    },
];

/// Table 4.11 (4.4.1.4): highest breaker rating for a conductor cross-section.
pub fn max_breaker_a(section_x10: u32) -> Option<u32> {
    match section_x10 {
        15 => Some(16),
        25 => Some(20),
        40 => Some(25),
        60 => Some(40),
        100 => Some(63),
        160 => Some(80),
        250 => Some(100),
        350 => Some(125),
        _ => None,
    }
}

/// A final circuit: one that feeds no sub-board.
fn terminal(doc: &Document, c: &Circuit) -> bool {
    doc.fed_board(c.id).is_none()
}

/// A final circuit whose nearest protection of 30 mA or less is the differential `d`: not one with its own
/// combined breaker of 30 mA or less, which counts for itself.
fn behind(doc: &Document, c: &Circuit, d: Id) -> bool {
    terminal(doc, c) && !c.own_30ma() && nearest_30ma(doc, c).is_some_and(|x| x.id == d)
}

/// The differential of 30 mA or less nearest upstream of a circuit, across boards.
fn nearest_30ma<'a>(doc: &'a Document, c: &Circuit) -> Option<&'a Differential> {
    doc.upstream(c).into_iter().find(|d| d.sensitivity_ma <= 30)
}

/// Findings about the dossier of one dwelling (title block, position plan), not about the installation drawn:
/// a template has neither, so they say nothing about it.
pub fn of_the_dossier(code: &str) -> bool {
    code.starts_with("missing_") || code == "points_to_place"
}

/// Kinds of every element of the circuit, appliances plugged into a socket included: a washing machine on a
/// socket still needs its 30 mA and its own circuit.
fn kinds(c: &Circuit) -> impl Iterator<Item = &'static Kind> + '_ {
    c.items().filter_map(|p| catalog::kind(&p.kind))
}

/// The kind of the appliance plugged into a single socket at `i` on `b`, if any: a multiple socket still has free
/// outlets, so it is not reserved for what is plugged into it.
fn plugged_into_single(b: &Branch, roles: &[Role], i: usize) -> Option<&'static Kind> {
    let p = &b.items[i];
    (p.quantity == 1
        && catalog::kind(&p.kind).is_some_and(|k| k.socket)
        && matches!(roles.get(i + 1), Some(Role::Plugged { .. })))
    .then(|| catalog::kind(&b.items[i + 1].kind))
    .flatten()
}

/// Whether a socket of the circuit can take something else than a fixed appliance. 4.2.4.3 b asks 30 mA for the
/// sockets "not intended to supply fixed appliances and machines": a single socket with a fixed appliance plugged
/// into it (an oven, a hob, a fridge) is intended for it. A multiple socket has free outlets, so it is not.
/// Reading a plugged appliance as that intention is ours, not confirmed (docs/01).
fn has_free_socket(c: &Circuit) -> bool {
    c.branches.iter().any(|b| {
        let roles = b.roles();
        b.items.iter().enumerate().any(|(i, p)| {
            catalog::kind(&p.kind).is_some_and(|k| k.socket)
                && !plugged_into_single(b, &roles, i).is_some_and(|k| k.fixed)
        })
    })
}

/// Counted loads on `c` that are neither fixed electric heating nor a single socket kept for a heater.
fn non_heating_loads(c: &Circuit) -> u32 {
    c.branches
        .iter()
        .map(|b| {
            let roles = b.roles();
            b.items
                .iter()
                .enumerate()
                .filter(|&(i, p)| {
                    roles[i] == Role::Load
                        && catalog::kind(&p.kind).is_some_and(|k| {
                            !k.passive
                                && !k.heating
                                && !plugged_into_single(b, &roles, i).is_some_and(|x| x.heating)
                        })
                })
                .count() as u32
        })
        .sum()
}

/// Points that draw current, one per number: sockets, lights, appliances. Junction boxes and data outlets never
/// count; neither do controls (a light with its switch is one point), an appliance plugged into a socket (the
/// socket counts) nor what stands behind a transformer (the transformer counts, `Role::Behind`).
fn loads(c: &Circuit) -> impl Iterator<Item = (&Point, &'static Kind)> + '_ {
    c.counted()
        .filter_map(|p| catalog::kind(&p.kind).map(|k| (p, k)))
        .filter(|(_, k)| !k.passive)
}

pub fn check(doc: &Document) -> Vec<Finding> {
    let mut out = Vec::new();
    // Warnings found while `on_circuit` holds `out`; appended after the circuits.
    let mut warnings = Vec::new();
    let mut on_circuit =
        |code: &'static str, reference: &'static str, c: &Circuit, value: u32, limit: u32| {
            out.push(Finding {
                severity: Severity::Error,
                code,
                reference,
                verified: true,
                circuit: Some(c.id),
                differential: None,
                value,
                limit,
            });
        };
    for c in &doc.circuits {
        // The breaker protects the whole run: the smallest section, a point's own cable included (4.4.1.4).
        let smallest = c.smallest_section();
        if let Some(max) = max_breaker_a(smallest) {
            if c.breaker_a > max {
                on_circuit(
                    "breaker_too_high",
                    "4.4.1.4, tableau 4.11",
                    c,
                    c.breaker_a,
                    max,
                );
            }
        }
        // 5.3.5.2 b: at most eight socket outlets, single or multiple, per final circuit. In a mixed circuit a fixed
        // appliance that is not on a dedicated circuit counts as one socket: one point is one appliance, or a set
        // switched together, so counting points never reports too much.
        let sockets: u32 = loads(c)
            .filter(|(_, k)| k.socket)
            .map(|(p, _)| p.quantity)
            .sum();
        let fixed = loads(c)
            .filter(|(_, k)| k.fixed && !k.dedicated && !k.heating)
            .count() as u32;
        let lights = loads(c).filter(|(_, k)| k.light).count() as u32;
        if sockets > 0 && sockets + fixed > 8 {
            on_circuit("too_many_sockets", "5.3.5.2 b", c, sockets + fixed, 8);
        } else if [sockets, fixed, lights].iter().filter(|&&n| n > 0).count() >= 2
            && sockets + fixed + lights > 8
        {
            // Same paragraph, as read: a light point would count as one socket too. Not confirmed, hence a warning.
            warnings.push(Finding {
                severity: Severity::Warning,
                code: "mixed_too_many_points",
                reference: "5.3.5.2 b",
                verified: false,
                circuit: Some(c.id),
                differential: None,
                value: sockets + fixed + lights,
                limit: 8,
            });
        }
        // Table 5.1: 1.5 mm² only for circuits without a socket, so every stretch of a circuit with a socket is 2.5 mm².
        if sockets > 0 && smallest < 25 {
            on_circuit("socket_section_too_small", "5.2.1.2", c, smallest, 25);
        }
        let near = nearest_30ma(doc, c);
        // 4.2.4.3 b: sockets, lighting and water-using machines behind 30 mA at most, in their board or in a
        // board upstream (a sub-board needs no differential of its own). A socket kept for a fixed appliance is
        // not one of those sockets (`has_free_socket`).
        let needs_30ma = has_free_socket(c) || kinds(c).any(|k| k.light || k.water);
        if needs_30ma && near.is_none() && !c.own_30ma() {
            let nearest = doc.upstream(c).first().map_or(0, |d| d.sensitivity_ma);
            on_circuit("needs_30ma", "4.2.4.3 b", c, nearest, 30);
        }
        // 5.2.1.2: dedicated circuits. A machine named in the text (and a charging point, 7.22) is alone on its
        // circuit; a junction box on the way is allowed (the cooker of figure 3.1 goes through one).
        let appliances: u32 = loads(c).map(|(p, _)| p.quantity).sum();
        let alone_broken = appliances > 1 && kinds(c).any(|k| k.dedicated);
        if alone_broken {
            on_circuit("dedicated_not_alone", "5.2.1.2", c, appliances, 1);
        }
        // Fixed electric heating has one or several circuits of its own, which may carry several heaters.
        // A single socket with a heater plugged into it is kept for that heater, not another appliance.
        let others = non_heating_loads(c);
        let heating_broken = others > 0 && kinds(c).any(|k| k.heating);
        if heating_broken {
            on_circuit("heating_not_dedicated", "5.2.1.2", c, others, 0);
        }
        // From 2600 W an appliance needs its own circuit. The power is not in the model: a warning, unless an
        // error above already asks to split the circuit.
        if appliances > 1 && !alone_broken && !heating_broken && kinds(c).any(|k| k.high_power) {
            warnings.push(Finding {
                severity: Severity::Warning,
                code: "may_need_dedicated",
                reference: "5.2.1.2",
                verified: true,
                circuit: Some(c.id),
                differential: None,
                value: appliances,
                limit: 1,
            });
        }
        // 7.22.4.1 b: a charging point has its own differential of 30 mA at most: the nearest one upstream protects
        // no other final circuit, sub-boards included.
        // Its own combined breaker of 30 mA or less is such a differential.
        if kinds(c).any(|k| k.charger) {
            if !c.own_30ma() {
                let shared = near.map_or(0, |d| {
                    doc.circuits.iter().filter(|x| behind(doc, x, d.id)).count() as u32
                });
                if near.is_none() || shared > 1 {
                    on_circuit(
                        "charger_own_differential",
                        "7.22.4.1 b",
                        c,
                        shared.max(1),
                        1,
                    );
                }
            }
            // 7.22.4.1 b (and Rapport au Roi AR 10/07/2022): DC fault current protection (type B, or type A with
            // 6 mA DC detection built into the charger). Warn when the 30 mA protection is not type B.
            let protection_kind = c
                .rcd
                .filter(|r| r.sensitivity_ma <= 30)
                .map(|r| r.kind)
                .or_else(|| near.map(|d| d.kind));
            if let Some(kind) = protection_kind {
                if kind != DifferentialType::B {
                    warnings.push(Finding {
                        severity: Severity::Warning,
                        code: "charger_differential_type",
                        reference: "7.22.4.1 b",
                        verified: true,
                        circuit: Some(c.id),
                        differential: None,
                        value: 0,
                        limit: 0,
                    });
                }
            }
        }
    }
    let main = doc.main_board();
    for d in &doc.differentials {
        let mut on_diff = |code: &'static str, reference: &'static str, value: u32, limit: u32| {
            out.push(Finding {
                severity: Severity::Error,
                code,
                reference,
                verified: true,
                circuit: None,
                differential: Some(d.id),
                value,
                limit,
            });
        };
        // 4.2.4.3 b: at most eight final circuits behind a differential of 30 mA or less: those for which it is the
        // nearest one upstream, sub-boards included. A feed is not a final circuit.
        if d.sensitivity_ma <= 30 {
            let n = doc.circuits.iter().filter(|c| behind(doc, c, d.id)).count() as u32;
            if n > 8 {
                on_diff("too_many_circuits", "4.2.4.3 b", n, 8);
            } else {
                // Whether the circuits of a sub-board with its own 30 mA count too is an open question: a warning.
                let all = doc
                    .circuits
                    .iter()
                    .filter(|c| terminal(doc, c) && doc.upstream(c).iter().any(|x| x.id == d.id))
                    .count() as u32;
                if all > 8 {
                    warnings.push(Finding {
                        severity: Severity::Warning,
                        code: "too_many_circuits_downstream",
                        reference: "4.2.4.3 b",
                        verified: false,
                        circuit: None,
                        differential: Some(d.id),
                        value: all,
                        limit: 8,
                    });
                }
            }
        }
        // 5.3.5.3 a: the head differential carries at least 40 A. Only the one with nothing of the installation
        // upstream: the head of the main board, not that of a sub-board.
        if d.parent.is_none() && d.board == main && d.rating_a < 40 {
            on_diff("head_rating_too_low", "5.3.5.3 a", d.rating_a, 40);
        }
    }
    // 4.2.4.3 b: earth electrode resistance thresholds (30 Ω verified; 100 Ω commonly applied, not read in Livre 1).
    if let Some(r) = doc.supply.earth_ohm_x10 {
        if r > 1000 {
            out.push(Finding {
                severity: Severity::Error,
                code: "earth_above_100_ohm",
                reference: "4.2.4.3 b",
                verified: false,
                circuit: None,
                differential: None,
                value: r,
                limit: 1000,
            });
        } else if r > 300 {
            warnings.push(Finding {
                severity: Severity::Warning,
                code: "earth_above_30_ohm",
                reference: "4.2.4.3 b",
                verified: true,
                circuit: None,
                differential: None,
                value: r,
                limit: 300,
            });
        }
    }
    // 4.4.1.4: when an energy source (PV inverter / battery) feeds into the board alongside the grid supply,
    // downstream differentials may carry I_meter + I_source unless a reinjection breaker limits the current.
    let source_a: u32 = doc
        .circuits
        .iter()
        .filter(|c| kinds(c).any(|k| k.source))
        .map(|c| c.breaker_a)
        .sum();
    if source_a > 0 {
        if let Some(meter_a) = doc.supply.meter_a {
            let total_a = meter_a.saturating_add(source_a);
            for d in &doc.differentials {
                if d.parent.is_some() && d.rating_a < total_a {
                    warnings.push(Finding {
                        severity: Severity::Warning,
                        code: "pv_reinjection_rating",
                        reference: "4.4.1.4",
                        verified: false,
                        circuit: None,
                        differential: Some(d.id),
                        value: total_a,
                        limit: d.rating_a,
                    });
                }
            }
        }
    }
    // 5.3.5.2 b, first paragraph: every socket has an earth contact, except at SELV or behind an individual
    // separation transformer. The model knows neither exception, and the general symbol (F1) does not say the
    // socket has no earth: a warning, counted once per circuit. Data sockets are not concerned.
    for c in &doc.circuits {
        let bare: u32 = c
            .items()
            .filter(|p| catalog::kind(&p.kind).is_some_and(|k| k.socket) && !p.earth)
            .map(|p| p.quantity)
            .sum();
        if bare > 0 {
            warnings.push(Finding {
                severity: Severity::Warning,
                code: "socket_without_earth",
                reference: "5.3.5.2 b",
                verified: true,
                circuit: Some(c.id),
                differential: None,
                value: bare,
                limit: 0,
            });
        }
    }
    for c in &doc.circuits {
        // 5.4.3.6: in a dwelling every cable has a protective conductor, except towards switches, at SELV and upstream
        // of the general differential; none of these is a circuit of the model.
        if !c.protective {
            out.push(Finding {
                severity: Severity::Error,
                code: "missing_protective_conductor",
                reference: "5.4.3.6",
                verified: true,
                circuit: Some(c.id),
                differential: None,
                value: 0,
                limit: 0,
            });
        }
        // 5.2.7.2: Fca only where 5.2.7.1 exempts the cable (embedded under 3 cm of non-combustible material, buried…).
        // The depth is not in the model: a warning, except buried or overhead.
        if c.fire_class.as_deref() == Some("Fca")
            && !matches!(c.laying.as_str(), "buried" | "overhead")
        {
            warnings.push(Finding {
                severity: Severity::Warning,
                code: "fire_class_fca",
                reference: "5.2.7.2",
                verified: true,
                circuit: Some(c.id),
                differential: None,
                value: 0,
                limit: 0,
            });
        }
    }
    out.append(&mut warnings);
    // Consistency checks of the drawing. They are not RGIE rules: no article, `verified: false`, shown as warnings.
    for c in &doc.circuits {
        let warn = |code: &'static str| Finding {
            severity: Severity::Warning,
            code,
            reference: "",
            verified: false,
            circuit: Some(c.id),
            differential: None,
            value: 0,
            limit: 0,
        };
        // A teleswitch or a timer left on a branch with nothing to switch (its last light removed): kept, said here.
        if c.branches.iter().any(|b| {
            b.device
                .as_deref()
                .and_then(catalog::device)
                .is_some_and(|d| d.light_only)
                && !b.has_switchable()
        }) {
            out.push(warn("device_controls_nothing"));
        }
        if matches!(
            c.cable.as_str(),
            "VOB" | "VOBst" | "H07V-U" | "H07V-R" | "H07V-K"
        ) && !c.in_conduit
        {
            out.push(warn("wires_need_conduit"));
        }
        // Table 2.23 E: a double switch switches two circuits separately: something on each of its two outputs.
        let groups: Vec<Group> = c.branches.iter().flat_map(Branch::groups).collect();
        let double = |g: &Group| {
            g.controls
                .iter()
                .any(|id| c.items().any(|p| p.id == *id && p.kind == "control_double"))
        };
        if groups.iter().any(|g| double(g) && g.out2.is_empty()) {
            out.push(warn("double_switch_one_point"));
        }
        // A control followed by nothing it can switch on its branch (a socket, a plugged appliance or nothing at all
        // comes next) switches nothing.
        if groups.iter().any(|g| g.out1.is_empty()) {
            out.push(warn("switch_controls_nothing"));
        }
        // A light with no control before it on its branch (3.1.2.2 a asks the switches on the diagram).
        let mut switched: Vec<Id> = groups
            .iter()
            .flat_map(|g| g.served().copied().collect::<Vec<_>>())
            .collect();
        // A teleswitch or a timer drives the lights of its branch from the board.
        for b in c.branches.iter().filter(|b| {
            b.device
                .as_deref()
                .and_then(catalog::device)
                .is_some_and(|d| d.light_only)
        }) {
            switched.extend(b.driven());
        }
        let bare = c
            .loads()
            .filter(|p| p.is_light() && !switched.contains(&p.id))
            .count() as u32;
        if bare > 0 {
            out.push(Finding {
                value: bare,
                ..warn("light_without_switch")
            });
        }
        // Fewer conductors than the circuit's live conductors, plus its protective conductor.
        if let Some(n) = c.conductors {
            let live = if !c.three_phase {
                2
            } else if doc.network == Network::Tri230 {
                3
            } else {
                4
            };
            let needed = live + u8::from(c.protective);
            if n < needed {
                out.push(Finding {
                    value: n as u32,
                    limit: needed as u32,
                    ..warn("conductors_inconsistent")
                });
            }
        }
        // A breaker of a sub-board stronger than the one feeding the board: no article forbids it, it is most often
        // a typing mistake.
        let feed = doc
            .board_of(c)
            .and_then(|b| doc.board(b))
            .and_then(|b| b.feed)
            .and_then(|f| doc.circuit(f));
        if let Some(f) = feed.filter(|f| c.breaker_a > f.breaker_a) {
            out.push(Finding {
                value: c.breaker_a,
                limit: f.breaker_a,
                ..warn("breaker_above_feed")
            });
        }
    }
    // 3.1.2.1 a: what every sheet must state. The VAT number only applies to those who have one: a warning.
    // The address of the installation needs its street, its postcode and its locality; a plot may have no number,
    // and the country goes without saying. One finding, whichever part is missing.
    let m = &doc.meta;
    let address = if [&m.street, &m.postcode, &m.city]
        .iter()
        .any(|v| v.trim().is_empty())
    {
        ""
    } else {
        "set"
    };
    for (value, code, severity) in [
        (address, "missing_address", Severity::Error),
        (
            m.responsible.as_str(),
            "missing_responsible",
            Severity::Error,
        ),
        (m.quality.as_str(), "missing_quality", Severity::Error),
        (m.number.as_str(), "missing_number", Severity::Error),
        (m.version.as_str(), "missing_version", Severity::Error),
        (m.date.as_str(), "missing_date", Severity::Error),
        (m.vat.as_str(), "missing_vat", Severity::Warning),
    ] {
        if value.trim().is_empty() {
            out.push(Finding {
                severity,
                code,
                reference: "3.1.2.1 a",
                verified: true,
                circuit: None,
                differential: None,
                value: 0,
                limit: 0,
            });
        }
    }
    // 3.1.2.3 a: the position plan shows the board, the sockets, the light points, the switches, the fixed
    // appliances and the junction boxes named on the single-line diagram. The dossier can still be written while
    // some are missing (an existing project keeps working): a warning that counts what is left to place.
    let to_place = plan::remaining(doc);
    if to_place > 0 && doc.circuits.iter().any(|c| !c.is_empty()) {
        out.push(Finding {
            severity: Severity::Warning,
            code: "points_to_place",
            reference: "3.1.2.3 a",
            verified: true,
            circuit: None,
            differential: None,
            value: to_place,
            limit: 0,
        });
    }
    // 5.3.5.2 b: at least two separate lighting circuits "pour les unités d'habitation qui comprennent plus de deux
    // locaux et/ou emplacements". The model does not know the rooms: a warning that recalls the condition. A mixed
    // circuit with a light counts as a lighting circuit; no lighting at all (a charging point alone) says nothing.
    let lighting = doc
        .circuits
        .iter()
        .filter(|c| kinds(c).any(|k| k.light))
        .count() as u32;
    if lighting == 1 {
        out.push(Finding {
            severity: Severity::Warning,
            code: "one_lighting_circuit",
            reference: "5.3.5.2 b",
            verified: true,
            circuit: None,
            differential: None,
            value: lighting,
            limit: 2,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn points_missing_from_the_plan_are_a_warning_that_counts_them() {
        use crate::command::{apply, Command};
        let to_place = |d: &Document| {
            check(d)
                .into_iter()
                .find(|f| f.code == "points_to_place")
                .map(|f| (f.severity, f.value, f.reference))
        };
        let mut d = Document::new();
        assert_eq!(to_place(&d), None, "nothing drawn yet: nothing to say");
        let child = d.differentials[1].id;
        apply(
            &mut d,
            &Command::AddCircuit {
                differential: child,
            },
        )
        .unwrap();
        let c = d.circuits[0].id;
        apply(
            &mut d,
            &Command::AddBranch {
                circuit: c,
                kind: "socket".into(),
            },
        )
        .unwrap();
        // The socket and the board.
        assert_eq!(to_place(&d), Some((Severity::Warning, 2, "3.1.2.3 a")));
        let (floor, point) = (d.floors[0].id, d.circuits[0].points()[0].id);
        apply(
            &mut d,
            &Command::Place {
                floor,
                what: Placed::Point { point },
                x: 100,
                y: 100,
                angle: 0,
            },
        )
        .unwrap();
        let board = d.main_board();
        apply(
            &mut d,
            &Command::Place {
                floor,
                what: Placed::Board { board },
                x: 300,
                y: 100,
                angle: 0,
            },
        )
        .unwrap();
        assert_eq!(to_place(&d), None);
    }

    #[test]
    fn the_reference_lists_every_article_check_cites() {
        let src = include_str!("rules.rs");
        let check = &src[src.find("pub fn check").unwrap()..src.find("#[cfg(test)]").unwrap()];
        for rule in REFERENCE.rules {
            let code = if rule.code == "title_block" {
                "missing_address"
            } else {
                rule.code
            };
            assert!(
                check.contains(&format!("\"{code}\"")),
                "{} is not checked",
                rule.code
            );
            assert!(
                check.contains(&format!("\"{}\"", rule.reference)),
                "{} cites another article",
                rule.code
            );
        }
    }

    /// One document per call; each circuit is a list of (kind, quantity), all behind the 30 mA differential.
    fn doc(circuits: &[&[(&str, u32)]]) -> Document {
        let mut doc = Document::new();
        let diff = doc.differentials[1].id;
        for points in circuits {
            let id = doc.fresh_id();
            let mut c = Circuit::new(id, diff);
            for (kind, quantity) in *points {
                let mut p = Point::new(doc.fresh_id(), kind);
                p.quantity = *quantity;
                c.push_alone(p);
            }
            doc.circuits.push(c);
        }
        doc
    }

    fn found(doc: &Document, code: &str) -> Option<(Severity, u32)> {
        check(doc)
            .into_iter()
            .find(|f| f.code == code)
            .map(|f| (f.severity, f.value))
    }

    #[test]
    fn signalling_is_never_counted_among_the_eight_points() {
        let signals: Vec<&str> = catalog::KINDS
            .iter()
            .filter(|k| k.category == "signal")
            .map(|k| k.key)
            .collect();
        assert!(signals.len() >= 13);
        for key in signals {
            assert_eq!(
                found(&doc(&[&[("socket", 8), (key, 1)]]), "too_many_sockets"),
                None,
                "{key}"
            );
        }
        assert_eq!(
            found(&doc(&[&[("socket", 8), ("fridge", 1)]]), "too_many_sockets"),
            Some((Severity::Error, 9))
        );
    }

    #[test]
    fn a_fixed_appliance_counts_as_one_socket() {
        assert_eq!(found(&doc(&[&[("socket", 8)]]), "too_many_sockets"), None);
        assert_eq!(
            found(
                &doc(&[&[("socket", 5), ("hood", 1), ("fridge", 1), ("microwave", 1)]]),
                "too_many_sockets"
            ),
            None
        );
        assert_eq!(
            found(
                &doc(&[&[("socket", 7), ("fridge", 1), ("hood", 1)]]),
                "too_many_sockets"
            ),
            Some((Severity::Error, 9))
        );
        assert_eq!(
            found(
                &doc(&[&[("socket", 8), ("junction_box", 1)]]),
                "too_many_sockets"
            ),
            None
        );
        // Without a socket, the circuit is not one of sockets.
        assert_eq!(
            found(&doc(&[&[("fridge", 1); 9]]), "too_many_sockets"),
            None
        );
    }

    #[test]
    fn a_mixed_circuit_with_many_lights_is_a_warning() {
        let mixed = doc(&[&[("socket", 6), ("fridge", 1), ("light", 1), ("light", 3)]]);
        assert_eq!(
            found(&mixed, "mixed_too_many_points"),
            Some((Severity::Warning, 9))
        );
        assert_eq!(found(&mixed, "too_many_sockets"), None);
        assert_eq!(
            found(&doc(&[&[("light", 1); 12]]), "mixed_too_many_points"),
            None
        );
        assert_eq!(
            found(
                &doc(&[&[("socket", 6), ("light", 1), ("light", 1)]]),
                "mixed_too_many_points"
            ),
            None
        );
        // The error, when it applies, is enough.
        assert_eq!(
            found(
                &doc(&[&[("socket", 9), ("light", 1)]]),
                "mixed_too_many_points"
            ),
            None
        );
    }

    /// A circuit right under the 300 mA head, with one branch of these elements.
    fn under_the_head(branch: &[(&str, u32)]) -> Document {
        let mut d = Document::new();
        let head = d.differentials[0].id;
        let mut c = Circuit::new(10, head);
        let mut id = 11;
        for (kind, quantity) in branch {
            let mut p = Point::new(id, kind);
            p.quantity = *quantity;
            if c.branches.is_empty() {
                c.push_alone(p);
            } else {
                c.branches[0].items.push(p);
            }
            id += 1;
        }
        d.circuits.push(c);
        d
    }

    #[test]
    fn a_socket_kept_for_a_fixed_appliance_needs_no_30ma() {
        let needs = |branch: &[(&str, u32)]| found(&under_the_head(branch), "needs_30ma").is_some();
        for kind in ["oven", "cooker", "hob", "fridge"] {
            assert!(!needs(&[("socket", 1), (kind, 1)]), "{kind}");
        }
        // A free socket, a second outlet, a water-using machine or a light still need it.
        assert!(needs(&[("socket", 1)]));
        assert!(needs(&[("socket", 2), ("oven", 1)]));
        assert!(needs(&[("socket", 1), ("dishwasher", 1)]));
        assert!(needs(&[("socket", 1), ("oven", 1), ("socket", 1)]));
        assert!(needs(&[("light", 1), ("socket", 1), ("oven", 1)]));
        // The appliance has to be plugged into the socket: wired before it, the socket stays free.
        assert!(needs(&[("oven", 1), ("socket", 1)]));
    }

    #[test]
    fn a_named_machine_is_alone_on_its_circuit() {
        assert_eq!(
            found(&doc(&[&[("washing_machine", 1)]]), "dedicated_not_alone"),
            None
        );
        assert_eq!(
            found(
                &doc(&[&[("washing_machine", 1), ("socket", 1)]]),
                "dedicated_not_alone"
            ),
            Some((Severity::Error, 2))
        );
        assert_eq!(
            found(&doc(&[&[("washing_machine", 2)]]), "dedicated_not_alone"),
            Some((Severity::Error, 2))
        );
        assert_eq!(
            found(
                &doc(&[&[("junction_box", 1), ("cooker", 1)]]),
                "dedicated_not_alone"
            ),
            None
        );
    }

    #[test]
    fn heating_has_circuits_of_its_own() {
        assert_eq!(
            found(
                &doc(&[&[("heater", 1), ("heater", 2), ("heater", 1)]]),
                "heating_not_dedicated"
            ),
            None
        );
        assert_eq!(
            found(
                &doc(&[&[("heater", 1), ("socket", 2)]]),
                "heating_not_dedicated"
            ),
            Some((Severity::Error, 1))
        );
        assert_eq!(
            found(
                &doc(&[&[("heater", 1), ("heat_pump", 1)]]),
                "heating_not_dedicated"
            ),
            Some((Severity::Error, 1))
        );
        assert_eq!(
            found(
                &doc(&[&[("heater", 1), ("junction_box", 1)]]),
                "heating_not_dedicated"
            ),
            None
        );
        // A single socket kept for a heater (or several such pairs) stays a heating circuit; a multiple or free
        // socket, or a socket feeding something else, does not.
        for kind in ["heater", "storage_heater", "storage_heater_fan"] {
            assert_eq!(
                found(
                    &under_the_head(&[("socket", 1), (kind, 1)]),
                    "heating_not_dedicated"
                ),
                None,
                "{kind}"
            );
        }
        assert_eq!(
            found(
                &under_the_head(&[("socket", 1), ("heater", 1), ("socket", 1), ("heater", 1)]),
                "heating_not_dedicated"
            ),
            None
        );
        assert_eq!(
            found(
                &under_the_head(&[("socket", 2), ("heater", 1)]),
                "heating_not_dedicated"
            ),
            Some((Severity::Error, 1))
        );
        assert_eq!(
            found(
                &under_the_head(&[("heater", 1), ("socket", 1)]),
                "heating_not_dedicated"
            ),
            Some((Severity::Error, 1))
        );
        assert_eq!(
            found(
                &under_the_head(&[("socket", 1), ("heater", 1), ("socket", 1), ("fridge", 1)]),
                "heating_not_dedicated"
            ),
            Some((Severity::Error, 1))
        );
    }

    #[test]
    fn a_possibly_powerful_appliance_sharing_its_circuit_is_a_warning() {
        assert_eq!(found(&doc(&[&[("boiler", 1)]]), "may_need_dedicated"), None);
        assert_eq!(
            found(
                &doc(&[&[("boiler", 1), ("socket", 1)]]),
                "may_need_dedicated"
            ),
            Some((Severity::Warning, 2))
        );
        assert_eq!(
            found(&doc(&[&[("motor", 2)]]), "may_need_dedicated"),
            Some((Severity::Warning, 2))
        );
        assert_eq!(
            found(
                &doc(&[&[("fridge", 1), ("socket", 4)]]),
                "may_need_dedicated"
            ),
            None
        );
        // An error already asks to split the circuit.
        assert_eq!(
            found(
                &doc(&[&[("heater", 1), ("boiler", 1)]]),
                "may_need_dedicated"
            ),
            None
        );
        assert_eq!(
            found(
                &doc(&[&[("oven", 1), ("water_heater", 1)]]),
                "may_need_dedicated"
            ),
            None
        );
    }

    #[test]
    fn a_single_lighting_circuit_is_a_warning() {
        assert_eq!(
            found(
                &doc(&[&[("light", 2), ("socket", 3)]]),
                "one_lighting_circuit"
            ),
            Some((Severity::Warning, 1))
        );
        assert_eq!(
            found(
                &doc(&[&[("light", 2)], &[("socket", 2), ("wall_light", 1)]]),
                "one_lighting_circuit"
            ),
            None
        );
        assert_eq!(
            found(&doc(&[&[("charger", 1)]]), "one_lighting_circuit"),
            None
        );
    }

    #[test]
    fn changes_are_dated_most_recent_first_and_name_known_rules() {
        let iso = |d: &str| d.len() == 10 && d.as_bytes()[4] == b'-' && d.as_bytes()[7] == b'-';
        for c in CHANGES {
            assert!(iso(c.date) && c.in_force.is_none_or(iso), "{}", c.key);
            assert!(c.kind == "rgie" || c.kind == "unifil", "{}", c.key);
            assert!(
                c.rule
                    .is_none_or(|r| REFERENCE.rules.iter().any(|x| x.code == r)),
                "{}",
                c.key
            );
            assert!(
                c.kind == "unifil" || !c.url.is_empty(),
                "{}: an RGIE change cites its source",
                c.key
            );
        }
        assert!(CHANGES.windows(2).all(|w| w[0].date >= w[1].date));
        assert!(REFERENCE.rules.iter().all(|r| iso(r.since)));
    }

    #[test]
    fn every_source_is_an_official_site_the_desktop_may_open() {
        let official = |url: &str| {
            SOURCE_SITES.iter().any(|s| url.starts_with(s)) && !url.contains(char::is_whitespace)
        };
        assert!(official(REFERENCE.url));
        assert!(CHANGES.iter().all(|c| c.url.is_empty() || official(c.url)));
        // Printed pages of Livre 1 version 07 that cite rules run from p. 48 (chapter 2.12) to p. 251 (7.22).
        assert!(REFERENCE.rules.iter().all(|r| (48..=251).contains(&r.page)));
    }

    #[test]
    fn a_socket_drawn_without_earth_is_a_warning_counted_once_per_circuit() {
        let mut d = Document::new();
        let child = d.differentials[1].id;
        let mut c = Circuit::new(10, child);
        c.push_alone(Point::new(11, "socket"));
        c.push_alone(Point::new(12, "data_socket"));
        d.circuits.push(c);
        let earth = |d: &Document| {
            check(d)
                .into_iter()
                .find(|f| f.code == "socket_without_earth")
                .map(|f| (f.severity, f.value, f.reference, f.verified))
        };
        assert_eq!(earth(&d), None);
        d.circuits[0].branches[0].items[0].earth = false;
        d.circuits[0].branches[0].items[0].quantity = 3;
        assert_eq!(earth(&d), Some((Severity::Warning, 3, "5.3.5.2 b", true)));
        assert_eq!(
            check(&d)
                .iter()
                .filter(|f| f.code == "socket_without_earth")
                .count(),
            1
        );
    }

    #[test]
    fn earth_resistance_thresholds_report_warning_above_30_and_error_above_100() {
        let mut d = Document::new();
        d.supply.earth_ohm_x10 = Some(300);
        assert_eq!(found(&d, "earth_above_30_ohm"), None);
        assert_eq!(found(&d, "earth_above_100_ohm"), None);
        d.supply.earth_ohm_x10 = Some(305);
        assert_eq!(
            found(&d, "earth_above_30_ohm"),
            Some((Severity::Warning, 305))
        );
        assert_eq!(found(&d, "earth_above_100_ohm"), None);
        d.supply.earth_ohm_x10 = Some(1005);
        assert_eq!(found(&d, "earth_above_30_ohm"), None);
        assert_eq!(
            found(&d, "earth_above_100_ohm"),
            Some((Severity::Error, 1005))
        );
    }

    #[test]
    fn charger_warns_when_30ma_protection_is_not_type_b() {
        let mut d = doc(&[&[("charger", 1)]]);
        assert_eq!(
            found(&d, "charger_differential_type"),
            Some((Severity::Warning, 0))
        );
        d.differentials[1].kind = DifferentialType::B;
        assert_eq!(found(&d, "charger_differential_type"), None);
    }

    #[test]
    fn pv_reinjection_warns_when_downstream_differential_rating_is_below_meter_plus_source() {
        let mut d = Document::new();
        d.supply.meter_a = Some(40);
        let head = d.differentials[0].id;
        let mut c = Circuit::new(10, head);
        c.breaker_a = 16;
        c.push_alone(Point::new(11, "inverter"));
        d.circuits.push(c);
        // Child differential is 40 A < 40 + 16 = 56 A
        assert_eq!(
            found(&d, "pv_reinjection_rating"),
            Some((Severity::Warning, 56))
        );
        d.differentials[1].rating_a = 63;
        assert_eq!(found(&d, "pv_reinjection_rating"), None);
    }

    #[test]
    fn h07v_wires_without_conduit_warn() {
        let mut d = doc(&[&[("light", 1)]]);
        d.circuits[0].cable = String::from("H07V-U");
        d.circuits[0].in_conduit = false;
        assert_eq!(
            found(&d, "wires_need_conduit"),
            Some((Severity::Warning, 0))
        );
        d.circuits[0].in_conduit = true;
        assert_eq!(found(&d, "wires_need_conduit"), None);
    }
}
