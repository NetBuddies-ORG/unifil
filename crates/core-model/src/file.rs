//! The `.unifil` file: the document as UTF-8 JSON in a small envelope, identical on both targets.
//! The core only turns a document into text and back; reading and writing the disk is the shell's job.
//! Everything read here is untrusted: it is checked against the same limits as the commands
//! before the engine accepts it. Format and decisions: `docs/adr/0003-fichier-unifil.md`.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::catalog;
use crate::command::{CoreError, BREAKERS_A, DIFF_RATINGS_A, SECTIONS_X10, SENSITIVITIES_MA};
use crate::model::{Document, Id, FORMAT_VERSION, META_FIELDS};

/// Marks a Unifil file, so that another JSON file is refused with a clear message.
pub const APP: &str = "unifil";
/// Largest file the core accepts. The reference project (400 points) weighs about 150 kB.
pub const MAX_FILE_BYTES: usize = 10 * 1024 * 1024;
/// Oldest format that can be read. Formats 1 to 3 only ever lived in the prototype's browser storage.
pub const OLDEST_FORMAT: u32 = 4;

// Bounds far above a real house (reference project: 3 boards, 40 circuits, 400 points),
// so that a crafted file cannot make the app slow or exhaust its memory.
const MAX_DIFFERENTIALS: usize = 64;
const MAX_CIRCUITS: usize = 500;
const MAX_POINTS: usize = 5_000;
const MAX_ID: Id = 1_000_000_000;

#[derive(Serialize)]
struct FileOut<'a> {
    app: &'static str,
    format: u32,
    document: &'a Document,
}

#[derive(Deserialize)]
struct FileIn {
    app: String,
    format: u32,
    document: serde_json::Value,
}

/// The file content for `doc`. Indented so that a file stays readable and diffable.
pub fn write(doc: &Document) -> String {
    let out = FileOut { app: APP, format: FORMAT_VERSION, document: doc };
    serde_json::to_string_pretty(&out).expect("a document always serialises")
}

/// Reads a file written by `write` (this version or an older readable one) and checks it.
pub fn read(text: &str) -> Result<Document, CoreError> {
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
    // Migrations from an older format go here, one step per version, before parsing.
    let mut doc: Document = serde_json::from_value(file.document).map_err(|_| CoreError::FileDamaged)?;
    doc.format = FORMAT_VERSION;
    validate(&doc)?;
    Ok(doc)
}

/// Checks that a document coming from outside (file, browser storage) respects every invariant the
/// commands guarantee. Rules about the installation itself are findings, not invariants: a file that
/// breaks the RGIE still opens, it is the verification panel that reports it.
pub fn validate(doc: &Document) -> Result<(), CoreError> {
    let bad = Err(CoreError::FileDamaged);
    if doc.format != FORMAT_VERSION || doc.next_id > MAX_ID {
        return bad;
    }
    let points = doc.circuits.iter().map(|c| c.points.len()).sum::<usize>();
    if doc.differentials.is_empty() || doc.differentials.len() > MAX_DIFFERENTIALS || doc.circuits.len() > MAX_CIRCUITS || points > MAX_POINTS {
        return bad;
    }

    // Identifiers are unique across the document and below `next_id`, so `fresh_id` never collides.
    let mut ids = HashSet::new();
    let ids_ok = doc.differentials.iter().map(|d| d.id)
        .chain(doc.circuits.iter().map(|c| c.id))
        .chain(doc.circuits.iter().flat_map(|c| c.points.iter().map(|p| p.id)))
        .all(|id| id < doc.next_id && ids.insert(id));
    if !ids_ok {
        return bad;
    }

    let mut meta = doc.meta.clone();
    if META_FIELDS.iter().any(|f| meta.field_mut(f).is_some_and(|v| v.chars().count() > 120)) {
        return bad;
    }

    for d in &doc.differentials {
        if !SENSITIVITIES_MA.contains(&d.sensitivity_ma) || !DIFF_RATINGS_A.contains(&d.rating_a) {
            return bad;
        }
        // Two levels at most: a child hangs under a head differential.
        if let Some(parent) = d.parent {
            if parent == d.id || doc.differential(parent).is_none_or(|p| p.parent.is_some()) {
                return bad;
            }
        }
    }

    for c in &doc.circuits {
        let circuit_ok = doc.differential(c.differential).is_some()
            && BREAKERS_A.contains(&c.breaker_a)
            && SECTIONS_X10.contains(&c.section_x10)
            && (!c.three_phase || doc.network.is_three_phase())
            && catalog::CABLES.contains(&c.cable.as_str())
            && catalog::laying(&c.laying).is_some()
            && c.name.chars().count() <= 60;
        if !circuit_ok {
            return bad;
        }
        for p in &c.points {
            let Some(kind) = catalog::kind(&p.kind) else { return bad };
            let control_ok = match &p.control {
                Some(key) => kind.light && catalog::control(key).is_some(),
                None => true,
            };
            let device_ok = match &p.device {
                Some(key) => catalog::device(key).is_some_and(|d| kind.light || !d.light_only),
                None => true,
            };
            let point_ok = (1..=8).contains(&p.quantity)
                && (1..=4).contains(&p.per_box)
                && (p.per_box == 1 || kind.socket)
                && (1..=6).contains(&p.buttons)
                && control_ok
                && device_ok;
            if !point_ok {
                return bad;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Circuit, Point};

    fn sample() -> Document {
        let mut doc = Document::new();
        let child = doc.differentials[1].id;
        let id = doc.fresh_id();
        let mut c = Circuit::new(id, child);
        c.name = String::from("Cuisine");
        let p = doc.fresh_id();
        let mut light = Point::new(p, "light");
        light.control = Some(String::from("two_way"));
        c.points.push(light);
        doc.circuits.push(c);
        doc.meta.address = String::from("Rue de l'Exemple 12, 4000 Liège");
        doc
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
        assert!(text.starts_with("{\n  \"app\": \"unifil\",\n  \"format\": 4,"));
        assert_eq!(read(&text).unwrap(), doc);
    }

    #[test]
    fn another_file_is_not_a_project() {
        assert_eq!(read("not json").unwrap_err(), CoreError::NotAProject);
        assert_eq!(read("{\"name\":\"package\"}").unwrap_err(), CoreError::NotAProject);
        let other = tamper(&sample(), |f| f["app"] = "trikker".into());
        assert_eq!(read(&other).unwrap_err(), CoreError::NotAProject);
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
        let cases: Vec<Box<dyn Fn(&mut serde_json::Value)>> = vec![
            Box::new(|f| f["document"]["circuits"][0]["points"][0]["kind"] = "toaster".into()),
            Box::new(|f| f["document"]["circuits"][0]["breaker_a"] = 63.into()),
            Box::new(|f| f["document"]["circuits"][0]["differential"] = 999.into()),
            Box::new(|f| f["document"]["circuits"][0]["points"][0]["quantity"] = 0.into()),
            Box::new(|f| f["document"]["circuits"][0]["points"][0]["per_box"] = 2.into()),
            Box::new(|f| f["document"]["circuits"][0]["points"][0]["id"] = 1.into()),
            Box::new(|f| f["document"]["next_id"] = 2.into()),
            Box::new(|f| f["document"]["differentials"][0]["parent"] = 1.into()),
            Box::new(|f| f["document"]["differentials"] = serde_json::json!([])),
            Box::new(|f| f["document"]["meta"]["client"] = "x".repeat(121).into()),
            Box::new(|f| f["document"]["network"] = "tri999".into()),
        ];
        for (i, edit) in cases.iter().enumerate() {
            let text = tamper(&doc, |f| edit(f));
            assert_eq!(read(&text).unwrap_err(), CoreError::FileDamaged, "case {i}");
        }
    }

    #[test]
    fn a_file_breaking_the_rgie_still_opens() {
        // 32 A on 2.5 mm²: a finding for the verification panel, not a damaged file.
        let mut doc = sample();
        doc.circuits[0].breaker_a = 32;
        assert_eq!(read(&write(&doc)).unwrap(), doc);
    }
}
