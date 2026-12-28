//! The engine is the only door into the core: a JSON request in, a JSON reply out.
//! The desktop shell (Tauri) and the web shell (WebAssembly) both call `dispatch`, nothing else,
//! so the two targets cannot drift apart.

use serde::{Deserialize, Serialize};

use crate::command::{apply, Command, CoreError};
use std::collections::BTreeMap;

use crate::album::{self, Album};
use crate::catalog::{self, Device, Kind, Laying};
use crate::dossier::{self, Sheet, Texts};
use crate::file;
use crate::labels::{self, Labels};
use crate::layout::{self, Scene};
use crate::listing::{self, Row};
use crate::model::{Document, Id};
use crate::pdf;
use crate::picture::{self, Pictures};
use crate::rules::REFERENCE;
use crate::rules::{self, Finding};
use crate::symbols;
use crate::templates;
use crate::thumbnail;

/// What the person responsible for the work writes in every title block, kept by the shell
/// ("Mes informations") and given to each new project.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    #[serde(default)]
    pub responsible: String,
    #[serde(default)]
    pub quality: String,
    #[serde(default)]
    pub vat: String,
    /// The person's own address, field by field like `Meta`. Absent from an older profile: empty.
    #[serde(default)]
    pub street: String,
    #[serde(default)]
    pub house: String,
    #[serde(default)]
    pub postcode: String,
    #[serde(default)]
    pub city: String,
    #[serde(default)]
    pub country: String,
}

/// The screens of the interface, as `Request::Show` names them. Only the plan, the dossier and the board view of
/// the installation change the view.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Screen {
    #[default]
    Home,
    Project,
    Installation,
    /// The installation shown as the front of its boards (`board_view`, `docs/adr/0035-vue-tableau.md`).
    Board,
    Plan,
    Dossier,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Request {
    Get,
    Apply {
        command: Command,
    },
    Undo,
    Redo,
    /// Start from a document kept by the shell (browser storage): checked, no history. It still counts
    /// as unsaved (`dirty`) until it is written to a file, since the browser may lose it. `pictures`: those of
    /// its levels, by key, kept apart by the shell; a level whose picture is missing or wrong loses it, the rest
    /// of the work stays.
    Load {
        /// Kept as written, of any readable format: brought to the current one like a file (`file::from_value`).
        #[cfg_attr(test, ts(type = "unknown"))]
        document: serde_json::Value,
        #[serde(default)]
        pictures: BTreeMap<String, String>,
    },
    /// Puts a picture (JPEG or PNG, in base64) under a level to trace over, as an undoable step
    /// (`docs/adr/0018-fond-de-plan.md`). The picture is checked and kept beside the document.
    Background {
        floor: Id,
        data: String,
    },
    /// Lay a JPEG picture given in base64 on a level, centred on (x, y), printed (format 20). The interface turns
    /// any picture into a JPEG first: the dossier writes no other kind.
    Image {
        floor: Id,
        data: String,
        x: i32,
        y: i32,
    },
    /// Set or clear the company logo in the title block (JPEG in base64; `None` clears it).
    Logo {
        #[cfg_attr(test, ts(optional = nullable))]
        data: Option<String>,
    },
    /// Answer a picture kept beside the document as a `data:` address in `Reply::file`. Changes nothing.
    Picture {
        key: String,
    },
    /// Start a project. `date` comes from the shell (the core has no clock). Clears the history.
    /// `template`: a key of `templates::TEMPLATES` or `templates::EXAMPLE`; `template_file`: a personal template
    /// kept by the shell (`file::read_template`), never both; `profile`: the title block of the person
    /// responsible. All are part of the starting point: the new project is not `dirty`.
    New {
        date: String,
        #[cfg_attr(test, ts(optional = nullable))]
        #[serde(default)]
        template: Option<String>,
        #[cfg_attr(test, ts(optional = nullable))]
        #[serde(default)]
        template_file: Option<String>,
        #[cfg_attr(test, ts(optional = nullable))]
        #[serde(default)]
        profile: Option<Profile>,
    },
    /// Switch to a copy of a `.unifil` file: `mode` "version" (next version of the same dossier) or
    /// "client" (same installation drawing, title block emptied for another client). Clears the history.
    Duplicate {
        file: String,
        #[cfg_attr(test, ts(type = "'version' | 'client'"))]
        mode: String,
        date: String,
    },
    /// Answer a small picture of the diagram in `Reply::file` (`thumbnail::svg`). Changes nothing.
    Thumbnail,
    /// Answer in `Reply::preview` the pictures of an installation and where a visit of them stops
    /// (`thumbnail::preview`), for the home screen. `template`: a key of `templates::TEMPLATES` or
    /// `templates::EXAMPLE`, to preview that template instead of the open document. Changes nothing.
    Preview {
        #[cfg_attr(test, ts(optional = nullable))]
        #[serde(default)]
        template: Option<String>,
    },
    /// Answer in `Reply::lesson` the sheets of the example project that the section "Apprendre" shows, and where each
    /// step and word is on them (`lesson::lesson`), in the language of the interface. Changes nothing.
    Lesson,
    /// Answer in `Reply::template` what a template holds, for the screen where one is chosen: `template`, a key of
    /// `templates::TEMPLATES` or `templates::EXAMPLE`, or `template_file`, a personal one kept by the shell; never
    /// both. Changes nothing.
    ViewTemplate {
        #[cfg_attr(test, ts(optional = nullable))]
        #[serde(default)]
        template: Option<String>,
        #[cfg_attr(test, ts(optional = nullable))]
        #[serde(default)]
        template_file: Option<String>,
    },
    /// Switch to the project read from a `.unifil` file. Clears the history: undoing must never bring
    /// back the content of another file into this one.
    Open {
        file: String,
    },
    /// Replace the current content with a `.unifil` file, as an undoable step (web: one project at a time).
    Import {
        file: String,
    },
    /// Start a new project from a Trikker file (`.trik`, `trikker_read::read`, `docs/adr/0030-import-trikker.md`):
    /// never in place of the open one. Clears the history; what was approached is in `Reply::report`. The project
    /// counts as unsaved (`dirty`): nothing of it is in a `.unifil` file yet. `date` comes from the shell.
    OpenTrikker {
        file: String,
        date: String,
    },
    /// Answer the `.unifil` content of the document in `Reply::file`. Changes nothing.
    Save,
    /// The shell has written the file: the document is no longer `dirty`.
    Saved,
    /// The interface's translations, by key, used to write the printed dossier. Not part of the document.
    Texts {
        texts: Texts,
    },
    /// The screen the interface shows, and on the plan the level it shows (`None` or unknown: the first one).
    /// The view only carries what that screen draws (`docs/adr/0015-vue-par-ecran.md`). Not part of the
    /// document: no step, nothing to save.
    Show {
        screen: Screen,
        #[cfg_attr(test, ts(optional))]
        #[serde(default)]
        floor: Option<Id>,
    },
    /// Answer the dossier as a PDF file (ASCII text) in `Reply::file`. Changes nothing.
    Pdf,
    /// The labels of the boards alone, as `Pdf`, whether the dossier has them or not.
    PdfLabels,
    /// Answer in `Reply::plans` every level to picture for the end of the dossier (`album`): the interface draws them
    /// and hands the pictures back with `SetAlbum`. Not part of the document.
    AlbumPlans,
    /// The pictures drawn from the last `AlbumPlans`, all at once. Kept beside the document, never saved; left aside as
    /// soon as what they show changes (`View.album_due`).
    SetAlbum {
        shots: Vec<album::Shot>,
    },
    /// Answer in `Reply::file` the installation as a text to paste into an AI, without any data of the title block
    /// (`ai::export_for`, `docs/adr/0038-echange-avec-une-ia.md`), with what the user looks for: `goal` is one of
    /// `ai::GOALS`, `question` their own words. Changes nothing.
    ForAi {
        #[serde(default)]
        goal: String,
        #[serde(default)]
        question: String,
    },
    /// Read the answer pasted from an AI and answer in `Reply::ai` what each change would do, against the document as
    /// it is now (`ai::run`). Changes nothing.
    ReadAi {
        text: String,
    },
    /// Apply the changes of that answer whose index is in `accepted`, in order, as one undoable step; the others are
    /// skipped. What became of each is in `Reply::ai`.
    ApplyAi {
        text: String,
        accepted: Vec<u32>,
    },
    /// Answer the installation as a Trikker file (`.trik`, XML) in `Reply::file`, and what was approached in
    /// `Reply::report` (`trikker::export`, `docs/adr/0029-export-trikker.md`). `date` (ISO date and time) and `lang`
    /// come from the shell. Changes nothing.
    Trikker {
        date: String,
        lang: String,
    },
    /// Answer the templates with their pictures in `Reply::templates`: the built-in ones, then the personal
    /// ones the shell keeps (`personal`), each read and checked. Changes nothing.
    Templates {
        #[serde(default)]
        personal: Vec<templates::Stored>,
    },
    /// Answer in `Reply::file` a personal template made from the current installation (`file::write_template`).
    /// Changes nothing.
    SaveTemplate {
        name: String,
    },
    /// Answer in `Reply::file` the same personal template under another name. Changes nothing.
    RenameTemplate {
        file: String,
        name: String,
    },
    /// Start trying out the installation (`docs/adr/0052-essai-de-l-installation.md`): every differential and
    /// breaker armed, every switch open, every board device at rest. Not part of the document: no step, nothing to
    /// save. `View.trial` then says what gets power.
    TrialStart,
    /// Stop trying out the installation: `View.trial` is `null` again.
    TrialEnd,
    /// One click of the trial (`trial::Part`). Refused when no trial is running or when the document has no such
    /// part. Changes nothing in the document.
    TrialFlip {
        part: crate::trial::Part,
    },
}

/// Everything a view needs to draw itself; derived data is computed here, never in the UI.
#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, Serialize)]
pub struct View {
    pub document: Document,
    /// The address of the installation on one line (`Meta::address_line`), to name the project.
    pub address: String,
    pub labels: Labels,
    /// The single-line diagram, laid out: the UI draws these primitives as they are.
    pub scene: Scene,
    /// The diagram as printed, one scene per sheet. Empty unless the dossier is shown (`Request::Show`).
    pub pages: Vec<Scene>,
    /// The list of circuits printed in the file.
    pub rows: Vec<Row>,
    /// The printed dossier, sheet by sheet: what the preview shows and the PDF contains. Empty unless the
    /// dossier is shown (`Request::Show`).
    pub sheets: Vec<Sheet>,
    /// The front of each board, in the order of the boards; empty unless the board view is shown (`Request::Show`).
    pub boards: Vec<crate::board_view::BoardFace>,
    /// The position plan of the level shown, alone; empty unless the plan is shown (`Request::Show`).
    /// Its `remaining` and `to_place` still count every level.
    pub plans: Vec<crate::plan::PlanScene>,
    /// Every symbol drawing the document needs, by name (`symbols::for_document`): the single source for the
    /// screen and the PDF.
    pub symbols: BTreeMap<String, String>,
    pub catalog: &'static [Kind],
    /// Shortcuts of the library: a kind with its options set, added by any command that takes a kind.
    pub presets: &'static [catalog::Preset],
    pub devices: &'static [Device],
    pub cables: &'static [&'static str],
    pub layings: &'static [Laying],
    /// Materials of a conduit, offered for a laying in a conduit (format 20).
    pub conduits: &'static [catalog::Conduit],
    /// The RGIE version and the rules applied, shown on the home screen.
    pub reference: crate::rules::Reference,
    pub findings: Vec<Finding>,
    /// Breakers and sections that `Command::SetRatings` corrects in one step (`rules::rating_fixes`).
    pub rating_fixes: Vec<crate::command::Rating>,
    /// Calculation aid shown in a circuit's panel, never printed: the longest cable its breaker still protects
    /// (`calc`, `docs/adr/0051-aide-longueur-maximale-protegee.md`). Not a finding.
    pub protected: Vec<crate::calc::ProtectedLength>,
    pub can_undo: bool,
    pub can_redo: bool,
    /// The document differs from the last file opened or saved.
    pub dirty: bool,
    /// The dossier asks for pictures of the 3D view and has none of the installation as it is now: the interface draws
    /// them (`Request::AlbumPlans`). Until then the dossier goes without.
    pub album_due: bool,
    /// What gets power while the installation is tried out (`Request::TrialStart`); `null` otherwise.
    pub trial: Option<crate::trial::Power>,
}

#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Clone, Debug, Serialize)]
pub struct Reply {
    pub ok: bool,
    pub error: Option<CoreError>,
    /// Omitted on requests that only answer a file, picture or template list (`Save`, `Thumbnail`, `Preview`,
    /// `Lesson`, `ViewTemplate`, `Picture`, `Pdf`, `AlbumPlans`, `ForAi`, `Trikker`, `Templates`, `SaveTemplate`, `RenameTemplate`).
    #[cfg_attr(test, ts(optional))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub view: Option<View>,
    /// The `.unifil` content in the reply to `Save`, the PDF to `Pdf`, the picture to `Thumbnail`.
    #[cfg_attr(test, ts(optional))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// Only in the reply to `Templates`.
    #[cfg_attr(test, ts(optional))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub templates: Option<Vec<templates::Info>>,
    /// Only in the reply to `Trikker` and `OpenTrikker`: what the file says differently from the project.
    #[cfg_attr(test, ts(optional))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report: Option<Vec<crate::trikker::Note>>,
    /// Only in the reply to `ReadAi` and `ApplyAi`: each change of the answer and what became of it.
    #[cfg_attr(test, ts(optional))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ai: Option<Vec<crate::ai::Proposal>>,
    /// Only in the reply to `Preview`.
    #[cfg_attr(test, ts(optional))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview: Option<thumbnail::Preview>,
    /// Only in the reply to `Lesson`.
    #[cfg_attr(test, ts(optional))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lesson: Option<crate::lesson::Lesson>,
    /// Only in the reply to `ViewTemplate`.
    #[cfg_attr(test, ts(optional))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template: Option<templates::Content>,
    /// Only in the reply to `AlbumPlans`.
    #[cfg_attr(test, ts(optional))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plans: Option<Vec<crate::plan::PlanScene>>,
}

/// Requests that only produce a file, picture or template list do not need the full `View` to be recomputed
/// and serialized.
fn needs_view(request: &Request) -> bool {
    !matches!(
        request,
        Request::Save
            | Request::Thumbnail
            | Request::Preview { .. }
            | Request::Lesson
            | Request::ViewTemplate { .. }
            | Request::Picture { .. }
            | Request::Pdf
            | Request::PdfLabels
            | Request::AlbumPlans
            | Request::ForAi { .. }
            | Request::ReadAi { .. }
            | Request::Trikker { .. }
            | Request::Templates { .. }
            | Request::SaveTemplate { .. }
            | Request::RenameTemplate { .. }
    )
}

const UNDO_DEPTH: usize = 100;

/// A short text from the shell, bounded like the title block fields.
fn clean(s: &str) -> String {
    s.trim().chars().take(120).collect()
}

pub struct Engine {
    doc: Document,
    undo: Vec<Document>,
    redo: Vec<Document>,
    /// The document as last opened or saved, to tell whether there is something to save.
    saved: Document,
    texts: Texts,
    /// What the interface shows (`Request::Show`): the view is computed for it alone.
    screen: Screen,
    floor: Option<Id>,
    /// The pictures under the levels, by key, beside the document: never copied at each step. They are only
    /// added to while a project is open, so that undoing always finds the picture a level named.
    pictures: Pictures,
    /// What the last `Trikker` or `OpenTrikker` request approached, handed to its reply.
    report: Option<Vec<crate::trikker::Note>>,
    /// What the last `ReadAi` or `ApplyAi` request found, handed to its reply.
    pub(crate) ai: Option<Vec<crate::ai::Proposal>>,
    /// What the last `Preview` request drew, handed to its reply.
    preview: Option<thumbnail::Preview>,
    /// What the last `Lesson` request composed, handed to its reply.
    lesson: Option<crate::lesson::Lesson>,
    /// What the last `ViewTemplate` request read, handed to its reply.
    template: Option<templates::Content>,
    /// The trial under way, beside the document: never saved, never undone (`docs/adr/0052-essai-de-l-installation.md`).
    trial: Option<crate::trial::State>,
    /// The pictures of the 3D view printed at the end of the dossier, beside the document like the trial.
    album: Album,
    /// What the last `AlbumPlans` request laid out, handed to its reply.
    plans: Option<Vec<crate::plan::PlanScene>>,
}

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}

impl Engine {
    pub fn new() -> Self {
        Engine {
            doc: Document::new(),
            undo: Vec::new(),
            redo: Vec::new(),
            saved: Document::new(),
            texts: Texts::new(),
            screen: Screen::default(),
            floor: None,
            pictures: Pictures::new(),
            report: None,
            ai: None,
            preview: None,
            lesson: None,
            template: None,
            trial: None,
            album: Album::default(),
            plans: None,
        }
    }

    pub fn document(&self) -> &Document {
        &self.doc
    }

    pub fn view(&self) -> View {
        let labels = labels::compute(&self.doc);
        // The dossier, plan, board and single-line scene are only computed for the screens that draw them
        // (`docs/adr/0015-vue-par-ecran.md`).
        let rows = if matches!(self.screen, Screen::Installation | Screen::Dossier) {
            listing::rows(&self.doc, &labels)
        } else {
            Vec::new()
        };
        let (pages, sheets) = if self.screen == Screen::Dossier {
            let pages = layout::printed(&self.doc, &labels);
            let shots = self.album.shots(&self.doc);
            let sheets = dossier::sheets_with(&self.doc, &pages, &rows, &self.texts, shots);
            (pages, sheets)
        } else {
            (Vec::new(), Vec::new())
        };
        let scene = if matches!(self.screen, Screen::Plan | Screen::Board | Screen::Dossier) {
            Scene::default()
        } else {
            layout::unifilaire(&self.doc, &labels)
        };
        let plans = match self.screen {
            Screen::Plan => {
                let shown = self
                    .floor
                    .and_then(|id| self.doc.floors.iter().find(|f| f.id == id));
                shown
                    .or(self.doc.floors.first())
                    .map(|f| crate::plan::scene(&self.doc, &labels, f, &self.texts))
                    .into_iter()
                    .collect()
            }
            _ => Vec::new(),
        };
        let findings = rules::check(&self.doc);
        View {
            document: self.doc.clone(),
            address: self.doc.meta.address_line(),
            scene,
            sheets,
            symbols: symbols::for_document(&self.doc),
            plans,
            boards: if self.screen == Screen::Board {
                crate::board_view::faces(&self.doc, &labels)
            } else {
                Vec::new()
            },
            pages,
            rows,
            catalog: catalog::KINDS,
            presets: catalog::PRESETS,
            devices: catalog::DEVICES,
            cables: catalog::CABLES,
            layings: catalog::LAYINGS,
            conduits: catalog::CONDUITS,
            reference: REFERENCE,
            labels,
            rating_fixes: rules::rating_fixes(&self.doc, &findings),
            findings,
            protected: crate::calc::protected_lengths(&self.doc),
            can_undo: !self.undo.is_empty(),
            can_redo: !self.redo.is_empty(),
            dirty: self.doc != self.saved,
            album_due: self.album.due(&self.doc),
            trial: self
                .trial
                .as_ref()
                .map(|s| crate::trial::power(&self.doc, s)),
        }
    }

    /// Applies a request. The only answer besides the view is the file content asked by `Save`.
    pub fn handle(&mut self, request: Request) -> Result<Option<String>, CoreError> {
        match request {
            Request::Get => {}
            Request::Apply { command } => self.apply(&command)?,
            Request::Background { floor, data } => {
                let (key, p) = picture::check(&data)?;
                let command = Command::SetBackground {
                    floor,
                    picture: key.clone(),
                    width_px: p.width,
                    height_px: p.height,
                };
                self.keep_picture(&key, p, &command)?;
            }
            Request::Image { floor, data, x, y } => {
                let (key, p) = picture::check(&data)?;
                if p.mime != "image/jpeg" {
                    return Err(CoreError::PictureNotSupported);
                }
                let command = Command::AddImage {
                    floor,
                    picture: key.clone(),
                    width_px: p.width,
                    height_px: p.height,
                    x,
                    y,
                };
                self.keep_picture(&key, p, &command)?;
            }
            Request::Logo { data } => match data {
                Some(raw) => {
                    let (key, p) = picture::check(&raw)?;
                    if p.mime != "image/jpeg" {
                        return Err(CoreError::PictureNotSupported);
                    }
                    let command = Command::SetLogo {
                        logo: Some(crate::model::Logo {
                            picture: key.clone(),
                            width_px: p.width,
                            height_px: p.height,
                        }),
                    };
                    self.keep_picture(&key, p, &command)?;
                }
                None => {
                    self.apply(&Command::SetLogo { logo: None })?;
                    self.prune_pictures();
                }
            },
            Request::Picture { key } => {
                return self
                    .pictures
                    .get(&key)
                    .or_else(|| self.album.pictures().get(&key))
                    .map(|p| Some(p.data_url()))
                    .ok_or(CoreError::UnknownPlanItem)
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
            Request::Load { document, pictures } => {
                let mut document = file::from_value(document)?;
                // Picture by picture: a damaged one costs only the background of its level.
                let pictures: Pictures = pictures
                    .into_iter()
                    .filter_map(|(k, d)| file::picture_ok(&k, &d).map(|p| (k, p)))
                    .collect();
                let lost = |key: &str, w: u32, h: u32| {
                    pictures
                        .get(key)
                        .is_none_or(|p| (p.width, p.height) != (w, h))
                };
                for f in &mut document.floors {
                    if f.background
                        .as_ref()
                        .is_some_and(|b| lost(&b.picture, b.width_px, b.height_px))
                    {
                        f.background = None;
                    }
                    f.images
                        .retain(|i| !lost(&i.picture, i.width_px, i.height_px));
                }
                if document
                    .meta
                    .logo
                    .as_ref()
                    .is_some_and(|l| lost(&l.picture, l.width_px, l.height_px))
                {
                    document.meta.logo = None;
                }
                file::validate(&document)?;
                self.undo.clear();
                self.redo.clear();
                self.doc = document;
                self.pictures = pictures;
                self.trial = None;
            }
            Request::New {
                date,
                template,
                template_file,
                profile,
            } => {
                let mut doc = match (&template, template_file) {
                    (Some(_), Some(_)) => return Err(CoreError::InvalidValue),
                    // Read and checked like a file; its title block is already empty.
                    (None, Some(file)) => file::read_template(&file)?.1,
                    _ => Document::new(),
                };
                doc.meta.date = clean(&date);
                if let Some(p) = profile {
                    doc.meta.responsible = clean(&p.responsible);
                    doc.meta.quality = clean(&p.quality);
                    doc.meta.vat = clean(&p.vat);
                    doc.meta.responsible_street = clean(&p.street);
                    doc.meta.responsible_house = clean(&p.house);
                    doc.meta.responsible_postcode = clean(&p.postcode);
                    doc.meta.responsible_city = clean(&p.city);
                    doc.meta.responsible_country = clean(&p.country);
                }
                if let Some(key) = template {
                    templates::build(&mut doc, &key, &self.texts)?;
                }
                self.switch_to(doc);
            }
            Request::Duplicate { file, mode, date } => {
                let (mut doc, pictures) = file::read_project(&file)?;
                match mode.as_str() {
                    // "1" becomes "2"; a version that is not a number is left for the user to change.
                    "version" => {
                        if let Ok(v) = doc.meta.version.trim().parse::<u32>() {
                            doc.meta.version = (v + 1).to_string();
                        }
                    }
                    "client" => {
                        for field in crate::model::ADDRESS_FIELDS
                            .iter()
                            .chain(&crate::model::CLIENT_ADDRESS_FIELDS)
                        {
                            if let Some(v) = doc.meta.field_mut(field) {
                                v.clear();
                            }
                        }
                        doc.meta.client.clear();
                        doc.meta.number.clear();
                        doc.meta.version = String::from("1");
                        // A scanned plan often carries the name and address of the previous client in its own
                        // title block: another client gets none of the backgrounds.
                        for f in &mut doc.floors {
                            f.background = None;
                            f.images.clear();
                        }
                        // Another client, another house: its earth has not been measured yet.
                        doc.supply.earth_ohm_x10 = None;
                    }
                    _ => return Err(CoreError::InvalidValue),
                }
                doc.meta.date = clean(&date);
                self.switch_to(doc);
                self.pictures = pictures;
                self.prune_pictures();
            }
            Request::TrialStart => self.trial = Some(crate::trial::State::default()),
            Request::TrialEnd => self.trial = None,
            Request::TrialFlip { part } => self
                .trial
                .as_mut()
                .ok_or(CoreError::InvalidValue)?
                .flip(&self.doc, part)?,
            Request::Thumbnail => return Ok(Some(thumbnail::svg(&self.doc))),
            Request::Preview { template } => {
                self.preview = Some(match template {
                    // Built apart, like the templates of the home screen (`templates::infos`).
                    Some(key) => {
                        let mut doc = Document::new();
                        templates::build(&mut doc, &key, &Texts::new())?;
                        thumbnail::preview(&doc)
                    }
                    None => thumbnail::preview(&self.doc),
                });
            }
            Request::Lesson => self.lesson = Some(crate::lesson::lesson(&self.texts)?),
            Request::ViewTemplate {
                template,
                template_file,
            } => {
                let doc = match (template, template_file) {
                    // Built apart, in the language of the interface: the open document stays as it is.
                    (Some(key), None) => {
                        let mut doc = Document::new();
                        templates::build(&mut doc, &key, &self.texts)?;
                        doc
                    }
                    (None, Some(file)) => file::read_template(&file)?.1,
                    _ => return Err(CoreError::InvalidValue),
                };
                self.template = Some(templates::content(&doc));
            }
            Request::Templates { .. } => return Ok(None),
            Request::SaveTemplate { name } => {
                return file::write_template(&self.doc, &name).map(Some)
            }
            Request::RenameTemplate { file, name } => {
                let (_, doc) = file::read_template(&file)?;
                return file::write_template(&doc, &name).map(Some);
            }
            Request::Open { file } => {
                let (doc, pictures) = file::read_project(&file)?;
                self.switch_to(doc);
                self.pictures = pictures;
            }
            Request::OpenTrikker { file, date } => {
                let (mut doc, notes) = crate::trikker_read::read(&file)?;
                doc.meta.date = clean(&date);
                self.switch_to(doc);
                // Something to save: the project exists in no file yet.
                self.saved = Document::new();
                self.report = Some(notes);
            }
            Request::Import { file } => {
                let (doc, pictures) = file::read_project(&file)?;
                // A picture of the file never takes the place of another one kept under the same key.
                if pictures
                    .iter()
                    .any(|(k, p)| self.pictures.get(k).is_some_and(|kept| kept.data != p.data))
                {
                    return Err(CoreError::FileDamaged);
                }
                // Added to those already kept: undoing the import brings back a document that names them.
                self.pictures.extend(pictures);
                self.replace(doc.clone());
                self.saved = doc;
                self.prune_pictures();
            }
            Request::Save => {
                // Never a file that the application would then refuse to open.
                let text = file::write_project(&self.doc, &self.pictures);
                return if text.len() > file::MAX_FILE_BYTES {
                    Err(CoreError::FileTooLarge)
                } else {
                    Ok(Some(text))
                };
            }
            Request::Saved => self.saved = self.doc.clone(),
            Request::Texts { texts } => self.texts = texts,
            Request::Show { screen, floor } => {
                self.screen = screen;
                self.floor = floor;
            }
            Request::Pdf => {
                let labels = labels::compute(&self.doc);
                let pages = layout::printed(&self.doc, &labels);
                let rows = listing::rows(&self.doc, &labels);
                let shots = self.album.shots(&self.doc);
                let sheets = dossier::sheets_with(&self.doc, &pages, &rows, &self.texts, shots);
                let mut pictures = std::borrow::Cow::Borrowed(&self.pictures);
                if !shots.is_empty() {
                    let own = pictures.to_mut();
                    for (key, picture) in self.album.pictures() {
                        own.entry(key.clone()).or_insert_with(|| picture.clone());
                    }
                }
                return Ok(Some(pdf::document(
                    &sheets,
                    &pages,
                    &self.texts,
                    self.doc.meta.a3,
                    &self.doc.meta.address_line(),
                    &pictures,
                )));
            }
            Request::PdfLabels => {
                return Ok(Some(pdf::document(
                    &dossier::label_sheets(&self.doc, &self.texts),
                    &[],
                    &self.texts,
                    self.doc.meta.a3,
                    &self.doc.meta.address_line(),
                    &self.pictures,
                )));
            }
            Request::AlbumPlans => {
                let labels = labels::compute(&self.doc);
                self.album.start(&self.doc);
                self.plans = Some(
                    album::floors(&self.doc)
                        .map(|f| crate::plan::scene(&self.doc, &labels, f, &self.texts))
                        .collect(),
                );
            }
            Request::SetAlbum { shots } => self.album.fill(shots)?,
            Request::ForAi { goal, question } => {
                let ask = crate::ai::Ask { goal, question };
                return Ok(Some(crate::ai::export_for(&self.doc, &self.texts, &ask)));
            }
            Request::ReadAi { text } => {
                let (_, proposals) = crate::ai::run(&self.doc, &text, None, &self.texts)?;
                self.ai = Some(proposals);
            }
            Request::ApplyAi { text, accepted } => {
                let accepted: std::collections::BTreeSet<u32> = accepted.into_iter().collect();
                let (next, proposals) =
                    crate::ai::run(&self.doc, &text, Some(&accepted), &self.texts)?;
                if next != self.doc {
                    self.push_undo();
                    self.doc = next;
                    self.redo.clear();
                }
                self.ai = Some(proposals);
            }
            Request::Trikker { date, lang } => {
                let (text, notes) =
                    crate::trikker::export(&self.doc, &self.pictures, &self.texts, &date, &lang);
                self.report = Some(notes);
                return Ok(Some(text));
            }
        }
        Ok(None)
    }

    /// Applies a command as one undoable step; a command that changes nothing leaves no step.
    fn apply(&mut self, command: &Command) -> Result<(), CoreError> {
        // Snapshot-based undo keeps the prototype simple; inverse commands can replace it later.
        let mut next = self.doc.clone();
        apply(&mut next, command)?;
        if next != self.doc {
            self.push_undo();
            self.doc = next;
            self.redo.clear();
        }
        Ok(())
    }

    /// Keeps a checked picture and applies the command that shows it.
    fn keep_picture(
        &mut self,
        key: &str,
        p: picture::Picture,
        command: &Command,
    ) -> Result<(), CoreError> {
        // Two different pictures with the same key (FNV is no proof): refused, never mixed up.
        if self
            .pictures
            .get(key)
            .is_some_and(|kept| kept.data != p.data)
        {
            return Err(CoreError::PictureNotSupported);
        }
        let total: usize = self.pictures.values().map(|p| p.data.len()).sum();
        if !self.pictures.contains_key(key) && total + p.data.len() > picture::MAX_PICTURES_B64 {
            return Err(CoreError::PictureTooLarge);
        }
        // Checked against the document first: a level that does not exist keeps no picture.
        apply(&mut self.doc.clone(), command)?;
        self.pictures.entry(key.to_string()).or_insert(p);
        self.apply(command)?;
        self.prune_pictures();
        Ok(())
    }

    /// Keeps only the pictures that the document or a step of its history still shows, so that importing file
    /// after file does not pile them up in memory. Undoing still finds every picture it needs.
    fn prune_pictures(&mut self) {
        let shown: std::collections::HashSet<&str> = std::iter::once(&self.doc)
            .chain(&self.undo)
            .chain(&self.redo)
            .flat_map(|d| d.pictures().into_iter().map(|(k, _, _)| k))
            .collect();
        let keep: std::collections::HashSet<String> = shown.into_iter().map(String::from).collect();
        self.pictures.retain(|k, _| keep.contains(k));
    }

    /// Another content in the same project: the previous one stays one `Undo` away.
    fn replace(&mut self, doc: Document) {
        self.push_undo();
        self.doc = doc;
        self.redo.clear();
    }

    /// Another project: no history, nothing to save yet, no picture of the previous one.
    fn switch_to(&mut self, doc: Document) {
        // Another project: the trial of this one ends.
        self.trial = None;
        self.album = Album::default();
        self.undo.clear();
        self.redo.clear();
        self.pictures.clear();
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
        let (error, file, templates, with_view) =
            match serde_json::from_str::<Request>(request_json) {
                Ok(request) => {
                    let with_view = needs_view(&request);
                    let personal = match &request {
                        Request::Templates { personal } => Some(personal.clone()),
                        _ => None,
                    };
                    match self.handle(request) {
                        Ok(file) => (
                            None,
                            file,
                            personal.map(|p| templates::infos(&p)),
                            with_view,
                        ),
                        Err(e) => (Some(e), None, None, with_view),
                    }
                }
                Err(_) => (Some(CoreError::BadRequest), None, None, true),
            };
        let report = self.report.take();
        let ai = self.ai.take();
        let preview = self.preview.take();
        let lesson = self.lesson.take();
        let template = self.template.take();
        let plans = self.plans.take();
        let reply = Reply {
            ok: error.is_none(),
            error,
            view: with_view.then(|| self.view()),
            file,
            templates,
            report,
            ai,
            preview,
            lesson,
            template,
            plans,
        };
        serde_json::to_string(&reply).unwrap_or_else(|_| String::from("{\"ok\":false}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::*;

    fn engine() -> Engine {
        Engine::new()
    }

    fn show(e: &mut Engine, screen: Screen) {
        e.handle(Request::Show {
            screen,
            floor: None,
        })
        .unwrap();
    }

    /// Findings about the installation, leaving aside the title block (a new document has none filled in).
    fn findings(e: &Engine) -> Vec<crate::rules::Finding> {
        e.view()
            .findings
            .into_iter()
            .filter(|f| !crate::rules::of_the_dossier(f.code))
            .collect()
    }

    fn child(e: &Engine) -> Id {
        e.document()
            .differentials
            .iter()
            .find(|d| d.parent.is_some())
            .unwrap()
            .id
    }

    fn add_circuit(e: &mut Engine) -> Id {
        let d = child(e);
        e.handle(Request::Apply {
            command: Command::AddCircuit { differential: d },
        })
        .unwrap();
        e.document().circuits.last().unwrap().id
    }

    /// A small, deterministic random sequence (xorshift): property tests without a dependency.
    struct Rng(u64);

    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }

        fn below(&mut self, n: usize) -> usize {
            if n == 0 {
                0
            } else {
                (self.next() % n as u64) as usize
            }
        }

        fn pick<T: Copy>(&mut self, from: &[T]) -> Option<T> {
            (!from.is_empty()).then(|| from[self.below(from.len())])
        }
    }

    /// A command on the branches of `doc`, often valid, sometimes not: identifiers taken from the document or made up.
    fn random_command(doc: &Document, rng: &mut Rng) -> Command {
        let circuits: Vec<Id> = doc.circuits.iter().map(|c| c.id).collect();
        let branches: Vec<Id> = doc
            .circuits
            .iter()
            .flat_map(|c| c.branches.iter().map(|b| b.id))
            .collect();
        let points: Vec<Id> = doc
            .circuits
            .iter()
            .flat_map(|c| c.items().map(|p| p.id))
            .collect();
        let kinds: Vec<&str> = catalog::KINDS.iter().map(|k| k.key).collect();
        let switches: Vec<&str> = catalog::KINDS
            .iter()
            .filter(|k| k.switch)
            .map(|k| k.key)
            .collect();
        let circuit = rng.pick(&circuits).unwrap_or(9_999);
        let branch = rng.pick(&branches).unwrap_or(9_999);
        let point = rng.pick(&points).unwrap_or(9_999);
        let at = rng.below(6) as u32;
        // Lights and switches more often than the rest: they are what this lot is about.
        let kind = String::from(match rng.below(4) {
            0 => rng.pick(&kinds).unwrap_or("light"),
            1 => rng.pick(&switches).unwrap_or("control_switch"),
            2 => "light",
            _ => "socket",
        });
        let floor = doc.floors[0].id;
        // A control, more often than not, for the commands that move a group.
        let controls: Vec<Id> = doc
            .circuits
            .iter()
            .flat_map(|c| c.items().filter(|p| p.is_control()).map(|p| p.id))
            .collect();
        let control = if rng.below(4) == 0 {
            point
        } else {
            rng.pick(&controls).unwrap_or(point)
        };
        let notes = ["", "salon", "  lave-linge  ", "x\ny", "é", "<b>"];
        let note = String::from(rng.pick(&notes).unwrap_or(""));
        match rng.below(30) {
            0 => Command::AddCircuit {
                differential: doc.differentials[1].id,
            },
            1 => Command::AddBranch { circuit, kind },
            2 => Command::InsertBranch { circuit, kind, at },
            3 | 4 => Command::AddItem { branch, kind },
            5 => Command::InsertItem { branch, kind, at },
            6 => Command::MoveBranch {
                branch,
                circuit,
                at,
            },
            7 | 8 => Command::MoveItem { point, branch, at },
            9 => Command::DetachItem { point, circuit, at },
            10 => Command::DuplicateBranch { branch },
            11 => Command::RemoveBranch { branch },
            12 => Command::RemoveItem { point },
            13 => Command::SetSwitchKind { point, kind },
            14 => Command::SetIntermediates {
                point,
                intermediates: rng.below(6) as u8,
            },
            15 => Command::SetSplit {
                point,
                split: rng.below(4) as u8,
            },
            16 => Command::SetQuantity {
                point,
                quantity: rng.below(4) as u32,
            },
            17 => Command::SetDevice {
                branch,
                device: rng
                    .pick(&[None, Some("teleswitch"), Some("timer"), Some("contactor")])
                    .flatten()
                    .map(String::from),
            },
            22 => Command::SetButtons {
                branch,
                buttons: rng.below(12) as u8,
            },
            23 | 24 => Command::SetNote { point, note },
            25 => Command::SetTransformer {
                point,
                volts_in: [0, 230, 1_001][rng.below(3)],
                volts_out: [12, 24, 0][rng.below(3)],
                power_w: [60, 20_001, 150][rng.below(3)],
            },
            19 | 20 => Command::MoveGroup {
                point: control,
                branch,
                at,
            },
            21 => Command::DetachGroup {
                point: control,
                circuit,
                at,
            },
            18 => Command::Place {
                floor,
                what: match rng.below(4) {
                    0 => Placed::Intermediate { point },
                    1 => Placed::Button { branch },
                    _ => Placed::Point { point },
                },
                x: 100 + at as i32 * 50,
                y: 100,
                angle: 0,
            },
            26 | 27 => Command::MoveItems {
                points: vec![point, control],
                branch,
                at,
            },
            28 => Command::DetachItems {
                points: vec![control, point],
                circuit,
                at,
            },
            29 => Command::RemoveItems {
                points: vec![point, control],
            },
            _ => Command::DuplicateCircuit { circuit },
        }
    }

    #[test]
    fn any_sequence_of_branch_commands_keeps_the_document_valid_and_undoes_exactly() {
        let mut done = 0;
        for seed in 1..=40u64 {
            let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15));
            let mut e = engine();
            add_circuit(&mut e);
            for step in 0..80 {
                let before = e.document().clone();
                let command = random_command(&before, &mut rng);
                let applied = e.handle(Request::Apply {
                    command: command.clone(),
                });
                let after = e.document().clone();
                if applied.is_err() {
                    assert_eq!(
                        after, before,
                        "seed {seed}, step {step}: a refused {command:?} changes nothing"
                    );
                    continue;
                }
                // Every invariant holds, nothing is lost through the file, no branch is ever empty.
                file::validate(&after).unwrap_or_else(|err| {
                    panic!("seed {seed}, step {step}: {command:?} broke an invariant: {err:?}")
                });
                assert_eq!(
                    file::read(&file::write(&after)).unwrap(),
                    after,
                    "seed {seed}, step {step}"
                );
                assert!(after
                    .circuits
                    .iter()
                    .flat_map(|c| &c.branches)
                    .all(|b| !b.items.is_empty()));
                done += 1;
                // Undone, then done again: exactly the two documents.
                if after != before {
                    e.handle(Request::Undo).unwrap();
                    assert_eq!(
                        e.document(),
                        &before,
                        "seed {seed}, step {step}: undo of {command:?}"
                    );
                    e.handle(Request::Redo).unwrap();
                    assert_eq!(
                        e.document(),
                        &after,
                        "seed {seed}, step {step}: redo of {command:?}"
                    );
                }
            }
        }
        // Enough commands went through for the test to say something (measured on 22 November 2026: 1 181 of 3 200).
        assert!(done > 800, "only {done} commands applied");
    }

    #[test]
    fn the_browser_s_copy_of_format_15_opens_like_the_file() {
        let fixture = include_str!("../tests/fixtures/format15_switches.unifil");
        let stored =
            serde_json::from_str::<serde_json::Value>(fixture).unwrap()["document"].clone();
        let mut e = engine();
        e.handle(Request::Load {
            document: stored,
            pictures: BTreeMap::new(),
        })
        .unwrap();
        assert_eq!(e.document(), &file::read(fixture).unwrap());
        // Something that is no document at all.
        assert_eq!(
            e.handle(Request::Load {
                document: serde_json::json!({ "format": "x" }),
                pictures: BTreeMap::new()
            })
            .unwrap_err(),
            CoreError::FileDamaged
        );
    }

    #[test]
    fn removing_a_point_takes_it_off_the_plan_and_undo_puts_both_back() {
        let mut e = engine();
        show(&mut e, Screen::Plan);
        let c = add_circuit(&mut e);
        e.handle(Request::Apply {
            command: Command::AddBranch {
                circuit: c,
                kind: "socket".into(),
            },
        })
        .unwrap();
        let (floor, point) = (
            e.document().floors[0].id,
            e.document().circuits[0].points()[0].id,
        );
        assert_eq!(e.view().plans[0].remaining, 2, "the socket and the board");
        e.handle(Request::Apply {
            command: Command::Place {
                floor,
                what: Placed::Point { point },
                x: 120,
                y: 80,
                angle: 0,
            },
        })
        .unwrap();
        let plan = &e.view().plans[0];
        assert_eq!(
            (
                plan.items.len(),
                plan.items[0].label.as_str(),
                plan.items[0].drawing.as_str(),
                plan.remaining
            ),
            (1, "A", "socket", 1)
        );
        // The plan request travels as JSON like any other command.
        let board = e.document().main_board();
        let reply = e.dispatch(&format!(r#"{{"op":"apply","command":{{"type":"place","floor":{floor},"what":{{"t":"board","board":{board}}},"x":300,"y":80}}}}"#));
        assert!(
            reply.contains("\"ok\":true") && e.view().plans[0].remaining == 0,
            "{floor}"
        );
        e.handle(Request::Apply {
            command: Command::RemoveItem { point },
        })
        .unwrap();
        assert_eq!(e.view().plans[0].items.len(), 1, "only the board is left");
        e.handle(Request::Undo).unwrap();
        assert_eq!(
            (
                e.document().circuits[0].points().len(),
                e.view().plans[0].items.len()
            ),
            (1, 2)
        );
    }

    #[test]
    fn a_point_added_on_the_plan_joins_its_circuit_and_one_undo_takes_it_off_both_views() {
        let mut e = engine();
        show(&mut e, Screen::Plan);
        let c = add_circuit(&mut e);
        e.handle(Request::Apply {
            command: Command::AddBranch {
                circuit: c,
                kind: "socket".into(),
            },
        })
        .unwrap();
        let floor = e.document().floors[0].id;
        let before = e.document().clone();
        let socket = Command::AddPointOnPlan {
            circuit: c,
            kind: "socket".into(),
            floor,
            x: 200,
            y: 100,
            angle: 90,
        };
        e.handle(Request::Apply { command: socket }).unwrap();
        let point = e.document().circuits[0].points()[1].id;
        assert_eq!(
            e.document().circuits[0].points()[1].kind,
            "socket",
            "at the end of its circuit"
        );
        let plan = &e.view().plans[0];
        assert_eq!(
            (plan.items.len(), plan.items[0].what, plan.items[0].angle),
            (1, Placed::Point { point }, 90)
        );
        assert_eq!(
            (
                plan.items[0].label.as_str(),
                e.view().labels.points[&point].as_str()
            ),
            ("A2", "A2"),
            "the same label in both views"
        );
        assert!(
            !plan
                .to_place
                .iter()
                .any(|t| t.what == Placed::Point { point }),
            "nothing left to place for it"
        );
        // What hangs on a wall says so before the point exists; a ceiling light does not.
        assert_eq!(plan.kind_mounts.get("socket"), plan.items[0].mount.as_ref());
        assert!(!plan.kind_mounts.contains_key("light"));
        e.handle(Request::Undo).unwrap();
        assert_eq!(
            e.document(),
            &before,
            "one step: the point and its symbol go together"
        );

        // A light comes with its switch before it on a new branch; the switch is left to place.
        let light = Command::AddPointOnPlan {
            circuit: c,
            kind: "light".into(),
            floor,
            x: 300,
            y: 300,
            angle: 0,
        };
        e.handle(Request::Apply { command: light }).unwrap();
        let branch = e.document().circuits[0].branches.last().unwrap().clone();
        let [switch, lamp] = [branch.items[0].id, branch.items[1].id];
        assert_eq!(branch.items[0].kind, "control_switch");
        assert_eq!(
            e.view().plans[0].items.last().map(|i| i.what),
            Some(Placed::Point { point: lamp }),
            "the light is put down"
        );
        assert!(e.view().plans[0]
            .to_place
            .iter()
            .any(|t| t.what == Placed::Point { point: switch }));

        // Refused, nothing changes: outside the plan, a bad angle, an unknown kind, level or circuit, the feed of a sub-board.
        let after = e.document().clone();
        let refused =
            |circuit: Id, kind: &str, floor: Id, x: i32, angle: u16| Command::AddPointOnPlan {
                circuit,
                kind: kind.into(),
                floor,
                x,
                y: 100,
                angle,
            };
        for (cmd, code) in [
            (refused(c, "socket", floor, -1, 0), CoreError::InvalidValue),
            (
                refused(c, "socket", floor, 100, 360),
                CoreError::InvalidValue,
            ),
            (refused(c, "nothing", floor, 100, 0), CoreError::UnknownKind),
            (
                refused(c, "socket", 9_999, 100, 0),
                CoreError::UnknownPlanItem,
            ),
            (
                refused(9_999, "socket", floor, 100, 0),
                CoreError::UnknownCircuit,
            ),
        ] {
            assert_eq!(e.handle(Request::Apply { command: cmd }).unwrap_err(), code);
            assert_eq!(e.document(), &after);
        }
        let feed = add_circuit(&mut e);
        e.handle(Request::Apply {
            command: Command::AddBoard {
                circuit: feed,
                name: "Garage".into(),
            },
        })
        .unwrap();
        let fed = e.document().clone();
        assert_eq!(
            e.handle(Request::Apply {
                command: refused(feed, "socket", floor, 100, 0)
            })
            .unwrap_err(),
            CoreError::BoardInUse
        );
        assert_eq!(e.document(), &fed);
        // The request travels as JSON like any other command.
        let reply = e.dispatch(&format!(r#"{{"op":"apply","command":{{"type":"add_point_on_plan","circuit":{c},"kind":"wall_light","floor":{floor},"x":50,"y":50}}}}"#));
        assert!(reply.contains("\"ok\":true"), "{reply}");
    }

    #[test]
    fn a_single_point_takes_the_letter_alone() {
        let mut e = engine();
        let c = add_circuit(&mut e);
        e.handle(Request::Apply {
            command: Command::AddBranch {
                circuit: c,
                kind: "cooker".into(),
            },
        })
        .unwrap();
        let p = e.document().circuits[0].points()[0].id;
        assert_eq!(e.view().labels.points[&p], "A");
        e.handle(Request::Apply {
            command: Command::AddBranch {
                circuit: c,
                kind: "socket".into(),
            },
        })
        .unwrap();
        assert_eq!(e.view().labels.points[&p], "A1");
    }

    #[test]
    fn a_point_inserted_between_two_others_takes_their_place_in_the_numbering() {
        let mut e = engine();
        let c = add_circuit(&mut e);
        for kind in ["socket", "socket"] {
            e.handle(Request::Apply {
                command: Command::AddBranch {
                    circuit: c,
                    kind: kind.into(),
                },
            })
            .unwrap();
        }
        let second = e.document().circuits[0].points()[1].id;
        e.handle(Request::Apply {
            command: Command::InsertBranch {
                circuit: c,
                kind: "light".into(),
                at: 1,
            },
        })
        .unwrap();
        let kinds: Vec<&str> = e.document().circuits[0]
            .points()
            .into_iter()
            .map(|p| p.kind.as_str())
            .collect();
        assert_eq!(kinds, ["socket", "light", "socket"]);
        assert_eq!(e.view().labels.points[&second], "A3");
        // Past the end: refused, nothing changes.
        let err = e
            .handle(Request::Apply {
                command: Command::InsertBranch {
                    circuit: c,
                    kind: "socket".into(),
                    at: 4,
                },
            })
            .unwrap_err();
        assert_eq!(err, CoreError::InvalidValue);
        e.handle(Request::Undo).unwrap();
        assert_eq!(e.view().labels.points[&second], "A2");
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
    fn a_shortcut_adds_a_socket_with_its_options_and_one_undo_takes_it_back() {
        let mut e = engine();
        let c = add_circuit(&mut e);
        let before = e.document().clone();
        for p in catalog::PRESETS {
            e.handle(Request::Apply {
                command: Command::AddBranch {
                    circuit: c,
                    kind: p.key.into(),
                },
            })
            .unwrap();
            let s = e.document().circuits[0]
                .points()
                .last()
                .map(|p| (*p).clone())
                .unwrap();
            assert_eq!(
                (s.kind.as_str(), s.per_box, s.waterproof, s.switched),
                ("socket", p.per_box, p.waterproof, p.switched),
                "{}",
                p.key
            );
            assert!(s.earth && s.child_safe, "{}", p.key);
        }
        for _ in catalog::PRESETS {
            e.handle(Request::Undo).unwrap();
        }
        assert_eq!(e.document(), &before);
        // On the plan too: the point keeps the kind of the shortcut, never its key.
        let floor = e.document().floors[0].id;
        e.handle(Request::Apply {
            command: Command::AddPointOnPlan {
                circuit: c,
                kind: "socket_waterproof".into(),
                floor,
                x: 200,
                y: 100,
                angle: 0,
            },
        })
        .unwrap();
        let s = e.document().circuits[0].points()[0].clone();
        assert!(s.kind == "socket" && s.waterproof);
        assert!(crate::file::validate(e.document()).is_ok());
    }

    #[test]
    fn breaker_above_table_4_11_is_reported() {
        let mut e = engine();
        let c = add_circuit(&mut e);
        e.handle(Request::Apply {
            command: Command::SetBreaker {
                circuit: c,
                amps: 32,
            },
        })
        .unwrap();
        let f = findings(&e);
        assert_eq!(f.len(), 1);
        assert_eq!(
            (f[0].code, f[0].value, f[0].limit),
            ("breaker_too_high", 32, 20)
        );
    }

    #[test]
    fn ratings_are_corrected_together_and_undone_in_one_step() {
        let mut e = engine();
        let (a, b) = (add_circuit(&mut e), add_circuit(&mut e));
        for circuit in [a, b] {
            e.handle(Request::Apply {
                command: Command::SetBreaker { circuit, amps: 32 },
            })
            .unwrap();
        }
        let before = e.document().clone();
        let ratings = e.view().rating_fixes;
        assert_eq!(ratings.len(), 2);

        // One circuit that does not exist, or one named twice: nothing changes, no step.
        let mut wrong = ratings.clone();
        wrong[1].circuit = 9_999;
        let twice = vec![ratings[0].clone(), ratings[0].clone()];
        for ratings in [wrong, twice, Vec::new()] {
            let command = Command::SetRatings { ratings };
            assert!(e.handle(Request::Apply { command }).is_err());
            assert_eq!(e.document(), &before);
        }

        e.handle(Request::Apply {
            command: Command::SetRatings { ratings },
        })
        .unwrap();
        assert!(findings(&e).is_empty());
        assert!(e.view().rating_fixes.is_empty());
        e.handle(Request::Undo).unwrap();
        assert_eq!(e.document(), &before);
    }

    fn sheet_texts(e: &Engine) -> Vec<String> {
        e.view()
            .sheets
            .iter()
            .flat_map(|s| s.items.iter())
            .filter_map(|i| match i {
                dossier::Item::Text { text, .. } => Some(text.clone()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn dispatch_speaks_json_and_survives_garbage() {
        let mut e = engine();
        let d = child(&e);
        let reply = e.dispatch(&format!(
            "{{\"op\":\"apply\",\"command\":{{\"type\":\"add_circuit\",\"differential\":{d}}}}}"
        ));
        assert!(reply.contains("\"ok\":true"));
        let bad = e.dispatch("not json");
        assert!(bad.contains("\"ok\":false") && bad.contains("bad_request"));
        assert_eq!(e.document().circuits.len(), 1);
    }

    #[test]
    fn an_unknown_kind_is_refused_and_changes_nothing() {
        let mut e = engine();
        let c = add_circuit(&mut e);
        let err = e
            .handle(Request::Apply {
                command: Command::AddBranch {
                    circuit: c,
                    kind: "toaster".into(),
                },
            })
            .unwrap_err();
        assert_eq!(err, CoreError::UnknownKind);
        assert!(e.document().circuits[0].is_empty());
    }

    #[test]
    fn a_washing_machine_sharing_its_circuit_is_reported() {
        let mut e = engine();
        let c = add_circuit(&mut e);
        e.handle(Request::Apply {
            command: Command::AddBranch {
                circuit: c,
                kind: "washing_machine".into(),
            },
        })
        .unwrap();
        assert!(findings(&e).is_empty());
        e.handle(Request::Apply {
            command: Command::AddBranch {
                circuit: c,
                kind: "socket".into(),
            },
        })
        .unwrap();
        assert!(e
            .view()
            .findings
            .iter()
            .any(|f| f.code == "dedicated_not_alone"));
    }

    #[test]
    fn a_teleswitch_brings_its_push_buttons_to_place_and_undoes_in_one_step() {
        let mut e = engine();
        let c = add_circuit(&mut e);
        e.handle(Request::Apply {
            command: Command::AddBranch {
                circuit: c,
                kind: "light".into(),
            },
        })
        .unwrap();
        let branch = e.document().circuits[0].branches[0].id;
        let before = e.document().clone();
        e.handle(Request::Apply {
            command: Command::SetDevice {
                branch,
                device: Some("teleswitch".into()),
            },
        })
        .unwrap();
        assert_eq!(
            e.document().circuits[0].branches[0].buttons,
            2,
            "a corridor with two entrances"
        );
        show(&mut e, Screen::Plan);
        let to_place = e.view().plans[0]
            .to_place
            .iter()
            .find(|t| t.what == Placed::Button { branch })
            .cloned()
            .unwrap();
        assert_eq!(
            (
                to_place.remaining,
                to_place.label.as_str(),
                to_place.drawing.as_str()
            ),
            (2, "A", "control_pushbutton")
        );
        e.handle(Request::Apply {
            command: Command::SetButtons { branch, buttons: 3 },
        })
        .unwrap();
        assert!(
            !e.view()
                .findings
                .iter()
                .any(|x| x.code == "device_needs_pushbuttons"),
            "the advice is gone"
        );
        e.handle(Request::Undo).unwrap();
        e.handle(Request::Undo).unwrap();
        assert_eq!(e.document(), &before);
    }

    #[test]
    fn a_teleswitch_on_a_socket_is_refused() {
        let mut e = engine();
        let c = add_circuit(&mut e);
        e.handle(Request::Apply {
            command: Command::AddBranch {
                circuit: c,
                kind: "socket".into(),
            },
        })
        .unwrap();
        let branch = e.document().circuits[0].branches[0].id;
        let err = e
            .handle(Request::Apply {
                command: Command::SetDevice {
                    branch,
                    device: Some("teleswitch".into()),
                },
            })
            .unwrap_err();
        assert_eq!(err, CoreError::InvalidValue);
    }

    #[test]
    fn the_cable_name_follows_type_and_section() {
        let mut e = engine();
        let c = add_circuit(&mut e);
        e.handle(Request::Apply {
            command: Command::SetCable {
                circuit: c,
                cable: "VOB".into(),
            },
        })
        .unwrap();
        assert!(e.view().scene.texts.iter().any(|t| t.text == "VOB 3G2,5"));
        assert!(e
            .view()
            .findings
            .iter()
            .any(|f| f.code == "wires_need_conduit"));
        e.handle(Request::Apply {
            command: Command::SetInConduit {
                circuit: c,
                on: true,
            },
        })
        .unwrap();
        assert!(findings(&e).is_empty());
    }

    #[test]
    fn several_title_block_fields_change_in_one_step() {
        let mut e = engine();
        let before = e.document().clone();
        let value = |field: &str, value: &str| crate::command::MetaValue {
            field: field.into(),
            value: value.into(),
        };
        let place = vec![value("postcode", "5000"), value("city", " Namur ")];
        // All or nothing: an unknown field, a field named twice, nothing at all.
        for values in [
            vec![value("postcode", "5000"), value("nope", "x")],
            vec![value("city", "Namur"), value("city", "Liège")],
            Vec::new(),
        ] {
            let command = Command::SetMetaFields { values };
            assert!(e.handle(Request::Apply { command }).is_err());
            assert_eq!(e.document(), &before);
        }
        e.handle(Request::Apply {
            command: Command::SetMetaFields { values: place },
        })
        .unwrap();
        let meta = &e.document().meta;
        assert_eq!(
            (meta.postcode.as_str(), meta.city.as_str()),
            ("5000", "Namur")
        );
        e.handle(Request::Undo).unwrap();
        assert_eq!(e.document(), &before);
    }

    #[test]
    fn the_title_block_fields_are_required_and_set_by_command() {
        let mut e = engine();
        assert!(e
            .view()
            .findings
            .iter()
            .any(|f| f.code == "missing_address" && f.reference == "3.1.2.1 a"));
        let set = |e: &mut Engine, field: &str, value: &str| {
            e.handle(Request::Apply {
                command: Command::SetMeta {
                    field: field.into(),
                    value: value.into(),
                },
            })
            .map(|_| ())
        };
        set(&mut e, "street", "  Rue de l'Exemple  ").unwrap();
        assert_eq!(e.document().meta.street, "Rue de l'Exemple");
        set(&mut e, "postcode", "4000").unwrap();
        assert!(
            e.view()
                .findings
                .iter()
                .any(|f| f.code == "missing_address"),
            "the locality is still missing"
        );
        set(&mut e, "city", "Liège").unwrap();
        assert!(
            !e.view()
                .findings
                .iter()
                .any(|f| f.code == "missing_address"),
            "neither the number nor the country is required"
        );
        assert_eq!(e.view().address, "Rue de l'Exemple, 4000 Liège");
        set(&mut e, "house", "12").unwrap();
        set(&mut e, "country", "Belgique").unwrap();
        assert_eq!(
            e.view().address,
            "Rue de l'Exemple 12, 4000 Liège, Belgique"
        );
        e.handle(Request::Undo).unwrap();
        assert_eq!(e.view().address, "Rue de l'Exemple 12, 4000 Liège");
        // The addresses of the client and of the person responsible are optional: no finding, and they print on
        // one line each. The client's is left out when it is the address of the installation.
        // The sheets are only composed on the dossier screen (docs/adr/0015-vue-par-ecran.md).
        show(&mut e, Screen::Dossier);
        let before = e.view().findings.len();
        let printed = |e: &Engine, text: &str| {
            !e.view().sheets.is_empty()
                && e.view()
                    .sheets
                    .iter()
                    .all(|s| format!("{s:?}").contains(text))
        };
        for (field, value) in [
            ("client_street", "Rue de l'Exemple"),
            ("client_house", "12"),
            ("client_postcode", "4000"),
            ("client_city", "Liège"),
        ] {
            set(&mut e, field, value).unwrap();
        }
        assert!(
            !printed(&e, "Rue de l'Exemple 12, 4000 Liège"),
            "same address: not printed twice"
        );
        set(&mut e, "client_city", "Herstal").unwrap();
        set(&mut e, "responsible_street", "Rue du Métier").unwrap();
        set(&mut e, "responsible_city", "Namur").unwrap();
        assert!(
            printed(&e, "Rue de l'Exemple 12, 4000 Herstal") && printed(&e, "Rue du Métier, Namur")
        );
        assert_eq!(e.view().findings.len(), before);
        e.handle(Request::Apply {
            command: Command::ClearClientAddress,
        })
        .unwrap();
        assert_eq!(e.document().meta.client_address_line(), "");
        e.handle(Request::Undo).unwrap();
        assert_eq!(
            e.document().meta.client_city,
            "Herstal",
            "emptied and brought back in one step"
        );
        // The one-line address of the older formats is no field any more.
        assert_eq!(
            set(&mut e, "address", "Rue A 1").unwrap_err(),
            CoreError::InvalidValue
        );
        let err = e
            .handle(Request::Apply {
                command: Command::SetMeta {
                    field: "password".into(),
                    value: "x".into(),
                },
            })
            .unwrap_err();
        assert_eq!(err, CoreError::InvalidValue);
    }

    #[test]
    fn the_list_of_circuits_groups_identical_points() {
        let mut e = engine();
        let c = add_circuit(&mut e);
        for _ in 0..2 {
            e.handle(Request::Apply {
                command: Command::AddBranch {
                    circuit: c,
                    kind: "socket".into(),
                },
            })
            .unwrap();
        }
        let p = e.document().circuits[0].points()[0].id;
        e.handle(Request::Apply {
            command: Command::SetQuantity {
                point: p,
                quantity: 3,
            },
        })
        .unwrap();
        show(&mut e, Screen::Installation);
        let row = &e.view().rows[0];
        assert_eq!(
            (row.letter.as_str(), row.cable.as_str(), row.poles),
            ("A", "XVB 3G2,5", 2)
        );
        assert_eq!(row.content, vec![(String::from("socket"), 4)]);
    }

    #[test]
    fn saving_then_opening_restores_the_project_without_history() {
        let mut e = engine();
        add_circuit(&mut e);
        assert!(e.view().dirty);
        let file = e.handle(Request::Save).unwrap().unwrap();
        assert!(
            e.view().dirty,
            "Save alone does not know whether the shell managed to write"
        );
        e.handle(Request::Saved).unwrap();
        assert!(!e.view().dirty);
        let saved = e.document().clone();

        e.handle(Request::New {
            date: "2026-11-11".into(),
            template: None,
            template_file: None,
            profile: None,
        })
        .unwrap();
        assert_eq!(e.document().meta.date, "2026-11-11");
        assert!(!e.view().dirty && !e.view().can_undo);

        e.handle(Request::Open { file }).unwrap();
        assert_eq!(e.document(), &saved);
        assert!(!e.view().dirty && !e.view().can_undo);
        add_circuit(&mut e);
        e.handle(Request::Undo).unwrap();
        assert!(
            !e.view().dirty,
            "undoing back to the saved state is clean again"
        );
    }

    /// The demonstration project of the web (docs/adr/0036-projet-de-demonstration.md): shipped with the interface,
    /// it must keep opening as the format changes, and carry nothing that names a real person or place.
    #[test]
    fn the_web_demonstration_project_opens_and_names_no_one() {
        let file = include_str!("../../../ui/src/lib/demo/demo.unifil");
        let mut e = engine();
        let reply: serde_json::Value = serde_json::from_str(
            &e.dispatch(&serde_json::json!({ "op": "open", "file": file }).to_string()),
        )
        .unwrap();
        assert_eq!(reply["ok"], true, "{}", reply["error"]);
        let doc = e.document();
        assert_eq!(doc.floors.len(), 2);
        assert!(doc.circuits.len() >= 10);
        assert!(doc.floors.iter().map(|f| f.placements.len()).sum::<usize>() >= 150);
        let m = &doc.meta;
        assert_eq!(
            (m.client.as_str(), m.street.as_str(), m.city.as_str()),
            ("Famille Démo", "Rue de la Démo", "Bruxelles")
        );
        // The owner is the fictitious client himself; nobody else is named.
        assert_eq!(m.responsible, m.client);
        assert!(
            m.organism.is_empty() && m.client_street.is_empty() && m.responsible_street.is_empty()
        );
        // The example shows an installation that passes every check.
        let findings = crate::rules::check(doc);
        assert!(findings.is_empty(), "{findings:?}");
        let lower = file.to_lowercase();
        for word in [
            "institut",
            "enseignement",
            "promotion sociale",
            "examen",
            "communauté",
        ] {
            assert!(!lower.contains(word), "{word}");
        }
    }

    #[test]
    fn a_trikker_file_opens_as_a_new_unsaved_project_with_its_report() {
        let mut e = engine();
        add_circuit(&mut e);
        let file = crate::trikker_read::tests::SAMPLE.to_string();
        let reply: serde_json::Value = serde_json::from_str(
            &e.dispatch(
                &serde_json::json!({ "op": "open_trikker", "file": file, "date": "2026-12-13" })
                    .to_string(),
            ),
        )
        .unwrap();
        assert_eq!(reply["ok"], true);
        assert!(reply["report"]
            .as_array()
            .is_some_and(|r| r.iter().any(|n| n["code"] == "network")));
        assert_eq!(e.document().meta.date, "2026-12-13");
        assert_eq!(e.document().circuits.len(), 3);
        let v = e.view();
        assert!(v.dirty, "nothing of it is in a file yet");
        assert!(!v.can_undo, "undoing never brings back the project before");
        // A file that is not one leaves the project as it was.
        let before = e.document().clone();
        let reply: serde_json::Value =
            serde_json::from_str(&e.dispatch(r#"{"op":"open_trikker","file":"<x/>","date":"d"}"#))
                .unwrap();
        assert_eq!(reply["error"]["code"], "not_a_trikker_file");
        assert_eq!(e.document(), &before);
    }

    #[test]
    fn a_refused_file_leaves_the_project_untouched() {
        let mut e = engine();
        add_circuit(&mut e);
        let before = e.document().clone();
        let reply = e.dispatch(
            r#"{"op":"open","file":"{\"app\":\"unifil\",\"format\":99,\"document\":{}}"}"#,
        );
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
        assert_eq!(
            e.handle(Request::Load {
                document: serde_json::to_value(&bad).unwrap(),
                pictures: BTreeMap::new()
            })
            .unwrap_err(),
            CoreError::FileDamaged
        );
        assert!(!e.view().can_undo);
        let mut kept = Document::new();
        kept.meta.street = "Rue de l'Exemple".into();
        e.handle(Request::Load {
            document: serde_json::to_value(&kept).unwrap(),
            pictures: BTreeMap::new(),
        })
        .unwrap();
        assert_eq!(e.document(), &kept);
        assert!(
            !e.view().can_undo && e.view().dirty,
            "restored, not yet in a file"
        );
        // What the browser kept before format 11: the address on one line, shared out when it is taken back.
        let mut old = Document::new();
        old.format = 10;
        old.meta.address = "Rue de l'Exemple 12, 4000 Liège".into();
        e.handle(Request::Load {
            document: serde_json::to_value(&old).unwrap(),
            pictures: BTreeMap::new(),
        })
        .unwrap();
        let m = &e.document().meta;
        assert_eq!(
            (
                m.address.as_str(),
                m.street.as_str(),
                m.house.as_str(),
                m.postcode.as_str(),
                m.city.as_str()
            ),
            ("", "Rue de l'Exemple", "12", "4000", "Liège")
        );
    }

    #[test]
    fn only_the_save_reply_carries_the_file() {
        let mut e = engine();
        assert!(!e.dispatch(r#"{"op":"get"}"#).contains("\"file\""));
        let reply: serde_json::Value =
            serde_json::from_str(&e.dispatch(r#"{"op":"save"}"#)).unwrap();
        assert!(reply["file"]
            .as_str()
            .unwrap()
            .contains("\"app\": \"unifil\""));
    }

    #[test]
    fn the_pdf_uses_the_translations_given_by_the_interface() {
        let mut e = engine();
        show(&mut e, Screen::Dossier);
        let texts = r#"{"op":"texts","texts":{"dossier.diagram":"Eendraadsschema"}}"#;
        assert!(
            e.dispatch(texts).contains("Eendraadsschema"),
            "the preview sheets are translated"
        );
        let before = e.document().clone();
        let pdf = e.handle(Request::Pdf).unwrap().unwrap();
        assert!(pdf.starts_with("%PDF-") && pdf.contains("(Eendraadsschema)"));
        assert_eq!(e.document(), &before);
        assert!(
            !e.view().can_undo,
            "neither texts nor the PDF are steps of the document"
        );
    }

    #[test]
    fn a_new_project_starts_from_a_template_and_the_profile_without_being_dirty() {
        let mut e = engine();
        let profile = Profile {
            responsible: "Jean Électricien".into(),
            quality: "Installateur".into(),
            vat: "BE0123456789".into(),
            street: "Rue du Métier".into(),
            house: "7".into(),
            postcode: "5000".into(),
            city: "Namur".into(),
            country: String::new(),
        };
        e.handle(Request::New {
            date: "2026-11-11".into(),
            template: Some("house".into()),
            template_file: None,
            profile: Some(profile),
        })
        .unwrap();
        assert_eq!(e.document().meta.responsible, "Jean Électricien");
        assert_eq!(
            e.document().meta.responsible_address_line(),
            "Rue du Métier 7, 5000 Namur"
        );
        // A profile kept before the address existed still reads, its address empty.
        let old: Profile =
            serde_json::from_str(r#"{"responsible":"Jean","quality":"Installateur","vat":""}"#)
                .unwrap();
        assert_eq!(
            (
                old.responsible.as_str(),
                old.street.as_str(),
                old.city.as_str()
            ),
            ("Jean", "", "")
        );
        assert!(!e.document().circuits.is_empty());
        assert!(!e.view().dirty && !e.view().can_undo);
        let err = e
            .handle(Request::New {
                date: "x".into(),
                template: Some("castle".into()),
                template_file: None,
                profile: None,
            })
            .unwrap_err();
        assert_eq!(err, CoreError::InvalidValue);
    }

    #[test]
    fn a_duplicate_is_the_next_version_or_a_blank_title_block() {
        let mut e = engine();
        for (field, value) in [
            ("street", "Rue A"),
            ("house", "1"),
            ("postcode", "1000"),
            ("city", "Bruxelles"),
            ("country", "Belgique"),
            ("client_street", "Rue B"),
            ("client_city", "Gand"),
            ("responsible_city", "Namur"),
        ] {
            e.handle(Request::Apply {
                command: Command::SetMeta {
                    field: field.into(),
                    value: value.into(),
                },
            })
            .unwrap();
        }
        add_circuit(&mut e);
        let file = e.handle(Request::Save).unwrap().unwrap();
        e.handle(Request::Duplicate {
            file: file.clone(),
            mode: "version".into(),
            date: "2026-12-01".into(),
        })
        .unwrap();
        assert_eq!(
            (
                e.document().meta.version.as_str(),
                e.document().meta.address_line().as_str(),
                e.document().meta.date.as_str()
            ),
            ("2", "Rue A 1, 1000 Bruxelles, Belgique", "2026-12-01")
        );
        e.handle(Request::Duplicate {
            file,
            mode: "client".into(),
            date: "2026-12-01".into(),
        })
        .unwrap();
        assert_eq!(
            (
                e.document().meta.version.as_str(),
                e.document().meta.address_line().as_str()
            ),
            ("1", "")
        );
        assert_eq!(
            (
                e.document().meta.client_address_line().as_str(),
                e.document().meta.responsible_address_line().as_str()
            ),
            ("", "Namur"),
            "the client's address goes, the installer's stays"
        );
        assert_eq!(e.document().circuits.len(), 1, "the drawing is kept");
    }

    #[test]
    fn templates_and_thumbnails_come_only_when_asked() {
        let mut e = engine();
        assert!(!e.dispatch(r#"{"op":"get"}"#).contains("\"templates\""));
        let reply: serde_json::Value =
            serde_json::from_str(&e.dispatch(r#"{"op":"templates"}"#)).unwrap();
        assert!(reply["templates"].as_array().is_some_and(|t| !t.is_empty()));
        let thumb: serde_json::Value =
            serde_json::from_str(&e.dispatch(r#"{"op":"thumbnail"}"#)).unwrap();
        assert!(thumb["file"].as_str().unwrap().starts_with("<svg"));
    }

    #[test]
    fn a_preview_answers_the_pictures_and_their_stops_and_changes_nothing() {
        let ask = |e: &mut Engine, request: &str| -> serde_json::Value {
            serde_json::from_str(&e.dispatch(request)).unwrap()
        };
        let keys = |reply: &serde_json::Value| -> Vec<String> {
            reply["preview"]["stops"]
                .as_array()
                .unwrap()
                .iter()
                .map(|s| s["key"].as_str().unwrap().to_string())
                .collect()
        };
        let mut e = engine();
        add_circuit(&mut e);
        add_circuit(&mut e);
        e.handle(Request::Undo).unwrap();
        show(&mut e, Screen::Installation);
        let state = |e: &Engine| {
            let v = e.view();
            (v.document, v.dirty, v.can_undo, v.can_redo, e.screen)
        };
        let before = state(&e);
        assert_eq!((before.1, before.2, before.3), (true, true, true));
        let reply = ask(&mut e, r#"{"op":"preview"}"#);
        assert_eq!(reply["ok"], true);
        assert!(reply.get("view").is_none(), "only the pictures");
        assert_eq!(
            reply["preview"]["diagram"]["svg"],
            thumbnail::svg(e.document())
        );
        assert!(reply["preview"]["diagram"]["width"].as_f64().unwrap() > 0.0);
        assert!(reply["preview"]["plan"].is_null(), "nothing is placed");
        assert_eq!(keys(&reply), ["supply", "breakers"]);
        assert_eq!(state(&e), before, "nothing changed");
        // Only when asked.
        assert!(ask(&mut e, r#"{"op":"get"}"#).get("preview").is_none());

        // A template is previewed apart: the open document stays empty.
        let mut e = engine();
        let reply = ask(&mut e, r#"{"op":"preview","template":"example"}"#);
        assert_eq!(reply["ok"], true);
        assert!(reply.get("view").is_none());
        let mut example = Document::new();
        templates::build(&mut example, templates::EXAMPLE, &Texts::new()).unwrap();
        let direct = serde_json::to_string(&thumbnail::preview(&example)).unwrap();
        assert_eq!(
            reply["preview"],
            serde_json::from_str::<serde_json::Value>(&direct).unwrap()
        );
        assert!(reply["preview"]["plan"]["svg"]
            .as_str()
            .unwrap()
            .starts_with("<svg"));
        assert_eq!(
            keys(&reply),
            ["supply", "breakers", "points", "floor", "labels"]
        );
        assert_eq!(*e.document(), Document::new());
        assert!(!e.view().dirty && !e.view().can_undo);
        // An unknown template: the error of `templates::build`, no picture.
        let reply = ask(&mut e, r#"{"op":"preview","template":"castle"}"#);
        assert_eq!(reply["ok"], false);
        assert_eq!(reply["error"]["code"], "invalid_value");
        assert!(reply.get("preview").is_none() && reply.get("view").is_none());
        assert_eq!(*e.document(), Document::new());
    }

    /// A personal template saved from a project of the house template, its title block filled in.
    fn saved_template(e: &mut Engine, name: &str) -> String {
        e.handle(Request::New {
            date: "2026-11-11".into(),
            template: Some("example".into()),
            template_file: None,
            profile: None,
        })
        .unwrap();
        e.handle(Request::Apply {
            command: Command::SetMeta {
                field: "client".into(),
                value: "M. Dupont".into(),
            },
        })
        .unwrap();
        e.handle(Request::SaveTemplate { name: name.into() })
            .unwrap()
            .unwrap()
    }

    #[test]
    fn a_project_saved_as_a_template_starts_a_new_project_without_its_title_block() {
        let mut e = engine();
        let template = saved_template(&mut e, "Maison type");
        assert!(
            e.view().dirty && e.view().can_undo,
            "saving a template changes nothing in the project"
        );
        let circuits = e.document().circuits.clone();
        let profile = Profile {
            responsible: "Jean Électricien".into(),
            quality: "Installateur".into(),
            vat: String::new(),
            ..Profile::default()
        };
        let new = Request::New {
            date: "2026-12-01".into(),
            template: None,
            template_file: Some(template.clone()),
            profile: Some(profile),
        };
        e.handle(new).unwrap();
        let doc = e.document();
        assert_eq!(doc.circuits, circuits);
        assert_eq!(
            (
                doc.meta.client.as_str(),
                doc.meta.address_line().as_str(),
                doc.meta.number.as_str()
            ),
            ("", "", "")
        );
        assert_eq!(
            (
                doc.meta.responsible.as_str(),
                doc.meta.date.as_str(),
                doc.meta.version.as_str()
            ),
            ("Jean Électricien", "2026-12-01", "1")
        );
        assert!(!e.view().dirty && !e.view().can_undo);
        // Not both kinds of template at once.
        let both = Request::New {
            date: "x".into(),
            template: Some("house".into()),
            template_file: Some(template),
            profile: None,
        };
        assert_eq!(e.handle(both).unwrap_err(), CoreError::InvalidValue);
    }

    #[test]
    fn a_template_shows_its_diagram_plan_and_circuits_and_changes_nothing() {
        let mut e = engine();
        let file = saved_template(&mut e, "Maison type");
        let before = (e.document().clone(), e.view().dirty, e.view().can_undo);
        e.handle(Request::Texts {
            texts: Texts::from([(
                String::from("template.circuit.sockets_kitchen"),
                String::from("Stopcontacten keuken"),
            )]),
        })
        .unwrap();
        let mut ask = |request: serde_json::Value| -> serde_json::Value {
            serde_json::from_str(&e.dispatch(&request.to_string())).unwrap()
        };
        let own = ask(serde_json::json!({ "op": "view_template", "template": "house" }));
        let shown = &own["template"];
        assert_eq!(own["ok"], true);
        let rows = shown["rows"].as_array().unwrap();
        assert!(rows.iter().any(|r| r["name"] == "Stopcontacten keuken"));
        let written = shown["scene"]["texts"].as_array().unwrap();
        assert!(!written.is_empty(), "a real diagram, with its texts");
        assert!(!shown["symbols"].as_object().unwrap().is_empty());
        assert!(shown["plan"]["svg"].as_str().unwrap().starts_with("<svg"));
        // A personal template keeps no position plan.
        let mine = ask(serde_json::json!({ "op": "view_template", "template_file": file }));
        assert!(!mine["template"]["rows"].as_array().unwrap().is_empty());
        assert!(mine["template"]["plan"].is_null());
        for bad in [
            serde_json::json!({ "op": "view_template" }),
            serde_json::json!({ "op": "view_template", "template": "castle" }),
            serde_json::json!({ "op": "view_template", "template_file": "{}" }),
            serde_json::json!({ "op": "view_template", "template": "house", "template_file": file }),
        ] {
            let reply = ask(bad);
            assert!(reply["ok"] == false && reply.get("template").is_none());
        }
        assert_eq!(
            (e.document().clone(), e.view().dirty, e.view().can_undo),
            before
        );
    }

    #[test]
    fn a_personal_template_is_renamed_and_listed() {
        let mut e = engine();
        let template = saved_template(&mut e, "Maison type");
        let renamed = e
            .handle(Request::RenameTemplate {
                file: template,
                name: "Maison 4 façades".into(),
            })
            .unwrap()
            .unwrap();
        let request =
            serde_json::json!({ "op": "templates", "personal": [{ "id": "t1", "file": renamed }] })
                .to_string();
        let reply: serde_json::Value = serde_json::from_str(&e.dispatch(&request)).unwrap();
        let mine = reply["templates"]
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["key"] == "t1")
            .unwrap()
            .clone();
        assert_eq!(mine["personal"]["name"], "Maison 4 façades");
        assert!(mine["circuits"].as_u64().unwrap() > 0);
        let err = e
            .handle(Request::RenameTemplate {
                file: String::from("{}"),
                name: "x".into(),
            })
            .unwrap_err();
        assert_eq!(err, CoreError::NotAProject);
    }

    #[test]
    fn templates_have_no_limit_and_any_starts_a_project() {
        let mut free = engine();
        let house = saved_template(&mut free, "Maison type");
        let circuits = free.document().circuits.len();
        // A former shell may still send how many templates it keeps: ignored.
        assert!(free
            .dispatch(r#"{"op":"save_template","name":"Encore","stored":99}"#)
            .contains("\"ok\":true"));
        free.handle(Request::New {
            date: "x".into(),
            template: None,
            template_file: Some(house),
            profile: None,
        })
        .unwrap();
        assert_eq!(free.document().circuits.len(), circuits);
        free.handle(Request::New {
            date: "x".into(),
            template: Some("house".into()),
            template_file: None,
            profile: None,
        })
        .unwrap();
    }

    #[test]
    fn an_empty_project_is_no_template() {
        let mut e = engine();
        assert_eq!(
            e.handle(Request::SaveTemplate {
                name: "Vide".into()
            })
            .unwrap_err(),
            CoreError::EmptyTemplate
        );
    }

    #[test]
    fn socket_options_are_set_by_command_and_only_on_sockets() {
        let mut e = engine();
        let c = add_circuit(&mut e);
        e.handle(Request::Apply {
            command: Command::AddBranch {
                circuit: c,
                kind: "socket".into(),
            },
        })
        .unwrap();
        e.handle(Request::Apply {
            command: Command::AddBranch {
                circuit: c,
                kind: "fridge".into(),
            },
        })
        .unwrap();
        let (socket, fridge) = (
            e.document().circuits[0].points()[0].id,
            e.document().circuits[0].points()[1].id,
        );
        // A new socket is drawn as before: earth contact and child protection.
        assert_eq!(e.document().circuits[0].points()[0].socket_flags(), "ec");
        let plain = e
            .view()
            .scene
            .symbols
            .iter()
            .find(|s| s.kind == "socket")
            .unwrap()
            .opts
            .clone();
        assert_eq!(plain, "ec");

        let set = |option: &str, on: bool| Request::Apply {
            command: Command::SetSocketOption {
                point: socket,
                option: option.into(),
                on,
            },
        };
        e.handle(set("waterproof", true)).unwrap();
        e.handle(set("earth", false)).unwrap();
        assert_eq!(e.document().circuits[0].points()[0].socket_flags(), "cw");
        let view = e.view();
        assert_eq!(
            view.scene
                .symbols
                .iter()
                .find(|s| s.kind == "socket")
                .unwrap()
                .opts,
            "cw"
        );
        assert!(
            view.symbols.contains_key("inline:socket/1:cw"),
            "the drawing of the variant is sent"
        );
        e.handle(Request::Undo).unwrap();
        assert_eq!(e.document().circuits[0].points()[0].socket_flags(), "ecw");
        e.handle(Request::Redo).unwrap();
        assert_eq!(e.document().circuits[0].points()[0].socket_flags(), "cw");

        let before = e.document().clone();
        let on_fridge = Request::Apply {
            command: Command::SetSocketOption {
                point: fridge,
                option: "waterproof".into(),
                on: true,
            },
        };
        assert_eq!(e.handle(on_fridge).unwrap_err(), CoreError::InvalidValue);
        assert_eq!(
            e.handle(set("gold_plated", true)).unwrap_err(),
            CoreError::InvalidValue
        );
        let unknown = Request::Apply {
            command: Command::SetSocketOption {
                point: 9999,
                option: "earth".into(),
                on: true,
            },
        };
        assert_eq!(e.handle(unknown).unwrap_err(), CoreError::UnknownPoint);
        assert_eq!(e.document(), &before);

        // The file keeps the options, and the PDF draws the same variant.
        let file = e.handle(Request::Save).unwrap().unwrap();
        let pdf = e.handle(Request::Pdf).unwrap().unwrap();
        assert!(
            pdf.contains("(h) Tj"),
            "the watertight letter is in the PDF"
        );
        e.handle(Request::Open { file }).unwrap();
        assert_eq!(e.document(), &before);
    }

    #[test]
    fn nine_sockets_on_a_circuit_are_reported() {
        let mut e = engine();
        let c = add_circuit(&mut e);
        e.handle(Request::Apply {
            command: Command::AddBranch {
                circuit: c,
                kind: "socket".into(),
            },
        })
        .unwrap();
        e.handle(Request::Apply {
            command: Command::AddBranch {
                circuit: c,
                kind: "socket".into(),
            },
        })
        .unwrap();
        let p = e.document().circuits[0].points()[0].id;
        e.handle(Request::Apply {
            command: Command::SetQuantity {
                point: p,
                quantity: 8,
            },
        })
        .unwrap();
        assert!(e
            .view()
            .findings
            .iter()
            .any(|f| f.code == "too_many_sockets" && f.value == 9));
    }

    #[test]
    fn the_view_carries_the_boards_only_on_the_board_screen() {
        let mut e = engine();
        e.handle(Request::New {
            date: "2026-11-12".into(),
            template: Some("house".into()),
            template_file: None,
            profile: None,
        })
        .unwrap();
        show(&mut e, Screen::Installation);
        assert!(e.view().boards.is_empty());
        let reply = e.dispatch(r#"{"op":"show","screen":"board"}"#);
        assert!(reply.contains("\"boards\":[{"), "the board view is sent");
        assert!(!e.view().can_undo && !e.view().dirty);
        let view = e.view();
        assert_eq!(
            view.boards,
            crate::board_view::faces(e.document(), &view.labels)
        );
        assert_eq!(view.boards.len(), e.document().boards.len());
        // A change on the board screen answers the boards up to date.
        let before = view.boards[0].used;
        let under = e.document().differentials[1].id;
        e.handle(Request::Apply {
            command: Command::AddCircuit {
                differential: under,
            },
        })
        .unwrap();
        let after: u32 = e.view().boards.iter().map(|b| b.used).sum();
        let total: u32 = view.boards.iter().map(|b| b.used).sum();
        assert!(
            after > total && e.view().boards[0].used >= before,
            "the new breaker takes room"
        );
        show(&mut e, Screen::Plan);
        assert!(e.view().boards.is_empty());
    }

    #[test]
    fn the_view_carries_the_dossier_only_on_the_dossier_screen() {
        let mut e = engine();
        e.handle(Request::New {
            date: "2026-11-12".into(),
            template: Some("house".into()),
            template_file: None,
            profile: None,
        })
        .unwrap();
        let reply = e.dispatch(r#"{"op":"show","screen":"installation"}"#);
        assert!(
            reply.contains("\"sheets\":[]")
                && reply.contains("\"pages\":[]")
                && reply.contains("\"plans\":[]"),
            "nothing printed, no plan"
        );
        assert!(
            !e.view().can_undo && !e.view().dirty,
            "showing a screen is no step and nothing to save"
        );
        show(&mut e, Screen::Dossier);
        let labels = labels::compute(e.document());
        let pages = layout::printed(e.document(), &labels);
        let rows = listing::rows(e.document(), &labels);
        let expected = dossier::sheets(e.document(), &pages, &rows, &e.texts);
        let view = e.view();
        assert!(!view.sheets.is_empty() && view.pages == pages);
        assert_eq!(
            serde_json::to_string(&view.sheets).unwrap(),
            serde_json::to_string(&expected).unwrap()
        );
        // Each change on the dossier screen answers sheets up to date, undo and redo included.
        let printed =
            |e: &Engine| serde_json::to_string(&(e.view().sheets, e.view().pages)).unwrap();
        let a4 = printed(&e);
        e.handle(Request::Apply {
            command: Command::SetPaper { a3: true },
        })
        .unwrap();
        let a3 = printed(&e);
        assert_ne!(a3, a4);
        e.handle(Request::Undo).unwrap();
        assert_eq!(printed(&e), a4);
        e.handle(Request::Redo).unwrap();
        assert_eq!(printed(&e), a3);
        e.handle(Request::Apply {
            command: Command::SetMeta {
                field: "client".into(),
                value: "Famille Peeters".into(),
            },
        })
        .unwrap();
        assert!(sheet_texts(&e)
            .iter()
            .any(|t| t.contains("Famille Peeters")));
    }

    #[test]
    fn the_pdf_is_the_same_whatever_the_screen() {
        let mut e = engine();
        e.handle(Request::New {
            date: "2026-11-12".into(),
            template: Some("house".into()),
            template_file: None,
            profile: None,
        })
        .unwrap();
        let mut pdfs = Vec::new();
        for screen in [
            Screen::Home,
            Screen::Installation,
            Screen::Plan,
            Screen::Dossier,
        ] {
            show(&mut e, screen);
            pdfs.push(e.handle(Request::Pdf).unwrap().unwrap());
        }
        assert!(pdfs.windows(2).all(|w| w[0] == w[1]));
    }

    #[test]
    fn an_unknown_screen_is_refused_and_changes_nothing() {
        let mut e = engine();
        show(&mut e, Screen::Dossier);
        let reply = e.dispatch(r#"{"op":"show","screen":"cellar"}"#);
        assert!(reply.contains("\"bad_request\""));
        assert!(!e.view().sheets.is_empty(), "still on the dossier");
    }

    #[test]
    fn the_plan_screen_gets_the_level_shown_alone_and_counts_every_level() {
        let mut e = engine();
        let c = add_circuit(&mut e);
        e.handle(Request::Apply {
            command: Command::AddBranch {
                circuit: c,
                kind: "socket".into(),
            },
        })
        .unwrap();
        let mut doc = e.document().clone();
        let second = doc.fresh_id();
        doc.floors.push(crate::model::Floor::new(second));
        e.handle(Request::Load {
            document: serde_json::to_value(&doc).unwrap(),
            pictures: BTreeMap::new(),
        })
        .unwrap();
        let first = e.document().floors[0].id;
        let point = e.document().circuits[0].points()[0].id;
        e.handle(Request::Apply {
            command: Command::Place {
                floor: second,
                what: Placed::Point { point },
                x: 120,
                y: 80,
                angle: 0,
            },
        })
        .unwrap();
        e.handle(Request::Show {
            screen: Screen::Plan,
            floor: Some(second),
        })
        .unwrap();
        let plans = e.view().plans;
        assert_eq!(
            (plans.len(), plans[0].items.len()),
            (1, 1),
            "the second level, alone"
        );
        assert_eq!(
            plans[0].remaining,
            crate::plan::remaining(e.document()),
            "what is left counts every level"
        );
        // No level, or one that does not exist: the first.
        for floor in [None, Some(9999)] {
            e.handle(Request::Show {
                screen: Screen::Plan,
                floor,
            })
            .unwrap();
            let plans = e.view().plans;
            assert_eq!((plans.len(), plans[0].items.len()), (1, 0), "{first}");
        }
    }

    #[test]
    fn a_picture_goes_under_a_level_beside_the_document_and_is_scaled_by_two_points() {
        let mut e = engine();
        let floor = e.document().floors[0].id;
        let data = crate::picture::tests::png(2_000, 1_000);
        let pdf_before = e.handle(Request::Pdf).unwrap();
        e.handle(Request::Background {
            floor,
            data: data.clone(),
        })
        .unwrap();
        let b = e.document().floors[0].background.clone().unwrap();
        assert_eq!((b.width_px, b.height_px, b.angle), (2_000, 1_000, 0.0));
        // The view and the document carry the key, never the picture; it is asked for once.
        let reply = e.dispatch(r#"{"op":"show","screen":"plan"}"#);
        assert!(!reply.contains(&data[..40]) && reply.contains(&b.picture));
        let url = e.dispatch(&format!(r#"{{"op":"picture","key":"{}"}}"#, b.picture));
        assert!(url.contains("data:image/png;base64,iVBOR"));
        assert!(e
            .dispatch(r#"{"op":"picture","key":"nope"}"#)
            .contains("unknown_plan_item"));
        // Two points 2.10 m apart on the plan are really 4.20 m apart: the picture doubles around the first one.
        let (x1, y1) = (b.x - 100.0, b.y);
        e.handle(Request::Apply {
            command: Command::ScaleBackground {
                floor,
                x1,
                y1,
                x2: x1 + 210.0,
                y2: y1,
                length_cm: 420.0,
            },
        })
        .unwrap();
        let s = e.document().floors[0].background.clone().unwrap();
        assert!(
            (s.scale - b.scale * 2.0).abs() < 1e-9 && (s.x - (b.x + 100.0)).abs() < 1e-9,
            "{s:?}"
        );
        // Moved, turned a little; refused off the plan.
        e.handle(Request::Apply {
            command: Command::PlaceBackground {
                floor,
                x: 5_000.0,
                y: 5_000.0,
                scale: s.scale,
                angle: -3.5,
            },
        })
        .unwrap();
        let off = Command::PlaceBackground {
            floor,
            x: -1.0,
            y: 5_000.0,
            scale: s.scale,
            angle: 0.0,
        };
        assert_eq!(
            e.handle(Request::Apply { command: off }).unwrap_err(),
            CoreError::InvalidValue
        );
        // The printed dossier never shows it.
        assert_eq!(e.handle(Request::Pdf).unwrap(), pdf_before);
        // Written in the file with its picture, read back the same; a picture missing or swapped is a damaged file.
        let text = e.handle(Request::Save).unwrap().unwrap();
        let (doc, pictures) = file::read_project(&text).unwrap();
        assert_eq!((&doc, pictures.len()), (e.document(), 1));
        let swapped = text.replace(&data, &crate::picture::tests::png(2_000, 1_001));
        assert_eq!(file::read(&swapped).unwrap_err(), CoreError::FileDamaged);
        let mut other = engine();
        other.handle(Request::Open { file: text.clone() }).unwrap();
        assert!(other
            .dispatch(&format!(r#"{{"op":"picture","key":"{}"}}"#, b.picture))
            .contains("data:image/png"));
        // Undone step by step down to no picture; redone, the picture is still there.
        for _ in 0..3 {
            e.handle(Request::Undo).unwrap();
        }
        assert!(e.document().floors[0].background.is_none());
        e.handle(Request::Redo).unwrap();
        assert!(e.handle(Request::Save).unwrap().unwrap().contains(&data));
        // A template keeps none; a level that copies the walls of another does not get its picture.
        e.handle(Request::Apply {
            command: Command::AddFloor {
                name: "Étage".into(),
                after: None,
                walls_from: Some(floor),
            },
        })
        .unwrap();
        assert!(e.document().floors[1].background.is_none());
        e.handle(Request::Apply {
            command: Command::RemoveBackground { floor },
        })
        .unwrap();
        assert!(
            !e.handle(Request::Save)
                .unwrap()
                .unwrap()
                .contains("pictures"),
            "only the pictures a level shows are written"
        );
    }

    #[test]
    fn the_browser_gives_back_the_pictures_and_a_missing_one_costs_only_the_picture() {
        let mut e = engine();
        let floor = e.document().floors[0].id;
        let data = crate::picture::tests::png(1_200, 900);
        e.handle(Request::Background {
            floor,
            data: data.clone(),
        })
        .unwrap();
        let doc = e.document().clone();
        let key = doc.floors[0].background.as_ref().unwrap().picture.clone();
        let mut web = engine();
        web.handle(Request::Load {
            document: serde_json::to_value(&doc).unwrap(),
            pictures: BTreeMap::from([(key.clone(), data)]),
        })
        .unwrap();
        assert_eq!(web.document(), &doc);
        let mut lost = engine();
        lost.handle(Request::Load {
            document: serde_json::to_value(&doc).unwrap(),
            pictures: BTreeMap::new(),
        })
        .unwrap();
        assert!(lost.document().floors[0].background.is_none());
        // Not a picture, or a level that does not exist: nothing changes.
        assert_eq!(
            e.handle(Request::Background {
                floor,
                data: "PHN2Zz4=".into()
            })
            .unwrap_err(),
            CoreError::PictureNotSupported
        );
        let png = crate::picture::tests::png(100, 100);
        assert_eq!(
            e.handle(Request::Background {
                floor: 9_999,
                data: png.clone()
            })
            .unwrap_err(),
            CoreError::UnknownPlanItem
        );
        let saved = e.handle(Request::Save).unwrap().unwrap();
        assert!(!saved.contains(&png));
        assert!(e.dispatch(r#"{"op":"apply","command":{"type":"set_background","floor":1,"picture":"x","width_px":10,"height_px":10}}"#).contains("bad_request"), "only the engine puts a picture");
    }

    #[test]
    fn a_picture_put_near_the_edge_of_the_plan_still_gives_a_file_that_opens() {
        let mut e = engine();
        let floor = e.document().floors[0].id;
        // A wall on the edge of the plan, its door opening past it: the drawing's area reaches below 0.
        e.handle(Request::Apply {
            command: Command::AddWall {
                floor,
                x1: 0,
                y1: 0,
                x2: 0,
                y2: 300,
                kind: crate::model::WallKind::Partition,
            },
        })
        .unwrap();
        let wall = e.document().floors[0].walls[0].id;
        e.handle(Request::Apply {
            command: Command::AddOpening {
                wall,
                kind: OpeningKind::Door,
                at: 100,
                flip: 0,
            },
        })
        .unwrap();
        let area = crate::plan::bounds(&e.document().floors[0]);
        assert!(
            area.x + area.w / 2 < 0,
            "the middle of the drawing's area is off the plan: {area:?}"
        );
        e.handle(Request::Background {
            floor,
            data: crate::picture::tests::png(400, 300),
        })
        .unwrap();
        let b = e.document().floors[0].background.clone().unwrap();
        assert!(b.x >= 0.0 && b.y >= 0.0, "{b:?}");
        let text = e.handle(Request::Save).unwrap().unwrap();
        assert!(file::read(&text).is_ok());
    }

    #[test]
    fn a_picture_and_a_zone_laid_on_the_plan_are_printed_and_kept_in_the_file() {
        let mut e = engine();
        let floor = e.document().floors[0].id;
        let jpeg = crate::picture::tests::jpeg(400, 200);
        // Only a JPEG: the interface converts any other picture first.
        let png = crate::picture::tests::png(400, 200);
        assert_eq!(
            e.handle(Request::Image {
                floor,
                data: png,
                x: 500,
                y: 500
            })
            .unwrap_err(),
            CoreError::PictureNotSupported
        );
        e.handle(Request::Image {
            floor,
            data: jpeg,
            x: 500,
            y: 500,
        })
        .unwrap();
        let image = e.document().floors[0].images[0].clone();
        assert_eq!((image.width_cm, image.height_cm()), (200, 100));
        e.handle(Request::Apply {
            command: Command::SetImage {
                image: image.id,
                width_cm: 300,
                mirror: true,
            },
        })
        .unwrap();
        e.handle(Request::Apply {
            command: Command::MoveImage {
                image: image.id,
                x: 600,
                y: 400,
                angle: 90,
            },
        })
        .unwrap();
        assert_eq!(
            e.handle(Request::Apply {
                command: Command::SetImage {
                    image: image.id,
                    width_cm: 5,
                    mirror: false
                }
            })
            .unwrap_err(),
            CoreError::InvalidValue
        );
        e.handle(Request::Apply {
            command: Command::AddZone {
                floor,
                x: 300,
                y: 300,
            },
        })
        .unwrap();
        let zone = e.document().floors[0].zones[0].id;
        e.handle(Request::Apply {
            command: Command::SetZone {
                zone,
                width_cm: 250,
                depth_cm: 120,
                color: "blue".into(),
            },
        })
        .unwrap();
        assert_eq!(
            e.handle(Request::Apply {
                command: Command::SetZone {
                    zone,
                    width_cm: 250,
                    depth_cm: 120,
                    color: "pink".into()
                }
            })
            .unwrap_err(),
            CoreError::InvalidValue
        );
        // A level is printed once something is placed on it.
        let board = e.document().boards[0].id;
        e.handle(Request::Apply {
            command: Command::Place {
                floor,
                what: Placed::Board { board },
                x: 100,
                y: 100,
                angle: 0,
            },
        })
        .unwrap();
        e.handle(Request::Show {
            screen: Screen::Plan,
            floor: Some(floor),
        })
        .unwrap();
        let plan = &e.view().plans[0];
        assert_eq!(
            (plan.images.len(), plan.zones.len(), plan.zones[0].fill),
            (1, 1, "#7fb0e6")
        );
        // Printed: the JPEG once, as an image; the zone half-transparent.
        let pdf = e.handle(Request::Pdf).unwrap().unwrap();
        assert!(
            pdf.contains("/Subtype /Image")
                && pdf.contains("/Filter [/ASCIIHexDecode /DCTDecode]")
                && pdf.contains("/Im1 Do")
        );
        assert!(pdf.contains("/ca 0.5") && pdf.contains("/GZ gs"));
        // Saved with its picture, read back the same.
        let file = e.handle(Request::Save).unwrap().unwrap();
        let (back, pictures) = file::read_project(&file).unwrap();
        assert_eq!((back.floors[0].images.len(), pictures.len()), (1, 1));
        // Undone, then removed: the picture goes once no step shows it.
        e.handle(Request::Apply {
            command: Command::RemoveImage { image: image.id },
        })
        .unwrap();
        assert!(e.document().floors[0].images.is_empty());
        e.handle(Request::Undo).unwrap();
        assert_eq!(e.document().floors[0].images.len(), 1);
        // Only the engine lays a picture.
        assert!(e.dispatch(r#"{"op":"apply","command":{"type":"add_image","floor":1,"picture":"0123456789abcdef","width_px":10,"height_px":10,"x":0,"y":0}}"#).contains("bad_request"));
    }

    #[test]
    fn a_copy_for_another_client_keeps_no_background_and_a_key_never_names_two_pictures() {
        let mut e = engine();
        let floor = e.document().floors[0].id;
        e.handle(Request::Background {
            floor,
            data: crate::picture::tests::png(400, 300),
        })
        .unwrap();
        let text = e.handle(Request::Save).unwrap().unwrap();
        e.handle(Request::Duplicate {
            file: text.clone(),
            mode: "client".into(),
            date: "2026-11-12".into(),
        })
        .unwrap();
        assert!(e.document().floors[0].background.is_none());
        assert!(!e
            .handle(Request::Save)
            .unwrap()
            .unwrap()
            .contains("pictures"));
        e.handle(Request::Duplicate {
            file: text,
            mode: "version".into(),
            date: "2026-11-12".into(),
        })
        .unwrap();
        assert!(
            e.document().floors[0].background.is_some(),
            "the next version of the same dossier keeps it"
        );
        // Another picture kept under the key of the one being imported: refused, nothing mixed up.
        let data = crate::picture::tests::png(500, 300);
        let (key, _) = crate::picture::check(&data).unwrap();
        let (_, other) = crate::picture::check(&crate::picture::tests::png(600, 300)).unwrap();
        e.pictures.insert(key, other);
        assert_eq!(
            e.handle(Request::Background { floor, data }).unwrap_err(),
            CoreError::PictureNotSupported
        );
    }

    #[test]
    fn file_and_export_requests_omit_the_view() {
        let mut e = engine();
        e.handle(Request::New {
            date: "2026-12-13".into(),
            template: Some("house".into()),
            template_file: None,
            profile: None,
        })
        .unwrap();
        for req in [
            r#"{"op":"save"}"#,
            r#"{"op":"thumbnail"}"#,
            r#"{"op":"preview"}"#,
            r#"{"op":"preview","template":"example"}"#,
            r#"{"op":"lesson"}"#,
            r#"{"op":"view_template","template":"house"}"#,
            r#"{"op":"pdf"}"#,
            r#"{"op":"templates","personal":[]}"#,
            r#"{"op":"save_template","name":"Mon modèle"}"#,
        ] {
            let reply: serde_json::Value = serde_json::from_str(&e.dispatch(req)).unwrap();
            assert_eq!(reply["ok"], true, "{req}");
            assert!(
                reply.get("view").is_none(),
                "{req} should not serialize the full view"
            );
        }
        let get: serde_json::Value = serde_json::from_str(&e.dispatch(r#"{"op":"get"}"#)).unwrap();
        assert!(get["view"].is_object());
    }

    #[test]
    fn the_view_omits_scene_and_rows_off_screen() {
        let mut e = engine();
        e.handle(Request::New {
            date: "2026-12-13".into(),
            template: Some("house".into()),
            template_file: None,
            profile: None,
        })
        .unwrap();
        show(&mut e, Screen::Installation);
        let inst = e.view();
        assert!(inst.scene.width > 0.0 && !inst.rows.is_empty());

        for screen in [Screen::Plan, Screen::Board] {
            show(&mut e, screen);
            let v = e.view();
            assert_eq!(v.scene.width, 0.0);
            assert!(v.scene.hits.is_empty());
            assert!(v.rows.is_empty());
        }

        show(&mut e, Screen::Dossier);
        let dos = e.view();
        assert_eq!(dos.scene.width, 0.0);
        assert!(!dos.rows.is_empty() && !dos.sheets.is_empty());
    }

    #[test]
    fn a_trial_changes_neither_the_document_nor_the_history_and_ends_with_another_project() {
        let mut e = Engine::new();
        e.handle(Request::New {
            date: String::new(),
            template: Some(String::from("house")),
            template_file: None,
            profile: None,
        })
        .unwrap();
        let before = e.document().clone();
        let can_undo = e.view().can_undo;
        let dirty = e.view().dirty;
        assert!(e.view().trial.is_none());
        let head = before.differentials[0].id;
        assert_eq!(
            e.handle(Request::TrialFlip {
                part: crate::trial::Part::Protection { id: head }
            }),
            Err(CoreError::InvalidValue),
            "no trial yet"
        );
        e.handle(Request::TrialStart).unwrap();
        let fresh = e.view().trial.unwrap();
        assert!(fresh.open.is_empty() && !fresh.circuits.is_empty());
        e.handle(Request::TrialFlip {
            part: crate::trial::Part::Protection { id: head },
        })
        .unwrap();
        let cut = e.view().trial.unwrap();
        assert_eq!(cut.open, vec![head]);
        assert!(
            cut.circuits.is_empty() && cut.on.is_empty(),
            "the head cuts everything"
        );
        assert_eq!(e.document(), &before);
        assert_eq!(e.view().can_undo, can_undo);
        assert_eq!(e.view().dirty, dirty);
        e.handle(Request::TrialEnd).unwrap();
        assert!(e.view().trial.is_none());
        e.handle(Request::TrialStart).unwrap();
        e.handle(Request::New {
            date: String::new(),
            template: None,
            template_file: None,
            profile: None,
        })
        .unwrap();
        assert!(e.view().trial.is_none(), "another project ends the trial");
        let reply = e.dispatch(r#"{"op":"trial_start"}"#);
        assert!(reply.contains("\"trial\":{"), "the view carries the trial");
    }
}
