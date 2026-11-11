//! The engine is the only door into the core: a JSON request in, a JSON reply out.
//! The desktop shell (Tauri) and the web shell (WebAssembly) both call `dispatch`, nothing else,
//! so the two targets cannot drift apart.

use serde::{Deserialize, Serialize};

use crate::command::{apply, Command, CoreError};
use std::collections::BTreeMap;

use crate::catalog::{self, Control, Device, Kind, Laying};
use crate::dossier::{self, Sheet, Texts};
use crate::file;
use crate::pdf;
use crate::symbols;
use crate::labels::{self, Labels};
use crate::layout::{self, Scene};
use crate::listing::{self, Row};
use crate::model::Document;
use crate::rules::{self, Finding};

/// What the current offer allows. The shell decides the values; the core only enforces them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entitlements {
    /// `None` = no limit.
    pub max_circuits: Option<u32>,
    /// Print "not valid for inspection" on every exported page.
    pub watermark: bool,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Request {
    Get,
    Apply { command: Command },
    Undo,
    Redo,
    /// Replace the document with one kept by the shell (browser storage). Checked, undoable.
    Load { document: Document },
    /// Start an empty project. `date` comes from the shell (the core has no clock). Clears the history.
    New { date: String },
    /// Switch to the project read from a `.unifil` file. Clears the history: undoing must never bring
    /// back the content of another file into this one.
    Open { file: String },
    /// Replace the current content with a `.unifil` file, as an undoable step (web: one project at a time).
    Import { file: String },
    /// Answer the `.unifil` content of the document in `Reply::file`. Changes nothing.
    Save,
    /// The shell has written the file: the document is no longer `dirty`.
    Saved,
    /// The interface's translations, by key, used to write the printed dossier. Not part of the document.
    Texts { texts: Texts },
    /// Answer the dossier as a PDF file (ASCII text) in `Reply::file`. Changes nothing.
    Pdf,
}

/// Everything a view needs to draw itself; derived data is computed here, never in the UI.
#[derive(Clone, Debug, Serialize)]
pub struct View {
    pub document: Document,
    pub labels: Labels,
    /// The single-line diagram, laid out: the UI draws these primitives as they are.
    pub scene: Scene,
    /// The diagram as printed, one scene per sheet.
    pub pages: Vec<Scene>,
    /// The list of circuits printed in the file.
    pub rows: Vec<Row>,
    /// The printed dossier, sheet by sheet: what the preview shows and the PDF contains.
    pub sheets: Vec<Sheet>,
    /// Every symbol drawing, by name (`symbols::all`): the single source for the screen and the PDF.
    pub symbols: BTreeMap<String, String>,
    pub catalog: &'static [Kind],
    pub controls: &'static [Control],
    pub devices: &'static [Device],
    pub cables: &'static [&'static str],
    pub layings: &'static [Laying],
    pub findings: Vec<Finding>,
    pub can_undo: bool,
    pub can_redo: bool,
    /// The document differs from the last file opened or saved.
    pub dirty: bool,
    pub entitlements: Entitlements,
}

#[derive(Clone, Debug, Serialize)]
pub struct Reply {
    pub ok: bool,
    pub error: Option<CoreError>,
    pub view: View,
    /// The `.unifil` content in the reply to `Save`, the PDF in the reply to `Pdf`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
}

const UNDO_DEPTH: usize = 100;

pub struct Engine {
    doc: Document,
    undo: Vec<Document>,
    redo: Vec<Document>,
    /// The document as last opened or saved, to tell whether there is something to save.
    saved: Document,
    texts: Texts,
    entitlements: Entitlements,
}

impl Engine {
    pub fn new(entitlements: Entitlements) -> Self {
        Engine { doc: Document::new(), undo: Vec::new(), redo: Vec::new(), saved: Document::new(), texts: Texts::new(), entitlements }
    }

    pub fn document(&self) -> &Document {
        &self.doc
    }

    pub fn view(&self) -> View {
        let labels = labels::compute(&self.doc);
        let pages = layout::printed(&self.doc, &labels);
        let rows = listing::rows(&self.doc, &labels);
        View {
            document: self.doc.clone(),
            scene: layout::unifilaire(&self.doc, &labels),
            sheets: dossier::sheets(&self.doc, &pages, &rows, self.entitlements.watermark, &self.texts),
            symbols: symbols::all(),
            pages,
            rows,
            catalog: catalog::KINDS,
            controls: catalog::CONTROLS,
            devices: catalog::DEVICES,
            cables: catalog::CABLES,
            layings: catalog::LAYINGS,
            labels,
            findings: rules::check(&self.doc),
            can_undo: !self.undo.is_empty(),
            can_redo: !self.redo.is_empty(),
            dirty: self.doc != self.saved,
            entitlements: self.entitlements,
        }
    }

    /// Applies a request. The only answer besides the view is the file content asked by `Save`.
    pub fn handle(&mut self, request: Request) -> Result<Option<String>, CoreError> {
        match request {
            Request::Get => {}
            Request::Apply { command } => {
                // Snapshot-based undo keeps the prototype simple; inverse commands can replace it later.
                let mut next = self.doc.clone();
                apply(&mut next, &command, self.entitlements.max_circuits)?;
                if next != self.doc {
                    self.push_undo();
                    self.doc = next;
                    self.redo.clear();
                }
            }
            Request::Undo => {
                if let Some(prev) = self.undo.pop() {
                    self.redo.push(std::mem::replace(&mut self.doc, prev));
                }
            }
            Request::Redo => {
                if let Some(next) = self.redo.pop() {
                    self.undo.push(std::mem::replace(&mut self.doc, next));
                }
            }
            Request::Load { document } => {
                file::validate(&document)?;
                self.replace(document);
            }
            Request::New { date } => {
                let mut doc = Document::new();
                doc.meta.date = date.trim().chars().take(120).collect();
                self.switch_to(doc);
            }
            Request::Open { file } => self.switch_to(file::read(&file)?),
            Request::Import { file } => {
                let doc = file::read(&file)?;
                self.replace(doc.clone());
                self.saved = doc;
            }
            Request::Save => return Ok(Some(file::write(&self.doc))),
            Request::Saved => self.saved = self.doc.clone(),
            Request::Texts { texts } => self.texts = texts,
            Request::Pdf => {
                let labels = labels::compute(&self.doc);
                let pages = layout::printed(&self.doc, &labels);
                let rows = listing::rows(&self.doc, &labels);
                let sheets = dossier::sheets(&self.doc, &pages, &rows, self.entitlements.watermark, &self.texts);
                return Ok(Some(pdf::document(&sheets, &pages, &self.texts, self.doc.meta.a3, &self.doc.meta.address)));
            }
        }
        Ok(None)
    }

    /// Another content in the same project: the previous one stays one `Undo` away.
    fn replace(&mut self, doc: Document) {
        self.push_undo();
        self.doc = doc;
        self.redo.clear();
    }

    /// Another project: no history, nothing to save yet.
    fn switch_to(&mut self, doc: Document) {
        self.undo.clear();
        self.redo.clear();
        self.saved = doc.clone();
        self.doc = doc;
    }

    fn push_undo(&mut self) {
        if self.undo.len() == UNDO_DEPTH {
            self.undo.remove(0);
        }
        self.undo.push(self.doc.clone());
    }

    /// JSON in, JSON out. Never panics on bad input: it answers `bad_request`.
    pub fn dispatch(&mut self, request_json: &str) -> String {
        let (error, file) = match serde_json::from_str::<Request>(request_json) {
            Ok(request) => match self.handle(request) {
                Ok(file) => (None, file),
                Err(e) => (Some(e), None),
            },
            Err(_) => (Some(CoreError::BadRequest), None),
        };
        let reply = Reply { ok: error.is_none(), error, view: self.view(), file };
        serde_json::to_string(&reply).unwrap_or_else(|_| String::from("{\"ok\":false}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::*;

    fn engine() -> Engine {
        Engine::new(Entitlements::default())
    }

    /// Findings about the installation, leaving aside the title block (a new document has none filled in).
    fn findings(e: &Engine) -> Vec<crate::rules::Finding> {
        e.view().findings.into_iter().filter(|f| !f.code.starts_with("missing_")).collect()
    }

    fn child(e: &Engine) -> Id {
        e.document().differentials.iter().find(|d| d.parent.is_some()).unwrap().id
    }

    fn add_circuit(e: &mut Engine) -> Id {
        let d = child(e);
        e.handle(Request::Apply { command: Command::AddCircuit { differential: d } }).unwrap();
        e.document().circuits.last().unwrap().id
    }

    #[test]
    fn a_single_point_takes_the_letter_alone() {
        let mut e = engine();
        let c = add_circuit(&mut e);
        e.handle(Request::Apply { command: Command::AddPoint { circuit: c, kind: "cooker".into() } }).unwrap();
        let p = e.document().circuits[0].points[0].id;
        assert_eq!(e.view().labels.points[&p], "A");
        e.handle(Request::Apply { command: Command::AddPoint { circuit: c, kind: "socket".into() } }).unwrap();
        assert_eq!(e.view().labels.points[&p], "A1");
    }

    #[test]
    fn undo_and_redo_restore_the_document() {
        let mut e = engine();
        let before = e.document().clone();
        add_circuit(&mut e);
        let after = e.document().clone();
        e.handle(Request::Undo).unwrap();
        assert_eq!(e.document(), &before);
        e.handle(Request::Redo).unwrap();
        assert_eq!(e.document(), &after);
    }

    #[test]
    fn breaker_above_table_4_11_is_reported() {
        let mut e = engine();
        let c = add_circuit(&mut e);
        e.handle(Request::Apply { command: Command::SetBreaker { circuit: c, amps: 32 } }).unwrap();
        let f = findings(&e);
        assert_eq!(f.len(), 1);
        assert_eq!((f[0].code, f[0].value, f[0].limit), ("breaker_too_high", 32, 20));
    }

    #[test]
    fn the_free_offer_caps_the_number_of_circuits() {
        let mut e = Engine::new(Entitlements { max_circuits: Some(2), watermark: true });
        add_circuit(&mut e);
        add_circuit(&mut e);
        let d = child(&e);
        let err = e.handle(Request::Apply { command: Command::AddCircuit { differential: d } }).unwrap_err();
        assert_eq!(err, CoreError::CircuitLimit { max: 2 });
        assert_eq!(e.document().circuits.len(), 2);
    }

    #[test]
    fn dispatch_speaks_json_and_survives_garbage() {
        let mut e = engine();
        let d = child(&e);
        let reply = e.dispatch(&format!("{{\"op\":\"apply\",\"command\":{{\"type\":\"add_circuit\",\"differential\":{d}}}}}"));
        assert!(reply.contains("\"ok\":true"));
        let bad = e.dispatch("not json");
        assert!(bad.contains("\"ok\":false") && bad.contains("bad_request"));
        assert_eq!(e.document().circuits.len(), 1);
    }

    #[test]
    fn an_unknown_kind_is_refused_and_changes_nothing() {
        let mut e = engine();
        let c = add_circuit(&mut e);
        let err = e.handle(Request::Apply { command: Command::AddPoint { circuit: c, kind: "toaster".into() } }).unwrap_err();
        assert_eq!(err, CoreError::UnknownKind);
        assert!(e.document().circuits[0].points.is_empty());
    }

    #[test]
    fn a_washing_machine_sharing_its_circuit_is_reported() {
        let mut e = engine();
        let c = add_circuit(&mut e);
        e.handle(Request::Apply { command: Command::AddPoint { circuit: c, kind: "washing_machine".into() } }).unwrap();
        assert!(findings(&e).is_empty());
        e.handle(Request::Apply { command: Command::AddPoint { circuit: c, kind: "socket".into() } }).unwrap();
        assert!(e.view().findings.iter().any(|f| f.code == "dedicated_not_alone"));
    }

    #[test]
    fn a_teleswitch_switches_the_light_to_pushbuttons() {
        let mut e = engine();
        let c = add_circuit(&mut e);
        e.handle(Request::Apply { command: Command::AddPoint { circuit: c, kind: "light".into() } }).unwrap();
        let p = e.document().circuits[0].points[0].id;
        assert_eq!(e.document().circuits[0].points[0].control.as_deref(), Some("switch"));
        e.handle(Request::Apply { command: Command::SetDevice { point: p, device: Some("teleswitch".into()) } }).unwrap();
        let point = &e.document().circuits[0].points[0];
        assert_eq!((point.control.as_deref(), point.buttons), (Some("pushbutton"), 2));
        // Back to a plain switch: the drawing is inconsistent and says so, without citing the RGIE.
        e.handle(Request::Apply { command: Command::SetControl { point: p, control: Some("switch".into()) } }).unwrap();
        let f = e.view().findings;
        assert!(f.iter().any(|x| x.code == "device_needs_pushbuttons" && x.reference.is_empty() && !x.verified));
    }

    #[test]
    fn a_teleswitch_on_a_socket_is_refused() {
        let mut e = engine();
        let c = add_circuit(&mut e);
        e.handle(Request::Apply { command: Command::AddPoint { circuit: c, kind: "socket".into() } }).unwrap();
        let p = e.document().circuits[0].points[0].id;
        let err = e.handle(Request::Apply { command: Command::SetDevice { point: p, device: Some("teleswitch".into()) } }).unwrap_err();
        assert_eq!(err, CoreError::InvalidValue);
    }

    #[test]
    fn the_cable_name_follows_type_and_section() {
        let mut e = engine();
        let c = add_circuit(&mut e);
        e.handle(Request::Apply { command: Command::SetCable { circuit: c, cable: "VOB".into() } }).unwrap();
        assert!(e.view().scene.texts.iter().any(|t| t.text == "VOB 3G2,5"));
        assert!(e.view().findings.iter().any(|f| f.code == "wires_need_conduit"));
        e.handle(Request::Apply { command: Command::SetLaying { circuit: c, laying: "conduit_embedded".into() } }).unwrap();
        assert!(findings(&e).is_empty());
    }

    #[test]
    fn the_title_block_fields_are_required_and_set_by_command() {
        let mut e = engine();
        assert!(e.view().findings.iter().any(|f| f.code == "missing_address" && f.reference == "3.1.2.1 a"));
        e.handle(Request::Apply { command: Command::SetMeta { field: "address".into(), value: "  Rue de l'Exemple 12  ".into() } }).unwrap();
        assert_eq!(e.document().meta.address, "Rue de l'Exemple 12");
        assert!(!e.view().findings.iter().any(|f| f.code == "missing_address"));
        let err = e.handle(Request::Apply { command: Command::SetMeta { field: "password".into(), value: "x".into() } }).unwrap_err();
        assert_eq!(err, CoreError::InvalidValue);
    }

    #[test]
    fn the_list_of_circuits_groups_identical_points() {
        let mut e = engine();
        let c = add_circuit(&mut e);
        for _ in 0..2 {
            e.handle(Request::Apply { command: Command::AddPoint { circuit: c, kind: "socket".into() } }).unwrap();
        }
        let p = e.document().circuits[0].points[0].id;
        e.handle(Request::Apply { command: Command::SetQuantity { point: p, quantity: 3 } }).unwrap();
        let row = &e.view().rows[0];
        assert_eq!((row.letter.as_str(), row.cable.as_str(), row.poles), ("A", "XVB 3G2,5", 2));
        assert_eq!(row.content, vec![(String::from("socket"), 4)]);
    }

    #[test]
    fn saving_then_opening_restores_the_project_without_history() {
        let mut e = engine();
        add_circuit(&mut e);
        assert!(e.view().dirty);
        let file = e.handle(Request::Save).unwrap().unwrap();
        assert!(e.view().dirty, "Save alone does not know whether the shell managed to write");
        e.handle(Request::Saved).unwrap();
        assert!(!e.view().dirty);
        let saved = e.document().clone();

        e.handle(Request::New { date: "2026-11-11".into() }).unwrap();
        assert_eq!(e.document().meta.date, "2026-11-11");
        assert!(!e.view().dirty && !e.view().can_undo);

        e.handle(Request::Open { file }).unwrap();
        assert_eq!(e.document(), &saved);
        assert!(!e.view().dirty && !e.view().can_undo);
        add_circuit(&mut e);
        e.handle(Request::Undo).unwrap();
        assert!(!e.view().dirty, "undoing back to the saved state is clean again");
    }

    #[test]
    fn a_refused_file_leaves_the_project_untouched() {
        let mut e = engine();
        add_circuit(&mut e);
        let before = e.document().clone();
        let reply = e.dispatch(r#"{"op":"open","file":"{\"app\":\"unifil\",\"format\":99,\"document\":{}}"}"#);
        assert!(reply.contains("file_too_new"));
        assert_eq!(e.document(), &before);
        assert!(e.view().can_undo);
    }

    #[test]
    fn an_import_can_be_undone() {
        let mut e = engine();
        let file = e.handle(Request::Save).unwrap().unwrap();
        add_circuit(&mut e);
        let mine = e.document().clone();
        e.handle(Request::Import { file }).unwrap();
        assert!(e.document().circuits.is_empty() && !e.view().dirty);
        e.handle(Request::Undo).unwrap();
        assert_eq!(e.document(), &mine);
    }

    #[test]
    fn a_stored_document_is_checked_before_loading() {
        let mut e = engine();
        let mut bad = Document::new();
        bad.differentials.clear();
        assert_eq!(e.handle(Request::Load { document: bad }).unwrap_err(), CoreError::FileDamaged);
        assert!(!e.view().can_undo);
    }

    #[test]
    fn only_the_save_reply_carries_the_file() {
        let mut e = engine();
        assert!(!e.dispatch(r#"{"op":"get"}"#).contains("\"file\""));
        let reply: serde_json::Value = serde_json::from_str(&e.dispatch(r#"{"op":"save"}"#)).unwrap();
        assert!(reply["file"].as_str().unwrap().contains("\"app\": \"unifil\""));
    }

    #[test]
    fn the_pdf_uses_the_translations_given_by_the_interface() {
        let mut e = engine();
        let texts = r#"{"op":"texts","texts":{"dossier.diagram":"Eendraadsschema"}}"#;
        assert!(e.dispatch(texts).contains("Eendraadsschema"), "the preview sheets are translated");
        let before = e.document().clone();
        let pdf = e.handle(Request::Pdf).unwrap().unwrap();
        assert!(pdf.starts_with("%PDF-") && pdf.contains("(Eendraadsschema)"));
        assert_eq!(e.document(), &before);
        assert!(!e.view().can_undo, "neither texts nor the PDF are steps of the document");
    }

    #[test]
    fn nine_sockets_on_a_circuit_are_reported() {
        let mut e = engine();
        let c = add_circuit(&mut e);
        e.handle(Request::Apply { command: Command::AddPoint { circuit: c, kind: "socket".into() } }).unwrap();
        e.handle(Request::Apply { command: Command::AddPoint { circuit: c, kind: "socket".into() } }).unwrap();
        let p = e.document().circuits[0].points[0].id;
        e.handle(Request::Apply { command: Command::SetQuantity { point: p, quantity: 8 } }).unwrap();
        assert!(e.view().findings.iter().any(|f| f.code == "too_many_sockets" && f.value == 9));
    }
}
