//! The installation as a text to paste into an AI the user chooses, and the answer it is asked for
//! (`docs/adr/0038-echange-avec-une-ia.md`). Nothing goes on the network: the user copies the text.
//!
//! Never written: the client, any address, the person responsible, the organism, the dossier number, the date,
//! the logo, the pictures. Names of boards, differentials, circuits, rooms and notes go as the user wrote them.
//! Every element carries its identifier (`[#12]`): labels (A1) change when a circuit moves, identifiers never do.
//!
//! Like the printed dossier, the core writes no sentence of its own: every text is a translation the interface
//! sent (`Request::Texts`, keys `ai.*` and those of the screen). Field and value names of the answer stay as the
//! commands spell them, in any language.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use serde::Serialize;
use serde_json::Value;

use crate::catalog;
use crate::command::{
    apply, Command, CoreError, BREAKERS_A, BREAKING_KA_X10, DIFF_RATINGS_A, SECTIONS_X10,
    SENSITIVITIES_MA, SOCKET_OPTIONS,
};
use crate::dossier::{tr, Texts};
use crate::labels::{self, Labels};
use crate::layout::Target;
use crate::model::*;
use crate::plan;
use crate::rules::{self, Severity};

/// Version of the answer's format, written in the export and expected back (`"unifil": 1`).
pub const ANSWER_FORMAT: u32 = 1;

/// The commands an AI may propose, with their fields: the single-line diagram only, never the plan, the title
/// block or the supply. The answer is checked against this list (`run`).
pub const ALLOWED: &[(&str, &str)] = &[
    ("add_differential", "parent: id | null, board: id"),
    (
        "set_differential",
        "differential: id, sensitivity_ma, kind, rating_a",
    ),
    ("rename_differential", "differential: id, name"),
    ("remove_differential", "differential: id"),
    ("add_circuit", "differential: id"),
    ("rename_circuit", "circuit: id, name"),
    ("set_breaker", "circuit: id, amps"),
    ("set_curve", "circuit: id, curve"),
    ("set_breaking_capacity", "circuit: id, breaking_ka_x10"),
    ("set_section", "circuit: id, section_x10"),
    ("set_cable", "circuit: id, cable"),
    ("set_laying", "circuit: id, laying"),
    ("set_in_conduit", "circuit: id, on"),
    ("set_three_phase", "circuit: id, on"),
    ("move_circuit", "circuit: id, holder: id, at"),
    ("remove_circuit", "circuit: id"),
    ("add_branch", "circuit: id, kind"),
    ("move_branch", "branch: id, circuit: id, at"),
    ("remove_branch", "branch: id"),
    ("set_device", "branch: id, device | null"),
    ("set_buttons", "branch: id, buttons"),
    ("add_item", "branch: id, kind"),
    ("insert_item", "branch: id, kind, at"),
    ("move_item", "point: id, branch: id, at"),
    ("remove_item", "point: id"),
    ("set_quantity", "point: id, quantity"),
    ("set_per_box", "point: id, per_box"),
    ("set_socket_option", "point: id, option, on"),
    ("set_switch_kind", "point: id, kind"),
    ("set_intermediates", "point: id, intermediates"),
    ("set_note", "point: id, note"),
];

/// The text to paste into an AI. Changes nothing.
/// What the user can ask the AI to look for first (`ai.goalText.<goal>`); the first is the default.
pub const GOALS: [&str; 4] = ["review", "control", "simplify", "extend"];
/// The user's own question to the AI, at most this many characters.
pub const MAX_QUESTION: usize = 1000;

/// What the user wants from the AI: one of `GOALS` (anything else is the first) and a question of their own, sent as
/// they wrote it, after the instructions.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ask {
    pub goal: String,
    pub question: String,
}

pub fn export(doc: &Document, texts: &Texts) -> String {
    export_for(doc, texts, &Ask::default())
}

pub fn export_for(doc: &Document, texts: &Texts, ask: &Ask) -> String {
    let labels = labels::compute(doc);
    let t = |key: &str| tr(texts, key, &[]);
    let mut o = String::new();

    let _ = writeln!(o, "# {}\n", t("ai.title"));
    let _ = writeln!(o, "{}\n", t("ai.intro"));
    let _ = writeln!(o, "{}\n", t("ai.privacy"));

    installation(&mut o, doc, texts);
    let rooms = rooms_of_points(doc, texts);
    for board in doc.ordered_boards() {
        board_tree(&mut o, doc, &labels, &rooms, board, texts);
    }
    position_plan(&mut o, doc, &labels, texts);
    findings(&mut o, doc, &labels, texts);
    values(&mut o, texts);
    answer(&mut o, texts, ask);
    o
}

fn yes_no(texts: &Texts, on: bool) -> String {
    tr(texts, if on { "ai.yes" } else { "ai.no" }, &[])
}

/// "2,5" for 25 tenths, "10" for 100.
fn tenths(v: u32) -> String {
    if v.is_multiple_of(10) {
        (v / 10).to_string()
    } else {
        format!("{},{}", v / 10, v % 10)
    }
}

fn network_key(n: Network) -> &'static str {
    match n {
        Network::Mono230 => "network.mono230",
        Network::Bi230 => "network.bi230",
        Network::Tri230 => "network.tri230",
        Network::Tri400N => "network.tri400_n",
    }
}

fn laying_text(texts: &Texts, laying: &str, in_conduit: bool) -> String {
    let key = catalog::LAYINGS
        .iter()
        .find(|l| l.key == laying)
        .and_then(|l| l.conduit.filter(|_| in_conduit).map(|c| c.key))
        .unwrap_or(laying);
    tr(texts, &format!("laying.{key}"), &[])
}

fn installation(o: &mut String, doc: &Document, texts: &Texts) {
    let t = |key: &str| tr(texts, key, &[]);
    let s = &doc.supply;
    let _ = writeln!(o, "## {}\n", t("ai.installation"));
    let _ = writeln!(
        o,
        "- {} : {}",
        t("network.label"),
        t(network_key(doc.network))
    );
    // `None` follows the network, earth included.
    let conductors = s.conductors.unwrap_or(if doc.network.is_three_phase() {
        doc.network.three_phase_conductors()
    } else {
        3
    });
    let meter = match s.meter_a {
        Some(a) => tr(texts, "ai.meter", &[("amps", a.to_string())]),
        None => tr(texts, "ai.meterUnknown", &[]),
    };
    let _ = writeln!(
        o,
        "- {} : {} {} x {} mm², {}, {}",
        t("ai.supply"),
        s.cable,
        conductors,
        tenths(s.section_x10),
        laying_text(texts, &s.laying, s.in_conduit),
        meter,
    );
    let earth = match s.earth_ohm_x10 {
        Some(v) => tr(texts, "ai.earthOhm", &[("ohm", tenths(v))]),
        None => t("ai.unknown"),
    };
    let _ = writeln!(o, "- {} : {}", t("ai.earth"), earth);
    let _ = writeln!(o, "- {} : {}\n", t("ai.surge"), yes_no(texts, doc.surge));
}

fn board_name(doc: &Document, texts: &Texts, board: &Board) -> String {
    if !board.name.is_empty() {
        return board.name.clone();
    }
    if doc.boards.first().is_some_and(|b| b.id == board.id) {
        tr(texts, "board.main", &[])
    } else {
        tr(texts, "ai.subBoard", &[])
    }
}

fn differential_line(texts: &Texts, d: &Differential) -> String {
    let mut line = tr(
        texts,
        "ai.differential",
        &[
            ("ma", d.sensitivity_ma.to_string()),
            ("type", format!("{:?}", d.kind)),
            ("amps", d.rating_a.to_string()),
        ],
    );
    if !d.name.is_empty() {
        let _ = write!(line, " « {} »", d.name);
    }
    let _ = write!(line, " [#{}]", d.id);
    line
}

fn board_tree(
    o: &mut String,
    doc: &Document,
    labels: &Labels,
    rooms: &RoomsOfPoints,
    board: &Board,
    texts: &Texts,
) {
    let _ = write!(o, "## {} [#{}]", board_name(doc, texts, board), board.id);
    if let Some(feed) = board.feed {
        let letter = labels.circuits.get(&feed).cloned().unwrap_or_default();
        let _ = write!(o, " — {}", tr(texts, "ai.fedBy", &[("letter", letter)]));
    }
    let _ = writeln!(o, "\n");
    // Circuits right on a sub-board's feed come first, then each head differential followed by those under it.
    for c in doc.circuits.iter().filter(|c| c.differential == board.id) {
        circuit(o, doc, labels, rooms, c, 0, texts);
    }
    for head in doc
        .differentials
        .iter()
        .filter(|d| d.parent.is_none() && d.board == board.id)
    {
        differential_tree(o, doc, labels, rooms, head, 0, texts);
    }
    let _ = writeln!(o);
}

/// A differential, its circuits, then the differentials under it, one step further in.
fn differential_tree(
    o: &mut String,
    doc: &Document,
    labels: &Labels,
    rooms: &RoomsOfPoints,
    d: &Differential,
    depth: usize,
    texts: &Texts,
) {
    let _ = writeln!(o, "{}- {}", "  ".repeat(depth), differential_line(texts, d));
    for c in doc.circuits.iter().filter(|c| c.differential == d.id) {
        circuit(o, doc, labels, rooms, c, depth + 1, texts);
    }
    // Bounded: a document holds `MAX_DIFFERENTIAL_DEPTH` levels.
    if depth + 1 < crate::command::MAX_DIFFERENTIAL_DEPTH {
        for child in doc.differentials.iter().filter(|x| x.parent == Some(d.id)) {
            differential_tree(o, doc, labels, rooms, child, depth + 1, texts);
        }
    }
}

fn circuit(
    o: &mut String,
    doc: &Document,
    labels: &Labels,
    rooms: &RoomsOfPoints,
    c: &Circuit,
    depth: usize,
    texts: &Texts,
) {
    let pad = "  ".repeat(depth);
    let letter = labels.circuits.get(&c.id).cloned().unwrap_or_default();
    let mut parts = vec![
        format!("{:?}{} A", c.curve, c.breaker_a),
        format!("{} mm²", tenths(c.section_x10)),
        c.cable.clone(),
        laying_text(texts, &c.laying, c.in_conduit),
        format!("{} kA", tenths(c.breaking_ka_x10)),
    ];
    if c.three_phase {
        parts.push(tr(texts, "ai.threePhase", &[]));
    }
    if let Some(rcd) = &c.rcd {
        parts.push(tr(
            texts,
            "ai.rcbo",
            &[("ma", rcd.sensitivity_ma.to_string())],
        ));
    }
    if c.old_part {
        parts.push(tr(texts, "ai.oldPart", &[]));
    }
    if let Some(m) = c.length_m {
        parts.push(format!("{m} m"));
    }
    let _ = write!(
        o,
        "{pad}- {}",
        tr(texts, "ai.circuit", &[("letter", letter)])
    );
    if !c.name.is_empty() {
        let _ = write!(o, " « {} »", c.name);
    }
    let _ = writeln!(o, " [#{}] : {}", c.id, parts.join(" · "));
    if let Some(sub) = doc.boards.iter().find(|b| b.feed == Some(c.id)) {
        let _ = writeln!(
            o,
            "{pad}  - {}",
            tr(texts, "ai.feeds", &[("board", board_name(doc, texts, sub))])
        );
    }
    for b in &c.branches {
        let mut line = format!("{pad}  - {} [#{}]", tr(texts, "ai.branch", &[]), b.id);
        if let Some(seg) = &b.segment {
            let _ = write!(
                line,
                " : {} {} mm², {}",
                seg.cable,
                tenths(seg.section_x10),
                laying_text(texts, &seg.laying, seg.in_conduit)
            );
        }
        if let Some(device) = &b.device {
            let _ = write!(
                line,
                " · {}",
                tr(texts, &format!("kind.device_{device}"), &[])
            );
            if b.has_buttons() {
                let _ = write!(
                    line,
                    " ({})",
                    tr(texts, "ai.buttons", &[("n", b.buttons.to_string())])
                );
            }
        }
        let _ = writeln!(o, "{line}");
        for p in &b.items {
            let _ = writeln!(o, "{pad}    - {}", point_line(doc, labels, rooms, p, texts));
        }
    }
}

fn point_line(
    doc: &Document,
    labels: &Labels,
    rooms: &RoomsOfPoints,
    p: &Point,
    texts: &Texts,
) -> String {
    let label = labels.points.get(&p.id).cloned().unwrap_or_default();
    let name = tr(texts, &format!("kind.{}", p.kind), &[]);
    let mut line = if p.is_control() {
        if label.is_empty() {
            name
        } else {
            format!("{name} → {label}")
        }
    } else if label.is_empty() {
        name
    } else {
        format!("{label} {name}")
    };
    if p.quantity > 1 {
        let _ = write!(line, " x{}", p.quantity);
    }
    let _ = write!(line, " [#{}]", p.id);
    let kind = catalog::kind(&p.kind);
    let mut details = Vec::new();
    if kind.is_some_and(|k| k.socket) {
        if p.per_box > 1 {
            details.push(tr(texts, "ai.perBox", &[("n", p.per_box.to_string())]));
        }
        // Only the options it has: the earth and child protection are said when missing too, since a socket
        // normally has them.
        for option in SOCKET_OPTIONS {
            let on = match option {
                "earth" => p.earth,
                "child_safe" => p.child_safe,
                "waterproof" => p.waterproof,
                "switched" => p.switched,
                _ => p.controlled,
            };
            if on {
                details.push(tr(texts, &format!("socket.{option}"), &[]));
            } else if matches!(option, "earth" | "child_safe") {
                details.push(tr(
                    texts,
                    "ai.without",
                    &[(
                        "option",
                        lower_first(&tr(texts, &format!("socket.{option}"), &[])),
                    )],
                ));
            }
        }
    } else if p.waterproof {
        details.push(tr(texts, "socket.waterproof", &[]));
    }
    if p.intermediates > 0 {
        details.push(tr(
            texts,
            "ai.intermediates",
            &[("n", p.intermediates.to_string())],
        ));
    }
    if p.kind == "transformer" {
        details.push(format!("{}/{} V, {} W", p.volts_in, p.volts_out, p.power_w));
    }
    if !details.is_empty() {
        let _ = write!(line, " ({})", details.join(", "));
    }
    if !p.note.is_empty() {
        let _ = write!(line, " — « {} »", p.note);
    }
    let what = Placed::Point { point: p.id };
    let wanted = plan::wanted(doc, what);
    let placed = plan::placed(doc, what);
    let mut whereabouts: Vec<String> = rooms
        .get(&p.id)
        .map(|names| {
            names
                .iter()
                .map(|(room, floor)| {
                    tr(
                        texts,
                        "ai.near",
                        &[("room", room.clone()), ("floor", floor.clone())],
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    if wanted > placed {
        whereabouts.push(tr(
            texts,
            "ai.toPlace",
            &[("n", (wanted - placed).to_string())],
        ));
    }
    if !whereabouts.is_empty() {
        let _ = write!(line, " — {}", whereabouts.join(", "));
    }
    line
}

/// For each point placed on the plan, the names of the rooms nearest to its symbols, with their level, without
/// repeats. A room is only a name put on the plan, with no outline: "near" is all the plan can tell.
type RoomsOfPoints = BTreeMap<Id, Vec<(String, String)>>;

/// "Contact de terre" read inside a sentence: "sans contact de terre".
fn lower_first(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map(|f| f.to_lowercase().chain(c).collect())
        .unwrap_or_default()
}

/// The name of a level as the screen shows it: an unnamed level takes the default name.
fn floor_name(texts: &Texts, floor: &Floor) -> String {
    if floor.name.is_empty() {
        tr(texts, "floor.default", &[])
    } else {
        floor.name.clone()
    }
}

fn rooms_of_points(doc: &Document, texts: &Texts) -> RoomsOfPoints {
    let mut out = RoomsOfPoints::new();
    for floor in &doc.floors {
        for pl in &floor.placements {
            let Placed::Point { point } = pl.what else {
                continue;
            };
            let nearest = floor.rooms.iter().min_by_key(|r| {
                let dx = i64::from(r.x - pl.x);
                let dy = i64::from(r.y - pl.y);
                dx * dx + dy * dy
            });
            if let Some(room) = nearest {
                let entry = (room.name.clone(), floor_name(texts, floor));
                let names = out.entry(point).or_default();
                if !names.contains(&entry) {
                    names.push(entry);
                }
            }
        }
    }
    out
}

fn position_plan(o: &mut String, doc: &Document, labels: &Labels, texts: &Texts) {
    let _ = writeln!(o, "## {}\n", tr(texts, "ai.plan", &[]));
    let _ = writeln!(o, "{}\n", tr(texts, "ai.planNote", &[]));
    for floor in &doc.floors {
        let rooms: Vec<&str> = floor.rooms.iter().map(|r| r.name.as_str()).collect();
        let rooms = if rooms.is_empty() {
            tr(texts, "ai.noRooms", &[])
        } else {
            rooms.join(", ")
        };
        let _ = writeln!(
            o,
            "- {}",
            tr(
                texts,
                "ai.floor",
                &[
                    ("name", floor_name(texts, floor)),
                    ("walls", floor.walls.len().to_string()),
                    ("rooms", rooms),
                ]
            )
        );
    }
    let to_place: Vec<String> = doc
        .circuits
        .iter()
        .flat_map(|c| c.items())
        .filter(|p| {
            let what = Placed::Point { point: p.id };
            plan::wanted(doc, what) > plan::placed(doc, what)
        })
        .map(
            |p| match labels.points.get(&p.id).filter(|l| !l.is_empty()) {
                Some(l) => format!("{l} [#{}]", p.id),
                None => format!(
                    "{} [#{}]",
                    tr(texts, &format!("kind.{}", p.kind), &[]),
                    p.id
                ),
            },
        )
        .collect();
    let _ = writeln!(
        o,
        "- {} : {}\n",
        tr(texts, "ai.stillToPlace", &[]),
        if to_place.is_empty() {
            tr(texts, "ai.none", &[])
        } else {
            to_place.join(", ")
        }
    );
}

/// A finding in words, as the screen writes it, with its article when it has one.
fn finding_sentence(f: &rules::Finding, labels: &Labels, texts: &Texts) -> String {
    let letter = f
        .circuit
        .and_then(|c| labels.circuits.get(&c).cloned())
        .unwrap_or_default();
    // Like the screen: a resistance of the earth is kept in tenths of an ohm.
    let value = if f.code.starts_with("earth_above_") {
        tenths(f.value)
    } else {
        f.value.to_string()
    };
    tr(
        texts,
        &format!("finding.{}", f.code),
        &[
            ("letter", letter),
            ("value", value),
            ("limit", f.limit.to_string()),
        ],
    )
}

fn findings(o: &mut String, doc: &Document, labels: &Labels, texts: &Texts) {
    let _ = writeln!(o, "## {}\n", tr(texts, "ai.findings", &[]));
    let all = rules::check(doc);
    if all.is_empty() {
        let _ = writeln!(o, "- {}\n", tr(texts, "findings.none", &[]));
        return;
    }
    for f in all {
        let sentence = finding_sentence(&f, labels, texts);
        let severity = tr(
            texts,
            match f.severity {
                Severity::Error => "ai.error",
                Severity::Warning => "ai.warning",
            },
            &[],
        );
        let mut line = format!("- [{severity}] {sentence}");
        if let Some(c) = f.circuit {
            let _ = write!(line, " [#{c}]");
        }
        if let Some(d) = f.differential {
            let _ = write!(line, " [#{d}]");
        }
        if !f.reference.is_empty() {
            let _ = write!(
                line,
                " — {}",
                tr(
                    texts,
                    "findings.reference",
                    &[("ref", f.reference.to_string())]
                )
            );
        }
        let _ = writeln!(o, "{line}");
    }
    let _ = writeln!(o);
}

fn list<T: ToString>(items: impl IntoIterator<Item = T>) -> String {
    items
        .into_iter()
        .map(|i| i.to_string())
        .collect::<Vec<_>>()
        .join(", ")
}

fn values(o: &mut String, texts: &Texts) {
    let _ = writeln!(o, "## {}\n", tr(texts, "ai.values", &[]));
    let kinds = catalog::KINDS
        .iter()
        .map(|k| format!("{} ({})", k.key, tr(texts, &format!("kind.{}", k.key), &[])));
    let _ = writeln!(o, "- kind : {}", list(kinds));
    let devices = catalog::DEVICES.iter().map(|d| {
        format!(
            "{} ({})",
            d.key,
            tr(texts, &format!("kind.device_{}", d.key), &[])
        )
    });
    let _ = writeln!(o, "- device : {}", list(devices));
    let layings = catalog::LAYINGS.iter().map(|l| {
        format!(
            "{} ({})",
            l.key,
            tr(texts, &format!("laying.{}", l.key), &[])
        )
    });
    let _ = writeln!(o, "- laying : {}", list(layings));
    let _ = writeln!(o, "- cable : {}", list(catalog::CABLES));
    let _ = writeln!(o, "- amps : {}", list(BREAKERS_A));
    let _ = writeln!(o, "- curve : B, C, D");
    let _ = writeln!(o, "- breaking_ka_x10 : {}", list(BREAKING_KA_X10));
    let _ = writeln!(o, "- section_x10 : {}", list(SECTIONS_X10));
    let _ = writeln!(o, "- sensitivity_ma : {}", list(SENSITIVITIES_MA));
    let _ = writeln!(o, "- kind (differential) : A, B, F");
    let _ = writeln!(o, "- rating_a : {}", list(DIFF_RATINGS_A));
    let _ = writeln!(o, "- option : {}", list(SOCKET_OPTIONS));
    let _ = writeln!(o, "- per_box : 1, 2, 3, 4");
    let _ = writeln!(o, "- intermediates : 0, 1, 2, 3, 4");
    let _ = writeln!(o, "- buttons : 1 … 10");
    let _ = writeln!(o, "- at : 0 = {}\n", tr(texts, "ai.first", &[]));
}

fn answer(o: &mut String, texts: &Texts, ask: &Ask) {
    let _ = writeln!(o, "## {}\n", tr(texts, "ai.answer", &[]));
    let goal = GOALS.iter().find(|g| **g == ask.goal).unwrap_or(&GOALS[0]);
    let _ = writeln!(o, "{}\n", tr(texts, &format!("ai.goalText.{goal}"), &[]));
    let question = clean_question(&ask.question);
    if !question.is_empty() {
        let _ = writeln!(o, "{}\n", tr(texts, "ai.question", &[]));
        for line in question.lines() {
            let _ = writeln!(o, "> {line}");
        }
        let _ = writeln!(o);
    }
    let _ = writeln!(o, "{}\n", tr(texts, "ai.instructions", &[]));
    let _ = writeln!(o, "```unifil");
    let _ = writeln!(o, "{{\"unifil\": {ANSWER_FORMAT}, \"changes\": [");
    let _ = writeln!(
        o,
        "  {{\"why\": \"…\", \"before\": {{\"amps\": 16}}, \"command\": {{\"type\": \"set_breaker\", \"circuit\": 12, \"amps\": 20}}}},"
    );
    let _ = writeln!(
        o,
        "  {{\"why\": \"…\", \"ref\": \"n1\", \"command\": {{\"type\": \"add_circuit\", \"differential\": 76}}}},"
    );
    let _ = writeln!(
        o,
        "  {{\"why\": \"…\", \"command\": {{\"type\": \"add_branch\", \"circuit\": \"n1\", \"kind\": \"socket\"}}}}"
    );
    let _ = writeln!(o, "]}}");
    let _ = writeln!(o, "```\n");
    let _ = writeln!(o, "{}\n", tr(texts, "ai.commands", &[]));
    for (name, fields) in ALLOWED {
        let _ = writeln!(o, "- {name} : {fields}");
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The answer pasted back: read, checked change by change, applied as one step.

/// Longest answer read, and most changes in it: far above a real answer, so that a pasted text cannot make the
/// application slow.
pub const MAX_ANSWER_BYTES: usize = 512 * 1024;
pub const MAX_CHANGES: usize = 200;
/// Longest explanation of a change kept, in characters.
const MAX_WHY: usize = 300;
/// Longest name an answer gives to an element it creates ("n1").
const MAX_REF: usize = 20;

/// What became of one change of the answer.
#[cfg_attr(test, derive(ts_rs::TS))]
#[cfg_attr(test, ts(rename = "AiStatus"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    /// Can be applied (reading only).
    Ready,
    /// Applied.
    Applied,
    /// Not ticked by the user.
    Skipped,
    /// The element it names no longer exists, or never did.
    Gone,
    /// Its value before the change is no longer the one the AI read: the user changed it since.
    Changed,
    /// Not a command an AI may propose (`ALLOWED`).
    NotAllowed,
    /// The command could not be read (missing field, value of the wrong kind).
    Unreadable,
    /// It names an element created by another change that was not applied.
    MissingRef,
    /// The core refused it: `error` says why.
    Refused,
    /// It would change nothing.
    NoEffect,
}

/// One change of the answer, as the review list shows it.
#[cfg_attr(test, derive(ts_rs::TS))]
#[cfg_attr(test, ts(rename = "AiProposal"))]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Proposal {
    /// Its place in the answer, from 0: what `ApplyAi::accepted` lists.
    pub index: u32,
    /// The AI's explanation, plain text, one line: shown as text, never as HTML.
    pub why: String,
    /// The command's type as written ("set_breaker"); empty when there is none.
    pub kind: String,
    /// The change in words, from the interface's translations ("Circuit C : disjoncteur 16 A → 20 A").
    pub summary: String,
    pub status: Status,
    /// Only with `Status::Refused`.
    pub error: Option<CoreError>,
    /// The element it acts on, or the one it creates, to select it on the diagram; `None` when it is gone.
    pub target: Option<Target>,
    /// The circuit it touches ("Circuit B « Four »"), or the differential or board when it touches no circuit, to
    /// group the changes on screen; empty when it touches nothing known.
    pub group: String,
    /// What it does to the verification, once the changes before it are made: problems it brings and problems it
    /// solves. Empty when it is not applied or changes nothing there.
    pub effects: Vec<Effect>,
}

/// A problem of the verification that a change brings (`added`) or solves.
#[cfg_attr(test, derive(ts_rs::TS))]
#[cfg_attr(test, ts(rename = "AiEffect"))]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Effect {
    pub added: bool,
    pub severity: Severity,
    /// The rule's article has been read in the official text (`Finding::verified`).
    pub verified: bool,
    /// The finding in words, from the interface's translations.
    pub sentence: String,
    /// Its article ("5.2.1.2"); empty for a rule of consistency.
    pub reference: String,
}

/// Reads `text` and goes through its changes in order on a copy of `doc`. `accepted`: `None` to see what each change
/// would do (nothing is kept), or the indexes the user ticked, which are applied. A change that cannot be applied is
/// reported and the others go on. Fails only when the text holds no readable answer.
pub fn run(
    doc: &Document,
    text: &str,
    accepted: Option<&BTreeSet<u32>>,
    texts: &Texts,
) -> Result<(Document, Vec<Proposal>), CoreError> {
    let changes = read(text)?;
    let mut work = doc.clone();
    let mut refs: BTreeMap<String, Id> = BTreeMap::new();
    let mut out = Vec::with_capacity(changes.len());
    // The verification as it stands before each change.
    let mut found = rules::check(&work);
    for (i, raw) in changes.iter().enumerate() {
        let index = i as u32;
        let why = raw
            .get("why")
            .and_then(Value::as_str)
            .map(clean_line)
            .unwrap_or_default();
        let command = raw.get("command").filter(|c| c.is_object());
        let kind: String = command
            .and_then(|c| c.get("type"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .chars()
            .take(40)
            .collect();
        let name = raw
            .get("ref")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|r| !r.is_empty() && r.chars().count() <= MAX_REF)
            .map(str::to_string);
        let mut p = Proposal {
            index,
            why,
            kind: kind.clone(),
            summary: String::new(),
            status: Status::Ready,
            error: None,
            target: None,
            group: String::new(),
            effects: Vec::new(),
        };
        let Some(command) = command else {
            p.status = Status::Unreadable;
            out.push(p);
            continue;
        };
        if !ALLOWED.iter().any(|(k, _)| *k == kind) {
            p.status = Status::NotAllowed;
            out.push(p);
            continue;
        }
        let mut value = command.clone();
        if !resolve(&mut value, &refs) {
            p.status = Status::MissingRef;
            out.push(p);
            continue;
        }
        let Ok(cmd) = serde_json::from_value::<Command>(value.clone()) else {
            p.status = Status::Unreadable;
            out.push(p);
            continue;
        };
        let labels = labels::compute(&work);
        p.summary = describe(&work, &labels, &value, texts);
        p.target = target_of(&work, &value);
        p.group = group_of(&work, &labels, p.target, texts);
        if !targets_exist(&work, &value) {
            p.status = Status::Gone;
            out.push(p);
            continue;
        }
        if let Some(before) = raw.get("before").and_then(Value::as_object) {
            let moved = before.iter().any(|(key, expected)| {
                current(&work, &value, key).is_some_and(|now| !same(&now, expected))
            });
            if moved {
                p.status = Status::Changed;
                out.push(p);
                continue;
            }
        }
        if accepted.is_some_and(|a| !a.contains(&index)) {
            p.status = Status::Skipped;
            out.push(p);
            continue;
        }
        let first_new = work.next_id;
        let mut next = work.clone();
        match apply(&mut next, &cmd) {
            Err(e) => {
                p.status = Status::Refused;
                p.error = Some(e);
            }
            Ok(()) if next == work => p.status = Status::NoEffect,
            Ok(()) => {
                let new = created(&next, &kind, first_new);
                if let (Some(name), Some(id)) = (&name, new) {
                    refs.insert(name.clone(), id);
                }
                let next_labels = labels::compute(&next);
                if let Some(id) = new {
                    p.target = Some(Target {
                        t: created_sort(&kind),
                        id,
                    });
                    p.group = group_of(&next, &next_labels, p.target, texts);
                }
                let after = rules::check(&next);
                p.effects = effects(&found, &labels, &after, &next_labels, texts);
                found = after;
                work = next;
                if accepted.is_some() {
                    p.status = Status::Applied;
                }
            }
        }
        out.push(p);
    }
    Ok((work, out))
}

/// The changes of the answer: the block after "```unifil", else after "```json", else from the first "{" to the
/// last "}" of the text.
fn read(text: &str) -> Result<Vec<Value>, CoreError> {
    if text.len() > MAX_ANSWER_BYTES {
        return Err(CoreError::FileTooLarge);
    }
    let block = fenced(text, "```unifil")
        .or_else(|| fenced(text, "```json"))
        .or_else(|| {
            let start = text.find('{')?;
            let end = text.rfind('}')?;
            (start < end).then(|| &text[start..=end])
        })
        .ok_or(CoreError::AiAnswerUnreadable)?;
    let answer: Value =
        serde_json::from_str(block.trim()).map_err(|_| CoreError::AiAnswerUnreadable)?;
    match answer.get("unifil").map(Value::as_u64) {
        None => {}
        Some(Some(v)) if v <= u64::from(ANSWER_FORMAT) => {}
        Some(Some(_)) => return Err(CoreError::AiAnswerTooNew),
        Some(None) => return Err(CoreError::AiAnswerUnreadable),
    }
    let changes = answer
        .get("changes")
        .and_then(Value::as_array)
        .ok_or(CoreError::AiAnswerUnreadable)?;
    if changes.len() > MAX_CHANGES {
        return Err(CoreError::AiAnswerUnreadable);
    }
    Ok(changes.clone())
}

/// What follows `open` up to the next "```".
fn fenced<'a>(text: &'a str, open: &str) -> Option<&'a str> {
    let start = text.find(open)? + open.len();
    let rest = &text[start..];
    Some(rest.find("```").map_or(rest, |end| &rest[..end]))
}

/// One line of plain text: no control character, trimmed, bounded.
/// The user's question: line breaks kept, other control characters dropped, at most `MAX_QUESTION` characters.
fn clean_question(s: &str) -> String {
    s.chars()
        .filter(|c| *c == '\n' || !c.is_control())
        .take(MAX_QUESTION)
        .collect::<String>()
        .trim()
        .to_string()
}

fn clean_line(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .take(MAX_WHY)
        .collect::<String>()
        .trim()
        .to_string()
}

/// Fields of a command that name an element.
const ID_FIELDS: [&str; 7] = [
    "differential",
    "circuit",
    "branch",
    "point",
    "holder",
    "parent",
    "board",
];

/// Replaces the name of an element created earlier in the answer ("n1") by its identifier. False when a name is
/// unknown: the change that created it was not applied.
fn resolve(command: &mut Value, refs: &BTreeMap<String, Id>) -> bool {
    let Some(fields) = command.as_object_mut() else {
        return false;
    };
    for field in ID_FIELDS {
        if let Some(v) = fields.get_mut(field) {
            if let Some(name) = v.as_str() {
                match refs.get(name.trim()) {
                    Some(id) => *v = Value::from(*id),
                    None => return false,
                }
            }
        }
    }
    true
}

/// Every element the command names exists in `doc`.
fn targets_exist(doc: &Document, command: &Value) -> bool {
    ID_FIELDS.iter().all(|field| {
        let Some(v) = command.get(*field) else {
            return true;
        };
        if v.is_null() {
            return true;
        }
        let Some(id) = v.as_u64().and_then(|n| Id::try_from(n).ok()) else {
            return false;
        };
        match *field {
            "differential" | "holder" => doc.holder(id).is_some(),
            "parent" => doc.differential(id).is_some(),
            "circuit" => doc.circuit(id).is_some(),
            "branch" => doc.branch(id).is_some(),
            "point" => doc.point(id).is_some(),
            _ => doc.board(id).is_some(),
        }
    })
}

/// The element a creating command just made: the first of its sort numbered from `from`.
fn created(doc: &Document, kind: &str, from: Id) -> Option<Id> {
    match kind {
        "add_differential" => doc
            .differentials
            .iter()
            .map(|d| d.id)
            .find(|id| *id >= from),
        "add_circuit" => doc.circuits.iter().map(|c| c.id).find(|id| *id >= from),
        "add_branch" => doc
            .circuits
            .iter()
            .flat_map(|c| c.branches.iter())
            .map(|b| b.id)
            .find(|id| *id >= from),
        "add_item" | "insert_item" => doc
            .circuits
            .iter()
            .flat_map(|c| c.items())
            .map(|p| p.id)
            .find(|id| *id >= from),
        _ => None,
    }
}

/// The sort of element a creating command makes (`created`).
fn created_sort(kind: &str) -> &'static str {
    match kind {
        "add_differential" => "differential",
        "add_circuit" => "circuit",
        "add_branch" => "branch",
        _ => "point",
    }
}

/// The circuit of an element in words, or its differential or board when it is one; empty for nothing known.
fn group_of(doc: &Document, labels: &Labels, target: Option<Target>, texts: &Texts) -> String {
    let Some(target) = target else {
        return String::new();
    };
    let circuit = match target.t {
        "circuit" => Some(target.id),
        "branch" => doc.circuit_of_branch(target.id).map(|c| c.id),
        "point" => doc
            .branch_of(target.id)
            .and_then(|b| doc.circuit_of_branch(b.id))
            .map(|c| c.id),
        _ => return holder_text(doc, target.id, texts),
    };
    circuit
        .map(|c| circuit_text(doc, labels, c, texts))
        .unwrap_or_default()
}

/// The element the command acts on, the most precise first, when it exists.
fn target_of(doc: &Document, command: &Value) -> Option<Target> {
    if let Some(id) = id_of(command, "point").filter(|id| doc.point(*id).is_some()) {
        return Some(Target { t: "point", id });
    }
    if let Some(id) = id_of(command, "branch").filter(|id| doc.branch(*id).is_some()) {
        return Some(Target { t: "branch", id });
    }
    if let Some(id) = id_of(command, "circuit").filter(|id| doc.circuit(*id).is_some()) {
        return Some(Target { t: "circuit", id });
    }
    ["differential", "parent"].iter().find_map(|field| {
        let id = id_of(command, field)?;
        match doc.holder(id)? {
            Upstream::Differential(_) => Some(Target {
                t: "differential",
                id,
            }),
            Upstream::Board(_) => Some(Target { t: "board", id }),
        }
    })
}

/// Problems of the verification that are in `after` and not in `before` (brought), then the reverse (solved). A
/// problem is the same while its rule and its circuit or differential are: nine sockets becoming ten is no new one.
fn effects(
    before: &[rules::Finding],
    before_labels: &Labels,
    after: &[rules::Finding],
    after_labels: &Labels,
    texts: &Texts,
) -> Vec<Effect> {
    let key = |f: &rules::Finding| (f.code, f.circuit, f.differential);
    let effect = |f: &rules::Finding, added: bool, labels: &Labels| Effect {
        added,
        severity: f.severity,
        verified: f.verified,
        sentence: finding_sentence(f, labels, texts),
        reference: f.reference.to_string(),
    };
    let brought = after
        .iter()
        .filter(|f| !before.iter().any(|b| key(b) == key(f)))
        .map(|f| effect(f, true, after_labels));
    let solved = before
        .iter()
        .filter(|f| !after.iter().any(|a| key(a) == key(f)))
        .map(|f| effect(f, false, before_labels));
    brought.chain(solved).collect()
}

fn id_of(command: &Value, field: &str) -> Option<Id> {
    command
        .get(field)?
        .as_u64()
        .and_then(|n| Id::try_from(n).ok())
}

/// The element a setting command changes, as the file writes it.
fn target_value(doc: &Document, command: &Value) -> Option<Value> {
    if let Some(id) = id_of(command, "point") {
        return serde_json::to_value(doc.point(id)?).ok();
    }
    if let Some(id) = id_of(command, "branch") {
        return serde_json::to_value(doc.branch(id)?).ok();
    }
    if let Some(id) = id_of(command, "circuit") {
        return serde_json::to_value(doc.circuit(id)?).ok();
    }
    if let Some(id) = id_of(command, "differential") {
        return serde_json::to_value(doc.differential(id)?).ok();
    }
    None
}

/// The value the field `key` of the command has now on its element; `None` when it cannot be told (a position).
fn current(doc: &Document, command: &Value, key: &str) -> Option<Value> {
    let kind = command.get("type")?.as_str()?;
    let field = match (kind, key) {
        (_, "amps") => "breaker_a".to_string(),
        ("set_in_conduit", "on") => "in_conduit".to_string(),
        ("set_three_phase", "on") => "three_phase".to_string(),
        ("set_socket_option", "on") => command.get("option")?.as_str()?.to_string(),
        (_, "holder") => "differential".to_string(),
        _ => key.to_string(),
    };
    let target = target_value(doc, command)?;
    match target.get(&field) {
        Some(v) => Some(v.clone()),
        // Fields left out of the file when empty or off.
        None if matches!(field.as_str(), "note" | "name") => Some(Value::from("")),
        None if field == "controlled" || field == "in_conduit" => Some(Value::from(false)),
        None => None,
    }
}

/// Equal as an AI may write them: 16 and "16", "C" and "c" for a curve are the same.
fn same(a: &Value, b: &Value) -> bool {
    let text = |v: &Value| match v {
        Value::String(s) => s.trim().to_string(),
        other => other.to_string(),
    };
    a == b || text(a).eq_ignore_ascii_case(&text(b))
}

/// A value of a command field, in words.
fn show_value(doc: &Document, labels: &Labels, field: &str, v: &Value, texts: &Texts) -> String {
    let n = v.as_u64().map(|n| n as u32);
    let s = v.as_str();
    match (field, n, s) {
        (_, _, _) if v.is_null() => tr(texts, "ai.none", &[]),
        ("amps" | "rating_a", Some(n), _) => format!("{n} A"),
        ("breaking_ka_x10", Some(n), _) => format!("{} kA", tenths(n)),
        ("section_x10", Some(n), _) => format!("{} mm²", tenths(n)),
        ("sensitivity_ma", Some(n), _) => format!("{n} mA"),
        ("laying", _, Some(k)) => tr(texts, &format!("laying.{k}"), &[]),
        ("kind", _, Some(k)) => tr(texts, &format!("kind.{k}"), &[]),
        ("device", _, Some(k)) => tr(texts, &format!("kind.device_{k}"), &[]),
        ("option", _, Some(k)) => lower_first(&tr(texts, &format!("socket.{k}"), &[])),
        ("name" | "note", _, Some(t)) => format!("« {} »", clean_line(t)),
        ("holder" | "differential", Some(id), _) => holder_text(doc, id, texts),
        ("circuit", Some(id), _) => circuit_text(doc, labels, id, texts),
        ("branch", Some(id), _) => branch_text(doc, labels, id, texts),
        _ => match v {
            Value::Bool(b) => yes_no(texts, *b),
            Value::String(t) => clean_line(t),
            other => other.to_string(),
        },
    }
}

fn circuit_text(doc: &Document, labels: &Labels, id: Id, texts: &Texts) -> String {
    let letter = labels.circuits.get(&id).cloned().unwrap_or_default();
    let mut s = tr(texts, "ai.circuit", &[("letter", letter)]);
    if let Some(c) = doc.circuit(id).filter(|c| !c.name.is_empty()) {
        let _ = write!(s, " « {} »", c.name);
    }
    s
}

fn branch_text(doc: &Document, labels: &Labels, id: Id, texts: &Texts) -> String {
    let letter = doc
        .circuit_of_branch(id)
        .and_then(|c| labels.circuits.get(&c.id).cloned())
        .unwrap_or_default();
    tr(texts, "ai.branchOf", &[("letter", letter)])
}

fn point_text(doc: &Document, labels: &Labels, id: Id, texts: &Texts) -> String {
    let Some(p) = doc.point(id) else {
        return format!("#{id}");
    };
    let name = tr(texts, &format!("kind.{}", p.kind), &[]);
    match labels.points.get(&id).filter(|l| !l.is_empty()) {
        Some(l) => format!("{l} {name}"),
        None => name,
    }
}

fn holder_text(doc: &Document, id: Id, texts: &Texts) -> String {
    match doc.holder(id) {
        Some(Upstream::Differential(d)) => {
            let mut s = tr(
                texts,
                "ai.differential",
                &[
                    ("ma", d.sensitivity_ma.to_string()),
                    ("type", format!("{:?}", d.kind)),
                    ("amps", d.rating_a.to_string()),
                ],
            );
            if !d.name.is_empty() {
                let _ = write!(s, " « {} »", d.name);
            }
            s
        }
        Some(Upstream::Board(b)) => board_name(doc, texts, b),
        None => format!("#{id}"),
    }
}

/// The change in words: `aiChange.<type>` with the element it acts on, its value now and the one proposed.
fn describe(doc: &Document, labels: &Labels, command: &Value, texts: &Texts) -> String {
    let kind = command.get("type").and_then(Value::as_str).unwrap_or("");
    let target = if let Some(id) = id_of(command, "point") {
        point_text(doc, labels, id, texts)
    } else if let Some(id) = id_of(command, "branch") {
        branch_text(doc, labels, id, texts)
    } else if let Some(id) = id_of(command, "circuit") {
        circuit_text(doc, labels, id, texts)
    } else if let Some(id) = id_of(command, "differential") {
        holder_text(doc, id, texts)
    } else if let Some(id) = id_of(command, "parent") {
        holder_text(doc, id, texts)
    } else {
        tr(texts, "board.main", &[])
    };
    // The field that carries the new value, and the place it goes to for a move.
    let field = match kind {
        "set_breaker" => "amps",
        "set_curve" => "curve",
        "set_breaking_capacity" => "breaking_ka_x10",
        "set_section" => "section_x10",
        "set_cable" => "cable",
        "set_laying" => "laying",
        "set_in_conduit" | "set_three_phase" | "set_socket_option" => "on",
        "rename_differential" | "rename_circuit" => "name",
        "set_quantity" => "quantity",
        "set_per_box" => "per_box",
        "set_switch_kind" | "add_branch" | "add_item" | "insert_item" => "kind",
        "set_intermediates" => "intermediates",
        "set_note" => "note",
        "set_device" => "device",
        "set_buttons" => "buttons",
        "move_circuit" => "holder",
        "move_branch" => "circuit",
        "move_item" => "branch",
        _ => "",
    };
    let to = if kind == "set_differential" {
        let get = |k: &str| command.get(k).map(|v| show_value(doc, labels, k, v, texts));
        format!(
            "{} type {}, {}",
            get("sensitivity_ma").unwrap_or_default(),
            command
                .get("kind")
                .and_then(Value::as_str)
                .unwrap_or_default(),
            get("rating_a").unwrap_or_default()
        )
    } else {
        command
            .get(field)
            .map(|v| show_value(doc, labels, field, v, texts))
            .unwrap_or_default()
    };
    let from = if kind.starts_with("set_") || kind.starts_with("rename_") {
        current(doc, command, field)
            .map(|v| show_value(doc, labels, field, &v, texts))
            .unwrap_or_default()
    } else {
        String::new()
    };
    let option = command
        .get("option")
        .map(|v| show_value(doc, labels, "option", v, texts))
        .unwrap_or_default();
    tr(
        texts,
        &format!("aiChange.{kind}"),
        &[
            ("target", target),
            ("from", from),
            ("to", to),
            ("option", option),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{Engine, Request};

    fn demo() -> Document {
        crate::file::read(include_str!("../../../ui/src/lib/demo/demo.unifil")).unwrap()
    }

    #[test]
    fn the_export_carries_no_title_block_data() {
        let mut doc = demo();
        doc.meta.client = "Client Secret".into();
        doc.meta.street = "Rue Cachée".into();
        doc.meta.house = "77".into();
        doc.meta.postcode = "9999".into();
        doc.meta.city = "Villesecrète".into();
        doc.meta.responsible = "Responsable Secret".into();
        doc.meta.vat = "BE0123456789".into();
        doc.meta.organism = "Organisme Secret".into();
        doc.meta.number = "DOSSIER-SECRET".into();
        doc.meta.client_street = "Avenue Privée".into();
        doc.meta.responsible_street = "Boulevard Privé".into();
        let text = export(&doc, &Texts::new());
        for secret in [
            "Client Secret",
            "Rue Cachée",
            "9999",
            "Villesecrète",
            "Responsable Secret",
            "BE0123456789",
            "Organisme Secret",
            "DOSSIER-SECRET",
            "Avenue Privée",
            "Boulevard Privé",
            "Famille Démo",
            &doc.meta.date,
        ] {
            assert!(!text.contains(secret), "{secret} leaked into the export");
        }
    }

    #[test]
    fn every_circuit_and_point_appears_with_its_label_and_identifier() {
        let doc = demo();
        let labels = labels::compute(&doc);
        let mut texts = Texts::new();
        texts.insert("ai.circuit".into(), "Circuit {letter}".into());
        let text = export(&doc, &texts);
        for c in &doc.circuits {
            let letter = &labels.circuits[&c.id];
            assert!(
                text.contains(&format!("Circuit {letter}")),
                "circuit {letter}"
            );
            assert!(text.contains(&format!("[#{}]", c.id)), "circuit {}", c.id);
            for p in c.items() {
                assert!(text.contains(&format!("[#{}]", p.id)), "point {}", p.id);
            }
        }
        for d in &doc.differentials {
            assert!(text.contains(&format!("[#{}]", d.id)));
        }
    }

    #[test]
    fn translations_fill_the_text_and_findings_cite_their_article() {
        let mut doc = demo();
        // Nine sockets on one circuit break a verified rule.
        let c = doc
            .circuits
            .iter()
            .position(|c| c.items().any(|p| p.kind == "socket"))
            .unwrap();
        let socket = doc.circuits[c]
            .items()
            .find(|p| p.kind == "socket")
            .unwrap()
            .clone();
        doc.circuits[c].branches[0].items.iter_mut().for_each(|p| {
            if p.id == socket.id {
                p.quantity = 9;
            }
        });
        let findings = rules::check(&doc);
        assert!(!findings.is_empty());
        let mut texts = Texts::new();
        texts.insert("ai.circuit".into(), "Circuit {letter}".into());
        texts.insert("findings.reference".into(), "RGIE, Livre 1, {ref}".into());
        let text = export(&doc, &texts);
        let letter = &labels::compute(&doc).circuits[&doc.circuits[c].id];
        assert!(text.contains(&format!("Circuit {letter}")));
        for f in findings.iter().filter(|f| !f.reference.is_empty()) {
            assert!(text.contains(&format!("RGIE, Livre 1, {}", f.reference)));
        }
    }

    #[test]
    fn every_allowed_command_is_a_command_of_the_core() {
        let src = include_str!("command.rs");
        for (name, _) in ALLOWED {
            let camel: String = name
                .split('_')
                .map(|w| {
                    let mut c = w.chars();
                    c.next()
                        .unwrap()
                        .to_uppercase()
                        .chain(c)
                        .collect::<String>()
                })
                .collect();
            assert!(
                src.contains(&format!("    {camel} {{")),
                "{name} is no command"
            );
        }
    }

    #[test]
    fn the_request_answers_the_text_and_changes_nothing() {
        let mut e = Engine::new();
        e.handle(Request::Open {
            file: include_str!("../../../ui/src/lib/demo/demo.unifil").into(),
        })
        .unwrap();
        let before = e.document().clone();
        let ask = || Request::ForAi {
            goal: String::new(),
            question: String::new(),
        };
        let first = e.handle(ask()).unwrap().unwrap();
        let second = e.handle(ask()).unwrap().unwrap();
        assert_eq!(first, second);
        assert_eq!(e.document(), &before);
        assert!(first.contains("```unifil"));
    }

    fn opened() -> Engine {
        let mut e = Engine::new();
        e.handle(Request::Open {
            file: include_str!("../../../ui/src/lib/demo/demo.unifil").into(),
        })
        .unwrap();
        e
    }

    /// The circuit "Four" of the demonstration: C20, 2.5 mm².
    const OVEN: Id = 10;

    fn answer(changes: &str) -> String {
        format!("Voici mes propositions.\n\n```unifil\n{{\"unifil\": 1, \"changes\": [{changes}]}}\n```\nBonne chance !")
    }

    fn read(e: &mut Engine, text: &str) -> Vec<Proposal> {
        e.handle(Request::ReadAi { text: text.into() }).unwrap();
        e.ai.take().unwrap()
    }

    fn apply_all(e: &mut Engine, text: &str, accepted: &[u32]) -> Vec<Proposal> {
        e.handle(Request::ApplyAi {
            text: text.into(),
            accepted: accepted.to_vec(),
        })
        .unwrap();
        e.ai.take().unwrap()
    }

    #[test]
    fn an_answer_is_read_without_changing_anything_then_applied_as_one_undoable_step() {
        let mut e = opened();
        let before = e.document().clone();
        let text = answer(
            r#"{"why": "Un four tient sur 16 A.", "before": {"amps": 20}, "command": {"type": "set_breaker", "circuit": 10, "amps": 16}},
               {"why": "Note.", "command": {"type": "rename_circuit", "circuit": 10, "name": "Four encastré"}}"#,
        );
        let mut texts = Texts::new();
        texts.insert(
            "aiChange.set_breaker".into(),
            "{target} : disjoncteur {from} → {to}".into(),
        );
        texts.insert("ai.circuit".into(), "Circuit {letter}".into());
        e.handle(Request::Texts { texts }).unwrap();
        let seen = read(&mut e, &text);
        assert_eq!(e.document(), &before);
        assert_eq!(seen.len(), 2);
        assert!(seen.iter().all(|p| p.status == Status::Ready));
        assert_eq!(
            seen[0].summary,
            "Circuit B « Four » : disjoncteur 20 A → 16 A"
        );
        assert_eq!(seen[0].why, "Un four tient sur 16 A.");

        let done = apply_all(&mut e, &text, &[0, 1]);
        assert!(done.iter().all(|p| p.status == Status::Applied));
        let oven = e.document().circuit(OVEN).unwrap();
        assert_eq!((oven.breaker_a, oven.name.as_str()), (16, "Four encastré"));
        e.handle(Request::Undo).unwrap();
        assert_eq!(
            e.document(),
            &before,
            "one undo takes back the whole answer"
        );
    }

    #[test]
    fn a_value_changed_since_or_an_element_gone_is_set_aside_and_the_rest_applies() {
        let mut e = opened();
        let text = answer(
            r#"{"why": "a", "before": {"amps": 25}, "command": {"type": "set_breaker", "circuit": 10, "amps": 16}},
               {"why": "b", "command": {"type": "set_breaker", "circuit": 999999, "amps": 16}},
               {"why": "c", "before": {"section_x10": 25}, "command": {"type": "set_section", "circuit": 10, "section_x10": 40}}"#,
        );
        let done = apply_all(&mut e, &text, &[0, 1, 2]);
        let status: Vec<Status> = done.iter().map(|p| p.status).collect();
        assert_eq!(status, [Status::Changed, Status::Gone, Status::Applied]);
        let oven = e.document().circuit(OVEN).unwrap();
        assert_eq!((oven.breaker_a, oven.section_x10), (20, 40));
    }

    #[test]
    fn only_the_listed_commands_pass_and_the_core_still_checks_values() {
        let mut e = opened();
        let before = e.document().clone();
        let text = answer(
            r#"{"why": "", "command": {"type": "set_meta", "field": "client", "value": "X"}},
               {"why": "", "command": {"type": "set_breaker", "circuit": 10, "amps": 17}},
               {"why": "", "command": {"type": "set_breaker", "circuit": 10}},
               {"why": "", "command": {"type": "set_breaker", "circuit": 10, "amps": 20}},
               {"why": "<script>x</script>\nligne"}"#,
        );
        let done = apply_all(&mut e, &text, &[0, 1, 2, 3, 4]);
        let status: Vec<Status> = done.iter().map(|p| p.status).collect();
        assert_eq!(
            status,
            [
                Status::NotAllowed,
                Status::Refused,
                Status::Unreadable,
                Status::NoEffect,
                Status::Unreadable
            ]
        );
        assert_eq!(done[1].error, Some(CoreError::InvalidValue));
        assert_eq!(done[4].why, "<script>x</script> ligne");
        assert_eq!(e.document(), &before);
        assert!(!e.view().can_undo, "nothing applied leaves no step");
    }

    #[test]
    fn a_created_element_is_named_by_its_ref_and_skipping_it_skips_what_needs_it() {
        let text = answer(
            r#"{"why": "", "ref": "n1", "command": {"type": "add_circuit", "differential": 76}},
               {"why": "", "ref": "n2", "command": {"type": "add_branch", "circuit": "n1", "kind": "socket"}},
               {"why": "", "command": {"type": "add_item", "branch": "n2", "kind": "socket"}}"#,
        );
        let mut e = opened();
        let count = e.document().circuits.len();
        let done = apply_all(&mut e, &text, &[0, 1, 2]);
        assert!(done.iter().all(|p| p.status == Status::Applied), "{done:?}");
        assert_eq!(e.document().circuits.len(), count + 1);
        let new = e.document().circuits.iter().max_by_key(|c| c.id).unwrap();
        assert_eq!(new.items().filter(|p| p.kind == "socket").count(), 2);
        // The new points are to place on the plan.
        assert!(new
            .items()
            .all(|p| plan::placed(e.document(), Placed::Point { point: p.id }) == 0));

        let mut e = opened();
        let done = apply_all(&mut e, &text, &[1, 2]);
        let status: Vec<Status> = done.iter().map(|p| p.status).collect();
        assert_eq!(
            status,
            [Status::Skipped, Status::MissingRef, Status::MissingRef]
        );
    }

    #[test]
    fn a_text_without_an_answer_or_from_a_newer_format_is_refused_whole() {
        let mut e = opened();
        for (text, error) in [
            ("Aucune proposition.", CoreError::AiAnswerUnreadable),
            (
                "```unifil\n{pas du json}\n```",
                CoreError::AiAnswerUnreadable,
            ),
            (
                "```unifil\n{\"unifil\": 2, \"changes\": []}\n```",
                CoreError::AiAnswerTooNew,
            ),
        ] {
            assert_eq!(e.handle(Request::ReadAi { text: text.into() }), Err(error));
        }
        // A bare JSON answer without the fence is still read.
        let bare = r#"{"changes": [{"why": "", "command": {"type": "set_breaker", "circuit": 10, "amps": 16}}]}"#;
        assert_eq!(read(&mut e, bare)[0].status, Status::Ready);
    }

    #[test]
    fn each_change_says_what_it_brings_to_the_verification_and_what_it_acts_on() {
        let mut e = opened();
        let text = answer(
            r#"{"why": "", "command": {"type": "set_breaker", "circuit": 10, "amps": 32}},
               {"why": "", "command": {"type": "set_breaker", "circuit": 10, "amps": 20}},
               {"why": "", "ref": "n1", "command": {"type": "add_circuit", "differential": 76}},
               {"why": "", "command": {"type": "set_breaker", "circuit": 10, "amps": 16}}"#,
        );
        let seen = read(&mut e, &text);
        let brought: Vec<&Effect> = seen[0].effects.iter().filter(|f| f.added).collect();
        assert!(
            !brought.is_empty(),
            "32 A on 2.5 mm² brings a problem: {:?}",
            seen[0]
        );
        assert!(seen[0].effects.iter().all(|f| f.added));
        assert!(brought
            .iter()
            .any(|f| f.severity == Severity::Error && !f.reference.is_empty()));
        // The next change, read after the first, solves what the first brought.
        assert_eq!(
            seen[1].effects.iter().filter(|f| !f.added).count(),
            brought.len()
        );
        assert_eq!(
            seen[0].target,
            Some(Target {
                t: "circuit",
                id: OVEN
            })
        );
        let new = seen[2].target.expect("the new circuit");
        assert_eq!(new.t, "circuit");
        assert!(
            e.document().circuit(new.id).is_none(),
            "reading changes nothing"
        );
        assert_eq!(
            seen[3].target,
            Some(Target {
                t: "circuit",
                id: OVEN
            })
        );
        assert!(seen[3].effects.is_empty());
    }

    #[test]
    fn the_goal_and_the_question_go_after_the_instructions_heading() {
        let mut texts = Texts::new();
        for g in GOALS {
            texts.insert(format!("ai.goalText.{g}"), format!("GOAL-{g}"));
        }
        texts.insert("ai.question".into(), "QUESTION".into());
        let mut e = Engine::new();
        e.handle(Request::Open {
            file: include_str!("../../../ui/src/lib/demo/demo.unifil").into(),
        })
        .unwrap();
        let doc = e.document().clone();
        let plain = export_for(&doc, &texts, &Ask::default());
        assert!(plain.contains("GOAL-review"));
        assert!(!plain.contains("QUESTION"));
        let unknown = Ask {
            goal: "<script>".into(),
            question: String::new(),
        };
        assert_eq!(export_for(&doc, &texts, &unknown), plain);
        let ask = Ask {
            goal: "control".into(),
            question: format!("Le four ?\u{7}\nEt la taque ?{}", "x".repeat(2000)),
        };
        let text = export_for(&doc, &texts, &ask);
        assert!(text.contains("GOAL-control") && !text.contains("GOAL-review"));
        assert!(text.contains("QUESTION\n\n> Le four ?\n> Et la taque ?x"));
        assert!(!text.contains('\u{7}'));
        assert!(!text.contains(&"x".repeat(MAX_QUESTION)));
        // Placed before the answer format, so the format stays the last thing the AI reads.
        assert!(text.find("QUESTION").unwrap() < text.find("```unifil").unwrap());
    }

    #[test]
    fn each_change_is_grouped_under_its_circuit() {
        let mut e = opened();
        let text = answer(
            r#"{"why": "", "command": {"type": "set_breaker", "circuit": 10, "amps": 16}},
               {"why": "", "ref": "b", "command": {"type": "add_branch", "circuit": 10, "kind": "socket"}},
               {"why": "", "command": {"type": "rename_differential", "differential": 76, "name": "Bas"}},
               {"why": "", "command": {"type": "explode"}}"#,
        );
        let seen = read(&mut e, &text);
        assert!(seen[0].group.contains("Four"), "{:?}", seen[0]);
        assert_eq!(seen[1].group, seen[0].group);
        assert!(!seen[2].group.is_empty() && seen[2].group != seen[0].group);
        assert_eq!(seen[3].group, "");
        assert_eq!(seen[3].kind, "explode");
    }
}
