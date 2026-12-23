//! Reading a Trikker file (`.trik`) into a new project (`docs/adr/0030-import-trikker.md`). The single-line diagram
//! only (lot 1): the title block, the supply, the differentials, the boards, the circuits, their branches, controls
//! and points. The position plan is not read yet: every point arrives "to place".
//!
//! The project is built by the commands of the core, one by one, from an empty document: what no command would
//! accept never enters it, and the result passes `file::validate` like any document coming from outside. What the
//! file says that Unifil cannot hold exactly becomes the nearest thing it can, and is reported (`Note`, a key of the
//! interface's texts `trikkerImport.<code>`). The file is untrusted: the XML reader below reads only what the format
//! uses, refuses document types and declared entities, and bounds the depth and the number of elements.

use std::collections::BTreeMap;

use crate::catalog;
use crate::command::{self, apply, Command, CoreError};
use crate::file;
use crate::labels;
use crate::layout;
use crate::model::*;
use crate::trikker::Note;

/// Deepest nesting of elements accepted. The deepest seen in a Trikker file is about 40.
pub const MAX_DEPTH: usize = 256;
/// Most elements accepted in one file. The richest file seen holds about 1 500.
pub const MAX_ELEMENTS: usize = 200_000;

// ---------------------------------------------------------------- XML

/// One element: its name, its attributes in order, its child elements and the text directly inside it.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct El {
    pub name: String,
    pub attrs: Vec<(String, String)>,
    pub kids: Vec<El>,
    pub text: String,
}

impl El {
    pub(crate) fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.as_str())
    }

    pub(crate) fn yes(&self, name: &str) -> bool {
        self.attr(name)
            .is_some_and(|v| v.eq_ignore_ascii_case("ja") || v.eq_ignore_ascii_case("true"))
    }

    pub(crate) fn child(&self, name: &str) -> Option<&El> {
        self.kids.iter().find(|k| k.name == name)
    }

    /// The nodes wired after this one: the elements of its `Children`.
    pub(crate) fn children(&self) -> &[El] {
        self.child("Children")
            .map(|c| c.kids.as_slice())
            .unwrap_or(&[])
    }

    /// The text of a child element, trimmed; `None` when absent or empty.
    pub(crate) fn text_of(&self, name: &str) -> Option<&str> {
        self.child(name)
            .map(|c| c.text.trim())
            .filter(|t| !t.is_empty())
    }
}

/// Reads an XML document: elements, attributes, text, comments, processing instructions and CDATA sections. A
/// document type, an entity declaration or an entity other than the five of XML is refused, so that no entity can
/// grow the document or name something outside it.
pub(crate) fn parse(text: &str) -> Result<El, CoreError> {
    let bad = || CoreError::NotATrikkerFile;
    let s = text.strip_prefix('\u{feff}').unwrap_or(text);
    let b = s.as_bytes();
    let n = b.len();
    let mut i = 0;
    let mut stack: Vec<El> = Vec::new();
    let mut root: Option<El> = None;
    let mut count = 0usize;
    // Where the markup characters are, all ASCII: every index below falls on a character boundary.
    let find = |from: usize, pat: &str| {
        s.get(from..)
            .and_then(|rest| rest.find(pat))
            .map(|k| from + k)
    };
    let name_end = |from: usize| {
        let mut j = from;
        while j < n
            && !b[j].is_ascii_whitespace()
            && !matches!(b[j], b'/' | b'>' | b'=' | b'<' | b'"' | b'\'')
        {
            j += 1;
        }
        j
    };
    let skip_ws = |mut j: usize| {
        while j < n && b[j].is_ascii_whitespace() {
            j += 1;
        }
        j
    };
    while i < n {
        if b[i] != b'<' {
            let end = find(i, "<").unwrap_or(n);
            let raw = &s[i..end];
            match stack.last_mut() {
                Some(top) => {
                    if !raw.trim().is_empty() || !top.text.is_empty() {
                        top.text.push_str(&unescape(raw)?);
                    }
                }
                None if raw.trim().is_empty() => {}
                None => return Err(bad()),
            }
            i = end;
            continue;
        }
        let rest = &s[i..];
        if rest.starts_with("<?") {
            i = find(i, "?>").ok_or_else(bad)? + 2;
        } else if rest.starts_with("<!--") {
            i = find(i + 4, "-->").ok_or_else(bad)? + 3;
        } else if rest.starts_with("<![CDATA[") {
            let end = find(i + 9, "]]>").ok_or_else(bad)?;
            stack
                .last_mut()
                .ok_or_else(bad)?
                .text
                .push_str(&s[i + 9..end]);
            i = end + 3;
        } else if rest.starts_with("<!") {
            // <!DOCTYPE, <!ENTITY…: never read.
            return Err(bad());
        } else if rest.starts_with("</") {
            let start = i + 2;
            let end = name_end(start);
            let j = skip_ws(end);
            if j >= n || b[j] != b'>' {
                return Err(bad());
            }
            let el = stack.pop().ok_or_else(bad)?;
            if el.name != s[start..end] {
                return Err(bad());
            }
            i = j + 1;
            match stack.last_mut() {
                Some(parent) => parent.kids.push(el),
                None if root.is_none() => root = Some(el),
                None => return Err(bad()),
            }
        } else {
            let start = i + 1;
            let end = name_end(start);
            if end == start {
                return Err(bad());
            }
            let mut el = El {
                name: s[start..end].to_string(),
                ..El::default()
            };
            let mut j = end;
            let closed = loop {
                j = skip_ws(j);
                if j >= n {
                    return Err(bad());
                }
                if b[j] == b'>' {
                    j += 1;
                    break false;
                }
                if b[j] == b'/' {
                    if j + 1 < n && b[j + 1] == b'>' {
                        j += 2;
                        break true;
                    }
                    return Err(bad());
                }
                let a_end = name_end(j);
                if a_end == j {
                    return Err(bad());
                }
                let a_name = &s[j..a_end];
                let k = skip_ws(a_end);
                if k >= n || b[k] != b'=' {
                    return Err(bad());
                }
                let q = skip_ws(k + 1);
                if q >= n || !matches!(b[q], b'"' | b'\'') {
                    return Err(bad());
                }
                let quote = if b[q] == b'"' { "\"" } else { "'" };
                let v_end = find(q + 1, quote).ok_or_else(bad)?;
                let raw = &s[q + 1..v_end];
                if raw.contains('<') {
                    return Err(bad());
                }
                el.attrs.push((a_name.to_string(), unescape(raw)?));
                j = v_end + 1;
            };
            count += 1;
            if count > MAX_ELEMENTS || stack.len() >= MAX_DEPTH {
                return Err(CoreError::FileTooLarge);
            }
            i = j;
            if closed {
                match stack.last_mut() {
                    Some(parent) => parent.kids.push(el),
                    None if root.is_none() => root = Some(el),
                    None => return Err(bad()),
                }
            } else {
                if root.is_some() {
                    return Err(bad());
                }
                stack.push(el);
            }
        }
    }
    if !stack.is_empty() {
        return Err(bad());
    }
    root.ok_or_else(bad)
}

/// The five entities of XML and character references; anything else is refused.
fn unescape(raw: &str) -> Result<String, CoreError> {
    if !raw.contains('&') {
        return Ok(raw.to_string());
    }
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(k) = rest.find('&') {
        out.push_str(&rest[..k]);
        let after = &rest[k + 1..];
        let end = after
            .find(';')
            .filter(|&e| e <= 10)
            .ok_or(CoreError::NotATrikkerFile)?;
        let name = &after[..end];
        let c = match name {
            "amp" => '&',
            "lt" => '<',
            "gt" => '>',
            "quot" => '"',
            "apos" => '\'',
            _ => {
                let code = if let Some(hex) =
                    name.strip_prefix("#x").or_else(|| name.strip_prefix("#X"))
                {
                    u32::from_str_radix(hex, 16).ok()
                } else if let Some(dec) = name.strip_prefix('#') {
                    dec.parse::<u32>().ok()
                } else {
                    None
                };
                code.and_then(char::from_u32)
                    .ok_or(CoreError::NotATrikkerFile)?
            }
        };
        out.push(c);
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    Ok(out)
}

// ---------------------------------------------------------------- reading the project

/// Who a report line is about: a circuit (written with its letter once the project is built), or a word.
pub(crate) enum About {
    Nothing,
    Circuit(Id),
    Text(String),
}

/// One element of a branch as the file gives it, before it is made by the commands.
#[derive(Clone, Debug, PartialEq)]
struct Item {
    kind: &'static str,
    quantity: u32,
    per_box: u8,
    waterproof: bool,
    controlled: bool,
    intermediates: u8,
    note: String,
    /// Ids of the file's nodes this element stands for, whose symbols on the plan become its own: one per
    /// socket merged into it, the two ends of a two-way chain.
    ids: Vec<String>,
    /// Ids of the intermediate switches of a two-way chain, placed as `Placed::Intermediate`.
    inter_ids: Vec<String>,
}

impl Item {
    fn new(kind: &'static str) -> Self {
        Item {
            kind,
            quantity: 1,
            per_box: 1,
            waterproof: false,
            controlled: false,
            intermediates: 0,
            note: String::new(),
            ids: vec![],
            inter_ids: vec![],
        }
    }

    fn is(&self, f: impl Fn(&catalog::Kind) -> bool) -> bool {
        catalog::kind(self.kind).is_some_and(f)
    }
}

/// A branch to make: its board device (key and push-buttons), its own cable, its elements in order.
#[derive(Default)]
struct Run {
    device: Option<(&'static str, u8)>,
    segment: Option<Segment>,
    items: Vec<Item>,
    /// Ids of the push-buttons of its board device, placed as `Placed::Button`.
    buttons: Vec<String>,
}

impl Run {
    /// Nothing in it that switches or stands before what follows: it can share a branch with its neighbours.
    fn plain(&self) -> bool {
        self.device.is_none()
            && self.segment.is_none()
            && self
                .items
                .iter()
                .all(|i| !i.is(|k| k.switch) && i.kind != "transformer")
    }
}

pub(crate) struct Im {
    pub(crate) doc: Document,
    pub(crate) notes: Vec<(&'static str, About)>,
    /// The two differentials of an empty document: kept only if something was put on them.
    pub(crate) defaults: [Id; 2],
    /// Sub-boards made, to name the next one.
    pub(crate) boards: u32,
    /// The circuit being read, for the report.
    pub(crate) circuit: Option<Id>,
    /// What each node of the file became, for its symbols on the plan.
    pub(crate) placed: BTreeMap<String, Placed>,
}

/// Reads a Trikker file into a new project, with what was approached. The project holds no history and no plan
/// yet; its date is left for the shell to set.
pub fn read(text: &str) -> Result<(Document, Vec<Note>), CoreError> {
    if text.len() > file::MAX_FILE_BYTES {
        return Err(CoreError::FileTooLarge);
    }
    let root = parse(text)?;
    let nodes = root.child("RootNodes").ok_or(CoreError::NotATrikkerFile)?;
    if root.name != "Document" {
        return Err(CoreError::NotATrikkerFile);
    }
    let doc = Document::new();
    let defaults = [doc.differentials[0].id, doc.differentials[1].id];
    let mut im = Im {
        doc,
        notes: Vec::new(),
        defaults,
        boards: 0,
        circuit: None,
        placed: BTreeMap::new(),
    };
    if root.attr("Version") != Some(crate::trikker::VERSION) {
        im.note(
            "version",
            About::Text(
                root.attr("Version")
                    .unwrap_or("?")
                    .chars()
                    .take(20)
                    .collect(),
            ),
        );
    }
    im.header(&root);
    // The start node that holds the installation; the other one holds the names of the rooms on the plan.
    let start = nodes
        .kids
        .iter()
        .find(|s| holds(s, &["Teller", "AutomatischeSchakelaar"]))
        .ok_or(CoreError::NotATrikkerFile)?;
    im.tree(start);
    if let Some(g) = root
        .child("Grondplan")
        .filter(|g| holds(g, &["GrondplanNode", "Muur"]))
    {
        crate::trikker_plan::read(&mut im, g, nodes);
    }
    im.finish();
    file::validate(&im.doc).map_err(|_| CoreError::FileDamaged)?;
    let notes = im.report();
    Ok((im.doc, notes))
}

/// Whether `el` holds, at any depth, an element named one of `names`.
fn holds(el: &El, names: &[&str]) -> bool {
    el.kids
        .iter()
        .any(|k| names.contains(&k.name.as_str()) || holds(k, names))
}

/// The value of `list` nearest to `v` (the smaller one when two are as near).
fn nearest(list: &[u32], v: u32) -> u32 {
    list.iter()
        .copied()
        .min_by_key(|x| (x.abs_diff(v), *x))
        .unwrap_or(v)
}

/// "2,5", "2.5" or "10" in tenths: 25, 25, 100.
fn tenths(s: &str) -> Option<u32> {
    let s = s.trim().replace(',', ".");
    let v: f64 = s.parse().ok()?;
    (v.is_finite() && v > 0.0 && v < 10_000.0).then(|| (v * 10.0).round() as u32)
}

pub(crate) fn number(s: Option<&str>) -> Option<u32> {
    s.and_then(|s| s.trim().parse::<f64>().ok())
        .filter(|v| v.is_finite() && *v >= 0.0 && *v < 1e9)
        .map(|v| v.round() as u32)
}

/// One line of free text: no control character, at most `max` characters.
pub(crate) fn line(s: &str, max: usize) -> (String, bool) {
    let clean: String = s
        .chars()
        .map(|c| {
            if c.is_control() || matches!(c, '\u{2028}' | '\u{2029}') {
                ' '
            } else {
                c
            }
        })
        .collect();
    let words = clean.split_whitespace().collect::<Vec<_>>().join(" ");
    let cut = words.chars().count() > max;
    (
        words
            .chars()
            .take(max)
            .collect::<String>()
            .trim_end()
            .to_string(),
        cut,
    )
}

fn is_belgium(country: &str) -> bool {
    matches!(
        country.trim().to_lowercase().as_str(),
        "belgique" | "belgië" | "belgie" | "belgien" | "belgium"
    )
}

impl Im {
    pub(crate) fn note(&mut self, code: &'static str, about: About) {
        self.notes.push((code, about));
    }

    fn here(&self) -> About {
        self.circuit.map(About::Circuit).unwrap_or(About::Nothing)
    }

    /// Applies a command to a copy: refused, it leaves the document as it was.
    pub(crate) fn run(&mut self, cmd: Command) -> bool {
        let mut next = self.doc.clone();
        match apply(&mut next, &cmd) {
            Ok(()) => {
                self.doc = next;
                true
            }
            Err(_) => false,
        }
    }

    fn meta(&mut self, field: &str, value: Option<&str>) {
        if let Some(v) = value.map(str::trim).filter(|v| !v.is_empty()) {
            let (v, _) = line(v, 120);
            self.run(Command::SetMeta {
                field: field.into(),
                value: v,
            });
        }
    }

    fn address(&mut self, el: Option<&El>, fields: [&str; 5]) {
        let Some(a) = el else { return };
        for (field, tag) in
            fields
                .iter()
                .zip(["Straat", "Huisnummer", "Postcode", "Gemeente", "Land"])
        {
            let v = a.text_of(tag).filter(|v| tag != "Land" || !is_belgium(v));
            self.meta(field, v);
        }
    }

    fn header(&mut self, root: &El) {
        let installer = root.child("Installateur");
        let user = root.child("Gebruiker").and_then(|g| g.attr("Naam"));
        self.meta(
            "responsible",
            installer.and_then(|i| i.attr("Naam")).or(user),
        );
        self.address(
            installer.and_then(|i| i.child("Adres")),
            [
                "responsible_street",
                "responsible_house",
                "responsible_postcode",
                "responsible_city",
                "responsible_country",
            ],
        );
        self.meta(
            "organism",
            root.child("Controleorganisme").and_then(|o| o.attr("Naam")),
        );
        let client = root.child("Klant");
        self.meta("client", client.and_then(|k| k.attr("Naam")));
        self.address(
            client.and_then(|k| k.child("Adres")),
            [
                "client_street",
                "client_house",
                "client_postcode",
                "client_city",
                "client_country",
            ],
        );
        self.address(
            client.and_then(|k| k.child("Werfadres")),
            ["street", "house", "postcode", "city", "country"],
        );
        // Where Trikker keeps the network is not known: Unifil's default stays, to be checked.
        self.note("network", About::Nothing);
    }

    // ------------------------------------------------------------ supply

    fn tree(&mut self, start: &El) {
        let kids = start.children();
        // The street cable, then the meter, then the cable to the main board.
        let (street, meter) = match kids.iter().find(|k| k.name == "Teller") {
            Some(m) => (None, Some(m)),
            None => match kids
                .iter()
                .find(|k| k.name == "Leiding" && k.children().iter().any(|c| c.name == "Teller"))
            {
                Some(l) => (Some(l), l.children().iter().find(|c| c.name == "Teller")),
                None => (None, None),
            },
        };
        let Some(meter) = meter else {
            self.note("no_meter", About::Nothing);
            self.board(self.doc.main_board(), kids, true);
            return;
        };
        let cable = meter.children().iter().find(|c| c.name == "Leiding");
        let mut supply = Supply::default();
        if let Some(c) = cable {
            let (kind, section, laying, conductors, fire) =
                self.cable_values(c, &command::SUPPLY_SECTIONS_X10);
            supply.cable = kind;
            supply.section_x10 = section;
            (supply.laying, supply.in_conduit) = laying;
            supply.conductors = conductors;
            supply.fire_class = fire;
        }
        if let Some(st) = street {
            let (cable, section_x10, (laying, in_conduit), conductors, _) =
                self.cable_values(st, &command::SUPPLY_SECTIONS_X10);
            supply.street = Some(StreetCable {
                cable,
                section_x10,
                conductors,
                laying,
                in_conduit,
            });
        }
        if !self.run(Command::SetSupply { supply }) {
            self.note("supply", About::Nothing);
        }
        match cable {
            Some(c) => self.board(self.doc.main_board(), c.children(), true),
            None => self.board(self.doc.main_board(), meter.children(), true),
        }
    }

    /// Type, section (nearest of `sections`), laying, conductors and fire class of a `Leiding`.
    fn cable_values(
        &mut self,
        c: &El,
        sections: &[u32],
    ) -> (String, u32, (String, bool), Option<u8>, Option<String>) {
        let kind = c.attr("GeleiderType").map(str::trim).unwrap_or("");
        let kind = match catalog::CABLES
            .iter()
            .find(|k| k.eq_ignore_ascii_case(kind))
        {
            Some(k) => k.to_string(),
            None => {
                if !kind.is_empty() {
                    self.note("cable", About::Text(line(kind, 20).0));
                }
                "XVB".to_string()
            }
        };
        let section = c.attr("GeleiderDoorsnede").and_then(tenths);
        let near = section.map(|s| nearest(sections, s));
        if section.is_some() && section != near {
            self.note("section", self.here());
        }
        let in_pipe = c.yes("InBuis");
        // The laying and the conduit are two settings, as in Trikker (format 21).
        let laying = match c.attr("Plaatsing") {
            Some("InWand") | None => "embedded",
            Some("OpWand") => "surface",
            Some("Ondergronds") => "buried",
            Some(_) => {
                self.note("laying", self.here());
                "embedded"
            }
        };
        let conductors = number(c.attr("AantalGeleiders"))
            .map(|n| n.min(255) as u8)
            .filter(|n| command::CONDUCTORS.contains(n));
        let fire = c
            .attr("Brandklasse")
            .and_then(|f| {
                catalog::FIRE_CLASSES
                    .iter()
                    .find(|k| k.eq_ignore_ascii_case(f.trim()))
            })
            .map(|f| f.to_string());
        (
            kind,
            near.unwrap_or(sections[0].max(25)),
            (laying.to_string(), in_pipe),
            conductors,
            fire,
        )
    }

    // ------------------------------------------------------------ boards and differentials

    /// What hangs in a board: differentials, breakers of circuits, the earth.
    fn board(&mut self, board: Id, kids: &[El], main: bool) {
        for k in kids {
            match k.name.as_str() {
                "AutomatischeSchakelaar" if is_differential(k) => self.differential(k, board, None),
                "AutomatischeSchakelaar" => {
                    // On the main board, a circuit needs a differential before it: the first head one.
                    let holder = if main {
                        self.note("no_differential", About::Nothing);
                        self.head_of(board)
                    } else {
                        board
                    };
                    self.circuit(k, holder);
                }
                "Verdeelbord" => self.board(board, k.children(), main),
                "Aardingsstrip" | "Aarding" | "Nota" => {}
                other => self.note("outside_circuit", About::Text(line(other, 30).0)),
            }
        }
    }

    /// The first head differential of the board, made when there is none.
    fn head_of(&mut self, board: Id) -> Id {
        if let Some(d) = self
            .doc
            .differentials
            .iter()
            .find(|d| d.board == board && d.parent.is_none())
        {
            return d.id;
        }
        self.run(Command::AddDifferential {
            parent: None,
            board: Some(board),
        });
        self.doc
            .differentials
            .last()
            .map(|d| d.id)
            .unwrap_or(self.defaults[0])
    }

    /// A differential and what is after it. `parent`: the differential it sits under, when it is not a head itself.
    /// Unifil holds `MAX_DIFFERENTIAL_DEPTH` levels in a board: a differential found deeper goes beside the last
    /// level, under the same parent, and is reported.
    fn differential(&mut self, el: &El, board: Id, parent: Option<Id>) {
        let Some(ma) = number(el.attr("VerliesStroomsterkte")) else {
            // A breaker at the head with no residual current: what is after it is read as if it were not there.
            self.note("main_breaker", About::Nothing);
            for v in el.children().iter().filter(|c| c.name == "Verdeelbord") {
                self.board(
                    board,
                    v.children(),
                    parent.is_none() && board == self.doc.main_board(),
                );
            }
            return;
        };
        if !self.run(Command::AddDifferential {
            parent,
            board: Some(board),
        }) {
            self.note("differential", About::Nothing);
            return;
        }
        let id = self
            .doc
            .differentials
            .last()
            .map(|d| d.id)
            .unwrap_or(self.defaults[0]);
        let sensitivity_ma = nearest(&command::SENSITIVITIES_MA, ma);
        let rating = number(el.attr("NominaleStroomsterkte")).unwrap_or(40);
        let rating_a = nearest(&command::DIFF_RATINGS_A, rating);
        let kind = rcd_type(el.attr("VerliesstroomschakelaarType"));
        if sensitivity_ma != ma
            || rating_a != rating
            || kind.is_none() && el.attr("VerliesstroomschakelaarType").is_some()
        {
            self.note("differential_values", About::Text(format!("{ma} mA")));
        }
        self.run(Command::SetDifferential {
            differential: id,
            sensitivity_ma,
            kind: kind.unwrap_or(DifferentialType::A),
            rating_a,
        });
        if let Some(name) = el.attr("NaamKring").filter(|n| !n.trim().is_empty()) {
            let (name, _) = line(name, MAX_DIFFERENTIAL_NAME);
            self.run(Command::RenameDifferential {
                differential: id,
                name,
            });
        }
        // Its children hang under it; on the last level, beside it.
        for v in el.children().iter().filter(|c| c.name == "Verdeelbord") {
            self.under_differential(v.children(), board, id, parent);
        }
    }

    /// What a differential carries: differentials under it (beside it, under `parent`, when it is on the last
    /// level), circuits on it.
    fn under_differential(&mut self, kids: &[El], board: Id, id: Id, parent: Option<Id>) {
        let full = self.doc.differential_depth(id) >= command::MAX_DIFFERENTIAL_DEPTH;
        let under = if full { parent } else { Some(id) };
        for k in kids {
            match k.name.as_str() {
                "AutomatischeSchakelaar" if is_differential(k) => {
                    if full {
                        self.note(
                            "differential_depth",
                            About::Text(format!(
                                "{} mA",
                                k.attr("VerliesStroomsterkte").unwrap_or("?")
                            )),
                        );
                    }
                    self.differential(k, board, under);
                }
                "AutomatischeSchakelaar" => self.circuit(k, id),
                "Verdeelbord" => self.under_differential(k.children(), board, id, parent),
                "Aardingsstrip" | "Aarding" | "Nota" => {}
                other => self.note("outside_circuit", About::Text(line(other, 30).0)),
            }
        }
    }

    // ------------------------------------------------------------ circuits

    fn circuit(&mut self, el: &El, holder: Id) {
        if !self.run(Command::AddCircuit {
            differential: holder,
        }) {
            self.note("circuit", About::Nothing);
            return;
        }
        let Some(id) = self.doc.circuits.last().map(|c| c.id) else {
            return;
        };
        self.circuit = Some(id);
        if let Some(name) = el.attr("NaamKring").filter(|n| !n.trim().is_empty()) {
            self.run(Command::RenameCircuit {
                circuit: id,
                name: line(name, 60).0,
            });
        }
        if let Some(a) = number(el.attr("NominaleStroomsterkte")) {
            let amps = nearest(&command::BREAKERS_A, a);
            if amps != a {
                self.note("breaker", About::Circuit(id));
            }
            self.run(Command::SetBreaker { circuit: id, amps });
        }
        match el.attr("Uitschakelcurve").map(str::trim) {
            Some("B") => self.run(Command::SetCurve {
                circuit: id,
                curve: Curve::B,
            }),
            Some("C") | None => true,
            Some("D") => self.run(Command::SetCurve {
                circuit: id,
                curve: Curve::D,
            }),
            Some(_) => {
                self.note("curve", About::Circuit(id));
                true
            }
        };
        if let Some(a) = number(el.attr("Kortsluitstroom")) {
            let ka = nearest(&command::BREAKING_KA_X10, a / 100);
            if ka * 100 != a {
                self.note("breaking", About::Circuit(id));
            }
            self.run(Command::SetBreakingCapacity {
                circuit: id,
                breaking_ka_x10: ka,
            });
        }
        if let Some(ma) = number(el.attr("VerliesStroomsterkte")) {
            let sensitivity_ma = nearest(&command::RCBO_SENSITIVITIES_MA, ma);
            let kind =
                rcd_type(el.attr("VerliesstroomschakelaarType")).unwrap_or(DifferentialType::A);
            if sensitivity_ma != ma
                || !self.run(Command::SetRcbo {
                    circuit: id,
                    rcd: Some(Rcd {
                        sensitivity_ma,
                        kind,
                    }),
                })
            {
                self.note("rcbo", About::Circuit(id));
            }
        }
        let Some(cable) = el.children().iter().find(|c| c.name == "Leiding") else {
            if !el.children().is_empty() {
                self.note("no_cable", About::Circuit(id));
            }
            self.circuit = None;
            return;
        };
        self.circuit_cable(id, cable);
        if let Some(b) = cable.children().iter().find(|c| c.name == "Verdeelbord") {
            self.sub_board(id, b);
            if cable
                .children()
                .iter()
                .any(|c| c.name != "Verdeelbord" && c.name != "Nota")
            {
                self.note("feed_items", About::Circuit(id));
            }
        } else {
            self.branches(id, cable.children());
        }
        self.circuit = None;
    }

    fn circuit_cable(&mut self, id: Id, cable: &El) {
        let (kind, section_x10, (laying, in_conduit), conductors, fire) =
            self.cable_values(cable, &command::SECTIONS_X10);
        self.run(Command::SetCable {
            circuit: id,
            cable: kind,
        });
        self.run(Command::SetSection {
            circuit: id,
            section_x10,
        });
        self.run(Command::SetLaying {
            circuit: id,
            laying,
        });
        if in_conduit {
            self.run(Command::SetInConduit {
                circuit: id,
                on: true,
            });
        }
        if cable
            .attr("MateriaalKarakteristiek")
            .is_some_and(|m| m.trim().eq_ignore_ascii_case("ICTA"))
        {
            self.run(Command::SetConduit {
                circuit: id,
                conduit: Some("icta".into()),
            });
        } else if cable.attr("MateriaalKarakteristiek").is_some() {
            self.note("conduit", About::Circuit(id));
        }
        if cable
            .attr("Beschermingsgeleider")
            .is_some_and(|v| v.eq_ignore_ascii_case("nee"))
        {
            self.run(Command::SetProtectiveConductor {
                circuit: id,
                on: false,
            });
        }
        if let Some(f) = fire {
            self.run(Command::SetFireClass {
                circuit: id,
                fire_class: Some(f),
            });
        }
        // The conductors are written only when they are not those of the network.
        if let Some(n) = conductors {
            let default = self
                .doc
                .circuit(id)
                .map(|c| layout::conductors(&self.doc, c));
            if default != Some(n) {
                self.run(Command::SetConductors {
                    circuit: id,
                    conductors: Some(n),
                });
            }
        }
    }

    fn sub_board(&mut self, feed: Id, el: &El) {
        self.boards += 1;
        // The file names no board: a name of its own, to rename.
        let mut name = format!("TD{}", self.boards + 1);
        while self
            .doc
            .boards
            .iter()
            .any(|b| b.name.eq_ignore_ascii_case(&name))
        {
            self.boards += 1;
            name = format!("TD{}", self.boards + 1);
        }
        if !self.run(Command::AddBoard {
            circuit: feed,
            name,
        }) {
            self.note("sub_board", About::Circuit(feed));
            return;
        }
        self.note("board_name", About::Nothing);
        let Some(board) = self.doc.boards.last().map(|b| b.id) else {
            return;
        };
        let saved = self.circuit.take();
        self.board(board, el.children(), false);
        self.circuit = saved;
    }

    // ------------------------------------------------------------ branches

    /// The nodes wired on a circuit's cable, made into branches. Plain neighbours (sockets, lights without a switch)
    /// share a branch; a control, a board device or a cable of its own starts one, and what follows a control's group
    /// starts the next, so that a control never switches more than in the file.
    fn branches(&mut self, circuit: Id, nodes: &[El]) {
        let mut runs: Vec<Run> = Vec::new();
        for n in nodes.iter().filter(|n| n.name != "Nota") {
            let run = self.run_of(n);
            if run.items.is_empty() {
                continue;
            }
            if let Some(last) = runs.last_mut() {
                let plugged_by_mistake = last.items.last().is_some_and(|i| i.kind == "socket")
                    && run
                        .items
                        .first()
                        .is_some_and(|i| i.is(|k| !k.socket && !k.light && !k.passive));
                if last.plain()
                    && run.plain()
                    && last.items.len() + run.items.len() <= MAX_ITEMS
                    && !plugged_by_mistake
                {
                    last.items.extend(run.items);
                    continue;
                }
            }
            runs.push(run);
        }
        for mut run in runs {
            merge_sockets(&mut run.items);
            if run.items.len() > MAX_ITEMS {
                self.note("branch_split", About::Circuit(circuit));
            }
            let mut chunks: Vec<Vec<Item>> =
                run.items.chunks(MAX_ITEMS).map(|c| c.to_vec()).collect();
            let first = chunks.remove(0);
            self.make_branch(
                circuit,
                first,
                run.device,
                run.segment.clone(),
                &run.buttons,
            );
            for rest in chunks {
                self.make_branch(circuit, rest, None, run.segment.clone(), &[]);
            }
        }
    }

    fn make_branch(
        &mut self,
        circuit: Id,
        items: Vec<Item>,
        device: Option<(&'static str, u8)>,
        segment: Option<Segment>,
        button_ids: &[String],
    ) {
        let Some(first) = items.first() else { return };
        if !self.run(Command::AddBranch {
            circuit,
            kind: first.kind.into(),
        }) {
            self.note("circuit_full", About::Circuit(circuit));
            return;
        }
        let Some(branch) = self
            .doc
            .circuit(circuit)
            .and_then(|c| c.branches.last())
            .map(|b| b.id)
        else {
            return;
        };
        for (k, item) in items.iter().enumerate() {
            if k > 0
                && !self.run(Command::AddItem {
                    branch,
                    kind: item.kind.into(),
                })
            {
                self.note("item", About::Circuit(circuit));
                continue;
            }
            let Some(point) = self
                .doc
                .branch(branch)
                .and_then(|b| b.items.last())
                .map(|p| p.id)
            else {
                continue;
            };
            self.item_values(point, item);
            for id in &item.ids {
                self.placed.insert(id.clone(), Placed::Point { point });
            }
            for id in &item.inter_ids {
                self.placed
                    .insert(id.clone(), Placed::Intermediate { point });
            }
        }
        if let Some(s) = segment {
            if !self.run(Command::SetSegment {
                branch,
                segment: Some(s),
            }) {
                self.note("segment", About::Circuit(circuit));
            }
        }
        if let Some((dev, buttons)) = device {
            if !self.run(Command::SetDevice {
                branch,
                device: Some(dev.into()),
            }) {
                self.note("device_refused", About::Circuit(circuit));
            } else if self.doc.branch(branch).is_some_and(|b| b.has_buttons()) {
                let ok = self
                    .doc
                    .branch(branch)
                    .is_some_and(|b| b.buttons_ok(buttons));
                if !ok || !self.run(Command::SetButtons { branch, buttons }) {
                    self.note("buttons", About::Circuit(circuit));
                }
                for id in button_ids {
                    self.placed.insert(id.clone(), Placed::Button { branch });
                }
            } else if buttons > 0 {
                self.note("buttons", About::Circuit(circuit));
            }
        }
    }

    fn item_values(&mut self, point: Id, item: &Item) {
        let here = self.here();
        if item.quantity > 1
            && !self.run(Command::SetQuantity {
                point,
                quantity: item.quantity,
            })
        {
            self.notes.push(("quantity", here));
        }
        // Each socket of the file has its own box and its own place on the plan.
        if item.quantity > 1 && item.kind == "socket" {
            self.run(Command::SetSideBySide { point, on: false });
        }
        if item.per_box > 1 {
            self.run(Command::SetPerBox {
                point,
                per_box: item.per_box,
            });
        }
        if item.waterproof {
            self.run(Command::SetSocketOption {
                point,
                option: "waterproof".into(),
                on: true,
            });
        }
        if item.controlled {
            self.run(Command::SetSocketOption {
                point,
                option: "controlled".into(),
                on: true,
            });
        }
        if item.intermediates > 0 {
            self.run(Command::SetIntermediates {
                point,
                intermediates: item.intermediates,
            });
        }
        if !item.note.is_empty() {
            self.run(Command::SetNote {
                point,
                note: item.note.clone(),
            });
        }
    }

    /// What one node wired on the circuit's cable makes: a board device first when it has one.
    fn run_of(&mut self, n: &El) -> Run {
        match n.name.as_str() {
            "Drukknop" | "Relais" => {
                let mut buttons: u32 = 0;
                let mut ids = Vec::new();
                let mut cur = n;
                while cur.name == "Drukknop" {
                    buttons += number(cur.attr("Aantal")).filter(|&a| a > 0).unwrap_or(1);
                    ids.extend(cur.attr("Id").map(String::from));
                    match cur
                        .children()
                        .iter()
                        .find(|c| c.name == "Drukknop" || c.name == "Relais")
                    {
                        Some(next) => cur = next,
                        None => break,
                    }
                }
                if cur.name != "Relais" {
                    // Push-buttons with nothing they drive in the board.
                    self.note("push_button", self.here());
                    return Run {
                        items: self.series(cur.children(), false),
                        ..Run::default()
                    };
                }
                let device = match cur.attr("Type") {
                    Some("Minuterie") => "timer",
                    Some("Impulsschakelaar") => "teleswitch",
                    Some("Tijdschakelaar") => "time_switch",
                    _ => {
                        self.note("device", self.here());
                        "relay"
                    }
                };
                Run {
                    device: Some((device, buttons.min(255) as u8)),
                    segment: None,
                    items: self.series(cur.children(), false),
                    buttons: ids,
                }
            }
            "Leiding" => {
                let (cable, section_x10, (laying, in_conduit), _, _) =
                    self.cable_values(n, &command::SECTIONS_X10);
                if holds(n, &["Relais", "Drukknop"]) {
                    self.note("device_inside", self.here());
                }
                Run {
                    segment: Some(Segment {
                        cable,
                        section_x10,
                        laying,
                        in_conduit,
                        length_m: None,
                    }),
                    items: self.series(n.children(), false),
                    ..Run::default()
                }
            }
            _ => Run {
                items: self.node(n, false),
                ..Run::default()
            },
        }
    }

    /// The elements wired one after the other under a node: each child and what is under it, in order.
    fn series(&mut self, nodes: &[El], after_control: bool) -> Vec<Item> {
        let mut out = Vec::new();
        for n in nodes.iter().filter(|n| n.name != "Nota") {
            out.extend(self.node(n, after_control));
        }
        out
    }

    /// The element a node stands for, then what is wired after it. `after_control`: right under a control, where a
    /// socket is switched by it.
    fn node(&mut self, n: &El, after_control: bool) -> Vec<Item> {
        let note = self.notes_of(n);
        let mut item = match n.name.as_str() {
            "Schakelaar" => return self.switch(n, note),
            "Bewegingsdetector" => {
                let mut it = Item::new("control_detector");
                it.note = note;
                it.ids.extend(n.attr("Id").map(String::from));
                let mut out = vec![it];
                out.extend(self.series(n.children(), true));
                return out;
            }
            "Lichtpunt" => {
                let mut it = Item::new(light_kind(n));
                if n.attr("Type") == Some("TL")
                    && n.attr("AantalBuislampen").is_some_and(|a| a != "Een")
                {
                    self.note("tubes", self.here());
                }
                if let Some(q) = number(n.attr("Aantal")) {
                    if q > 8 {
                        self.note("quantity", self.here());
                    }
                    it.quantity = q.clamp(1, 8);
                }
                it.waterproof = n.yes("HalfWaterdicht");
                it
            }
            "Contactdoos" => {
                let mut it = Item::new("socket");
                it.per_box = match n.attr("Aantal") {
                    Some("Twee") => 2,
                    Some("Drie") => 3,
                    Some("Vier") => 4,
                    _ => 1,
                };
                it.waterproof = n.yes("HalfWaterdicht");
                it.controlled = after_control;
                it
            }
            "Toestel" => Item::new(self.appliance(n)),
            "Verwarmingstoestel" => Item::new("heater"),
            "Boiler" => {
                // A water heater with storage (G24) or without (G23): Trikker has one word for both.
                self.note("boiler", self.here());
                Item::new("boiler")
            }
            "Motor" => Item::new("motor"),
            "Transformator" => Item::new("transformer"),
            "Aftakkast" => Item::new("junction_box"),
            "Relais" | "Drukknop" => {
                // A board device under another element: the file wires it where Unifil cannot put it.
                self.note("device_inside", self.here());
                return self.series(n.children(), after_control);
            }
            "Leiding" => {
                self.note("cable_inside", self.here());
                return self.series(n.children(), after_control);
            }
            other => {
                self.note("unknown", About::Text(line(other, 30).0));
                return self.series(n.children(), after_control);
            }
        };
        item.note = note;
        item.ids.extend(n.attr("Id").map(String::from));
        let mut out = vec![item];
        out.extend(self.series(n.children(), false));
        out
    }

    /// A switch and what it switches. A chain of two-way switches (`Wissel`, then `Kruis` or other switches in
    /// between, then `Wissel`) is one two-way control with its intermediates.
    fn switch(&mut self, n: &El, note: String) -> Vec<Item> {
        let typ = n.attr("Type");
        if typ == Some("Wissel") {
            let mut cur = n;
            let mut inter: u32 = 0;
            let mut end = None;
            while let Some(next) = cur.children().iter().find(|c| c.name == "Schakelaar") {
                if next.attr("Type") == Some("Wissel") {
                    end = Some(next);
                    break;
                }
                inter += 1;
                cur = next;
            }
            let mut it = Item::new("control_two_way");
            it.note = note;
            it.ids.extend(n.attr("Id").map(String::from));
            let Some(end) = end else {
                // A two-way switch alone: read as a single switch.
                self.note("two_way_alone", self.here());
                let mut single = Item::new("control_switch");
                single.note = it.note;
                single.ids = it.ids;
                let mut out = vec![single];
                out.extend(self.series(n.children(), true));
                return out;
            };
            if inter > command::MAX_INTERMEDIATES as u32 {
                self.note("intermediates", self.here());
            }
            it.intermediates = inter.min(command::MAX_INTERMEDIATES as u32) as u8;
            it.ids.extend(end.attr("Id").map(String::from));
            // What hangs beside the chain on its first switches, then what the last one switches.
            let mut link = n;
            while !std::ptr::eq(link, end) {
                let next = link
                    .children()
                    .iter()
                    .find(|c| c.name == "Schakelaar")
                    .unwrap_or(end);
                if !std::ptr::eq(link, n) {
                    it.inter_ids.extend(link.attr("Id").map(String::from));
                }
                if link
                    .children()
                    .iter()
                    .any(|c| c.name != "Schakelaar" && c.name != "Nota")
                {
                    self.note("two_way_branch", self.here());
                }
                link = next;
            }
            let mut out = vec![it];
            out.extend(self.series(end.children(), true));
            return out;
        }
        let kind = match (
            n.attr("AantalPolen") == Some("Dubbelpolig"),
            n.yes("Dimmer"),
            n.yes("Trekschakelaar"),
        ) {
            (true, true, _) => "control_dimmer_bipolar",
            (true, false, _) => "control_bipolar",
            (false, true, _) => "control_dimmer",
            (false, false, true) => "control_pull",
            _ => "control_switch",
        };
        if typ == Some("Kruis") {
            self.note("intermediate_alone", self.here());
        } else if typ.is_some() {
            self.note("control", self.here());
        }
        let mut it = Item::new(kind);
        it.note = note;
        it.ids.extend(n.attr("Id").map(String::from));
        let mut out = vec![it];
        out.extend(self.series(n.children(), true));
        out
    }

    fn appliance(&mut self, n: &El) -> &'static str {
        match n.attr("Type") {
            Some("Wasmachine") => "washing_machine",
            Some("Droogkast") => "dryer",
            Some("Vaatwasmachine") => "dishwasher",
            Some("ElektrischeOven") => "oven",
            Some("Kookfornuis") => "cooker",
            Some("Koelkast") => "fridge",
            Some("Microgolfoven") => "microwave",
            Some("Diepvriezer") => "freezer",
            Some("Ventilator") => "fan",
            Some(other) => {
                self.note("appliance", About::Text(line(other, 30).0));
                "appliance"
            }
            None => "appliance",
        }
    }

    /// The notes written on a node, joined on one line and cut to the length of a note.
    fn notes_of(&mut self, n: &El) -> String {
        let texts: Vec<&str> = n
            .children()
            .iter()
            .filter(|c| c.name == "Nota")
            .filter_map(|c| c.attr("Tekst"))
            .filter(|t| !t.trim().is_empty())
            .collect();
        if texts.is_empty() {
            return String::new();
        }
        let (note, cut) = line(&texts.join(" · "), MAX_NOTE_CHARS);
        if cut {
            self.note("note_cut", self.here());
        }
        note
    }

    // ------------------------------------------------------------ end

    /// The differentials of the empty document go when nothing was put on them.
    fn finish(&mut self) {
        let [head, child] = self.defaults;
        let used = |doc: &Document, d: Id| {
            doc.circuits.iter().any(|c| c.differential == d)
                || doc.differentials.iter().any(|x| x.parent == Some(d))
        };
        if !used(&self.doc, child) {
            self.run(Command::RemoveDifferential {
                differential: child,
            });
        }
        if !used(&self.doc, head) {
            self.run(Command::RemoveDifferential { differential: head });
        }
    }

    /// The report, one line per code in the order first met, its circuits by their letters.
    fn report(&self) -> Vec<Note> {
        let letters: BTreeMap<Id, String> = labels::compute(&self.doc).circuits;
        let mut out: Vec<Note> = Vec::new();
        for (code, about) in &self.notes {
            let item = match about {
                About::Nothing => None,
                About::Circuit(id) => letters.get(id).cloned(),
                About::Text(t) => Some(t.clone()),
            };
            let n = match out.iter_mut().position(|n| n.code == *code) {
                Some(k) => &mut out[k],
                None => {
                    out.push(Note {
                        code,
                        items: vec![],
                    });
                    out.last_mut().expect("just pushed")
                }
            };
            if let Some(item) = item.filter(|i| !i.is_empty()) {
                if !n.items.contains(&item) {
                    n.items.push(item);
                }
            }
        }
        out
    }
}

/// A breaker that carries a board of its own (`Verdeelbord`) and no cable: a differential, or a main breaker.
fn is_differential(el: &El) -> bool {
    let kids = el.children();
    kids.iter().any(|c| c.name == "Verdeelbord") && !kids.iter().any(|c| c.name == "Leiding")
}

fn rcd_type(s: Option<&str>) -> Option<DifferentialType> {
    match s.map(|s| s.trim().trim_start_matches("Type").trim()) {
        Some("A") | None => Some(DifferentialType::A),
        Some("B") => Some(DifferentialType::B),
        Some("F") => Some(DifferentialType::F),
        Some(_) => None,
    }
}

fn light_kind(n: &El) -> &'static str {
    if n.yes("Wandverlichting") {
        return "wall_light";
    }
    match n.attr("Type") {
        Some("Spot") => "spot",
        Some("LEDStrip") => "led_strip",
        Some("TL") => "fluorescent",
        Some("Signalisatielamp") => "beacon",
        _ => "light",
    }
}

/// Identical sockets one after the other become one socket with their number, as Unifil draws them: Trikker
/// writes one node per box. A socket followed by an appliance keeps it.
fn merge_sockets(items: &mut Vec<Item>) {
    let mut out: Vec<Item> = Vec::with_capacity(items.len());
    for it in items.drain(..) {
        if let Some(last) = out.last_mut() {
            let same = |a: &Item, b: &Item| {
                a.kind == "socket"
                    && a.per_box == b.per_box
                    && a.waterproof == b.waterproof
                    && a.controlled == b.controlled
                    && a.note.is_empty()
                    && b.note.is_empty()
            };
            if it.kind == "socket" && same(last, &it) && last.quantity < 8 {
                last.quantity += 1;
                last.ids.extend(it.ids);
                continue;
            }
        }
        out.push(it);
    }
    *items = out;
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    #[test]
    fn the_reader_takes_attributes_entities_and_nesting() {
        let el = parse("\u{feff}<?xml version=\"1.0\"?>\n<!-- c --><A x=\"1 &amp; 2\" y='&#233;&#xE9;'><B/><C>t&lt;u</C></A>").unwrap();
        assert_eq!(el.name, "A");
        assert_eq!(el.attr("x"), Some("1 & 2"));
        assert_eq!(el.attr("y"), Some("éé"));
        assert_eq!(el.kids.len(), 2);
        assert_eq!(el.text_of("C"), Some("t<u"));
    }

    #[test]
    fn the_reader_refuses_what_it_does_not_read() {
        for bad in [
            "<!DOCTYPE x [<!ENTITY a \"b\">]><A>&a;</A>",
            "<A>&a;</A>",
            "<A><B></A>",
            "<A>",
            "<A/><B/>",
            "text",
            "",
            "<A x=1/>",
            "<A x=\"<\"/>",
        ] {
            assert_eq!(parse(bad), Err(CoreError::NotATrikkerFile), "{bad}");
        }
        let deep = "<A>".repeat(MAX_DEPTH + 1) + &"</A>".repeat(MAX_DEPTH + 1);
        assert_eq!(parse(&deep), Err(CoreError::FileTooLarge));
    }

    #[test]
    fn sections_read_with_a_comma_or_a_point() {
        assert_eq!(tenths("2,5"), Some(25));
        assert_eq!(tenths("2.5"), Some(25));
        assert_eq!(tenths("10"), Some(100));
        assert_eq!(tenths("x"), None);
    }

    /// A small installation written by hand in the way of a Trikker 2.0.2.0 file (no data of any real file): street
    /// cable, meter, a 300 mA head with a circuit of sockets, a 30 mA under it with a lighting circuit (two-way
    /// chain with one intermediate, a switch and a socket it switches), a 10 mA under that one (a third level), a
    /// teleswitch with three push-buttons, a timer, a radiator plugged into a socket, a section written "2.5".
    pub(crate) const SAMPLE: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<Document xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" Version="2.0.2.0" Datum="2026-12-13T10:00:00+01:00" Taal="fr">
  <Installateur Naam="Installateur Exemple" Bijschrift="Schéma dessiné par: ">
    <Adres>
      <Straat>Rue de l'Essai</Straat>
      <Land>Belgique</Land>
    </Adres>
  </Installateur>
  <Controleorganisme Naam="Organisme">
    <Adres />
  </Controleorganisme>
  <Klant Naam="Client &amp; Fils" PlaatsInstallatie="Adresse">
    <Adres><Land>België</Land></Adres>
    <Werfadres><Gemeente>Namur</Gemeente><Land>Belgique</Land></Werfadres>
  </Klant>
  <Gebruiker Naam="Installateur Exemple" />
  <Grondplan />
  <EmbeddedFileContents />
  <RootNodes>
    <StartNode Id="1">
      <Children>
        <Leiding Id="2" GeleiderType="EXVB" GeleiderDoorsnede="10" AantalGeleiders="4" Beschermingsgeleider="Nee" Plaatsing="Ondergronds">
          <Children>
            <Teller Id="3">
              <Children>
                <Leiding Id="4" GeleiderType="XVB" Brandklasse="Cca" GeleiderDoorsnede="10" AantalGeleiders="4" Beschermingsgeleider="Nee" Plaatsing="OpWand">
                  <Children>
                    <AutomatischeSchakelaar Id="5" StartSubkring="Automatisch" VerliesStroomsterkte="300" VerliesstroomschakelaarType="Type A" NominaleStroomsterkte="40">
                      <Children>
                        <Verdeelbord Id="6">
                          <Children>
                            <AutomatischeSchakelaar Id="7" NaamKring="Prises" StartSubkring="Automatisch" Kortsluitstroom="3000" NominaleStroomsterkte="20" Uitschakelcurve="C">
                              <Children>
                                <Leiding Id="8" GeleiderType="XVB" Brandklasse="Cca" GeleiderDoorsnede="2,5" InBuis="Ja" AantalGeleiders="3" Plaatsing="InWand" MateriaalKarakteristiek="ICTA">
                                  <Children>
                                    <Contactdoos Id="9" Width="9" Aantal="Twee" />
                                    <Contactdoos Id="10" Width="9" Aantal="Twee" />
                                    <Contactdoos Id="11" Width="6">
                                      <Children>
                                        <Verwarmingstoestel Id="12" />
                                        <Nota Id="13" Width="10" Height="10" Tekst="Salle de bain" />
                                      </Children>
                                    </Contactdoos>
                                  </Children>
                                </Leiding>
                              </Children>
                              <Width>14</Width>
                            </AutomatischeSchakelaar>
                            <AutomatischeSchakelaar Id="20" NaamKring="RDC" StartSubkring="Automatisch" VerliesStroomsterkte="30" VerliesstroomschakelaarType="Type A" NominaleStroomsterkte="40">
                              <Children>
                                <Verdeelbord Id="21">
                                  <Children>
                                    <AutomatischeSchakelaar Id="22" StartSubkring="Automatisch" Kortsluitstroom="10000" NominaleStroomsterkte="16" Uitschakelcurve="B">
                                      <Children>
                                        <Leiding Id="23" GeleiderType="VOB" GeleiderDoorsnede="2.5" InBuis="Ja" AantalGeleiders="3" Plaatsing="InWand">
                                          <Children>
                                            <Schakelaar Id="24" Type="Wissel">
                                              <Children>
                                                <Schakelaar Id="25" Type="Kruis">
                                                  <Children>
                                                    <Schakelaar Id="26" Type="Wissel">
                                                      <Children>
                                                        <Lichtpunt Id="27" Aantal="2" />
                                                      </Children>
                                                    </Schakelaar>
                                                  </Children>
                                                </Schakelaar>
                                              </Children>
                                            </Schakelaar>
                                            <Schakelaar Id="28" AantalPolen="Dubbelpolig">
                                              <Children>
                                                <Contactdoos Id="29" Width="6" HalfWaterdicht="Ja" />
                                              </Children>
                                            </Schakelaar>
                                            <Drukknop Id="30" Aantal="3">
                                              <Children>
                                                <Relais Id="31" Type="Impulsschakelaar">
                                                  <Children>
                                                    <Lichtpunt Id="32" Type="Spot" />
                                                  </Children>
                                                </Relais>
                                              </Children>
                                            </Drukknop>
                                            <Drukknop Id="33">
                                              <Children>
                                                <Relais Id="34" Type="Minuterie">
                                                  <Children>
                                                    <Lichtpunt Id="35" HalfWaterdicht="Ja" />
                                                  </Children>
                                                </Relais>
                                              </Children>
                                            </Drukknop>
                                          </Children>
                                        </Leiding>
                                      </Children>
                                    </AutomatischeSchakelaar>
                                    <AutomatischeSchakelaar Id="40" StartSubkring="Automatisch" VerliesStroomsterkte="10" VerliesstroomschakelaarType="Type A" NominaleStroomsterkte="40">
                                      <Children>
                                        <Verdeelbord Id="41">
                                          <Children>
                                            <AutomatischeSchakelaar Id="42" StartSubkring="Automatisch" Kortsluitstroom="3000" NominaleStroomsterkte="20" Uitschakelcurve="C">
                                              <Children>
                                                <Leiding Id="43" GeleiderType="XVB" GeleiderDoorsnede="2,5" AantalGeleiders="3" Plaatsing="InWand">
                                                  <Children>
                                                    <Contactdoos Id="44" Width="6" />
                                                  </Children>
                                                </Leiding>
                                              </Children>
                                            </AutomatischeSchakelaar>
                                          </Children>
                                        </Verdeelbord>
                                      </Children>
                                    </AutomatischeSchakelaar>
                                  </Children>
                                </Verdeelbord>
                              </Children>
                            </AutomatischeSchakelaar>
                            <Aardingsstrip Id="50"><Children><Aarding Id="51" /></Children></Aardingsstrip>
                          </Children>
                        </Verdeelbord>
                      </Children>
                      <Width>20</Width>
                    </AutomatischeSchakelaar>
                  </Children>
                </Leiding>
              </Children>
            </Teller>
          </Children>
        </Leiding>
      </Children>
    </StartNode>
    <StartNode Id="60"><Children><Nota Id="61" Tekst="Cuisine" TekstGrootte="4" /></Children></StartNode>
  </RootNodes>
</Document>"#;

    fn codes(notes: &[Note]) -> Vec<&str> {
        notes.iter().map(|n| n.code).collect()
    }

    #[test]
    fn a_fourth_level_of_differentials_goes_beside_the_third_and_is_reported() {
        let fourth = r#"<AutomatischeSchakelaar Id="90" StartSubkring="Automatisch" VerliesStroomsterkte="10" VerliesstroomschakelaarType="Type A" NominaleStroomsterkte="25"><Children><Verdeelbord Id="91"><Children><AutomatischeSchakelaar Id="92" StartSubkring="Automatisch" Kortsluitstroom="3000" NominaleStroomsterkte="16" Uitschakelcurve="C"><Children><Leiding Id="93" GeleiderType="XVB" GeleiderDoorsnede="2,5" AantalGeleiders="3" Plaatsing="InWand"><Children><Contactdoos Id="94" Width="6" /></Children></Leiding></Children></AutomatischeSchakelaar></Children></Verdeelbord></Children></AutomatischeSchakelaar>"#;
        let text = SAMPLE.replacen(
            r#"<AutomatischeSchakelaar Id="42" "#,
            &format!(r#"{fourth}<AutomatischeSchakelaar Id="42" "#),
            1,
        );
        let (doc, notes) = read(&text).unwrap();
        file::validate(&doc).unwrap();
        let [_, rdc, ten, extra] = [0, 1, 2, 3].map(|i| &doc.differentials[i]);
        assert_eq!(doc.differential_depth(ten.id), 3);
        // Under the 30 mA, beside the 10 mA it was written under; its circuit stays on it.
        assert_eq!((extra.parent, extra.rating_a), (Some(rdc.id), 25));
        assert!(doc.circuits.iter().any(|c| c.differential == extra.id));
        assert!(codes(&notes).contains(&"differential_depth"));
    }

    #[test]
    fn a_trikker_file_becomes_a_project() {
        let (doc, notes) = read(SAMPLE).unwrap();
        file::validate(&doc).unwrap();
        // Title block; the Belgian country is Unifil's default and stays empty.
        assert_eq!(doc.meta.responsible, "Installateur Exemple");
        assert_eq!(doc.meta.responsible_street, "Rue de l'Essai");
        assert_eq!(doc.meta.responsible_country, "");
        assert_eq!(doc.meta.client, "Client & Fils");
        assert_eq!(doc.meta.organism, "Organisme");
        assert_eq!(doc.meta.city, "Namur");
        // Supply.
        assert_eq!(doc.supply.cable, "XVB");
        assert_eq!(doc.supply.section_x10, 100);
        assert_eq!(doc.supply.fire_class.as_deref(), Some("Cca"));
        assert_eq!(doc.supply.laying, "surface");
        let street = doc.supply.street.as_ref().unwrap();
        assert_eq!(
            (street.cable.as_str(), street.laying.as_str()),
            ("EXVB", "buried")
        );
        // Differentials: the 300 mA head, the 30 mA under it, the 10 mA under that one (three levels, as written).
        let ds: Vec<(u32, usize, &str)> = doc
            .differentials
            .iter()
            .map(|d| {
                (
                    d.sensitivity_ma,
                    doc.differential_depth(d.id),
                    d.name.as_str(),
                )
            })
            .collect();
        assert_eq!(ds, vec![(300, 1, ""), (30, 2, "RDC"), (10, 3, "")]);
        assert!(!codes(&notes).contains(&"differential_depth"));
        // Circuits.
        assert_eq!(doc.circuits.len(), 3);
        let sockets = &doc.circuits[0];
        assert_eq!(
            (
                sockets.name.as_str(),
                sockets.breaker_a,
                sockets.laying.as_str(),
                sockets.in_conduit,
                sockets.conduit.as_deref()
            ),
            ("Prises", 20, "embedded", true, Some("icta"))
        );
        assert_eq!(sockets.section_x10, 25);
        // Two identical double sockets become one socket x2; the radiator stays plugged into its socket.
        let items: Vec<(&str, u32, u8)> = sockets
            .branches
            .iter()
            .flat_map(|b| {
                b.items
                    .iter()
                    .map(|p| (p.kind.as_str(), p.quantity, p.per_box))
            })
            .collect();
        assert_eq!(
            items,
            vec![("socket", 2, 2), ("socket", 1, 1), ("heater", 1, 1)]
        );
        let br = &sockets.branches[0];
        assert!(matches!(br.roles()[2], Role::Plugged { .. }));
        assert_eq!(br.items[1].note, "Salle de bain");
        // The lighting circuit: "2.5" read as 2.5 mm², 10 kA, curve B.
        let light = &doc.circuits[1];
        assert_eq!(
            (light.section_x10, light.breaking_ka_x10, light.curve),
            (25, 100, Curve::B)
        );
        let kinds: Vec<Vec<&str>> = light
            .branches
            .iter()
            .map(|b| b.items.iter().map(|p| p.kind.as_str()).collect())
            .collect();
        assert_eq!(
            kinds,
            vec![
                vec!["control_two_way", "light"],
                vec!["control_bipolar", "socket"],
                vec!["spot"],
                vec!["light"]
            ]
        );
        assert_eq!(light.branches[0].items[0].intermediates, 1);
        assert_eq!(light.branches[0].items[1].quantity, 2);
        let switched = &light.branches[1].items[1];
        assert!(
            switched.controlled && switched.waterproof,
            "a socket under a switch is switched by it"
        );
        assert_eq!(
            (
                light.branches[2].device.as_deref(),
                light.branches[2].buttons
            ),
            (Some("teleswitch"), 3)
        );
        assert_eq!(
            (
                light.branches[3].device.as_deref(),
                light.branches[3].buttons
            ),
            (Some("timer"), 1)
        );
        assert!(light.branches[3].items[0].waterproof);
        // Nothing of the plan is read: every point is still to place.
        assert!(doc.floors.iter().all(|f| f.placements.is_empty()));
        assert!(codes(&notes).contains(&"network"));
    }

    /// The plan of `SAMPLE`: a ground floor of 4 m by 3 m with a partition, a door, a window, a zone, a WC and a
    /// stair, and the symbols of the installation; an upper floor with the name of a room and the board.
    const PLAN: &str = r#"<Grondplan><Pages>
  <GrondplanPage Id="p1"><Muren /><GrondplanElementen>
    <Muur><P1 X="0" Y="0" /><P2 X="4000" Y="0" /></Muur>
    <Muur><P1 X="4000" Y="0" /><P2 X="4000" Y="3000" /></Muur>
    <Muur><P1 X="4000" Y="3000" /><P2 X="0" Y="3000" /></Muur>
    <Muur><P1 X="0" Y="3000" /><P2 X="0" Y="0" /></Muur>
    <Muur><P1 X="2000" Y="0" /><P2 X="2000" Y="3000" /></Muur>
    <Deur Type="LinksDraaiend" Gespiegeld="Ja"><P1 X="500" Y="3000" /><P2 X="1300" Y="3000" /></Deur>
    <Raam><P1 X="2500" Y="0" /><P2 X="3500" Y="0" /></Raam>
    <Raam><P1 X="9000" Y="9000" /><P2 X="9500" Y="9000" /></Raam>
    <Vlak Breedte="1000" Hoek="-90" Hoogte="600" Transparantie="50"><Center X="1000" Y="1000" /><KleurAsInt>-9226747</KleurAsInt></Vlak>
    <Figuur Breedte="400" Hoek="180" Hoogte="650" FileName="03_02_wc.png" ImageAsBase64="AAAA"><Center X="3000" Y="2500" /></Figuur>
    <Figuur Breedte="400" Hoek="0" Hoogte="400" FileName="99_plante.png"><Center X="3000" Y="1500" /></Figuur>
    <Trap Breedte="900"><P1 X="1000" Y="2500" /><P2 X="1000" Y="500" /></Trap>
  </GrondplanElementen><GrondplanNodes>
    <GrondplanNode><NodeId>9</NodeId><Position X="300" Y="300" /><Rotation>0</Rotation></GrondplanNode>
    <GrondplanNode><NodeId>10</NodeId><Position X="600" Y="300" /><Rotation>1.5707964</Rotation></GrondplanNode>
    <GrondplanNode><NodeId>24</NodeId><Position X="2200" Y="300" /><Rotation>0</Rotation></GrondplanNode>
    <GrondplanNode><NodeId>25</NodeId><Position X="2200" Y="1500" /><Rotation>0</Rotation></GrondplanNode>
    <GrondplanNode><NodeId>26</NodeId><Position X="2200" Y="2700" /><Rotation>3.1415927</Rotation></GrondplanNode>
    <GrondplanNode><NodeId>27</NodeId><Position X="3000" Y="1000" /><Rotation>0</Rotation></GrondplanNode>
    <GrondplanNode><NodeId>27</NodeId><Position X="3000" Y="2000" /><Rotation>0</Rotation></GrondplanNode>
    <GrondplanNode><NodeId>30</NodeId><Position X="1500" Y="2800" /><Rotation>0</Rotation></GrondplanNode>
    <GrondplanNode><NodeId>50</NodeId><Position X="100" Y="100" /><Rotation>0</Rotation></GrondplanNode>
    <GrondplanNode><NodeId>gone</NodeId><Position X="100" Y="100" /><Rotation>0</Rotation></GrondplanNode>
  </GrondplanNodes></GrondplanPage>
  <GrondplanPage Id="p2"><Muren /><GrondplanElementen /><GrondplanNodes>
    <GrondplanNode><NodeId>61</NodeId><Position X="1000" Y="1000" /><Rotation>0</Rotation></GrondplanNode>
    <GrondplanNode><NodeId>62</NodeId><Position X="500" Y="500" /><Rotation>0</Rotation></GrondplanNode>
  </GrondplanNodes></GrondplanPage>
</Pages></Grondplan>"#;

    #[test]
    fn the_plan_of_a_trikker_file_is_read_into_levels() {
        let text = SAMPLE.replace("<Grondplan />", PLAN).replace(r#"<Nota Id="61" Tekst="Cuisine" TekstGrootte="4" />"#, r#"<Nota Id="61" Tekst="Cuisine&#xA;" TekstGrootte="4" /><VerdeelbordGrondplan Id="62" />"#);
        let (doc, notes) = read(&text).unwrap();
        let floors: Vec<&str> = doc.floors.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(floors, vec!["", "+1"]);
        let ground = &doc.floors[0];
        // Millimetres become centimetres; the four sides are outside walls, the partition is not.
        assert_eq!(ground.walls.len(), 5);
        assert_eq!(
            ground
                .walls
                .iter()
                .filter(|w| w.kind == WallKind::Exterior)
                .count(),
            4
        );
        assert_eq!(
            (ground.walls[4].x1, ground.walls[4].y2, ground.walls[4].kind),
            (200, 300, WallKind::Partition)
        );
        let door = ground
            .openings
            .iter()
            .find(|o| o.kind == OpeningKind::Door)
            .unwrap();
        assert_eq!((door.wall, door.width_cm), (ground.walls[2].id, 80));
        assert_eq!(
            door.at,
            400 - 130,
            "measured from the start of its wall, which runs the other way"
        );
        assert_eq!(door.flip & 2, 2, "turned to the other side");
        let window = ground
            .openings
            .iter()
            .find(|o| o.kind == OpeningKind::Window)
            .unwrap();
        assert_eq!(
            (window.wall, window.at, window.width_cm),
            (ground.walls[0].id, 250, 100)
        );
        assert_eq!(ground.openings.len(), 2, "a window on no wall is left out");
        assert_eq!(
            (
                ground.zones[0].width_cm,
                ground.zones[0].depth_cm,
                ground.zones[0].angle
            ),
            (100, 60, 270)
        );
        assert_eq!(
            ground
                .furniture
                .iter()
                .map(|f| (f.kind.as_str(), f.width_cm, f.depth_cm, f.angle))
                .collect::<Vec<_>>(),
            vec![("wc", 40, 65, 180)]
        );
        assert_eq!(
            (
                ground.stairs[0].x,
                ground.stairs[0].y,
                ground.stairs[0].width_cm,
                ground.stairs[0].length_cm,
                ground.stairs[0].angle
            ),
            (100, 150, 90, 200, 0)
        );
        // Symbols: the two merged sockets on their one point, the two ends of the two-way chain and its intermediate,
        // the two lamps, a push-button; the board upstairs.
        let count = |what: fn(&Placed) -> bool| {
            doc.floors
                .iter()
                .flat_map(|f| &f.placements)
                .filter(|p| what(&p.what))
                .count()
        };
        assert_eq!(count(|p| matches!(p, Placed::Intermediate { .. })), 1);
        assert_eq!(count(|p| matches!(p, Placed::Button { .. })), 1);
        assert_eq!(count(|p| matches!(p, Placed::Point { .. })), 6);
        assert_eq!(
            doc.floors[1]
                .placements
                .iter()
                .map(|p| p.what)
                .collect::<Vec<_>>(),
            vec![Placed::Board {
                board: doc.main_board()
            }]
        );
        let sockets = ground.placements.iter().find(|p| p.x == 60).unwrap();
        assert_eq!(sockets.angle, 90);
        let socket = match sockets.what {
            Placed::Point { point } => doc.point(point).unwrap(),
            _ => panic!("a point"),
        };
        assert_eq!((socket.kind.as_str(), socket.quantity), ("socket", 2));
        assert_eq!(
            doc.floors[1]
                .rooms
                .iter()
                .map(|r| (r.name.as_str(), r.x, r.y))
                .collect::<Vec<_>>(),
            vec![("Cuisine", 100, 100)]
        );
        let c = codes(&notes);
        for code in [
            "plan",
            "wall_kind",
            "door_swing",
            "stair",
            "furniture",
            "floor_name",
            "plan_opening",
            "plan_figure",
            "plan_skipped",
        ] {
            assert!(c.contains(&code), "{code} in {c:?}");
        }
        assert!(notes
            .iter()
            .any(|n| n.code == "plan_skipped" && n.items == vec!["Aardingsstrip".to_string()]));
        assert!(notes
            .iter()
            .any(|n| n.code == "plan_figure" && n.items == vec!["99_plante.png".to_string()]));
    }

    #[test]
    fn a_plan_written_for_trikker_reads_back() {
        let text = SAMPLE.replace("<Grondplan />", PLAN).replace(
            r#"<Nota Id="61" Tekst="Cuisine" TekstGrootte="4" />"#,
            r#"<Nota Id="61" Tekst="Cuisine" TekstGrootte="4" /><VerdeelbordGrondplan Id="62" />"#,
        );
        let (doc, _) = read(&text).unwrap();
        let (xml, _) = crate::trikker::export(
            &doc,
            &crate::picture::Pictures::new(),
            &crate::dossier::Texts::new(),
            "2026-12-13T10:00:00+01:00",
            "fr",
        );
        let (again, _) = read(&xml).unwrap();
        // The export moves the plan to its own origin: compared by sizes, not by place.
        let shape = |d: &Document| {
            d.floors
                .iter()
                .map(|f| {
                    let walls: Vec<_> = f
                        .walls
                        .iter()
                        .map(|w| (crate::plan::length_cm(w.x1, w.y1, w.x2, w.y2), w.kind))
                        .collect();
                    let openings: Vec<_> = f
                        .openings
                        .iter()
                        .map(|o| (o.kind, o.at, o.width_cm, o.flip))
                        .collect();
                    let stairs: Vec<_> = f
                        .stairs
                        .iter()
                        .map(|s| (s.width_cm, s.length_cm, s.angle))
                        .collect();
                    let rooms: Vec<_> = f.rooms.iter().map(|r| r.name.clone()).collect();
                    let mut symbols: Vec<_> = f
                        .placements
                        .iter()
                        .map(|p| (std::mem::discriminant(&p.what), p.angle))
                        .collect();
                    symbols.sort_by_key(|s| s.1);
                    (
                        walls,
                        openings,
                        stairs,
                        rooms,
                        symbols,
                        f.zones
                            .iter()
                            .map(|z| (z.width_cm, z.depth_cm, z.angle))
                            .collect::<Vec<_>>(),
                    )
                })
                .collect::<Vec<_>>()
        };
        let (mut want, got) = (shape(&doc), shape(&again));
        // A piece of furniture goes to Trikker as a grey zone.
        want[0].5.push((40, 65, 180));
        assert_eq!(got, want);
    }

    #[test]
    fn a_plan_drawn_left_of_zero_is_moved_onto_the_plan() {
        let plan = r#"<Grondplan><Pages><GrondplanPage Id="p"><GrondplanElementen>
            <Muur><P1 X="-2000" Y="-1000" /><P2 X="1000" Y="-1000" /></Muur>
          </GrondplanElementen></GrondplanPage></Pages></Grondplan>"#;
        let (doc, _) = read(&SAMPLE.replace("<Grondplan />", plan)).unwrap();
        let w = &doc.floors[0].walls[0];
        assert_eq!((w.x1, w.y1, w.x2, w.y2), (50, 50, 350, 50));
    }

    #[test]
    fn a_project_written_for_trikker_reads_back() {
        let (doc, _) = read(SAMPLE).unwrap();
        let (xml, _) = crate::trikker::export(
            &doc,
            &crate::picture::Pictures::new(),
            &crate::dossier::Texts::new(),
            "2026-12-13T10:00:00+01:00",
            "fr",
        );
        let (again, _) = read(&xml).unwrap();
        // Circuits compared in any order: Trikker writes the differentials under a differential before its circuits.
        let shape = |d: &Document| {
            let mut all: Vec<_> = d
                .circuits
                .iter()
                .map(|c| {
                    (
                        c.breaker_a,
                        c.section_x10,
                        c.cable.clone(),
                        c.laying.clone(),
                        c.branches
                            .iter()
                            .flat_map(|b| {
                                b.items
                                    .iter()
                                    .map(|p| (p.kind.clone(), p.quantity, p.per_box))
                            })
                            .collect::<Vec<_>>(),
                    )
                })
                .collect();
            all.sort();
            all
        };
        assert_eq!(shape(&again), shape(&doc));
        let sens = |d: &Document| {
            d.differentials
                .iter()
                .map(|x| (x.sensitivity_ma, x.parent.is_some()))
                .collect::<Vec<_>>()
        };
        assert_eq!(sens(&again), sens(&doc));
    }

    #[test]
    fn a_buried_cable_in_a_conduit_goes_to_trikker_and_back_with_both() {
        let (mut doc, _) = read(SAMPLE).unwrap();
        let id = doc.circuits[0].id;
        crate::command::apply(
            &mut doc,
            &Command::SetLaying {
                circuit: id,
                laying: "buried".into(),
            },
        )
        .unwrap();
        crate::command::apply(
            &mut doc,
            &Command::SetInConduit {
                circuit: id,
                on: true,
            },
        )
        .unwrap();
        let (xml, _) = crate::trikker::export(
            &doc,
            &crate::picture::Pictures::new(),
            &crate::dossier::Texts::new(),
            "2026-12-13T10:00:00+01:00",
            "fr",
        );
        assert!(
            xml.lines()
                .any(|l| l.contains("InBuis=\"Ja\"") && l.contains("Plaatsing=\"Ondergronds\"")),
            "two settings, as in Trikker"
        );
        let (again, _) = read(&xml).unwrap();
        assert!(
            again
                .circuits
                .iter()
                .any(|c| c.laying == "buried" && c.in_conduit),
            "the conduit of a buried cable is no longer lost"
        );
    }

    #[test]
    fn what_is_not_a_trikker_file_is_refused() {
        assert_eq!(
            read("{\"app\":\"unifil\"}").unwrap_err(),
            CoreError::NotATrikkerFile
        );
        assert_eq!(
            read("<Document><RootNodes/></Document>").unwrap_err(),
            CoreError::NotATrikkerFile
        );
        assert_eq!(read("<Other><RootNodes><StartNode><Children><Teller/></Children></StartNode></RootNodes></Other>").unwrap_err(), CoreError::NotATrikkerFile);
        let truncated = &SAMPLE[..SAMPLE.len() / 2];
        assert_eq!(read(truncated).unwrap_err(), CoreError::NotATrikkerFile);
        let huge = " ".repeat(file::MAX_FILE_BYTES + 1);
        assert_eq!(read(&huge).unwrap_err(), CoreError::FileTooLarge);
    }
}
