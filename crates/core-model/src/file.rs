//! The `.unifil` file: the document as UTF-8 JSON in a small envelope, identical on both targets.
//! The core only turns a document into text and back; reading and writing the disk is the shell's job.
//! Everything read here is untrusted: it is checked against the same limits as the commands
//! before the engine accepts it. Format and decisions: `docs/adr/0003-fichier-unifil.md`.
//! A personal template ("modèle personnel") uses the same envelope with `kind` and `name`, and no title
//! block: `docs/adr/0007-modeles-personnels.md`.

use std::collections::{BTreeMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::catalog;
use crate::command::{
    length_ok, segment_ok, supply_ok, CoreError, BREAKERS_A, BREAKING_KA_X10, CONDUCTORS,
    DIFF_RATINGS_A, MAX_BOARDS, MAX_BOARD_DEPTH, MAX_DIFFERENTIAL_DEPTH, RCBO_SENSITIVITIES_MA,
    SECTIONS_X10, SENSITIVITIES_MA,
};
use crate::model::{
    Board, Branch, Circuit, Document, Floor, Id, Meta, Placed, Point, Upstream, ADDRESS_FIELDS,
    FORMAT_VERSION, MAX_BOARD_NAME, MAX_ITEMS, META_FIELDS,
};
use crate::picture::{self, Pictures};
use crate::plan;

/// Marks a Unifil file, so that another JSON file is refused with a clear message.
pub const APP: &str = "unifil";
/// Largest file the core accepts. The reference project (400 points) weighs about 150 kB; the pictures under the
/// plan (`picture::MAX_PICTURES_B64`) take most of the rest.
pub const MAX_FILE_BYTES: usize = 40 * 1024 * 1024;
/// `kind` of a personal template file. A project file has no `kind`.
pub const TEMPLATE_KIND: &str = "template";
/// Largest personal template. A template is read at every listing of the home screen, so it is bounded far below
/// a project file; the reference project (400 points) weighs about 150 kB.
pub const MAX_TEMPLATE_BYTES: usize = 1024 * 1024;
/// Longest name of a personal template, like a circuit name.
pub const MAX_TEMPLATE_NAME: usize = 60;
/// Oldest format that can be read. Formats 1 to 3 only ever lived in the prototype's browser storage.
/// Format 4 lacks the socket options: `serde` gives them their defaults, so no rewriting is needed.
/// Formats 4 and 5 have no position plan: `upgrade` gives them one empty level.
/// Formats 4 to 6 have one board, not written: `upgrade` writes it and puts everything in it.
/// Formats 4 to 10 write the address of the installation on one line: `upgrade` shares it out.
pub const OLDEST_FORMAT: u32 = 4;

// Bounds far above a real house (reference project: 3 boards, 40 circuits, 400 points),
// so that a crafted file cannot make the app slow or exhaust its memory.
const MAX_DIFFERENTIALS: usize = 64;
pub(crate) const MAX_CIRCUITS: usize = 500;
/// Elements of the installation, controls included: format 16 may add a switch before each light of an older file.
pub(crate) const MAX_POINTS: usize = 10_000;
const MAX_ID: Id = 1_000_000_000;

#[derive(Serialize)]
struct FileOut<'a> {
    app: &'static str,
    format: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    kind: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<&'a str>,
    document: &'a Document,
    /// The pictures under the levels (format 13), in base64 by key: only those a level shows.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pictures: BTreeMap<&'a str, &'a str>,
}

#[derive(Deserialize)]
struct FileIn {
    app: String,
    format: u32,
    #[serde(default)]
    kind: Option<String>,
    #[serde(default)]
    name: Option<String>,
    document: serde_json::Value,
    #[serde(default)]
    pictures: BTreeMap<String, String>,
}

/// The file content for `doc`, without pictures. Indented so that a file stays readable and diffable.
pub fn write(doc: &Document) -> String {
    write_project(doc, &Pictures::new())
}

/// The file content for `doc` with the pictures it shows (levels and title-block logo), and only those.
pub fn write_project(doc: &Document, pictures: &Pictures) -> String {
    let used: BTreeMap<&str, &str> = doc
        .pictures()
        .into_iter()
        .filter_map(|(key, _, _)| {
            pictures
                .get_key_value(key)
                .map(|(k, p)| (k.as_str(), p.data.as_str()))
        })
        .collect();
    let out = FileOut {
        app: APP,
        format: FORMAT_VERSION,
        kind: None,
        name: None,
        document: doc,
        pictures: used,
    };
    serde_json::to_string_pretty(&out).expect("a document always serialises")
}

/// Reads a file written by `write` (this version or an older readable one) and checks it.
/// A personal template is not a project: it is refused here and read by `read_template`.
pub fn read(text: &str) -> Result<Document, CoreError> {
    read_project(text).map(|(doc, _)| doc)
}

/// Like `read`, with the pictures under the levels, each checked again (`picture::check`).
pub fn read_project(text: &str) -> Result<(Document, Pictures), CoreError> {
    let file = envelope(text)?;
    if file.kind.is_some() {
        return Err(CoreError::NotAProject);
    }
    document(file)
}

/// Checks pictures given by key, as a file or the browser keeps them: each one is a JPEG or a PNG whose key is
/// its own, and all together stay within `picture::MAX_PICTURES_B64`. `None` for anything else.
pub fn pictures(given: BTreeMap<String, String>) -> Option<Pictures> {
    if given.values().map(String::len).sum::<usize>() > picture::MAX_PICTURES_B64 {
        return None;
    }
    given
        .into_iter()
        .map(|(key, data)| picture_ok(&key, &data).map(|p| (key, p)))
        .collect()
}

/// One picture given by key: a JPEG or a PNG whose key is its own.
pub fn picture_ok(key: &str, data: &str) -> Option<picture::Picture> {
    picture::check(data)
        .ok()
        .filter(|(k, _)| k == key)
        .map(|(_, p)| p)
}

/// Every picture the document shows is there, with the size it was given.
pub fn validate_pictures(doc: &Document, pictures: &Pictures) -> Result<(), CoreError> {
    let ok = doc.pictures().into_iter().all(|(key, w, h)| {
        pictures
            .get(key)
            .is_some_and(|p| (p.width, p.height) == (w, h))
    });
    if ok {
        Ok(())
    } else {
        Err(CoreError::FileDamaged)
    }
}

/// The content of a personal template made from `doc`: its installation (network, surge arrester,
/// differentials, circuits and points) without its title block (`blank_title_block`), under `name`.
/// An installation without any circuit is no starting point: refused.
pub fn write_template(doc: &Document, name: &str) -> Result<String, CoreError> {
    let name = template_name(name).ok_or(CoreError::InvalidValue)?;
    if doc.circuits.is_empty() {
        return Err(CoreError::EmptyTemplate);
    }
    let mut doc = doc.clone();
    blank_title_block(&mut doc);
    blank_plan(&mut doc);
    let out = FileOut {
        app: APP,
        format: FORMAT_VERSION,
        kind: Some(TEMPLATE_KIND),
        name: Some(&name),
        document: &doc,
        pictures: BTreeMap::new(),
    };
    let text = serde_json::to_string_pretty(&out).expect("a document always serialises");
    if text.len() > MAX_TEMPLATE_BYTES {
        return Err(CoreError::TemplateTooLarge);
    }
    Ok(text)
}

/// Reads a personal template kept by the shell (configuration folder, browser storage): the same checks
/// as a project file, then the title block is emptied again, whatever the file says.
pub fn read_template(text: &str) -> Result<(String, Document), CoreError> {
    if text.len() > MAX_TEMPLATE_BYTES {
        return Err(CoreError::FileTooLarge);
    }
    let file = envelope(text)?;
    if file.kind.as_deref() != Some(TEMPLATE_KIND) {
        return Err(CoreError::NotAProject);
    }
    let name = file
        .name
        .as_deref()
        .and_then(template_name)
        .ok_or(CoreError::FileDamaged)?;
    let (mut doc, _) = document(file)?;
    if doc.circuits.is_empty() {
        return Err(CoreError::FileDamaged);
    }
    blank_title_block(&mut doc);
    blank_plan(&mut doc);
    Ok((name, doc))
}

/// A template keeps nothing of the client nor of the person who drew it: every title block field is
/// emptied, the version goes back to "1". Only the paper size, the unit of sensitivities and the size of the plan's symbols
/// stay, habits rather than facts.
pub fn blank_title_block(doc: &mut Document) {
    doc.meta = Meta {
        version: String::from("1"),
        a3: doc.meta.a3,
        milliamps: doc.meta.milliamps,
        symbol_size: doc.meta.symbol_size,
        ..Meta::default()
    };
}

/// A template keeps nothing of the dwelling either: its walls, its room names, where each point is and the
/// measured resistance of its earth belong to one house. The plan of a project started from a template is empty, everything is to place.
pub fn blank_plan(doc: &mut Document) {
    // The resistance of the earth electrode was measured at that house.
    doc.supply.earth_ohm_x10 = None;
    // A shared earth and the place of its disconnector belong to one building.
    doc.supply.common_earth = false;
    doc.supply.common_earth_switch.clear();
    doc.floors.truncate(1);
    for f in &mut doc.floors {
        f.name.clear();
        f.walls.clear();
        f.rooms.clear();
        f.placements.clear();
        f.openings.clear();
        f.stairs.clear();
        f.furniture.clear();
        f.background = None;
        f.images.clear();
        f.zones.clear();
    }
}

/// A template name as typed: trimmed, without control characters, at most `MAX_TEMPLATE_NAME`
/// characters. `None` if nothing is left.
pub fn template_name(name: &str) -> Option<String> {
    let name: String = name
        .chars()
        .filter(|c| !c.is_control())
        .collect::<String>()
        .trim()
        .chars()
        .take(MAX_TEMPLATE_NAME)
        .collect();
    let name = name.trim_end().to_string();
    (!name.is_empty()).then_some(name)
}

/// The envelope shared by project and template files: size, application and format checked.
fn envelope(text: &str) -> Result<FileIn, CoreError> {
    if text.len() > MAX_FILE_BYTES {
        return Err(CoreError::FileTooLarge);
    }
    let file: FileIn = serde_json::from_str(text).map_err(|_| CoreError::NotAProject)?;
    if file.app != APP {
        return Err(CoreError::NotAProject);
    }
    if file.format > FORMAT_VERSION {
        return Err(CoreError::FileTooNew);
    }
    if file.format < OLDEST_FORMAT {
        return Err(CoreError::FileDamaged);
    }
    Ok(file)
}

/// The document of a checked envelope, brought to the current format and checked, with its pictures.
fn document(file: FileIn) -> Result<(Document, Pictures), CoreError> {
    let doc = parse(file.format, file.document)?;
    validate(&doc)?;
    let pictures = pictures(file.pictures).ok_or(CoreError::FileDamaged)?;
    validate_pictures(&doc, &pictures)?;
    Ok((doc, pictures))
}

/// A document as written, of format `format`, brought to the current format, not yet checked. The steps that change
/// its shape run before parsing (`migrate`), the others on the parsed document (`upgrade`).
fn parse(format: u32, mut value: serde_json::Value) -> Result<Document, CoreError> {
    if format > FORMAT_VERSION {
        return Err(CoreError::FileTooNew);
    }
    if format < OLDEST_FORMAT {
        return Err(CoreError::FileDamaged);
    }
    if format < 16 {
        crate::migrate::to_16(&mut value, MAX_POINTS)?;
    }
    if format < 17 {
        crate::migrate::to_17(&mut value)?;
    }
    if format < 18 {
        crate::migrate::to_18(&value)?;
    }
    if format < 19 {
        crate::migrate::to_19(&value)?;
    }
    if format < 20 {
        crate::migrate::to_20(&value)?;
    }
    if format < 21 {
        crate::migrate::to_21(&mut value)?;
    }
    let mut doc: Document = serde_json::from_value(value).map_err(|_| CoreError::FileDamaged)?;
    doc.format = format;
    upgrade(&mut doc)?;
    Ok(doc)
}

/// A document kept by the shell (the browser's copy), as written, of any readable format: brought to the current
/// one like a file. Not yet checked: the caller runs `validate`.
pub fn from_value(value: serde_json::Value) -> Result<Document, CoreError> {
    let format = value
        .get("format")
        .and_then(serde_json::Value::as_u64)
        .and_then(|n| u32::try_from(n).ok())
        .ok_or(CoreError::FileDamaged)?;
    parse(format, value)
}

/// Brings a document of an older readable format (a file, or the browser's stored project) to the current one.
pub fn upgrade(doc: &mut Document) -> Result<(), CoreError> {
    if doc.format > FORMAT_VERSION {
        return Err(CoreError::FileTooNew);
    }
    if doc.format < OLDEST_FORMAT {
        return Err(CoreError::FileDamaged);
    }
    // Before format 6 there was no position plan: one empty level, every point still to place.
    if doc.floors.is_empty() {
        let id = doc.fresh_id();
        doc.floors.push(Floor::new(id));
    }
    // Before format 7 there was one board, not written: it becomes the main board and holds everything, the
    // symbol of the board on the plan included. The supply cable takes its default (`Supply::default`).
    if doc.boards.is_empty() {
        let main = doc.fresh_id();
        doc.boards.push(Board {
            id: main,
            name: String::new(),
            feed: None,
            row_modules: crate::model::ROW_WIDTHS[0],
        });
        for d in &mut doc.differentials {
            d.board = main;
        }
        for p in doc.floors.iter_mut().flat_map(|f| f.placements.iter_mut()) {
            if let Placed::Board { board } = &mut p.what {
                *board = main;
            }
        }
    }
    // Before format 11 the address of the installation was one free line: it is shared out between street,
    // number, postcode and locality when it reads that way, and goes whole to the street otherwise.
    if !doc.meta.address.is_empty() {
        let line = std::mem::take(&mut doc.meta.address);
        let mut meta = doc.meta.clone();
        let filled = ADDRESS_FIELDS
            .iter()
            .any(|f| meta.field_mut(f).is_some_and(|v| !v.is_empty()));
        if line.chars().count() > 120 || filled {
            return Err(CoreError::FileDamaged);
        }
        doc.meta.split_address(&line);
    }
    // Before format 12 any opening could carry both flip bits, though only a door drew them: a window keeps
    // none, a garage door keeps the side only (it now draws it).
    if doc.format < 12 {
        for o in doc.floors.iter_mut().flat_map(|f| f.openings.iter_mut()) {
            o.flip &= match o.kind {
                crate::model::OpeningKind::Door => 3,
                crate::model::OpeningKind::DoubleDoor | crate::model::OpeningKind::Garage => 2,
                crate::model::OpeningKind::SlidingDoor | crate::model::OpeningKind::BayWindow => 1,
                crate::model::OpeningKind::Window => 0,
            };
        }
    }
    // Before format 23 every symbol had the usual size: a file that says it is older cannot hold another one.
    if doc.format < 23 && !doc.meta.symbol_size.is_normal() {
        return Err(CoreError::FileDamaged);
    }
    // Before format 24 no label was moved and every level was printed on one sheet.
    let moved = doc
        .floors
        .iter()
        .flat_map(|f| f.placements.iter())
        .any(|p| p.label.is_some());
    let raised = doc
        .floors
        .iter()
        .flat_map(|f| f.placements.iter())
        .any(|p| p.height_cm.is_some() || p.hidden_ok);
    // Before format 30 no height was set by hand, and nothing was hidden on purpose.
    if doc.format < 30 && raised {
        return Err(CoreError::FileDamaged);
    }
    // Before format 33 the dossier had no picture of the 3D view.
    if doc.format < 33 && doc.meta.dossier_pictures {
        return Err(CoreError::FileDamaged);
    }
    // Before format 32 a light had no colour nor strength of its own.
    if doc.format < 32
        && doc
            .circuits
            .iter()
            .flat_map(|c| c.branches.iter())
            .flat_map(|b| b.items.iter())
            .any(|p| p.tint.is_some() || p.strength.is_some())
    {
        return Err(CoreError::FileDamaged);
    }
    // Before format 31 there was no television.
    if doc.format < 31
        && doc
            .floors
            .iter()
            .flat_map(|f| f.furniture.iter())
            .any(|m| m.height_cm.is_some() || matches!(m.kind.as_str(), "tv" | "tv_unit"))
    {
        return Err(CoreError::FileDamaged);
    }
    // Before format 31 every row had 13 modules.
    if doc.format < 31
        && doc
            .boards
            .iter()
            .any(|b| b.row_modules != crate::model::ROW_WIDTHS[0])
    {
        return Err(CoreError::FileDamaged);
    }
    if doc.format < 24 && (moved || doc.meta.dossier_split_lights) {
        return Err(CoreError::FileDamaged);
    }
    // Before format 26 only door, window and garage door existed.
    let new_opening = doc.floors.iter().flat_map(|f| f.openings.iter()).any(|o| {
        matches!(
            o.kind,
            crate::model::OpeningKind::DoubleDoor
                | crate::model::OpeningKind::SlidingDoor
                | crate::model::OpeningKind::BayWindow
        )
    });
    if doc.format < 26 && new_opening {
        return Err(CoreError::FileDamaged);
    }
    // Before format 27 cone motion detectors (`control_detector_wide`, `control_detector_narrow`) did not exist.
    let cone_detector = doc.circuits.iter().flat_map(|c| c.items()).any(|p| {
        matches!(
            p.kind.as_str(),
            "control_detector_wide" | "control_detector_narrow"
        )
    });
    if doc.format < 27 && cone_detector {
        return Err(CoreError::FileDamaged);
    }
    // Before format 28 a board held two levels of differentials.
    if doc.format < 28
        && doc
            .differentials
            .iter()
            .any(|d| doc.differential_depth(d.id) > 2)
    {
        return Err(CoreError::FileDamaged);
    }
    // Before format 29 no staircase turned on winders.
    let winder = doc
        .floors
        .iter()
        .flat_map(|f| f.stairs.iter())
        .any(|s| s.shape == crate::model::StairShape::Winder);
    if doc.format < 29 && winder {
        return Err(CoreError::FileDamaged);
    }
    // Before format 30 side-by-side sockets were placed one by one, and an outside wall was 30 cm thick.
    if doc.format < 30 {
        crate::plan::to_30(doc);
    }
    doc.format = FORMAT_VERSION;
    Ok(())
}

/// Checks that a document coming from outside (file, browser storage) respects every invariant the
/// commands guarantee. Rules about the installation itself are findings, not invariants: a file that
/// breaks the RGIE still opens, it is the verification panel that reports it.
pub fn validate(doc: &Document) -> Result<(), CoreError> {
    let bad = Err(CoreError::FileDamaged);
    if doc.format != FORMAT_VERSION || doc.next_id > MAX_ID {
        return bad;
    }
    let points = doc
        .circuits
        .iter()
        .map(|c| c.items().count())
        .sum::<usize>();
    if doc.differentials.is_empty()
        || doc.differentials.len() > MAX_DIFFERENTIALS
        || doc.circuits.len() > MAX_CIRCUITS
        || points > MAX_POINTS
    {
        return bad;
    }

    // Identifiers are unique across the document and below `next_id`, so `fresh_id` never collides.
    let mut ids = HashSet::new();
    let ids_ok = doc
        .boards
        .iter()
        .map(|b| b.id)
        .chain(doc.differentials.iter().map(|d| d.id))
        .chain(doc.circuits.iter().map(|c| c.id))
        .chain(
            doc.circuits
                .iter()
                .flat_map(|c| c.branches.iter().map(|b| b.id)),
        )
        .chain(doc.circuits.iter().flat_map(|c| c.items().map(|p| p.id)))
        .chain(doc.floors.iter().flat_map(|f| {
            std::iter::once(f.id)
                .chain(f.walls.iter().map(|w| w.id))
                .chain(f.rooms.iter().map(|r| r.id))
                .chain(f.placements.iter().map(|p| p.id))
                .chain(f.openings.iter().map(|o| o.id))
                .chain(f.stairs.iter().map(|s| s.id))
                .chain(f.furniture.iter().map(|m| m.id))
                .chain(f.images.iter().map(|i| i.id))
                .chain(f.zones.iter().map(|z| z.id))
        }))
        .all(|id| id < doc.next_id && ids.insert(id));
    if !ids_ok || !plan::valid(doc) {
        return bad;
    }

    let mut meta = doc.meta.clone();
    // The one-line address of the older formats is gone once `upgrade` has run.
    if !meta.address.is_empty()
        || META_FIELDS
            .iter()
            .any(|f| meta.field_mut(f).is_some_and(|v| v.chars().count() > 120))
        || meta
            .logo
            .as_ref()
            .is_some_and(|l| l.picture.is_empty() || l.width_px == 0 || l.height_px == 0)
    {
        return bad;
    }

    if !supply_ok(&doc.supply) {
        return bad;
    }
    if doc
        .boards
        .iter()
        .any(|b| !crate::model::ROW_WIDTHS.contains(&b.row_modules))
    {
        return bad;
    }

    // Boards: the main one first and only it without a feed; each feed is an existing circuit without points
    // that feeds this board alone; no board feeds itself, through any number of others.
    if doc.boards.is_empty()
        || doc.boards.len() > MAX_BOARDS
        || doc.boards[0].feed.is_some()
        || !doc.boards[0].name.is_empty() && doc.boards[0].name.chars().count() > MAX_BOARD_NAME
    {
        return bad;
    }
    let mut names = HashSet::new();
    for b in &doc.boards[1..] {
        let Some(feed) = b.feed.and_then(|f| doc.circuit(f)) else {
            return bad;
        };
        let name_ok = !b.name.trim().is_empty()
            && b.name.chars().count() <= MAX_BOARD_NAME
            && names.insert(b.name.to_lowercase());
        let alone = doc.boards.iter().filter(|o| o.feed == b.feed).count() == 1;
        if !name_ok || !alone || !feed.is_empty() {
            return bad;
        }
    }
    if doc.ordered_boards().len() != doc.boards.len()
        || doc
            .boards
            .iter()
            .any(|b| doc.board_depth(b.id) > MAX_BOARD_DEPTH)
    {
        return bad;
    }

    let main = doc.main_board();
    for d in &doc.differentials {
        let name_ok = crate::command::clean_name(&d.name, crate::model::MAX_DIFFERENTIAL_NAME)
            .is_ok_and(|n| n == d.name)
            && crate::model::differential_name_ok(&d.name);
        if !name_ok
            || !SENSITIVITIES_MA.contains(&d.sensitivity_ma)
            || !DIFF_RATINGS_A.contains(&d.rating_a)
            || doc.board(d.board).is_none()
        {
            return bad;
        }
        // A differential hangs under one of the same board, without a loop, `MAX_DIFFERENTIAL_DEPTH` levels at most.
        if let Some(parent) = d.parent {
            if parent == d.id
                || doc.differential(parent).is_none_or(|p| p.board != d.board)
                || doc.is_under(parent, d.id)
                || doc.differential_depth(d.id) > MAX_DIFFERENTIAL_DEPTH
            {
                return bad;
            }
        }
    }
    // Nothing comes before the general differential on the main board.
    if !doc.differentials.iter().any(|d| d.board == main) {
        return bad;
    }

    for c in &doc.circuits {
        let circuit_ok = matches!(
            doc.holder(c.differential),
            Some(Upstream::Differential(_)) | Some(Upstream::Board(_))
        ) && (!c.three_phase || doc.network.is_three_phase())
            && (c.rcd.is_none() || doc.fed_board(c.id).is_none())
            && circuit_fields_ok(c);
        if !circuit_ok {
            return bad;
        }
    }
    Ok(())
}

/// Checks every invariant of a single point (kind, options, note, transformer, switch settings).
pub(crate) fn point_ok(p: &Point) -> bool {
    let Some(kind) = catalog::kind(&p.kind) else {
        return false;
    };
    (1..=8).contains(&p.quantity)
        && (1..=4).contains(&p.per_box)
        && (p.per_box == 1 || kind.socket)
        // Socket options belong to sockets; a light may only be waterproof (format 20).
        && (kind.socket
            || p.earth
                && p.child_safe
                && !p.switched
                && !p.controlled
                && (!p.waterproof || kind.light))
        && (kind.light || p.tint.is_none() && p.strength.is_none())
        && (!kind.switch || p.quantity == 1 && !p.side_by_side)
        && p.note == p.note.trim()
        && crate::command::clean_note(&p.note).is_ok()
        && if p.is_transformer() {
            crate::model::transformer_ok(p.volts_in, p.volts_out, p.power_w)
        } else {
            (p.volts_in, p.volts_out, p.power_w) == (0, 0, 0)
        }
        && if p.kind == "control_two_way" {
            p.intermediates <= crate::command::MAX_INTERMEDIATES
        } else {
            p.intermediates == 0
        }
        && if p.kind == "control_double" {
            (1..=MAX_ITEMS as u8).contains(&p.split)
        } else {
            p.split == 1
        }
}

/// Checks every invariant of a branch and all of its elements.
pub(crate) fn branch_ok(b: &Branch) -> bool {
    // A teleswitch with nothing left to drive is a hint (`device_controls_nothing`), not a damaged file.
    (1..=MAX_ITEMS).contains(&b.items.len())
        && b.segment.as_ref().is_none_or(segment_ok)
        && b.device
            .as_deref()
            .is_none_or(|key| catalog::device(key).is_some())
        // Push-buttons belong to a teleswitch (at least one) or a timer (none in a format 18 file).
        && b.buttons_ok(b.buttons)
        && b.items.iter().all(point_ok)
}

/// Checks every intrinsic invariant of a circuit and its branches (independent of its holder or network).
pub(crate) fn circuit_fields_ok(c: &Circuit) -> bool {
    BREAKERS_A.contains(&c.breaker_a)
        && SECTIONS_X10.contains(&c.section_x10)
        && catalog::CABLES.contains(&c.cable.as_str())
        && catalog::laying_ok(&c.laying, c.in_conduit)
        && c.name.chars().count() <= 60
        && BREAKING_KA_X10.contains(&c.breaking_ka_x10)
        && c.rcd
            .is_none_or(|r| RCBO_SENSITIVITIES_MA.contains(&r.sensitivity_ma))
        && c.conductors.is_none_or(|n| CONDUCTORS.contains(&n))
        && c.fire_class
            .as_deref()
            .is_none_or(|f| catalog::FIRE_CLASSES.contains(&f))
        && c.conduit
            .as_deref()
            .is_none_or(|m| catalog::conduit(m).is_some() && c.in_conduit)
        && length_ok(c.length_m)
        && c.branches.len() <= crate::command::MAX_BRANCHES
        && c.branches.iter().all(branch_ok)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Branch, Circuit, Differential, Point};

    type FileEdit = Box<dyn Fn(&mut serde_json::Value)>;

    fn sample() -> Document {
        let mut doc = Document::new();
        let child = doc.differentials[1].id;
        let id = doc.fresh_id();
        let mut c = Circuit::new(id, child);
        c.name = String::from("Cuisine");
        let (sw, p, b) = (doc.fresh_id(), doc.fresh_id(), doc.fresh_id());
        c.branches.push(Branch::new(
            b,
            vec![Point::new(sw, "control_two_way"), Point::new(p, "light")],
        ));
        doc.circuits.push(c);
        doc.meta.street = String::from("Rue de l'Exemple");
        doc.meta.house = String::from("12");
        doc.meta.postcode = String::from("4000");
        doc.meta.city = String::from("Liège");
        doc
    }

    /// What formats 4 to 10 wrote: the address on one line, none of its parts.
    fn one_line_address(doc: &Document, line: &str) -> String {
        tamper(doc, |f| {
            f["format"] = 10.into();
            f["document"]["format"] = 10.into();
            let meta = f["document"]["meta"].as_object_mut().unwrap();
            for key in ADDRESS_FIELDS {
                meta.remove(key);
            }
            meta.insert("address".into(), line.into());
        })
    }

    #[test]
    fn a_format_10_file_opens_with_its_address_shared_out() {
        let doc = sample();
        assert_eq!(
            read(&one_line_address(&doc, "Rue de l'Exemple 12, 4000 Liège")).unwrap(),
            doc
        );
        // (one line, street, number, postcode, locality, country)
        let cases = [
            (
                "Rue de l'Exemple 12 4000 Liège",
                "Rue de l'Exemple",
                "12",
                "4000",
                "Liège",
                "",
            ),
            (
                "Avenue Louise 54 bte 12, 1050 Ixelles, Belgique",
                "Avenue Louise",
                "54 bte 12",
                "1050",
                "Ixelles",
                "Belgique",
            ),
            (
                "Rue du 11 Novembre 12A, 7000 Mons",
                "Rue du 11 Novembre",
                "12A",
                "7000",
                "Mons",
                "",
            ),
            (
                "Rue du 11 Novembre, 7000 Mons",
                "Rue du 11 Novembre",
                "",
                "7000",
                "Mons",
                "",
            ),
            (
                "Kerkstraat 3/2,  9000  Gent",
                "Kerkstraat",
                "3/2",
                "9000",
                "Gent",
                "",
            ),
            (
                "Rue Haute 5, 1460 Ittre (Virginal)",
                "Rue Haute",
                "5",
                "1460",
                "Ittre (Virginal)",
                "",
            ),
            // Not read with certainty: everything stays in the street, nothing is lost.
            (
                "Rue de l'Église 3, Liège",
                "Rue de l'Église 3, Liège",
                "",
                "",
                "",
                "",
            ),
            (
                "12 rue de la Paix, 75002 Paris",
                "12 rue de la Paix, 75002 Paris",
                "",
                "",
                "",
                "",
            ),
            ("4000 Liège", "4000 Liège", "", "", "", ""),
        ];
        for (line, street, house, postcode, city, country) in cases {
            let m = read(&one_line_address(&doc, line)).unwrap().meta;
            assert_eq!(
                (
                    m.street.as_str(),
                    m.house.as_str(),
                    m.postcode.as_str(),
                    m.city.as_str(),
                    m.country.as_str()
                ),
                (street, house, postcode, city, country),
                "{line}"
            );
            assert!(m.address.is_empty(), "{line}");
        }
        assert_eq!(
            read(&one_line_address(&doc, ""))
                .unwrap()
                .meta
                .address_line(),
            ""
        );
        assert_eq!(
            read(&one_line_address(&doc, &"x".repeat(121))).unwrap_err(),
            CoreError::FileDamaged
        );
    }

    #[test]
    fn a_format_11_file_opens_with_straight_stairs_no_furniture_and_tidy_openings() {
        use crate::model::{Opening, OpeningKind, Stair, StairShape, Wall};
        let mut doc = sample();
        let (wall, garage, window, stair) = (
            doc.fresh_id(),
            doc.fresh_id(),
            doc.fresh_id(),
            doc.fresh_id(),
        );
        let f = &mut doc.floors[0];
        f.walls.push(Wall {
            id: wall,
            x1: 1000,
            y1: 1000,
            x2: 1600,
            y2: 1000,
            kind: crate::model::WallKind::Partition,
        });
        f.openings.push(Opening {
            id: garage,
            wall,
            kind: OpeningKind::Garage,
            at: 0,
            width_cm: 240,
            flip: 3,
        });
        f.openings.push(Opening {
            id: window,
            wall,
            kind: OpeningKind::Window,
            at: 300,
            width_cm: 120,
            flip: 1,
        });
        f.stairs.push(Stair {
            id: stair,
            x: 2000,
            y: 2000,
            width_cm: 90,
            length_cm: 300,
            angle: 0,
            shape: StairShape::Straight,
            length2_cm: 0,
            mirror: false,
        });
        let old = tamper(&doc, |f| {
            f["format"] = 11.into();
            f["document"]["format"] = 11.into();
            let floor = f["document"]["floors"][0].as_object_mut().unwrap();
            floor.remove("furniture");
            for key in ["shape", "length2_cm", "mirror"] {
                floor["stairs"][0].as_object_mut().unwrap().remove(key);
            }
        });
        let back = read(&old).unwrap();
        let f = &back.floors[0];
        // The garage door keeps its side, the window loses what it never drew.
        assert_eq!(
            f.openings.iter().map(|o| o.flip).collect::<Vec<_>>(),
            vec![2, 0]
        );
        assert_eq!(
            (f.stairs[0].shape, f.furniture.len()),
            (StairShape::Straight, 0)
        );
        // Format 12 itself refuses what format 11 tolerated.
        assert_eq!(read(&write(&doc)).unwrap_err(), CoreError::FileDamaged);
    }

    #[test]
    fn furniture_and_shaped_stairs_are_written_and_checked() {
        use crate::model::{Furniture, Stair, StairShape};
        let mut doc = sample();
        let (bed, stair) = (doc.fresh_id(), doc.fresh_id());
        doc.floors[0].furniture.push(Furniture {
            id: bed,
            kind: "bed_single".into(),
            x: 500,
            y: 500,
            width_cm: 90,
            depth_cm: 200,
            angle: 90,
            height_cm: None,
        });
        doc.floors[0].stairs.push(Stair {
            id: stair,
            x: 2000,
            y: 2000,
            width_cm: 140,
            length_cm: 300,
            angle: 0,
            shape: StairShape::Spiral,
            length2_cm: 0,
            mirror: true,
        });
        assert_eq!(read(&write(&doc)).unwrap(), doc);
        for edit in [
            |f: &mut serde_json::Value| {
                f["document"]["floors"][0]["furniture"][0]["kind"] = "oven".into()
            },
            |f: &mut serde_json::Value| {
                f["document"]["floors"][0]["furniture"][0]["width_cm"] = 5.into()
            },
            |f: &mut serde_json::Value| f["document"]["floors"][0]["furniture"][0]["id"] = 1.into(),
            |f: &mut serde_json::Value| {
                f["document"]["floors"][0]["stairs"][0]["shape"] = "helix".into()
            },
            |f: &mut serde_json::Value| {
                f["document"]["floors"][0]["stairs"][0]["width_cm"] = 40.into()
            },
        ] {
            assert_eq!(
                read(&tamper(&doc, edit)).unwrap_err(),
                CoreError::FileDamaged
            );
        }
        // A template keeps none of it.
        let mut blank = doc.clone();
        blank_plan(&mut blank);
        assert!(blank.floors[0].furniture.is_empty() && blank.floors[0].stairs.is_empty());
    }

    #[test]
    fn a_one_line_address_beside_its_parts_is_a_damaged_file() {
        let doc = sample();
        let both = tamper(&doc, |f| {
            f["document"]["meta"]["address"] = "Rue A 1".into()
        });
        assert_eq!(read(&both).unwrap_err(), CoreError::FileDamaged);
        assert!(
            !write(&doc).contains("\"address\""),
            "the one-line address is never written again"
        );
        assert_eq!(doc.meta.address_line(), "Rue de l'Exemple 12, 4000 Liège");
    }

    /// Replaces one value inside the document of a written file.
    fn tamper(doc: &Document, edit: impl FnOnce(&mut serde_json::Value)) -> String {
        let mut file: serde_json::Value = serde_json::from_str(&write(doc)).unwrap();
        edit(&mut file);
        file.to_string()
    }

    #[test]
    fn a_written_file_reads_back_identical() {
        let doc = sample();
        let text = write(&doc);
        assert!(text.starts_with(&format!(
            "{{\n  \"app\": \"unifil\",\n  \"format\": {FORMAT_VERSION},"
        )));
        assert_eq!(read(&text).unwrap(), doc);
    }

    #[test]
    fn another_file_is_not_a_project() {
        assert_eq!(read("not json").unwrap_err(), CoreError::NotAProject);
        assert_eq!(
            read("{\"name\":\"package\"}").unwrap_err(),
            CoreError::NotAProject
        );
        let other = tamper(&sample(), |f| f["app"] = "trikker".into());
        assert_eq!(read(&other).unwrap_err(), CoreError::NotAProject);
    }

    /// A file written by format 15 (before 17 November 2026): every kind of switch, lights switched with another
    /// one, next to it or not, a cable of its own on both sides of a shared switch, symbols of switches on the plan.
    const FORMAT_15: &str = include_str!("../tests/fixtures/format15_switches.unifil");

    #[test]
    fn a_format_15_file_opens_with_its_switches_on_the_branches_of_their_lights() {
        use crate::model::{Placed, Segment};
        let doc = read(FORMAT_15).unwrap();
        let c = &doc.circuits[0];
        let shape: Vec<Vec<(Id, &str)>> = c
            .branches
            .iter()
            .map(|b| b.items.iter().map(|p| (p.id, p.kind.as_str())).collect())
            .collect();
        assert_eq!(
            shape,
            vec![
                vec![(40, "control_switch"), (10, "light"), (11, "wall_light")],
                vec![(42, "control_two_way"), (12, "light"), (15, "light")],
                vec![(44, "control_two_way"), (13, "light")],
                vec![(14, "socket")],
                vec![(16, "fluorescent")],
                vec![(17, "light")],
            ],
            "each point on its branch, its switch before it; a light switched with another one joins its branch; a \
             push-button became a button of the teleswitch of its branch (format 17)"
        );
        assert_eq!(
            c.branches.iter().map(|b| b.id).collect::<Vec<_>>(),
            [41, 43, 45, 46, 47, 49]
        );
        assert_eq!(doc.next_id, 50);
        let p = |id: Id| doc.point(id).unwrap();
        assert_eq!(
            (
                p(42).intermediates,
                p(44).intermediates,
                c.branches[5].buttons
            ),
            (0, 3, 2)
        );
        assert_eq!(
            (p(11).quantity, p(14).per_box, p(14).waterproof),
            (2, 2, true),
            "everything else stays"
        );
        // The cable and the board device go with the branch; the cable of a light that joined another one is lost.
        assert_eq!(
            c.branches[2].segment,
            Some(Segment {
                cable: "XVB".into(),
                section_x10: 15,
                laying: "surface".into(),
                in_conduit: false,
                length_m: Some(12)
            })
        );
        assert_eq!(
            (
                c.branches[1].segment.as_ref(),
                c.branches[5].device.as_deref()
            ),
            (None, Some("teleswitch"))
        );
        // Numbers: one per branch (`labels::numbers`); a switch takes none.
        let l = crate::labels::compute(&doc);
        let label = |id: Id| l.points[&id].as_str();
        assert_eq!(
            [
                label(10),
                label(11),
                label(12),
                label(15),
                label(13),
                label(14),
                label(16),
                label(17)
            ],
            ["A1", "A1", "A2", "A2", "A3", "A4", "A5", "A6"]
        );
        assert_eq!(
            [label(40), label(42), label(44), l.branches[&49].as_str()],
            ["A1", "A2", "A3", "A6"]
        );
        // The symbols of the switches stand for the new switch elements, at the same places, under the same identifiers.
        let what: Vec<(Id, Placed, i32, u16)> = doc.floors[0]
            .placements
            .iter()
            .map(|p| (p.id, p.what, p.x, p.angle))
            .collect();
        assert_eq!(
            what,
            vec![
                (30, Placed::Point { point: 44 }, 100, 0),
                (31, Placed::Point { point: 44 }, 200, 0),
                (32, Placed::Intermediate { point: 44 }, 300, 90),
                (33, Placed::Intermediate { point: 44 }, 400, 0),
                (34, Placed::Intermediate { point: 44 }, 500, 0),
                (35, Placed::Point { point: 40 }, 600, 0),
                (36, Placed::Point { point: 11 }, 700, 0),
                (37, Placed::Board { board: 1 }, 800, 0),
            ]
        );
        // A light that had no switch keeps none, and says so.
        assert!(crate::rules::check(&doc)
            .iter()
            .any(|f| f.code == "light_without_switch" && f.value == 1));
        // Written again, it reads back identical; the browser's copy of format 15 opens the same way.
        assert_eq!(read(&write(&doc)).unwrap(), doc);
        let stored: serde_json::Value =
            serde_json::from_str::<serde_json::Value>(FORMAT_15).unwrap()["document"].clone();
        let mut validated = from_value(stored).unwrap();
        validate(&validated).unwrap();
        validated.format = doc.format;
        assert_eq!(validated, doc);
    }

    /// A file written by format 16 (before 22 November 2026): push-button elements on a branch with a teleswitch, on
    /// a branch without one, alone on their branch, two on a branch with a timer; a teleswitch without any; their
    /// symbols on the plan.
    const FORMAT_16: &str = include_str!("../tests/fixtures/format16_pushbuttons.unifil");

    #[test]
    fn a_format_16_file_opens_with_its_push_buttons_on_the_teleswitch_of_their_branch() {
        use crate::model::Placed;
        let doc = read(FORMAT_16).unwrap();
        let c = &doc.circuits[0];
        let shape: Vec<(Id, Vec<Id>, Option<&str>, u8)> = c
            .branches
            .iter()
            .map(|b| {
                (
                    b.id,
                    b.items.iter().map(|p| p.id).collect(),
                    b.device.as_deref(),
                    b.buttons,
                )
            })
            .collect();
        assert_eq!(
            shape,
            vec![
                (20, vec![22, 23], Some("teleswitch"), 3),
                // Two push-buttons, no teleswitch: one, with their buttons added up.
                (24, vec![27], Some("teleswitch"), 3),
                // Twice six buttons by a timer: a teleswitch, with at most ten.
                (30, vec![33], Some("teleswitch"), 10),
                // A teleswitch that had no push-button: the usual two.
                (34, vec![35, 36], Some("teleswitch"), 2),
                (37, vec![38], None, 0),
            ],
            "the branch that held a push-button only (28) is gone"
        );
        assert_eq!(
            c.branches[1].segment.as_ref().map(|s| s.length_m),
            Some(Some(9)),
            "the rest of the branch stays"
        );
        assert_eq!(doc.next_id, 60, "no new identifier");
        // The symbols of the push-buttons are symbols of the buttons of their branch, same identifier and place.
        let what: Vec<(Id, Placed, i32, u16)> = doc.floors[0]
            .placements
            .iter()
            .map(|p| (p.id, p.what, p.x, p.angle))
            .collect();
        assert_eq!(
            what,
            vec![
                (40, Placed::Button { branch: 20 }, 100, 0),
                (41, Placed::Button { branch: 24 }, 200, 90),
                (42, Placed::Button { branch: 24 }, 300, 0),
                (44, Placed::Button { branch: 30 }, 500, 0),
                (45, Placed::Point { point: 22 }, 600, 0),
                (46, Placed::Point { point: 35 }, 700, 0),
            ]
        );
        // One number per branch; the buttons carry that of what their teleswitch drives.
        let l = crate::labels::compute(&doc);
        let label = |id: Id| l.points[&id].as_str();
        assert_eq!(
            [
                label(22),
                label(23),
                label(27),
                label(33),
                label(36),
                label(38)
            ],
            ["A1", "A1", "A2", "A3", "A4", "A5"]
        );
        assert_eq!(
            [
                l.branches[&20].as_str(),
                l.branches[&24].as_str(),
                l.branches[&34].as_str()
            ],
            ["A1", "A2", "A4"]
        );
        assert!(!l.branches.contains_key(&37));
        assert!(
            !crate::rules::check(&doc)
                .iter()
                .any(|f| f.code == "light_without_switch"),
            "the teleswitch drives its lights"
        );
        // Written again, it reads back identical; the browser's copy opens the same way.
        assert_eq!(read(&write(&doc)).unwrap(), doc);
        let stored =
            serde_json::from_str::<serde_json::Value>(FORMAT_16).unwrap()["document"].clone();
        let back = from_value(stored).unwrap();
        validate(&back).unwrap();
        assert_eq!(back, doc);
    }

    /// A file written by format 17 (before 22 November 2026, the second one): a teleswitch with its buttons, a two-way
    /// chain, a socket with the appliance plugged into it, placements of buttons.
    const FORMAT_17: &str = include_str!("../tests/fixtures/format17_teleswitch.unifil");

    #[test]
    fn a_format_17_file_opens_as_it_was_with_no_note_and_no_transformer() {
        use crate::model::Placed;
        let doc = read(FORMAT_17).unwrap();
        assert_eq!(doc.format, FORMAT_VERSION);
        let c = &doc.circuits[0];
        let shape: Vec<(Id, Vec<Id>, u8)> = c
            .branches
            .iter()
            .map(|b| (b.id, b.items.iter().map(|p| p.id).collect(), b.buttons))
            .collect();
        assert_eq!(
            shape,
            vec![
                (20, vec![21, 22], 3),
                (23, vec![24, 25], 0),
                (26, vec![27, 28], 0)
            ]
        );
        assert!(c
            .items()
            .all(|p| p.note.is_empty() && (p.volts_in, p.volts_out, p.power_w) == (0, 0, 0)));
        assert_eq!(
            (
                doc.point(24).unwrap().intermediates,
                doc.point(27).unwrap().per_box,
                doc.point(22).unwrap().quantity
            ),
            (2, 2, 2)
        );
        assert_eq!(
            c.branches[2].segment.as_ref().map(|s| s.length_m),
            Some(Some(7))
        );
        let what: Vec<Placed> = doc.floors[0].placements.iter().map(|p| p.what).collect();
        assert_eq!(
            what,
            vec![
                Placed::Button { branch: 20 },
                Placed::Button { branch: 20 },
                Placed::Intermediate { point: 24 },
                Placed::Point { point: 24 },
                Placed::Point { point: 27 }
            ]
        );
        assert_eq!(doc.next_id, 60, "no new identifier");
        // One number per branch; the appliance on the socket takes none of its own.
        let l = crate::labels::compute(&doc);
        assert_eq!(
            [
                l.points[&21].as_str(),
                l.points[&22].as_str(),
                l.points[&25].as_str(),
                l.points[&27].as_str(),
                l.points[&28].as_str()
            ],
            ["A1", "A1", "A2", "A3", "A3"]
        );
        // Written again it is of the current format, and reads back identical; no empty note, no zero value in the text.
        let text = write(&doc);
        assert!(
            text.contains(&format!("\"format\": {FORMAT_VERSION}"))
                && !text.contains("\"note\"")
                && !text.contains("volts_in")
                && !text.contains("power_w"),
            "empty fields are not written"
        );
        assert_eq!(read(&text).unwrap(), doc);
        // The browser's copy opens the same way.
        let stored =
            serde_json::from_str::<serde_json::Value>(FORMAT_17).unwrap()["document"].clone();
        let back = from_value(stored).unwrap();
        validate(&back).unwrap();
        assert_eq!(back, doc);
    }

    #[test]
    fn a_format_18_file_opens_as_it_was_and_cannot_hold_what_only_format_19_writes() {
        // A timer without push-buttons, a socket after a switch: unchanged, unswitched.
        let mut doc = sample();
        let b = doc.circuits[0].branches[0].id;
        doc.branch_mut(b).unwrap().device = Some(String::from("timer"));
        let as_18 = |doc: &Document, edit: fn(&mut serde_json::Value)| {
            tamper(doc, |f| {
                f["format"] = 18.into();
                f["document"]["format"] = 18.into();
                edit(f);
            })
        };
        let back = read(&as_18(&doc, |_| {})).unwrap();
        assert_eq!(
            (back.format, back.circuits[0].branches[0].buttons),
            (FORMAT_VERSION, 0)
        );
        assert_eq!(back, doc);
        for edit in [
            (|f: &mut serde_json::Value| f["document"]["network"] = "bi230".into())
                as fn(&mut serde_json::Value),
            |f| f["document"]["differentials"][1]["sensitivity_ma"] = 10.into(),
            |f| f["document"]["differentials"][1]["rating_a"] = 16.into(),
            |f| f["document"]["circuits"][0]["branches"][0]["buttons"] = 1.into(),
            |f| {
                f["document"]["circuits"][0]["branches"][0]["items"][0]["kind"] =
                    "control_pull".into()
            },
            |f| {
                f["document"]["circuits"][0]["branches"][0]["items"][1]["kind"] = "whirlpool".into()
            },
            |f| f["document"]["circuits"][0]["branches"][0]["items"][1]["controlled"] = true.into(),
        ] {
            assert_eq!(
                read(&as_18(&doc, edit)).unwrap_err(),
                CoreError::FileDamaged
            );
        }
        // In the current format, push-buttons on a timer are read; a socket option on a light is damage.
        doc.branch_mut(b).unwrap().buttons = 2;
        assert_eq!(read(&write(&doc)).unwrap(), doc);
        doc.circuits[0].branches[0].items[1].controlled = true;
        assert_eq!(read(&write(&doc)).unwrap_err(), CoreError::FileDamaged);
    }

    #[test]
    fn a_format_17_file_cannot_hold_what_only_format_18_writes() {
        // A note, a transformer or its values in a file that says it is older: damaged, not repaired.
        for edit in [
            (|v: &mut serde_json::Value| {
                v["document"]["circuits"][0]["branches"][0]["items"][0]["note"] =
                    "lave-linge".into()
            }) as fn(&mut serde_json::Value),
            |v| v["document"]["circuits"][0]["branches"][0]["items"][0]["volts_in"] = 230.into(),
            |v| {
                v["document"]["circuits"][0]["branches"][0]["items"][0]["kind"] =
                    "transformer".into()
            },
        ] {
            let mut v: serde_json::Value = serde_json::from_str(FORMAT_17).unwrap();
            edit(&mut v);
            assert_eq!(read(&v.to_string()).unwrap_err(), CoreError::FileDamaged);
            let stored = v["document"].clone();
            assert_eq!(from_value(stored).unwrap_err(), CoreError::FileDamaged);
        }
        // The same in a file of format 18 is allowed when it is valid.
        let doc = read(FORMAT_17).unwrap();
        let mut with = doc.clone();
        with.circuits[0].branches[0].items[0].note = String::from("cage d'escalier");
        with.circuits[0].branches[1].items[1] = Point {
            kind: String::from("transformer"),
            ..Point::new(25, "transformer")
        };
        assert_eq!(read(&write(&with)).unwrap(), with);
        // A format 15 or 16 document goes through every step; one older than that did not know notes either.
        let old = read(FORMAT_15).unwrap();
        assert_eq!(old.format, FORMAT_VERSION);
        assert_eq!(read(FORMAT_16).unwrap().format, FORMAT_VERSION);
    }

    #[test]
    fn a_format_16_file_keeps_every_placed_push_button_even_beyond_its_buttons() {
        // One push-button of one button, placed twice (format 16 would not have allowed it, `to_17` keeps both).
        let mut v: serde_json::Value = serde_json::from_str(FORMAT_16).unwrap();
        v["document"]["circuits"][0]["branches"][0]["items"][0]["buttons"] = 1.into();
        v["document"]["floors"][0]["placements"][1]["what"] =
            serde_json::json!({ "t": "point", "point": 21 });
        let mut doc = v["document"].clone();
        crate::migrate::to_17(&mut doc).unwrap();
        assert_eq!(doc["circuits"][0]["branches"][0]["buttons"], 2);
        // Not a document: damaged, not a crash.
        let mut broken = serde_json::json!({ "circuits": [{ "branches": [{ "items": [] }] }] });
        assert_eq!(
            crate::migrate::to_17(&mut broken),
            Err(CoreError::FileDamaged)
        );
    }

    #[test]
    fn a_format_15_file_that_would_grow_too_large_or_names_an_unknown_switch_is_damaged() {
        let mut v: serde_json::Value = serde_json::from_str(FORMAT_15).unwrap();
        v["document"]["circuits"][0]["points"][0]["control"] = "toggle".into();
        assert_eq!(read(&v.to_string()).unwrap_err(), CoreError::FileDamaged);
        // A switch symbol of a light that has no switch.
        let mut v: serde_json::Value = serde_json::from_str(FORMAT_15).unwrap();
        v["document"]["floors"][0]["placements"][6]["what"] =
            serde_json::json!({ "t": "control", "point": 16 });
        assert_eq!(read(&v.to_string()).unwrap_err(), CoreError::FileDamaged);
        // Bounded before the switches are added: one more element per light.
        let mut doc = serde_json::json!({ "next_id": 1, "circuits": [{ "points": [] }] });
        let light =
            serde_json::json!({ "id": 0, "kind": "light", "quantity": 1, "control": "switch" });
        let many: Vec<serde_json::Value> = (0..6)
            .map(|i| {
                let mut l = light.clone();
                l["id"] = i.into();
                l
            })
            .collect();
        doc["circuits"][0]["points"] = many.into();
        assert_eq!(
            crate::migrate::to_16(&mut doc.clone(), 11),
            Err(CoreError::FileDamaged)
        );
        assert!(crate::migrate::to_16(&mut doc, 12).is_ok());
    }

    #[test]
    fn a_file_from_a_newer_version_is_refused() {
        let newer = tamper(&sample(), |f| f["format"] = (FORMAT_VERSION + 1).into());
        assert_eq!(read(&newer).unwrap_err(), CoreError::FileTooNew);
    }

    #[test]
    fn a_huge_file_is_refused_before_parsing() {
        let huge = " ".repeat(MAX_FILE_BYTES + 1);
        assert_eq!(read(&huge).unwrap_err(), CoreError::FileTooLarge);
    }

    #[test]
    fn a_file_breaking_an_invariant_is_damaged() {
        let doc = sample();
        let cases: Vec<FileEdit> = vec![
            Box::new(|f| {
                f["document"]["circuits"][0]["branches"][0]["items"][1]["kind"] = "toaster".into()
            }),
            Box::new(|f| f["document"]["circuits"][0]["breaker_a"] = 64.into()),
            Box::new(|f| f["document"]["circuits"][0]["differential"] = 999.into()),
            Box::new(|f| {
                f["document"]["circuits"][0]["branches"][0]["items"][1]["quantity"] = 0.into()
            }),
            Box::new(|f| {
                f["document"]["circuits"][0]["branches"][0]["items"][1]["per_box"] = 2.into()
            }),
            Box::new(|f| f["document"]["circuits"][0]["branches"][0]["items"][1]["id"] = 1.into()),
            // Branches and their elements (format 16).
            Box::new(|f| f["document"]["circuits"][0]["branches"][0]["id"] = 1.into()),
            Box::new(|f| {
                f["document"]["circuits"][0]["branches"][0]["items"] = serde_json::json!([])
            }),
            Box::new(|f| {
                let light = f["document"]["circuits"][0]["branches"][0]["items"][1].clone();
                let items = f["document"]["circuits"][0]["branches"][0]["items"]
                    .as_array_mut()
                    .unwrap();
                for i in 0..8 {
                    let mut p = light.clone();
                    p["id"] = (800 + i).into();
                    items.push(p);
                }
                f["document"]["next_id"] = 900.into();
            }),
            Box::new(|f| {
                f["document"]["circuits"][0]["branches"][0]["items"][0]["quantity"] = 2.into()
            }),
            Box::new(|f| {
                f["document"]["circuits"][0]["branches"][0]["items"][0]["side_by_side"] =
                    true.into()
            }),
            Box::new(|f| {
                f["document"]["circuits"][0]["branches"][0]["items"][0]["intermediates"] = 5.into()
            }),
            Box::new(|f| {
                f["document"]["circuits"][0]["branches"][0]["items"][1]["intermediates"] = 1.into()
            }),
            // Push-buttons without a teleswitch; a teleswitch without any, or with too many (format 17).
            Box::new(|f| f["document"]["circuits"][0]["branches"][0]["buttons"] = 2.into()),
            Box::new(|f| {
                f["document"]["circuits"][0]["branches"][0]["device"] = "teleswitch".into()
            }),
            Box::new(|f| {
                f["document"]["circuits"][0]["branches"][0]["device"] = "teleswitch".into();
                f["document"]["circuits"][0]["branches"][0]["buttons"] = 11.into();
            }),
            // More symbols of push-buttons than the teleswitch has, or for a branch without one.
            Box::new(|f| {
                f["document"]["circuits"][0]["branches"][0]["device"] = "teleswitch".into();
                f["document"]["circuits"][0]["branches"][0]["buttons"] = 1.into();
                f["document"]["floors"][0]["placements"] = serde_json::json!([
                    { "id": 50, "what": { "t": "button", "branch": 8 }, "x": 0, "y": 0 },
                    { "id": 51, "what": { "t": "button", "branch": 8 }, "x": 10, "y": 0 }
                ]);
                f["document"]["next_id"] = 60.into();
            }),
            Box::new(|f| {
                f["document"]["floors"][0]["placements"] = serde_json::json!([{ "id": 50, "what": { "t": "button", "branch": 8 }, "x": 0, "y": 0 }]);
                f["document"]["next_id"] = 60.into();
            }),
            // Notes and transformers (format 18): too long, several lines, control characters, spaces at the ends.
            Box::new(|f| {
                f["document"]["circuits"][0]["branches"][0]["items"][1]["note"] =
                    "x".repeat(41).into()
            }),
            Box::new(|f| {
                f["document"]["circuits"][0]["branches"][0]["items"][1]["note"] =
                    "deux\nlignes".into()
            }),
            Box::new(|f| {
                f["document"]["circuits"][0]["branches"][0]["items"][1]["note"] = "tab\t".into()
            }),
            Box::new(|f| {
                f["document"]["circuits"][0]["branches"][0]["items"][1]["note"] = " espace".into()
            }),
            Box::new(|f| {
                f["document"]["circuits"][0]["branches"][0]["items"][1]["note"] = "fin ".into()
            }),
            Box::new(|f| {
                f["document"]["circuits"][0]["branches"][0]["items"][1]["note"] =
                    "a\u{2028}b".into()
            }),
            Box::new(|f| {
                f["document"]["circuits"][0]["branches"][0]["items"][1]["volts_in"] = 230.into()
            }),
            Box::new(|f| {
                f["document"]["circuits"][0]["branches"][0]["items"][1]["power_w"] = 60.into()
            }),
            // A transformer without its values, with a value out of bounds.
            Box::new(|f| {
                f["document"]["circuits"][0]["branches"][0]["items"][1]["kind"] =
                    "transformer".into()
            }),
            Box::new(|f| {
                f["document"]["circuits"][0]["branches"][0]["items"][1]["kind"] =
                    "transformer".into();
                f["document"]["circuits"][0]["branches"][0]["items"][1]["volts_in"] = 230.into();
                f["document"]["circuits"][0]["branches"][0]["items"][1]["volts_out"] = 0.into();
                f["document"]["circuits"][0]["branches"][0]["items"][1]["power_w"] = 60.into();
            }),
            Box::new(|f| {
                f["document"]["circuits"][0]["branches"][0]["items"][1]["kind"] =
                    "transformer".into();
                f["document"]["circuits"][0]["branches"][0]["items"][1]["volts_in"] = 1001.into();
                f["document"]["circuits"][0]["branches"][0]["items"][1]["volts_out"] = 12.into();
                f["document"]["circuits"][0]["branches"][0]["items"][1]["power_w"] = 60.into();
            }),
            Box::new(|f| {
                f["document"]["circuits"][0]["branches"][0]["items"][1]["kind"] =
                    "transformer".into();
                f["document"]["circuits"][0]["branches"][0]["items"][1]["volts_in"] = 230.into();
                f["document"]["circuits"][0]["branches"][0]["items"][1]["volts_out"] = 12.into();
                f["document"]["circuits"][0]["branches"][0]["items"][1]["power_w"] = 20_001.into();
            }),
            // The push-button is no element any more.
            Box::new(|f| {
                f["document"]["circuits"][0]["branches"][0]["items"][0]["kind"] =
                    "control_pushbutton".into()
            }),
            Box::new(|f| {
                f["document"]["circuits"][0]["branches"][0]["items"][1]["split"] = 2.into()
            }),
            Box::new(|f| f["document"]["circuits"][0]["branches"][0]["device"] = "toaster".into()),
            Box::new(|f| {
                f["document"]["circuits"][0]["branches"][0]["segment"] =
                    serde_json::json!({ "cable": "XYZ", "section_x10": 25, "laying": "embedded" })
            }),
            // A switch symbol of format 15 in a document of format 16.
            Box::new(
                |f| f["document"]["floors"][0]["placements"] = serde_json::json!([{ "id": 50, "what": { "t": "control", "point": 7 }, "x": 0, "y": 0 }]),
            ),
            Box::new(|f| f["document"]["next_id"] = 2.into()),
            Box::new(|f| f["document"]["differentials"][0]["parent"] = 1.into()),
            Box::new(|f| f["document"]["differentials"] = serde_json::json!([])),
            Box::new(|f| f["document"]["meta"]["client"] = "x".repeat(121).into()),
            Box::new(|f| f["document"]["meta"]["postcode"] = "9".repeat(121).into()),
            Box::new(|f| f["document"]["meta"]["client_city"] = "x".repeat(121).into()),
            Box::new(|f| f["document"]["meta"]["responsible_street"] = "x".repeat(121).into()),
            Box::new(|f| f["document"]["network"] = "tri999".into()),
        ];
        for (i, edit) in cases.iter().enumerate() {
            let text = tamper(&doc, |f| edit(f));
            assert_eq!(read(&text).unwrap_err(), CoreError::FileDamaged, "case {i}");
        }
    }

    fn filled() -> Document {
        let mut doc = sample();
        doc.meta.client = String::from("M. Dupont");
        doc.meta.client_street = String::from("Rue du Client");
        doc.meta.responsible_city = String::from("Jodoigne");
        doc.meta.responsible = String::from("Jean Électricien");
        doc.meta.vat = String::from("BE0123456789");
        doc.meta.number = String::from("2026-042");
        doc.meta.version = String::from("3");
        doc.meta.date = String::from("2026-11-11");
        doc.meta.a3 = true;
        doc
    }

    #[test]
    fn a_template_keeps_the_installation_and_drops_the_title_block() {
        let doc = filled();
        let text = write_template(&doc, "  Maison 3 façades\n ").unwrap();
        for private in [
            "Liège",
            "Dupont",
            "Rue du Client",
            "Jodoigne",
            "Électricien",
            "BE0123456789",
            "2026-042",
            "2026-11-11",
        ] {
            assert!(!text.contains(private), "{private}");
        }
        let (name, back) = read_template(&text).unwrap();
        assert_eq!(name, "Maison 3 façades");
        assert_eq!(
            (
                back.circuits.clone(),
                back.differentials.clone(),
                back.network
            ),
            (doc.circuits.clone(), doc.differentials.clone(), doc.network)
        );
        assert_eq!(
            (
                back.meta.version.as_str(),
                back.meta.a3,
                back.meta.address_line().as_str()
            ),
            ("1", true, "")
        );
    }

    #[test]
    fn a_template_needs_a_name_and_a_circuit() {
        assert_eq!(
            write_template(&sample(), " \t ").unwrap_err(),
            CoreError::InvalidValue
        );
        assert_eq!(
            write_template(&Document::new(), "Vide").unwrap_err(),
            CoreError::EmptyTemplate
        );
        assert_eq!(
            template_name(&"x".repeat(80)).map(|n| n.chars().count()),
            Some(MAX_TEMPLATE_NAME)
        );
    }

    #[test]
    fn a_template_and_a_project_are_not_mistaken_for_each_other() {
        let template = write_template(&sample(), "Cuisine").unwrap();
        assert_eq!(read(&template).unwrap_err(), CoreError::NotAProject);
        assert_eq!(
            read_template(&write(&sample())).unwrap_err(),
            CoreError::NotAProject
        );
    }

    #[test]
    fn a_crafted_template_is_checked_and_loses_its_title_block() {
        let template = write_template(&sample(), "Cuisine").unwrap();
        let edit = |f: &mut dyn FnMut(&mut serde_json::Value)| {
            let mut v: serde_json::Value = serde_json::from_str(&template).unwrap();
            f(&mut v);
            v.to_string()
        };
        // Same invariants as a project file.
        let bad = edit(&mut |v| v["document"]["circuits"][0]["breaker_a"] = 64.into());
        assert_eq!(read_template(&bad).unwrap_err(), CoreError::FileDamaged);
        let nameless = edit(&mut |v| v["name"] = "   ".into());
        assert_eq!(
            read_template(&nameless).unwrap_err(),
            CoreError::FileDamaged
        );
        let empty = edit(&mut |v| v["document"]["circuits"] = serde_json::json!([]));
        assert_eq!(read_template(&empty).unwrap_err(), CoreError::FileDamaged);
        let huge = edit(&mut |v| v["padding"] = " ".repeat(MAX_TEMPLATE_BYTES).into());
        assert_eq!(read_template(&huge).unwrap_err(), CoreError::FileTooLarge);
        let newer = edit(&mut |v| v["format"] = (FORMAT_VERSION + 1).into());
        assert_eq!(read_template(&newer).unwrap_err(), CoreError::FileTooNew);
        // A title block slipped into the file is dropped.
        let (_, doc) = read_template(&edit(&mut |v| {
            v["document"]["meta"]["client"] = "M. Dupont".into()
        }))
        .unwrap();
        assert!(doc.meta.client.is_empty());
    }

    #[test]
    fn a_format_4_file_opens_with_the_sockets_as_they_were_drawn() {
        // What format 4 wrote: no socket options at all.
        let mut doc = sample();
        let child = doc.differentials[1].id;
        let id = doc.fresh_id();
        let mut c = Circuit::new(id, child);
        let (p, b) = (doc.fresh_id(), doc.fresh_id());
        c.branches
            .push(Branch::new(b, vec![Point::new(p, "socket")]));
        doc.circuits.push(c);
        let old = tamper(&doc, |f| {
            f["format"] = 4.into();
            f["document"]["format"] = 4.into();
            for circuit in f["document"]["circuits"].as_array_mut().unwrap() {
                for b in circuit["branches"].as_array_mut().unwrap() {
                    for p in b["items"].as_array_mut().unwrap() {
                        for key in ["earth", "child_safe", "waterproof", "switched"] {
                            p.as_object_mut().unwrap().remove(key);
                        }
                    }
                }
            }
        });
        assert!(!old.contains("child_safe"));
        assert_eq!(read(&old).unwrap(), doc);
    }

    #[test]
    fn socket_options_on_another_point_are_a_damaged_file() {
        let doc = sample();
        // A light may be waterproof (format 20), nothing else; a switch not even that.
        let wet = tamper(&doc, |f| {
            f["document"]["circuits"][0]["branches"][0]["items"][1]["waterproof"] = true.into()
        });
        assert!(read(&wet).is_ok());
        for edit in [
            (|f: &mut serde_json::Value| {
                f["document"]["circuits"][0]["branches"][0]["items"][1]["earth"] = false.into()
            }) as fn(&mut serde_json::Value),
            |f| f["document"]["circuits"][0]["branches"][0]["items"][0]["waterproof"] = true.into(),
        ] {
            assert_eq!(
                read(&tamper(&doc, edit)).unwrap_err(),
                CoreError::FileDamaged
            );
        }
    }

    #[test]
    fn a_format_19_file_opens_as_it_was_and_cannot_hold_what_only_format_20_writes() {
        let doc = sample();
        let as_19 = |edit: fn(&mut serde_json::Value)| {
            tamper(&doc, |f| {
                f["format"] = 19.into();
                f["document"]["format"] = 19.into();
                edit(f);
            })
        };
        assert_eq!(read(&as_19(|_| {})).unwrap(), doc);
        for edit in [
            (|f: &mut serde_json::Value| f["document"]["differentials"][1]["name"] = "RDC".into())
                as fn(&mut serde_json::Value),
            |f| f["document"]["circuits"][0]["conduit"] = "icta".into(),
            |f| f["document"]["circuits"][0]["branches"][0]["items"][1]["waterproof"] = true.into(),
            |f| f["document"]["circuits"][0]["branches"][0]["items"][1]["kind"] = "beacon".into(),
            |f| {
                f["document"]["circuits"][0]["branches"][0]["items"][0]["kind"] =
                    "control_dimmer_bipolar".into()
            },
            |f| f["document"]["floors"][0]["zones"] = serde_json::json!([]),
            |f| f["document"]["floors"][0]["images"] = serde_json::json!([]),
        ] {
            assert_eq!(read(&as_19(edit)).unwrap_err(), CoreError::FileDamaged);
        }
        // In the current format: a material without a conduit laying, a lone capital as a name are damage.
        for edit in [
            (|f: &mut serde_json::Value| f["document"]["circuits"][0]["conduit"] = "icta".into())
                as fn(&mut serde_json::Value),
            |f| f["document"]["differentials"][1]["name"] = "B".into(),
        ] {
            assert_eq!(
                read(&tamper(&doc, edit)).unwrap_err(),
                CoreError::FileDamaged
            );
        }
    }

    #[test]
    fn a_format_20_file_reads_its_conduit_layings_as_a_laying_in_a_conduit() {
        let doc = sample();
        let as_20 = |edit: fn(&mut serde_json::Value)| {
            tamper(&doc, |f| {
                f["format"] = 20.into();
                f["document"]["format"] = 20.into();
                edit(f);
            })
        };
        assert_eq!(read(&as_20(|_| {})).unwrap(), doc);
        let old = read(&as_20(|f| {
            f["document"]["circuits"][0]["laying"] = "conduit_embedded".into();
            f["document"]["circuits"][0]["conduit"] = "icta".into();
            f["document"]["supply"]["laying"] = "conduit".into();
        }))
        .unwrap();
        let a = &old.circuits[0];
        assert_eq!(
            (a.laying.as_str(), a.in_conduit, a.conduit.as_deref()),
            ("embedded", true, Some("icta")),
            "C8, material kept"
        );
        assert_eq!(
            (old.supply.laying.as_str(), old.supply.in_conduit),
            ("surface", true),
            "C4"
        );
        // A file that says it is older cannot hold the new field; in the current format, the old layings are gone and
        // an overhead cable is never in a conduit.
        assert_eq!(
            read(&as_20(
                |f| f["document"]["circuits"][0]["in_conduit"] = true.into()
            ))
            .unwrap_err(),
            CoreError::FileDamaged
        );
        assert_eq!(
            read(&as_20(|f| f["document"]["meta"]["milliamps"] = true.into())).unwrap_err(),
            CoreError::FileDamaged
        );
        for edit in [
            (|f: &mut serde_json::Value| {
                f["document"]["circuits"][0]["laying"] = "conduit_embedded".into()
            }) as fn(&mut serde_json::Value),
            |f| {
                f["document"]["circuits"][0]["laying"] = "overhead".into();
                f["document"]["circuits"][0]["in_conduit"] = true.into();
            },
        ] {
            assert_eq!(
                read(&tamper(&doc, edit)).unwrap_err(),
                CoreError::FileDamaged
            );
        }
    }

    #[test]
    fn the_colour_of_a_light_comes_with_format_32_and_only_on_a_light() {
        // The first branch of the sample: a switch, then a light.
        let mut doc = sample();
        let old = tamper(&doc, |f| {
            f["format"] = 31.into();
            f["document"]["format"] = 31.into();
        });
        assert_eq!(read(&old).unwrap(), doc);
        let light = doc.circuits[0].branches[0].items[1].id;
        crate::command::apply(
            &mut doc,
            &crate::command::Command::SetLamp {
                point: light,
                tint: Some(crate::model::LampTint::Cold),
                strength: Some(crate::model::LampStrength::Weak),
            },
        )
        .unwrap();
        assert_eq!(read(&write(&doc)).unwrap(), doc);
        for (format, item, key, value) in [
            (31, 1, "tint", "warm"),
            (31, 1, "strength", "strong"),
            (32, 0, "tint", "warm"),
            (32, 1, "tint", "green"),
        ] {
            let bad = tamper(&sample(), |f| {
                f["format"] = format.into();
                f["document"]["format"] = format.into();
                f["document"]["circuits"][0]["branches"][0]["items"][item][key] = value.into();
            });
            assert_eq!(read(&bad).unwrap_err(), CoreError::FileDamaged);
        }
    }

    #[test]
    fn a_format_30_file_opens_with_rows_of_13_modules_and_no_other_width_passes() {
        let mut doc = Document::new();
        let old = tamper(&doc, |f| {
            f["format"] = 30.into();
            f["document"]["boards"][0]
                .as_object_mut()
                .unwrap()
                .remove("row_modules");
        });
        assert_eq!(read(&old).unwrap(), doc);
        doc.boards[0].row_modules = 24;
        assert_eq!(read(&write(&doc)).unwrap(), doc);
        for (format, modules) in [(FORMAT_VERSION, 14), (FORMAT_VERSION, 0), (30, 24)] {
            let bad = tamper(&doc, |f| {
                f["format"] = format.into();
                f["document"]["boards"][0]["row_modules"] = modules.into();
            });
            assert_eq!(read(&bad).unwrap_err(), CoreError::FileDamaged);
        }
    }

    /// What format 6 and older wrote: no board, no supply, differentials without their board.
    fn before_boards(f: &mut serde_json::Value) {
        let d = f["document"].as_object_mut().unwrap();
        d.remove("boards");
        d.remove("supply");
        for diff in f["document"]["differentials"].as_array_mut().unwrap() {
            diff.as_object_mut().unwrap().remove("board");
        }
    }

    #[test]
    fn a_format_5_file_opens_with_an_empty_plan() {
        // What format 5 wrote: no position plan and no board. Its differentials were numbered 2 and 3.
        let mut doc = Document::new();
        doc.floors.clear();
        doc.next_id = 4;
        let old = tamper(&doc, |f| {
            f["format"] = 5.into();
            f["document"]["format"] = 5.into();
            f["document"].as_object_mut().unwrap().remove("floors");
            before_boards(f);
        });
        let back = read(&old).unwrap();
        assert_eq!(back.format, FORMAT_VERSION);
        assert_eq!(back.floors, vec![Floor::new(4)]);
        assert_eq!(
            back.boards,
            vec![Board {
                id: 5,
                name: String::new(),
                feed: None,
                row_modules: 13
            }],
            "the main board took a fresh identifier"
        );
        assert_eq!(back.next_id, 6);
        assert_eq!(
            (back.differentials, back.circuits),
            (
                doc.differentials
                    .iter()
                    .map(|d| Differential {
                        board: 5,
                        ..d.clone()
                    })
                    .collect::<Vec<_>>(),
                doc.circuits
            )
        );
    }

    #[test]
    fn a_format_7_file_opens_with_the_cable_and_protection_it_was_drawn_with() {
        let doc = sample();
        let old = tamper(&doc, |f| {
            f["format"] = 7.into();
            f["document"]["format"] = 7.into();
            for c in f["document"]["circuits"].as_array_mut().unwrap() {
                let c = c.as_object_mut().unwrap();
                for key in [
                    "curve",
                    "breaking_ka_x10",
                    "rcd",
                    "conductors",
                    "protective",
                    "fire_class",
                    "length_m",
                ] {
                    c.remove(key);
                }
                for b in c["branches"].as_array_mut().unwrap() {
                    b.as_object_mut().unwrap().remove("segment");
                }
            }
        });
        assert!(!old.contains("\"breaking_ka_x10\""));
        let back = read(&old).unwrap();
        assert_eq!(
            back.circuits, doc.circuits,
            "curve C, 3 kA, a protective conductor, conductors after the network"
        );
    }

    #[test]
    fn a_format_14_file_opens_with_the_meter_alone() {
        let doc = sample();
        let old = tamper(&doc, |f| {
            f["format"] = 14.into();
            f["document"]["format"] = 14.into();
            let s = f["document"]["supply"].as_object_mut().unwrap();
            for key in [
                "conductors",
                "fire_class",
                "street",
                "meter_breaking_ka_x10",
                "earth_ohm_x10",
            ] {
                s.remove(key);
            }
        });
        assert!(!old.contains("earth_ohm_x10"));
        let back = read(&old).unwrap();
        assert_eq!(back.supply, doc.supply);
        assert!(!back.supply.operator_drawn());
    }

    /// Format 25: a shared earth and its disconnector are kept; a format 24 file has an earth of its own.
    #[test]
    fn a_common_earth_is_kept_and_a_format_24_file_has_none() {
        let mut doc = sample();
        doc.supply.common_earth = true;
        doc.supply.common_earth_switch = "Local compteurs".into();
        assert_eq!(read(&write(&doc)).unwrap().supply, doc.supply);
        let old = tamper(&sample(), |f| {
            f["format"] = 24.into();
            f["document"]["format"] = 24.into();
        });
        let back = read(&old).unwrap();
        assert!(!back.supply.common_earth && back.supply.common_earth_switch.is_empty());
        assert!(!write(&back).contains("common_earth"));
    }

    #[test]
    fn a_supply_no_command_would_produce_is_a_damaged_file() {
        use crate::command::{apply, Command};
        use crate::model::{StreetCable, Supply};
        let mut doc = sample();
        let street = StreetCable {
            cable: "EXVB".into(),
            section_x10: 100,
            conductors: Some(4),
            laying: "buried".into(),
            in_conduit: false,
        };
        let supply = Supply {
            street: Some(street),
            meter_breaking_ka_x10: Some(100),
            fire_class: Some("Cca".into()),
            conductors: Some(4),
            earth_ohm_x10: Some(250),
            ..Supply::default()
        };
        apply(&mut doc, &Command::SetSupply { supply }).unwrap();
        assert_eq!(read(&write(&doc)).unwrap().supply, doc.supply);
        for edit in [
            |f: &mut serde_json::Value| f["document"]["supply"]["street"]["cable"] = "ABC".into(),
            |f: &mut serde_json::Value| {
                f["document"]["supply"]["street"]["laying"] = "nowhere".into()
            },
            |f: &mut serde_json::Value| f["document"]["supply"]["street"]["conductors"] = 9.into(),
            |f: &mut serde_json::Value| {
                f["document"]["supply"]["meter_breaking_ka_x10"] = 30.into()
            },
            |f: &mut serde_json::Value| f["document"]["supply"]["fire_class"] = "Gca".into(),
            |f: &mut serde_json::Value| f["document"]["supply"]["conductors"] = 1.into(),
            |f: &mut serde_json::Value| f["document"]["supply"]["earth_ohm_x10"] = 0.into(),
            // A place for the common disconnector without a shared earth, or with a line break (format 25).
            |f: &mut serde_json::Value| {
                f["document"]["supply"]["common_earth_switch"] = "Cave".into()
            },
            |f: &mut serde_json::Value| {
                f["document"]["supply"]["common_earth"] = true.into();
                f["document"]["supply"]["common_earth_switch"] = "Cave\nlocal".into()
            },
        ] {
            assert_eq!(
                read(&tamper(&doc, edit)).unwrap_err(),
                CoreError::FileDamaged
            );
        }
        // A template keeps the operator's part, not the earth measured at that house.
        let (_, template) = read_template(&write_template(&doc, "Maison").unwrap()).unwrap();
        assert_eq!(
            template.supply,
            Supply {
                earth_ohm_x10: None,
                ..doc.supply.clone()
            }
        );
    }

    #[test]
    fn a_format_6_file_puts_everything_in_one_main_board() {
        use crate::command::{apply, Command};
        let mut doc = sample();
        let floor = doc.floors[0].id;
        let board = doc.main_board();
        apply(
            &mut doc,
            &Command::Place {
                floor,
                what: Placed::Board { board },
                x: 50,
                y: 50,
                angle: 0,
            },
        )
        .unwrap();
        let old = tamper(&doc, |f| {
            f["format"] = 6.into();
            f["document"]["format"] = 6.into();
            before_boards(f);
            f["document"]["floors"][0]["placements"][0]["what"] =
                serde_json::json!({ "t": "board" });
        });
        let back = read(&old).unwrap();
        let main = back.main_board();
        assert_eq!(back.boards.len(), 1);
        assert!(back.differentials.iter().all(|d| d.board == main));
        assert_eq!(
            back.floors[0].placements[0].what,
            Placed::Board { board: main },
            "the board symbol stays on the plan"
        );
        assert_eq!(back.supply, crate::model::Supply::default());
        assert_eq!(
            plan::wanted(&back, Placed::Board { board: main }),
            plan::placed(&back, Placed::Board { board: main })
        );
    }

    #[test]
    fn a_plan_no_command_would_produce_is_a_damaged_file() {
        use crate::command::{apply, Command};
        use crate::model::Placed;
        let mut doc = sample();
        let (floor, point) = (doc.floors[0].id, doc.circuits[0].points()[1].id);
        apply(
            &mut doc,
            &Command::AddWall {
                floor,
                x1: 0,
                y1: 0,
                x2: 400,
                y2: 0,
                kind: crate::model::WallKind::Partition,
            },
        )
        .unwrap();
        apply(
            &mut doc,
            &Command::AddRoom {
                floor,
                name: "Cuisine".into(),
                x: 200,
                y: 150,
            },
        )
        .unwrap();
        apply(
            &mut doc,
            &Command::Place {
                floor,
                what: Placed::Point { point },
                x: 200,
                y: 200,
                angle: 0,
            },
        )
        .unwrap();
        assert_eq!(read(&write(&doc)).unwrap(), doc);
        let cases: Vec<FileEdit> = vec![
            // The same light twice while it exists once.
            Box::new(|f| {
                let mut twin = f["document"]["floors"][0]["placements"][0].clone();
                twin["id"] = 900.into();
                f["document"]["next_id"] = 901.into();
                f["document"]["floors"][0]["placements"]
                    .as_array_mut()
                    .unwrap()
                    .push(twin);
            }),
            Box::new(|f| f["document"]["floors"][0]["placements"][0]["what"]["point"] = 999.into()),
            Box::new(|f| f["document"]["floors"][0]["placements"][0]["x"] = (-5).into()),
            Box::new(|f| f["document"]["floors"][0]["placements"][0]["id"] = 1.into()),
            Box::new(|f| f["document"]["floors"][0]["walls"][0]["x2"] = 100_000.into()),
            Box::new(|f| f["document"]["floors"][0]["walls"][0]["x2"] = 3.into()),
            Box::new(|f| f["document"]["floors"][0]["rooms"][0]["name"] = "".into()),
            Box::new(|f| f["document"]["floors"][0]["rooms"][0]["name"] = "x".repeat(61).into()),
            Box::new(|f| f["document"]["floors"] = serde_json::json!([])),
        ];
        for (i, edit) in cases.iter().enumerate() {
            let text = tamper(&doc, |f| edit(f));
            // An empty list of levels is repaired like an older file, not refused.
            if i == cases.len() - 1 {
                assert_eq!(read(&text).unwrap().floors.len(), 1);
            } else {
                assert_eq!(read(&text).unwrap_err(), CoreError::FileDamaged, "case {i}");
            }
        }
    }

    #[test]
    fn a_template_keeps_nothing_of_the_dwelling() {
        use crate::command::{apply, Command};
        use crate::model::Placed;
        let mut doc = sample();
        let floor = doc.floors[0].id;
        apply(
            &mut doc,
            &Command::AddWall {
                floor,
                x1: 0,
                y1: 0,
                x2: 400,
                y2: 0,
                kind: crate::model::WallKind::Partition,
            },
        )
        .unwrap();
        apply(
            &mut doc,
            &Command::AddRoom {
                floor,
                name: "Chambre de Zoé".into(),
                x: 200,
                y: 150,
            },
        )
        .unwrap();
        let board = doc.main_board();
        apply(
            &mut doc,
            &Command::Place {
                floor,
                what: Placed::Board { board },
                x: 50,
                y: 50,
                angle: 0,
            },
        )
        .unwrap();
        let text = write_template(&doc, "Maison").unwrap();
        assert!(!text.contains("Zoé"));
        let (_, back) = read_template(&text).unwrap();
        assert_eq!(back.floors, vec![Floor::new(floor)]);
    }

    #[test]
    fn a_file_breaking_the_rgie_still_opens() {
        // 32 A on 2.5 mm²: a finding for the verification panel, not a damaged file.
        let mut doc = sample();
        doc.circuits[0].breaker_a = 32;
        assert_eq!(read(&write(&doc)).unwrap(), doc);
    }

    #[test]
    fn format_26_openings_are_written_read_and_refused_in_older_files() {
        use crate::command::{apply, Command};
        use crate::model::{OpeningKind, WallKind};
        let mut doc = sample();
        let floor = doc.floors[0].id;
        apply(
            &mut doc,
            &Command::AddWall {
                floor,
                x1: 0,
                y1: 0,
                x2: 800,
                y2: 0,
                kind: WallKind::Exterior,
            },
        )
        .unwrap();
        let wall = doc.floors[0].walls[0].id;
        for (kind, at, flip) in [
            (OpeningKind::DoubleDoor, 50, 2),
            (OpeningKind::SlidingDoor, 250, 1),
            (OpeningKind::BayWindow, 400, 1),
        ] {
            apply(
                &mut doc,
                &Command::AddOpening {
                    wall,
                    kind,
                    at,
                    flip,
                },
            )
            .unwrap();
        }
        let text = write(&doc);
        assert_eq!(read(&text).unwrap(), doc);
        // A file claiming format 25 cannot carry format 26 opening kinds.
        let older = tamper(&doc, |f| f["format"] = 25.into());
        assert_eq!(read(&older).unwrap_err(), CoreError::FileDamaged);
        // A format 25 file with a plain door still opens as it was.
        let mut plain = sample();
        let floor = plain.floors[0].id;
        apply(
            &mut plain,
            &Command::AddWall {
                floor,
                x1: 0,
                y1: 0,
                x2: 400,
                y2: 0,
                kind: WallKind::Partition,
            },
        )
        .unwrap();
        let wall = plain.floors[0].walls[0].id;
        apply(
            &mut plain,
            &Command::AddOpening {
                wall,
                kind: OpeningKind::Door,
                at: 100,
                flip: 0,
            },
        )
        .unwrap();
        let plain_25 = tamper(&plain, |f| f["format"] = 25.into());
        assert_eq!(read(&plain_25).unwrap(), plain);
    }

    #[test]
    fn format_27_cone_detectors_are_written_read_and_refused_in_older_files() {
        use crate::command::{apply, Command};
        let mut doc = sample();
        let c = doc.circuits[0].id;
        for kind in ["control_detector_wide", "control_detector_narrow"] {
            apply(
                &mut doc,
                &Command::AddBranch {
                    circuit: c,
                    kind: kind.into(),
                },
            )
            .unwrap();
        }
        let text = write(&doc);
        assert_eq!(read(&text).unwrap(), doc);
        let older = tamper(&doc, |f| f["format"] = 26.into());
        assert_eq!(read(&older).unwrap_err(), CoreError::FileDamaged);
        // A format 26 file with the official E21 detector still opens as it was.
        let mut plain = sample();
        let c = plain.circuits[0].id;
        apply(
            &mut plain,
            &Command::AddBranch {
                circuit: c,
                kind: "control_detector".into(),
            },
        )
        .unwrap();
        let plain_26 = tamper(&plain, |f| f["format"] = 26.into());
        assert_eq!(read(&plain_26).unwrap(), plain);
    }

    #[test]
    fn format_28_third_level_differentials_are_written_read_and_refused_beyond() {
        use crate::command::{apply, Command};
        let mut doc = sample();
        let child = doc
            .differentials
            .iter()
            .find(|d| d.parent.is_some())
            .unwrap()
            .id;
        apply(
            &mut doc,
            &Command::AddDifferential {
                parent: Some(child),
                board: None,
            },
        )
        .unwrap();
        let third = doc.differentials.last().unwrap().clone();
        assert_eq!(read(&write(&doc)).unwrap(), doc);
        // A file claiming format 27 held two levels at most; one of format 27 with two levels opens as it was.
        let older = tamper(&doc, |f| f["format"] = 27.into());
        assert_eq!(read(&older).unwrap_err(), CoreError::FileDamaged);
        let plain = sample();
        assert_eq!(
            read(&tamper(&plain, |f| f["format"] = 27.into())).unwrap(),
            plain
        );
        // A fourth level, or two differentials under each other, is a damaged file.
        let mut fourth = doc.clone();
        let mut d = third.clone();
        d.id = fourth.fresh_id();
        d.parent = Some(third.id);
        fourth.differentials.push(d);
        assert_eq!(read(&write(&fourth)).unwrap_err(), CoreError::FileDamaged);
        let mut looped = doc.clone();
        let i = looped
            .differentials
            .iter()
            .position(|d| d.id == child)
            .unwrap();
        looped.differentials[i].parent = Some(third.id);
        assert_eq!(read(&write(&looped)).unwrap_err(), CoreError::FileDamaged);
    }

    #[test]
    fn format_29_winders_are_written_read_and_refused_in_older_files() {
        use crate::command::{apply, Command};
        use crate::model::StairShape;
        let mut doc = sample();
        let floor = doc.floors[0].id;
        apply(
            &mut doc,
            &Command::AddStair {
                floor,
                x: 500,
                y: 500,
            },
        )
        .unwrap();
        let stair = doc.floors[0].stairs[0].id;
        apply(
            &mut doc,
            &Command::SetStairShape {
                stair,
                shape: StairShape::Winder,
            },
        )
        .unwrap();
        assert_eq!(read(&write(&doc)).unwrap(), doc);
        let older = tamper(&doc, |f| f["format"] = 28.into());
        assert_eq!(read(&older).unwrap_err(), CoreError::FileDamaged);
        // A format 28 file with a landing opens as it was.
        let mut plain = doc.clone();
        apply(
            &mut plain,
            &Command::SetStairShape {
                stair,
                shape: StairShape::Quarter,
            },
        )
        .unwrap();
        assert_eq!(
            read(&tamper(&plain, |f| f["format"] = 28.into())).unwrap(),
            plain
        );
    }
}
