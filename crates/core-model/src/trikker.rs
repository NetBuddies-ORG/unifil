//! Export to the file format of Trikker (`.trik`), one way only (`docs/adr/0029-export-trikker.md`). The format is
//! not documented: what is written here follows one file made with Trikker 2.0.2.0 and the table of
//! `docs/08-export-trikker.md`. A value never seen in such a file is not invented: the element is written as the
//! nearest one known, with a note, and the report says so (`Note`).
//!
//! Trikker keeps the single-line diagram as a tree: each node is wired after its parent (a switch, then what it
//! switches; a socket, then the appliance plugged into it). The position plan is in millimetres, one page per level;
//! a symbol names its node by identifier. Identifiers are derived from those of Unifil, so that the same project
//! always gives the same file (the core has no randomness).

use std::collections::BTreeMap;

use serde::Serialize;

use crate::catalog;
use crate::dossier::Texts;
use crate::labels::{self, Labels};
use crate::layout;
use crate::model::*;
use crate::picture::Pictures;

/// The version of Trikker whose file this export follows.
pub const VERSION: &str = "2.0.2.0";

/// Something Unifil holds that the file says differently, or not at all: a key of the interface's texts
/// (`trikker.<code>`) and the labels or names it concerns, in order, without repeats.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Note {
    pub code: &'static str,
    pub items: Vec<String>,
}

/// The `.trik` content and what was approached. `date` comes from the shell, as an ISO date and time
/// ("2026-11-30T18:00:00+01:00"); `lang` is the language of the interface ("fr", "nl").
pub fn export(
    doc: &Document,
    pictures: &Pictures,
    texts: &Texts,
    date: &str,
    lang: &str,
) -> (String, Vec<Note>) {
    let labels = labels::compute(doc);
    let mut e = Ex {
        doc,
        texts,
        labels: &labels,
        x: Xml::default(),
        notes: Vec::new(),
        nodes: BTreeMap::new(),
    };
    e.write(pictures, date, lang);
    (e.x.out, e.notes)
}

// ---------------------------------------------------------------- identifiers

/// What a node stands for, so that two nodes made from the same Unifil element never share an identifier.
#[derive(Clone, Copy)]
#[repr(u16)]
enum Part {
    Start = 1,
    Rooms,
    StreetCable,
    Meter,
    SupplyCable,
    Differential,
    DiffBoard,
    Breaker,
    CircuitCable,
    BranchCable,
    EarthStrip,
    Earth,
    Point,
    SecondTwoWay,
    Intermediate,
    Button,
    Device,
    Note,
    SubBoard,
    Room,
    BoardOnPlan,
    Page,
}

fn guid(role: Part, id: Id, index: u32) -> String {
    // "unifil" in the last group: a fixed mark, the rest unique by role, element and index.
    format!(
        "{id:08x}-{:04x}-4{:03x}-8000-756e6966696c",
        role as u16,
        index & 0xfff
    )
}

// ---------------------------------------------------------------- XML

/// Writes indented XML as the file of Trikker does. An element is only written once something goes in it, or when it
/// closes: an element left empty is written `<Tag ... />`, and an empty `Children` is not written at all.
#[derive(Default)]
struct Xml {
    out: String,
    /// Indentation of the outermost element written by this writer.
    base: usize,
    /// The open elements: name, opening tag, whether it is written yet.
    stack: Vec<(String, String, bool)>,
}

fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\'' => o.push_str("&apos;"),
            '\n' => o.push_str("&#xA;"),
            c if c.is_control() => {}
            c => o.push(c),
        }
    }
    o
}

impl Xml {
    fn indent(&mut self, depth: usize) {
        for _ in 0..self.base + depth {
            self.out.push_str("  ");
        }
    }
    fn flush(&mut self) {
        for d in 0..self.stack.len() {
            if !self.stack[d].2 {
                let tag = self.stack[d].1.clone();
                self.indent(d);
                self.out.push_str(&tag);
                self.out.push('\n');
                self.stack[d].2 = true;
            }
        }
    }
    fn line(&mut self, s: &str) {
        self.flush();
        let d = self.stack.len();
        self.indent(d);
        self.out.push_str(s);
        self.out.push('\n');
    }
    fn tag(name: &str, attrs: &[(&str, String)], close: bool) -> String {
        let mut s = format!("<{name}");
        for (k, v) in attrs {
            s.push_str(&format!(" {k}=\"{}\"", esc(v)));
        }
        s.push_str(if close { " />" } else { ">" });
        s
    }
    fn open(&mut self, name: &str, attrs: &[(&str, String)]) {
        self.stack
            .push((name.to_string(), Self::tag(name, attrs, false), false));
    }
    fn close(&mut self, name: &str) {
        let (open, tag, written) = self.stack.pop().unwrap_or_default();
        debug_assert_eq!(open, name);
        let d = self.stack.len();
        if written {
            self.indent(d);
            self.out.push_str(&format!("</{name}>\n"));
        } else if name != "Children" {
            self.line(&format!("{} />", tag.trim_end_matches('>')));
        }
    }
    fn empty(&mut self, name: &str, attrs: &[(&str, String)]) {
        self.line(&Self::tag(name, attrs, true));
    }
    fn text(&mut self, name: &str, value: &str) {
        self.line(&format!("<{name}>{}</{name}>", esc(value)));
    }
}

/// A millimetre value as Trikker writes it: no needless decimals.
fn mm(v: f64) -> String {
    let r = (v * 1000.0).round() / 1000.0;
    if r.fract() == 0.0 {
        format!("{}", r as i64)
    } else {
        format!("{r}")
    }
}

/// A cross-section as written in the file: decimal comma ("2,5"), no trailing zero.
fn section(x10: u32) -> String {
    if x10.is_multiple_of(10) {
        (x10 / 10).to_string()
    } else {
        format!("{},{}", x10 / 10, x10 % 10)
    }
}

fn yes(b: bool) -> String {
    String::from(if b { "Ja" } else { "Nee" })
}

/// Outlets in one box, as the file writes them.
fn outlets(n: u8) -> Option<&'static str> {
    match n {
        2 => Some("Twee"),
        3 => Some("Drie"),
        4 => Some("Vier"),
        _ => None,
    }
}

// ---------------------------------------------------------------- the export

struct Ex<'a> {
    doc: &'a Document,
    texts: &'a Texts,
    labels: &'a Labels,
    x: Xml,
    notes: Vec<Note>,
    /// The nodes written for each symbol the plan may show, in order: the k-th symbol of a point goes to its k-th node.
    nodes: BTreeMap<String, Vec<String>>,
}

fn placed_key(p: &Placed) -> String {
    match p {
        Placed::Board { board } => format!("b{board}"),
        Placed::Point { point } => format!("p{point}"),
        Placed::Intermediate { point } => format!("i{point}"),
        Placed::Button { branch } => format!("u{branch}"),
    }
}

impl Ex<'_> {
    fn note(&mut self, code: &'static str, item: String) {
        match self.notes.iter_mut().find(|n| n.code == code) {
            Some(n) => {
                if !item.is_empty() && !n.items.contains(&item) {
                    n.items.push(item);
                }
            }
            None => self.notes.push(Note {
                code,
                items: if item.is_empty() { vec![] } else { vec![item] },
            }),
        }
    }

    fn t(&self, key: &str) -> String {
        self.texts
            .get(key)
            .cloned()
            .unwrap_or_else(|| key.to_string())
    }

    fn label(&self, id: Id) -> String {
        self.labels.points.get(&id).cloned().unwrap_or_default()
    }

    fn remember(&mut self, what: Placed, node: &str) {
        self.nodes
            .entry(placed_key(&what))
            .or_default()
            .push(node.to_string());
    }

    fn write(&mut self, pictures: &Pictures, date: &str, lang: &str) {
        self.x
            .out
            .push_str("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n");
        let date: String = date
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | ':' | '+' | '.' | 'T'))
            .take(40)
            .collect();
        let auto = format!(
            "V.{} {}",
            date.get(0..10).unwrap_or(""),
            date.get(11..19).unwrap_or("")
        );
        self.x.open(
            "Document",
            &[
                (
                    "xmlns:xsi",
                    "http://www.w3.org/2001/XMLSchema-instance".into(),
                ),
                ("xmlns:xsd", "http://www.w3.org/2001/XMLSchema".into()),
                ("Version", VERSION.into()),
                ("Datum", date.clone()),
                ("VersieAutomatisch", auto.trim().into()),
                (
                    "Taal",
                    if lang == "nl" {
                        "nl".into()
                    } else {
                        "fr".into()
                    },
                ),
            ],
        );
        self.header();
        // The tree first, then the plan that names its nodes; written in the order of the file.
        let tree = {
            let saved = std::mem::take(&mut self.x);
            self.x.base = 1;
            self.tree();
            std::mem::replace(&mut self.x, saved).out
        };
        self.plan(pictures);
        self.x.empty("EmbeddedFileContents", &[]);
        self.x.out.push_str(&tree);
        self.x.close("Document");
    }

    fn address(
        &mut self,
        tag: &str,
        street: &str,
        house: &str,
        postcode: &str,
        city: &str,
        country: &str,
    ) {
        self.x.open(tag, &[]);
        for (name, v) in [
            ("Straat", street),
            ("Huisnummer", house),
            ("Postcode", postcode),
            ("Gemeente", city),
        ] {
            if !v.trim().is_empty() {
                self.x.text(name, v.trim());
            }
        }
        self.x.text(
            "Land",
            if country.trim().is_empty() {
                "Belgique"
            } else {
                country.trim()
            },
        );
        self.x.close(tag);
    }

    fn header(&mut self) {
        let m = &self.doc.meta;
        let named = |n: &str| {
            if n.trim().is_empty() {
                vec![]
            } else {
                vec![("Naam", n.trim().to_string())]
            }
        };
        let mut a = named(&m.responsible);
        a.push(("Bijschrift", format!("{} ", self.t("trikker.drawnBy"))));
        self.x.open("Installateur", &a);
        self.address(
            "Adres",
            &m.responsible_street,
            &m.responsible_house,
            &m.responsible_postcode,
            &m.responsible_city,
            &m.responsible_country,
        );
        self.x.close("Installateur");
        self.x.open("Controleorganisme", &named(&m.organism));
        self.x.empty("Adres", &[]);
        self.x.close("Controleorganisme");
        let mut a = named(&m.client);
        a.push(("PlaatsInstallatie", self.t("trikker.installationAddress")));
        self.x.open("Klant", &a);
        self.address(
            "Adres",
            &m.client_street,
            &m.client_house,
            &m.client_postcode,
            &m.client_city,
            &m.client_country,
        );
        self.address(
            "Werfadres",
            &m.street,
            &m.house,
            &m.postcode,
            &m.city,
            &m.country,
        );
        self.x.close("Klant");
        self.x.empty("Gebruiker", &named(&m.responsible));
        let filled = [
            &m.responsible,
            &m.client,
            &m.organism,
            &m.street,
            &m.client_street,
            &m.responsible_street,
        ]
        .iter()
        .any(|v| !v.trim().is_empty());
        if filled {
            self.note("header", String::new());
        }
        // The file of the example holds no network: where Trikker keeps it is not known.
        self.note("network", self.doc.network.text().to_string());
    }

    // ------------------------------------------------------------ single-line diagram

    #[allow(clippy::too_many_arguments)]
    fn cable(
        &mut self,
        role: Part,
        id: Id,
        cable: &str,
        section_x10: u32,
        conductors: u8,
        protective: bool,
        laying: &str,
        in_conduit: bool,
        fire: Option<&str>,
        conduit: Option<&str>,
        place: &str,
    ) -> String {
        let node = guid(role, id, 0);
        let mut a = vec![("Id", node.clone()), ("GeleiderType", cable.to_string())];
        if let Some(f) = fire {
            a.push(("Brandklasse", f.to_string()));
        }
        a.push(("GeleiderDoorsnede", section(section_x10)));
        if in_conduit {
            a.push(("InBuis", yes(true)));
            match conduit {
                Some("icta") => a.push(("MateriaalKarakteristiek", "ICTA".into())),
                Some(_) => self.note("conduit", place.to_string()),
                None => {}
            }
        }
        a.push(("AantalGeleiders", conductors.to_string()));
        if !protective {
            a.push(("Beschermingsgeleider", yes(false)));
        }
        let plaatsing = match laying {
            "embedded" => Some("InWand"),
            "surface" => Some("OpWand"),
            "buried" => Some("Ondergronds"),
            _ => {
                self.note("laying", place.to_string());
                None
            }
        };
        if let Some(p) = plaatsing {
            a.push(("Plaatsing", p.to_string()));
        }
        self.x.open("Leiding", &a);
        self.x.open("Children", &[]);
        node
    }

    fn end(&mut self, tag: &str) {
        self.x.close("Children");
        self.x.close(tag);
    }

    fn tree(&mut self) {
        self.x.open("RootNodes", &[]);
        let doc = self.doc;
        self.x.open("StartNode", &[("Id", guid(Part::Start, 0, 0))]);
        self.x.open("Children", &[]);
        let s = &doc.supply;
        let poles = doc.network.poles();
        if let Some(st) = &s.street {
            self.cable(
                Part::StreetCable,
                0,
                &st.cable,
                st.section_x10,
                st.conductors.unwrap_or(poles),
                false,
                &st.laying,
                st.in_conduit,
                None,
                None,
                "arrivée",
            );
        }
        if s.meter_a.is_some() || s.meter_breaking_ka_x10.is_some() {
            self.note("meter_breaker", String::new());
        }
        if s.earth_ohm_x10.is_some() {
            self.note("earth_value", String::new());
        }
        self.x.open("Teller", &[("Id", guid(Part::Meter, 0, 0))]);
        self.x.open("Children", &[]);
        self.cable(
            Part::SupplyCable,
            0,
            &s.cable,
            s.section_x10,
            s.conductors.unwrap_or(poles),
            false,
            &s.laying,
            s.in_conduit,
            s.fire_class.as_deref(),
            None,
            "arrivée",
        );
        let main = doc.main_board();
        self.board_content(main, true);
        self.end("Leiding");
        self.end("Teller");
        if s.street.is_some() {
            self.end("Leiding");
        }
        self.x.close("Children");
        self.x.close("StartNode");
        self.rooms_start();
        self.x.close("RootNodes");
    }

    /// What hangs in a board: its head differentials and the circuits that sit right on it (a sub-board).
    fn board_content(&mut self, board: Id, main: bool) {
        let doc = self.doc;
        if main && doc.surge {
            self.note("surge", String::new());
        }
        let heads: Vec<&Differential> = doc
            .differentials
            .iter()
            .filter(|d| d.board == board && d.parent.is_none())
            .collect();
        let first_head = heads.first().map(|d| d.id);
        for d in heads {
            self.differential(d, main && Some(d.id) == first_head);
        }
        for c in doc.circuits.iter().filter(|c| c.differential == board) {
            self.circuit(c);
        }
    }

    fn differential(&mut self, d: &Differential, earth: bool) {
        let doc = self.doc;
        let mut a = vec![
            ("Id", guid(Part::Differential, d.id, 0)),
            ("StartSubkring", "Automatisch".into()),
            ("VerliesStroomsterkte", d.sensitivity_ma.to_string()),
        ];
        // Its name first, as Trikker writes it (seen 13 December 2026).
        if !d.name.is_empty() {
            a.insert(0, ("NaamKring", d.name.clone()));
        }
        a.push(("VerliesstroomschakelaarType", format!("Type {:?}", d.kind)));
        a.push(("NominaleStroomsterkte", d.rating_a.to_string()));
        self.x.open("AutomatischeSchakelaar", &a);
        self.x.open("Children", &[]);
        self.x
            .open("Verdeelbord", &[("Id", guid(Part::DiffBoard, d.id, 0))]);
        self.x.open("Children", &[]);
        for child in doc.differentials.iter().filter(|x| x.parent == Some(d.id)) {
            self.differential(child, false);
        }
        for c in doc.circuits.iter().filter(|c| c.differential == d.id) {
            self.circuit(c);
        }
        if earth {
            self.x
                .open("Aardingsstrip", &[("Id", guid(Part::EarthStrip, 0, 0))]);
            self.x.open("Children", &[]);
            self.x.empty("Aarding", &[("Id", guid(Part::Earth, 0, 0))]);
            self.end("Aardingsstrip");
        }
        self.end("Verdeelbord");
        self.x.close("Children");
        self.x.text("Width", "20");
        self.x.close("AutomatischeSchakelaar");
    }

    fn circuit(&mut self, c: &Circuit) {
        let doc = self.doc;
        let mut a = vec![("Id", guid(Part::Breaker, c.id, 0))];
        if !c.name.trim().is_empty() {
            a.push(("NaamKring", c.name.trim().to_string()));
        }
        a.push(("StartSubkring", "Automatisch".into()));
        if let Some(r) = c.rcd {
            a.push(("VerliesStroomsterkte", r.sensitivity_ma.to_string()));
            a.push(("VerliesstroomschakelaarType", format!("Type {:?}", r.kind)));
        }
        a.push(("Kortsluitstroom", (c.breaking_ka_x10 * 100).to_string()));
        a.push(("NominaleStroomsterkte", c.breaker_a.to_string()));
        a.push(("Uitschakelcurve", format!("{:?}", c.curve)));
        if c.three_phase {
            self.note(
                "three_phase",
                self.labels.circuits.get(&c.id).cloned().unwrap_or_default(),
            );
        }
        self.x.open("AutomatischeSchakelaar", &a);
        self.x.open("Children", &[]);
        let letter = self.labels.circuits.get(&c.id).cloned().unwrap_or_default();
        self.cable(
            Part::CircuitCable,
            c.id,
            &c.cable,
            c.section_x10,
            layout::conductors(doc, c),
            c.protective,
            &c.laying,
            c.in_conduit,
            c.fire_class.as_deref(),
            c.conduit.as_deref(),
            &letter,
        );
        if let Some(b) = doc.fed_board(c.id) {
            self.x
                .open("Verdeelbord", &[("Id", guid(Part::SubBoard, b.id, 0))]);
            self.x.open("Children", &[]);
            self.board_content(b.id, false);
            self.end("Verdeelbord");
        }
        for br in &c.branches {
            self.branch(c, br);
        }
        self.end("Leiding");
        self.x.close("Children");
        self.x.text("Width", "14");
        self.x.close("AutomatischeSchakelaar");
    }

    fn branch(&mut self, c: &Circuit, br: &Branch) {
        let doc = self.doc;
        if let Some(seg) = &br.segment {
            let letter = self.labels.circuits.get(&c.id).cloned().unwrap_or_default();
            self.cable(
                Part::BranchCable,
                br.id,
                &seg.cable,
                seg.section_x10,
                layout::conductors(doc, c),
                c.protective,
                &seg.laying,
                seg.in_conduit,
                c.fire_class.as_deref(),
                None,
                &letter,
            );
        }
        // The board device and its push-buttons come first: what it drives hangs under it.
        let mut opened: Vec<&'static str> = Vec::new();
        if let Some(dev) = br.device.as_deref() {
            if br.has_buttons() {
                for k in 0..br.buttons {
                    let node = guid(Part::Button, br.id, k as u32);
                    self.remember(Placed::Button { branch: br.id }, &node);
                    self.x.open("Drukknop", &[("Id", node)]);
                    self.x.open("Children", &[]);
                    opened.push("Drukknop");
                }
                if br.buttons > 1 {
                    self.note(
                        "buttons_chained",
                        self.labels
                            .branches
                            .get(&br.id)
                            .cloned()
                            .unwrap_or_default(),
                    );
                }
            }
            let mut a = vec![("Id", guid(Part::Device, br.id, 0))];
            // As Trikker names them; the teleswitch and the time switch seen 13 December 2026.
            let typ = match dev {
                "timer" => Some("Minuterie"),
                "teleswitch" => Some("Impulsschakelaar"),
                "time_switch" => Some("Tijdschakelaar"),
                _ => None,
            };
            match typ {
                Some(t) => a.push(("Type", t.into())),
                None => self.note("device", self.t(&format!("kind.device_{dev}"))),
            }
            self.x.open("Relais", &a);
            self.x.open("Children", &[]);
            if typ.is_none() {
                let text = self.t(&format!("kind.device_{dev}"));
                self.nota(Part::Note, br.id, 1, &text);
            }
            opened.push("Relais");
        }
        let roles = br.roles();
        let groups = br.groups();
        let mut i = 0;
        let n = br.items.len();
        while i < n {
            let p = &br.items[i];
            match roles[i] {
                Role::Control => {
                    // A run of controls, then what they switch: nested, the last control holding what it switches.
                    let g = groups
                        .iter()
                        .find(|g| g.controls.first() == Some(&p.id))
                        .cloned()
                        .unwrap_or_default();
                    let count = g.controls.len().max(1);
                    let mut tags = Vec::new();
                    for k in 0..count {
                        let cp = &br.items[i + k];
                        tags.extend(self.control(cp));
                    }
                    i += count;
                    let served = g.out1.len() + g.out2.len();
                    for _ in 0..served {
                        self.element(&br.items[i], &roles, br, i);
                        i += 1;
                    }
                    for t in tags.into_iter().rev() {
                        self.end(t);
                    }
                }
                Role::Plugged { .. } => {
                    // Written with its socket.
                    i += 1;
                }
                _ => {
                    self.element(p, &roles, br, i);
                    i += 1;
                }
            }
        }
        for t in opened.into_iter().rev() {
            self.end(t);
        }
        if br.segment.is_some() {
            self.end("Leiding");
        }
    }

    /// Opens the node(s) of a control and leaves them open (their children follow); answers the tags to close.
    fn control(&mut self, p: &Point) -> Vec<&'static str> {
        let label = self.label(p.id);
        let first = guid(Part::Point, p.id, 0);
        self.remember(Placed::Point { point: p.id }, &first);
        let mut out = Vec::new();
        match p.kind.as_str() {
            "control_two_way" => {
                // E7, E9 x n, E7: the chain as Trikker draws it.
                self.x
                    .open("Schakelaar", &[("Id", first), ("Type", "Wissel".into())]);
                self.x.open("Children", &[]);
                out.push("Schakelaar");
                for k in 0..p.intermediates {
                    let node = guid(Part::Intermediate, p.id, k as u32);
                    self.remember(Placed::Intermediate { point: p.id }, &node);
                    // The intermediate (E9) between the two two-way switches (seen 13 December 2026).
                    self.x
                        .open("Schakelaar", &[("Id", node), ("Type", "Kruis".into())]);
                    self.x.open("Children", &[]);
                    out.push("Schakelaar");
                }
                let second = guid(Part::SecondTwoWay, p.id, 0);
                self.remember(Placed::Point { point: p.id }, &second);
                self.x
                    .open("Schakelaar", &[("Id", second), ("Type", "Wissel".into())]);
                self.x.open("Children", &[]);
                out.push("Schakelaar");
            }
            "control_detector" | "control_detector_wide" | "control_detector_narrow" => {
                self.x.open("Bewegingsdetector", &[("Id", first)]);
                self.x.open("Children", &[]);
                out.push("Bewegingsdetector");
            }
            "control_bipolar" | "control_dimmer" | "control_dimmer_bipolar" | "control_pull" => {
                // As Trikker writes them (seen 13 December 2026): the poles, then the dimmer; the pull cord.
                let mut a = vec![("Id", first)];
                if matches!(
                    p.kind.as_str(),
                    "control_bipolar" | "control_dimmer_bipolar"
                ) {
                    a.push(("AantalPolen", "Dubbelpolig".into()));
                }
                if matches!(p.kind.as_str(), "control_dimmer" | "control_dimmer_bipolar") {
                    a.push(("Dimmer", yes(true)));
                }
                if p.kind == "control_pull" {
                    a.push(("Trekschakelaar", yes(true)));
                }
                self.x.open("Schakelaar", &a);
                self.x.open("Children", &[]);
                out.push("Schakelaar");
            }
            kind => {
                self.x.open("Schakelaar", &[("Id", first)]);
                self.x.open("Children", &[]);
                if kind != "control_switch" {
                    let text = self.t(&format!("kind.{kind}"));
                    self.nota(Part::Note, p.id, 1, &text);
                    self.note("control", label);
                }
                out.push("Schakelaar");
            }
        }
        if !p.note.is_empty() {
            self.nota(Part::Note, p.id, 0, &p.note.clone());
        }
        out
    }

    fn nota(&mut self, role: Part, id: Id, index: u32, text: &str) {
        let w = ((text.chars().count() as f32 * 1.35).ceil() as u32 + 1).max(7);
        self.x.empty(
            "Nota",
            &[
                ("Id", guid(role, id, index)),
                ("Width", w.to_string()),
                ("Height", "10".into()),
                ("Tekst", text.to_string()),
            ],
        );
    }

    /// A socket, a light or an appliance, with what hangs under it (its plugged appliance, what stands behind a
    /// transformer is written after it as its siblings: the file has no such link).
    fn element(&mut self, p: &Point, roles: &[crate::model::Role], br: &Branch, i: usize) {
        let label = self.label(p.id);
        let k = catalog::kind(&p.kind);
        let plugged = br
            .items
            .get(i + 1)
            .filter(|_| matches!(roles.get(i + 1), Some(crate::model::Role::Plugged { .. })));
        if k.is_some_and(|k| k.socket) {
            // One node per box: the plan places each box. A group on one base is one node, as far as Trikker's four
            // outlets go.
            let (boxes, per_box) = match p.plan_outlets() {
                n if p.grouped() && n <= 4 => (1, n),
                _ => (p.quantity, p.per_box),
            };
            for q in 0..boxes {
                let node = guid(Part::Point, p.id, q);
                self.remember(Placed::Point { point: p.id }, &node);
                let width = match per_box {
                    2 => 9,
                    3 => 12,
                    4 => 15,
                    _ => 6,
                };
                let mut a = vec![("Id", node), ("Width", width.to_string())];
                if let Some(w) = outlets(per_box) {
                    a.push(("Aantal", w.into()));
                }
                if p.waterproof {
                    a.push(("HalfWaterdicht", yes(true)));
                }
                if !p.child_safe || !p.earth || p.switched {
                    self.note("socket_options", label.clone());
                }
                self.x.open("Contactdoos", &a);
                self.x.open("Children", &[]);
                if q == 0 {
                    if !p.note.is_empty() {
                        self.nota(Part::Note, p.id, 0, &p.note.clone());
                    }
                    if let Some(a) = plugged {
                        self.appliance(a, &label);
                    }
                }
                self.end("Contactdoos");
            }
            return;
        }
        // A light keeps its number of lights on one node, as Trikker does (`Aantal`); its node comes back once per
        // lamp on the plan (seen 13 December 2026). An appliance has one node per item.
        let light = k.is_some_and(|k| k.light);
        let nodes = if light { 1 } else { p.quantity };
        if p.quantity > 1 && !light {
            self.note("quantity_split", label.clone());
        }
        if p.is_transformer() {
            self.note("transformer", label.clone());
        }
        for q in 0..nodes {
            let node = guid(Part::Point, p.id, q);
            for _ in 0..if light { p.quantity.max(1) } else { 1 } {
                self.remember(Placed::Point { point: p.id }, &node);
            }
            let (tag, mut a, extra): (&str, Vec<(&str, String)>, Option<String>) = if light {
                let mut a = vec![("Id", node)];
                let mut extra = None;
                // Waterproof right after the identifier, before the type (seen 13 December 2026).
                if p.waterproof {
                    a.push(("HalfWaterdicht", yes(true)));
                }
                match p.kind.as_str() {
                    "wall_light" => a.push(("Wandverlichting", yes(true))),
                    "spot" => a.push(("Type", "Spot".into())),
                    "beacon" => a.push(("Type", "Signalisatielamp".into())),
                    "led_strip" => a.push(("Type", "LEDStrip".into())),
                    "fluorescent" => a.push(("Type", "TL".into())),
                    "fluorescent_triple" => {
                        a.push(("Type", "TL".into()));
                        extra = Some(self.t("kind.fluorescent_triple"));
                    }
                    "light" => {}
                    other => extra = Some(self.t(&format!("kind.{other}"))),
                }
                if extra.is_some() {
                    self.note("kind", label.clone());
                }
                ("Lichtpunt", a, extra)
            } else if p.kind == "junction_box" {
                (
                    "Aftakkast",
                    vec![("Id", node), ("StartSubkring", "Automatisch".into())],
                    None,
                )
            } else {
                self.appliance_attrs(p, node, &label)
            };
            if light && p.quantity > 1 {
                a.push(("Aantal", p.quantity.to_string()));
            }
            self.x.open(tag, &a);
            self.x.open("Children", &[]);
            if q == 0 {
                if let Some(text) = extra {
                    self.nota(Part::Note, p.id, 1, &text);
                }
                if let Some(t) = p.transformer_text() {
                    self.nota(Part::Note, p.id, 2, &t);
                }
                if !p.note.is_empty() {
                    self.nota(Part::Note, p.id, 0, &p.note.clone());
                }
            }
            self.end(tag);
        }
    }

    /// The type of an appliance as the file names it, or none and its name in a note.
    /// The element and the type of an appliance as the file names them, or a `Toestel` with no type and its name in a
    /// note. The heater, the boiler, the motor and the transformer are elements of their own (seen 13 December 2026).
    fn appliance_attrs(
        &mut self,
        p: &Point,
        node: String,
        label: &str,
    ) -> (&'static str, Vec<(&'static str, String)>, Option<String>) {
        let own = match p.kind.as_str() {
            "heater" => Some("Verwarmingstoestel"),
            "boiler" => Some("Boiler"),
            "motor" => Some("Motor"),
            "transformer" => Some("Transformator"),
            _ => None,
        };
        if let Some(tag) = own {
            return (tag, vec![("Id", node)], None);
        }
        let typ = match p.kind.as_str() {
            "washing_machine" => Some("Wasmachine"),
            "dryer" => Some("Droogkast"),
            "dishwasher" => Some("Vaatwasmachine"),
            "oven" => Some("ElektrischeOven"),
            "cooker" => Some("Kookfornuis"),
            "fridge" => Some("Koelkast"),
            "microwave" => Some("Microgolfoven"),
            "freezer" => Some("Diepvriezer"),
            "fan" => Some("Ventilator"),
            _ => None,
        };
        let mut a = vec![("Id", node)];
        match typ {
            Some(t) => {
                a.push(("Type", t.into()));
                ("Toestel", a, None)
            }
            None => {
                self.note("kind", label.to_string());
                ("Toestel", a, Some(self.t(&format!("kind.{}", p.kind))))
            }
        }
    }

    fn appliance(&mut self, p: &Point, label: &str) {
        let node = guid(Part::Point, p.id, 0);
        self.remember(Placed::Point { point: p.id }, &node);
        let (tag, a, extra) = self.appliance_attrs(p, node, label);
        if extra.is_none() && p.note.is_empty() {
            self.x.empty(tag, &a);
            return;
        }
        self.x.open(tag, &a);
        self.x.open("Children", &[]);
        if let Some(text) = extra {
            self.nota(Part::Note, p.id, 1, &text);
        }
        if !p.note.is_empty() {
            self.nota(Part::Note, p.id, 0, &p.note.clone());
        }
        self.end(tag);
    }

    /// The second start node: the names of the rooms and the boards, placed on the plan.
    fn rooms_start(&mut self) {
        let doc = self.doc;
        self.x.open("StartNode", &[("Id", guid(Part::Rooms, 0, 0))]);
        self.x.open("Children", &[]);
        for f in &doc.floors {
            for r in &f.rooms {
                let w = ((r.name.chars().count() as f32 * 1.4).ceil() as u32 + 2).max(10);
                self.x.empty(
                    "Nota",
                    &[
                        ("Id", guid(Part::Room, r.id, 0)),
                        ("Width", w.to_string()),
                        ("Height", "10".into()),
                        ("Tekst", r.name.clone()),
                        ("TekstGrootte", "4".into()),
                    ],
                );
            }
            for p in f
                .placements
                .iter()
                .filter(|p| matches!(p.what, Placed::Board { .. }))
            {
                self.x.empty(
                    "VerdeelbordGrondplan",
                    &[("Id", guid(Part::BoardOnPlan, p.id, 0))],
                );
            }
        }
        self.x.close("Children");
        self.x.close("StartNode");
    }

    // ------------------------------------------------------------ position plan

    fn plan(&mut self, pictures: &Pictures) {
        let doc = self.doc;
        // One offset for every level, so that they stay aligned; a margin of 1 m on the page.
        let mut min = (i64::MAX, i64::MAX);
        let mut max = (i64::MIN, i64::MIN);
        let mut see = |x: i32, y: i32| {
            min = (min.0.min(x as i64), min.1.min(y as i64));
            max = (max.0.max(x as i64), max.1.max(y as i64));
        };
        for f in &doc.floors {
            f.walls.iter().for_each(|w| {
                see(w.x1, w.y1);
                see(w.x2, w.y2)
            });
            f.placements.iter().for_each(|p| see(p.x, p.y));
            f.rooms.iter().for_each(|r| see(r.x, r.y));
            f.stairs.iter().for_each(|s| see(s.x, s.y));
            f.furniture.iter().for_each(|m| see(m.x, m.y));
            f.images.iter().for_each(|i| see(i.x, i.y));
            f.zones.iter().for_each(|z| see(z.x, z.y));
        }
        if min.0 == i64::MAX {
            min = (0, 0);
            max = (0, 0);
        }
        let (ox, oy) = (min.0 as f64 - 100.0, min.1 as f64 - 100.0);
        let page_w = ((max.0 - min.0 + 200) * 10).max(22_000);
        let page_h = ((max.1 - min.1 + 200) * 10).max(15_000);
        let at = |x: f64, y: f64| [("X", mm((x - ox) * 10.0)), ("Y", mm((y - oy) * 10.0))];

        self.x.open("Grondplan", &[]);
        self.x.open("Pages", &[]);
        for f in &doc.floors {
            self.x
                .open("GrondplanPage", &[("Id", guid(Part::Page, f.id, 0))]);
            self.x.empty("Muren", &[]);
            self.x.open("GrondplanElementen", &[]);
            if let Some(b) = &f.background {
                if let Some(pic) = pictures.get(&b.picture) {
                    if pic.mime != "image/png" {
                        self.note("background_jpeg", f.name.clone());
                    }
                    let a = vec![
                        ("Breedte", mm(b.width_px as f64 * b.scale * 10.0)),
                        ("Hoek", mm(b.angle)),
                        ("Hoogte", mm(b.height_px as f64 * b.scale * 10.0)),
                        (
                            "FileName",
                            format!(
                                "{}.{}",
                                if f.name.is_empty() { "fond" } else { &f.name },
                                if pic.mime == "image/png" {
                                    "png"
                                } else {
                                    "jpg"
                                }
                            ),
                        ),
                        ("ImageAsBase64", pic.data.clone()),
                    ];
                    self.x.open("Figuur", &a);
                    self.x.empty("Center", &at(b.x, b.y));
                    self.x.close("Figuur");
                }
            }
            // Pictures laid on the plan (format 20): JPEG, as Trikker keeps them; a mirrored one says so after its
            // height (seen 13 December 2026).
            for (n, i) in f.images.iter().enumerate() {
                let Some(pic) = pictures.get(&i.picture) else {
                    continue;
                };
                // Every picture seen in a Trikker file was a PNG; Unifil prints JPEG only.
                if pic.mime != "image/png" {
                    self.note("image_jpeg", f.name.clone());
                }
                let mut a = vec![
                    ("Breedte", mm(i.width_cm as f64 * 10.0)),
                    ("Hoek", i.angle.to_string()),
                    ("Hoogte", mm(i.height_cm() as f64 * 10.0)),
                ];
                if i.mirror {
                    a.push(("Gespiegeld", yes(true)));
                }
                a.push((
                    "FileName",
                    format!(
                        "image-{}.{}",
                        n + 1,
                        if pic.mime == "image/png" {
                            "png"
                        } else {
                            "jpg"
                        }
                    ),
                ));
                a.push(("ImageAsBase64", pic.data.clone()));
                self.x.open("Figuur", &a);
                self.x.empty("Center", &at(i.x as f64, i.y as f64));
                self.x.close("Figuur");
            }
            // Coloured zones: half-transparent rectangles, their colour as Trikker writes one (ARGB, signed).
            for z in &f.zones {
                let rgb = u32::from_str_radix(
                    crate::plan::zone_color(&z.color)
                        .unwrap_or("#b9b9b9")
                        .trim_start_matches('#'),
                    16,
                )
                .unwrap_or(0xb9b9b9);
                self.x.open(
                    "Vlak",
                    &[
                        ("Breedte", mm(z.width_cm as f64 * 10.0)),
                        ("Hoek", z.angle.to_string()),
                        ("Hoogte", mm(z.depth_cm as f64 * 10.0)),
                        ("Transparantie", "50".into()),
                    ],
                );
                self.x.empty("Center", &at(z.x as f64, z.y as f64));
                self.x
                    .text("KleurAsInt", &((0xff00_0000 | rgb) as i32).to_string());
                self.x.close("Vlak");
            }
            if f.walls.iter().any(|w| w.kind == WallKind::Exterior) {
                self.note("wall_thickness", String::new());
            }
            for w in &f.walls {
                self.x.open("Muur", &[]);
                self.x.empty("P1", &at(w.x1 as f64, w.y1 as f64));
                self.x.empty("P2", &at(w.x2 as f64, w.y2 as f64));
                self.x.close("Muur");
            }
            for o in &f.openings {
                let Some(w) = f.walls.iter().find(|w| w.id == o.wall) else {
                    continue;
                };
                let len = crate::plan::length_cm(w.x1, w.y1, w.x2, w.y2).max(1) as f64;
                let (ux, uy) = ((w.x2 - w.x1) as f64 / len, (w.y2 - w.y1) as f64 / len);
                let a0 = o.at as f64;
                let a1 = (o.at + o.width_cm) as f64;
                let p1 = (w.x1 as f64 + ux * a0, w.y1 as f64 + uy * a0);
                let p2 = (w.x1 as f64 + ux * a1, w.y1 as f64 + uy * a1);
                let (tag, attrs): (&str, Vec<(&str, String)>) = match o.kind {
                    OpeningKind::Window | OpeningKind::BayWindow => ("Raam", vec![]),
                    OpeningKind::Door | OpeningKind::DoubleDoor | OpeningKind::SlidingDoor => {
                        self.note("door_side", String::new());
                        (
                            "Deur",
                            vec![
                                (
                                    "Type",
                                    if o.flip & 1 == 1 {
                                        "RechtsDraaiend"
                                    } else {
                                        "LinksDraaiend"
                                    }
                                    .into(),
                                ),
                                ("Gespiegeld", yes(o.flip & 2 == 2)),
                            ],
                        )
                    }
                    OpeningKind::Garage => {
                        ("Garagepoort", vec![("Gespiegeld", yes(o.flip & 2 == 2))])
                    }
                };
                self.x.open(tag, &attrs);
                self.x.empty("P1", &at(p1.0, p1.1));
                self.x.empty("P2", &at(p2.0, p2.1));
                self.x.close(tag);
            }
            for s in &f.stairs {
                self.stair(s, &at);
            }
            for m in &f.furniture {
                self.note("furniture", String::new());
                self.x.open(
                    "Vlak",
                    &[
                        ("Breedte", mm(m.width_cm as f64 * 10.0)),
                        ("Hoek", m.angle.to_string()),
                        ("Hoogte", mm(m.depth_cm as f64 * 10.0)),
                        ("Transparantie", "50".into()),
                    ],
                );
                self.x.empty("Center", &at(m.x as f64, m.y as f64));
                self.x.text("KleurAsInt", "-6528494");
                self.x.close("Vlak");
            }
            self.x.close("GrondplanElementen");
            self.x.open("GrondplanNodes", &[]);
            for r in &f.rooms {
                self.symbol(&guid(Part::Room, r.id, 0), &at(r.x as f64, r.y as f64), 0);
            }
            let mut used: BTreeMap<String, usize> = BTreeMap::new();
            for p in &f.placements {
                let node = match p.what {
                    Placed::Board { .. } => Some(guid(Part::BoardOnPlan, p.id, 0)),
                    what => {
                        let key = placed_key(&what);
                        let k = used.entry(key.clone()).or_insert(0);
                        let node = self.nodes.get(&key).and_then(|v| v.get(*k)).cloned();
                        *k += 1;
                        if node.is_none() {
                            if let Placed::Point { point } = what {
                                let l = self.label(point);
                                self.note("placed_once", l);
                            }
                        }
                        node
                    }
                };
                if let Some(node) = node {
                    if p.angle != 0 {
                        self.note("rotation", String::new());
                    }
                    self.symbol(&node, &at(p.x as f64, p.y as f64), p.angle);
                }
            }
            self.x.close("GrondplanNodes");
            self.x.close("GrondplanPage");
        }
        self.x.close("Pages");
        self.x.text("Breedte", &page_w.to_string());
        self.x.text("Hoogte", &page_h.to_string());
        self.x.close("Grondplan");
    }

    fn symbol(&mut self, node: &str, at: &[(&str, String); 2], angle: u16) {
        self.x.open("GrondplanNode", &[]);
        self.x.text("NodeId", node);
        self.x.empty("Position", at);
        let rad = (angle as f64).to_radians();
        self.x.text(
            "Rotation",
            &if angle == 0 {
                String::from("0")
            } else {
                format!("{:.7}", rad).trim_end_matches('0').to_string()
            },
        );
        self.x.close("GrondplanNode");
    }

    /// A flight of stairs as Trikker draws it: a strip from its foot (P1) to its head (P2), as wide as the flight. A
    /// quarter turn is two strips; a spiral one is written straight across its circle.
    fn stair(&mut self, s: &Stair, at: &dyn Fn(f64, f64) -> [(&'static str, String); 2]) {
        let rad = (s.angle as f64).to_radians();
        // At angle 0 the flight goes up towards the top of the plan.
        let (dx, dy) = (rad.sin(), -rad.cos());
        let (cx, cy) = (s.x as f64, s.y as f64);
        let strip = |x: &mut Self, a: (f64, f64), b: (f64, f64)| {
            x.x.open("Trap", &[("Breedte", mm(s.width_cm as f64 * 10.0))]);
            x.x.empty("P1", &at(a.0, a.1));
            x.x.empty("P2", &at(b.0, b.1));
            x.x.close("Trap");
        };
        match s.shape {
            StairShape::Straight => {
                let h = s.length_cm as f64 / 2.0;
                strip(self, (cx - dx * h, cy - dy * h), (cx + dx * h, cy + dy * h));
            }
            StairShape::Quarter | StairShape::Winder => {
                // First flight up, then a quarter turn (right, or left when mirrored) for the second.
                let h = s.length_cm as f64 / 2.0;
                let foot = (cx - dx * h, cy - dy * h);
                let head = (cx + dx * h, cy + dy * h);
                strip(self, foot, head);
                let sign = if s.mirror { -1.0 } else { 1.0 };
                let (tx, ty) = (-dy * sign, dx * sign);
                let w = s.width_cm as f64 / 2.0;
                let start = (head.0 + tx * w, head.1 + ty * w);
                let l2 = s.length2_cm as f64;
                strip(self, start, (start.0 + tx * l2, start.1 + ty * l2));
            }
            StairShape::Spiral => {
                self.note("stair_spiral", String::new());
                let r = s.width_cm as f64 / 2.0;
                strip(self, (cx - dx * r, cy - dy * r), (cx + dx * r, cy + dy * r));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::{apply, Command};
    use crate::engine::Engine;

    /// The elements of a written file, checked balanced: each closing tag closes the last one opened.
    fn balanced(xml: &str) -> Vec<String> {
        let mut stack: Vec<String> = Vec::new();
        let mut seen = Vec::new();
        for part in xml.split('<').skip(1) {
            let tag = part.split('>').next().unwrap();
            if tag.starts_with('?') {
                continue;
            }
            if let Some(name) = tag.strip_prefix('/') {
                assert_eq!(stack.pop().as_deref(), Some(name), "closing {name}");
            } else {
                let name = tag.split([' ', '/']).next().unwrap().to_string();
                seen.push(name.clone());
                if !tag.ends_with('/') {
                    stack.push(name);
                }
            }
        }
        assert!(stack.is_empty(), "left open: {stack:?}");
        seen
    }

    fn run(doc: &mut Document, cmd: Command) {
        apply(doc, &cmd).unwrap();
    }

    /// A circuit with a timer of two push-buttons and a light, three sockets, a sub-board fed by a circuit.
    fn project() -> Document {
        let mut doc = Document::new();
        doc.meta.client = String::from("Dupont & fils <\"test\">");
        let d = doc.differentials[1].id;
        run(&mut doc, Command::AddCircuit { differential: d });
        let c = doc.circuits[0].id;
        run(
            &mut doc,
            Command::AddBranch {
                circuit: c,
                kind: "light".into(),
            },
        );
        let br = doc.circuits[0].branches[0].id;
        run(
            &mut doc,
            Command::SetDevice {
                branch: br,
                device: Some("timer".into()),
            },
        );
        run(
            &mut doc,
            Command::SetButtons {
                branch: br,
                buttons: 2,
            },
        );
        run(
            &mut doc,
            Command::AddBranch {
                circuit: c,
                kind: "socket".into(),
            },
        );
        let s = doc.circuits[0].branches[1].items[0].id;
        run(
            &mut doc,
            Command::SetQuantity {
                point: s,
                quantity: 3,
            },
        );
        doc
    }

    #[test]
    fn the_file_is_well_formed_escapes_what_is_typed_and_is_always_the_same() {
        let doc = project();
        let (a, _) = export(
            &doc,
            &Pictures::new(),
            &Texts::new(),
            "2026-11-30T18:00:00+01:00",
            "fr",
        );
        let (b, _) = export(
            &doc,
            &Pictures::new(),
            &Texts::new(),
            "2026-11-30T18:00:00+01:00",
            "fr",
        );
        assert_eq!(a, b, "the same project gives the same file");
        assert!(a.starts_with("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<Document "));
        let tags = balanced(&a);
        assert_eq!(&tags[..4], ["Document", "Installateur", "Adres", "Land"]);
        assert!(a.contains("Naam=\"Dupont &amp; fils &lt;&quot;test&quot;&gt;\""));
        assert!(a.contains("VersieAutomatisch=\"V.2026-11-30 18:00:00\""));
        // The order of the file of Trikker: plan, embedded files, then the tree.
        let (g, e, r) = (
            a.find("<Grondplan>").unwrap(),
            a.find("<EmbeddedFileContents />").unwrap(),
            a.find("<RootNodes>").unwrap(),
        );
        assert!(g < e && e < r);
    }

    #[test]
    fn the_tree_follows_the_wiring_and_the_report_says_what_was_approached() {
        let doc = project();
        let (xml, notes) = export(
            &doc,
            &Pictures::new(),
            &Texts::new(),
            "2026-11-30T18:00:00+01:00",
            "fr",
        );
        // Meter, supply cable, head differential, its board, the 30 mA one, its board, the breaker, its cable.
        let tags = balanced(&xml);
        let tree = &tags[tags.iter().position(|t| t == "RootNodes").unwrap()..];
        let wanted = [
            "StartNode",
            "Children",
            "Teller",
            "Children",
            "Leiding",
            "Children",
            "AutomatischeSchakelaar",
            "Children",
            "Verdeelbord",
            "Children",
            "AutomatischeSchakelaar",
        ];
        assert_eq!(&tree[1..12], wanted);
        // Two push-buttons, one after the other, then the timer, then its light.
        let at = xml.find("<Drukknop").unwrap();
        let rest = &xml[at..];
        let order: Vec<usize> = ["<Drukknop", "<Drukknop", "Type=\"Minuterie\"", "<Lichtpunt"]
            .iter()
            .scan(0, |from, pat| {
                let i = rest[*from..].find(pat).map(|i| i + *from);
                *from = i.unwrap() + 1;
                i
            })
            .collect();
        assert_eq!(order.len(), 4);
        // Three sockets on one base, one node of three outlets.
        assert_eq!(xml.matches("<Contactdoos").count(), 1);
        assert!(xml.contains("Aantal=\"Drie\""));
        let codes: Vec<&str> = notes.iter().map(|n| n.code).collect();
        assert!(
            codes.contains(&"buttons_chained") && codes.contains(&"network"),
            "{codes:?}"
        );
    }

    #[test]
    fn a_sub_board_hangs_on_the_cable_of_its_feed() {
        let mut doc = Document::new();
        let head = doc.differentials[0].id;
        run(&mut doc, Command::AddCircuit { differential: head });
        let feed = doc.circuits[0].id;
        run(
            &mut doc,
            Command::AddBoard {
                circuit: feed,
                name: "Garage".into(),
            },
        );
        let (xml, _) = export(&doc, &Pictures::new(), &Texts::new(), "", "fr");
        let cable = xml
            .find(&format!(
                "<Leiding Id=\"{}\"",
                guid(Part::CircuitCable, feed, 0)
            ))
            .unwrap();
        let board = xml
            .find(&format!(
                "<Verdeelbord Id=\"{}\"",
                guid(Part::SubBoard, doc.boards[1].id, 0)
            ))
            .unwrap();
        assert!(cable < board);
        balanced(&xml);
    }

    #[test]
    fn three_boards_nest_with_their_differentials() {
        let mut doc = Document::new();
        let head = doc.differentials[0].id;
        let mut holder = head;
        for (name, ma) in [("Étage", 30), ("Salle de bain", 10)] {
            run(
                &mut doc,
                Command::AddCircuit {
                    differential: holder,
                },
            );
            let feed = doc.circuits.last().unwrap().id;
            run(
                &mut doc,
                Command::AddBoard {
                    circuit: feed,
                    name: name.into(),
                },
            );
            let board = doc.boards.last().unwrap().id;
            run(
                &mut doc,
                Command::AddDifferential {
                    parent: None,
                    board: Some(board),
                },
            );
            holder = doc.differentials.last().unwrap().id;
            run(
                &mut doc,
                Command::SetDifferential {
                    differential: holder,
                    sensitivity_ma: ma,
                    kind: crate::model::DifferentialType::A,
                    rating_a: 40,
                },
            );
        }
        run(
            &mut doc,
            Command::AddCircuit {
                differential: holder,
            },
        );
        let (xml, _) = export(&doc, &Pictures::new(), &Texts::new(), "", "fr");
        balanced(&xml);
        // Each board inside the one above it. A differential carries what is after it in a `Verdeelbord` of its own
        // (`differential`), and so does a sub-board: main 300 mA, floor board, its 30 mA, bathroom board, its 10 mA.
        let (mut depth, mut deepest) = (0, 0);
        for line in xml.lines().map(str::trim) {
            if line.starts_with("<Verdeelbord") && !line.ends_with("/>") {
                depth += 1;
                deepest = deepest.max(depth);
            } else if line == "</Verdeelbord>" {
                depth -= 1;
            }
        }
        assert_eq!(deepest, 5, "300 mA, floor, 30 mA, bathroom, 10 mA");
        assert!(xml.contains("VerliesStroomsterkte=\"10\""));
    }

    #[test]
    fn every_symbol_of_the_plan_names_a_node_of_the_tree() {
        let mut doc = project();
        let floor = doc.floors[0].id;
        run(
            &mut doc,
            Command::AddWall {
                floor,
                x1: 1000,
                y1: 1000,
                x2: 1500,
                y2: 1000,
                kind: WallKind::Exterior,
            },
        );
        let mut placed = 0;
        for what in crate::plan::everything(&doc) {
            for _ in 0..crate::plan::wanted(&doc, what) {
                run(
                    &mut doc,
                    Command::Place {
                        floor,
                        what,
                        x: 1100 + placed * 20,
                        y: 1100,
                        angle: 0,
                    },
                );
                placed += 1;
            }
        }
        let (xml, notes) = export(&doc, &Pictures::new(), &Texts::new(), "", "fr");
        let ids: Vec<&str> = xml
            .match_indices("<NodeId>")
            .map(|(i, _)| &xml[i + 8..i + 44])
            .collect();
        // Every placed symbol, but the lights kept on one node.
        assert!(!ids.is_empty());
        for id in &ids {
            assert!(xml.contains(&format!("Id=\"{id}\"")), "{id} names no node");
        }
        assert!(xml.contains("<Muur>"));
        assert!(notes.iter().any(|n| n.code == "wall_thickness"));
        // The engine answers it without changing the project.
        let mut e = Engine::new();
        let text = crate::file::write(&doc);
        e.dispatch(&serde_json::json!({ "op": "open", "file": text }).to_string());
        let before = e.document().clone();
        let r: serde_json::Value = serde_json::from_str(
            &e.dispatch(r#"{"op":"trikker","date":"2026-11-30T18:00:00+01:00","lang":"nl"}"#),
        )
        .unwrap();
        assert_eq!(r["ok"], true);
        assert!(r["file"].as_str().unwrap().contains("Taal=\"nl\""));
        assert!(r["report"].is_array());
        assert_eq!(e.document(), &before);
        assert!(r.get("view").is_none());
        let view = e.view();
        assert!(!view.can_undo);
        assert!(!view.dirty);
    }
}
