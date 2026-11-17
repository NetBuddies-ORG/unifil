// Desktop shell: forwards `dispatch` to the shared core and does what the core cannot do itself:
// reading and writing `.unifil` files, the recent projects of the home screen, the person's profile,
// opening a project from the system (drag and drop, double-click), and saving the PDF the core writes.
// No business rule here (docs/adr/0003-fichier-unifil.md, 0004-pdf-vectoriel.md, 0005-accueil.md).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::collections::hash_map::DefaultHasher;
use std::ffi::OsString;
use std::fs;
use std::hash::{Hash, Hasher};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command as Process;
use std::sync::Mutex;
use std::time::UNIX_EPOCH;

use core_model::engine::Profile;
use core_model::file::{MAX_FILE_BYTES, MAX_TEMPLATE_BYTES};
use core_model::rules::{CHANGES, REFERENCE};
use core_model::templates::MAX_PERSONAL;
use core_model::{Engine, Entitlements};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tauri::{AppHandle, DragDropEvent, Emitter, Manager, RunEvent, State, WindowEvent};
use tauri_plugin_dialog::DialogExt;

const EXTENSION: &str = "unifil";
/// Folder created in the user's documents for projects not yet saved elsewhere.
const FOLDER: &str = "Unifil";
/// The recent projects shown on the home screen, most recent first.
const RECENT: &str = "recent.json";
const MAX_RECENT: usize = 12;
/// "Mes informations": what the person responsible writes in every title block.
const PROFILE: &str = "profile.json";
/// Present while a project is open; still there at launch if Unifil did not close normally.
const SESSION_LOCK: &str = "session.lock";
/// The open project's work when its file could not be written (USB key removed, folder protected, disk full),
/// proposed again at the next launch (docs/adr/0021-copie-de-secours.md). One copy at a time: one project is open.
const RECOVERY: &str = "recovery.unifil";
/// The project file that copy belongs to. Written after the copy, removed before a new one.
const RECOVERY_PATH: &str = "recovery.path";
/// Pictures of the recent projects' diagrams.
const THUMBS: &str = "thumbs";
/// Personal templates ("Mes modèles"), one file each, written and checked by the core
/// (docs/adr/0007-modeles-personnels.md).
const TEMPLATES: &str = "templates";
const TEMPLATE_EXTENSION: &str = "json";
/// Bytes of personal templates read for one listing. Beyond, the others are listed as unreadable (they can still
/// be deleted), so that files dropped in the folder cannot exhaust the memory.
const TEMPLATES_BUDGET: u64 = 20 * 1024 * 1024;
const MAX_THUMB_BYTES: u64 = 2 * 1024 * 1024;
/// The licence key pasted by the user, as text (docs/adr/0008-licence.md). Never a `.key` file: those are secret
/// signing keys, which never reach this app.
const LICENCE: &str = "licence.txt";
/// The release date of this version, written by hand with the version number at each release
/// (docs/adr/0008-licence.md). A licence gives the pro offer to every version released on or before its end of
/// updates; the computer's clock plays no part.
const RELEASE_DATE: &str = "2026-11-11";

/// The open project: every project is a file, written again after each change (no "save?" question).
/// `path` is reserved as soon as the project starts; the file appears with the first change.
struct Project {
    engine: Engine,
    path: Option<PathBuf>,
}

struct AppState {
    project: Mutex<Project>,
    /// A project the system asked to open (double-click, `open` on macOS) before the interface was ready.
    pending: Mutex<Option<PathBuf>>,
    /// The interface has started (`startup`): a project opened from the system is announced by an event.
    ready: Mutex<bool>,
    /// The recovery copy was written by this run, or taken back by the user: a file written for the same
    /// project makes it useless. A copy found at launch is only removed by the user's choice.
    recovery_mine: Mutex<bool>,
}

/// What the file commands answer: the core reply, and the name of the project's file.
#[derive(Clone, Serialize)]
struct Opened {
    reply: String,
    name: Option<String>,
}

/// Remembered between launches: a project opened or saved, with what identifies it for the user.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Recent {
    path: PathBuf,
    #[serde(default)]
    address: String,
    #[serde(default)]
    client: String,
    #[serde(default)]
    number: String,
    #[serde(default)]
    version: String,
    #[serde(default)]
    circuits: u32,
    /// Errors of the verification at the last save: 0 means ready for the inspection.
    #[serde(default)]
    errors: u32,
    #[serde(default)]
    pinned: bool,
}

/// A recent project as the home screen shows it.
#[derive(Serialize)]
struct RecentView {
    path: String,
    /// File name without extension.
    name: String,
    /// Folder, with the home folder written `~`.
    folder: String,
    address: String,
    client: String,
    number: String,
    version: String,
    circuits: u32,
    errors: u32,
    pinned: bool,
    /// Last change of the file, in seconds since 1970; `None` if unknown.
    modified: Option<u64>,
    exists: bool,
    /// Picture of the diagram (standalone SVG, shown as an image).
    thumbnail: Option<String>,
}

/// What the interface learns at launch.
#[derive(Serialize)]
struct Startup {
    /// A project the system asked to open.
    opened: Option<Opened>,
    /// The project that was open when Unifil last stopped without closing normally.
    unclean: Option<String>,
    /// Its name, to say which project it was.
    unclean_name: Option<String>,
    /// The name of the project whose last changes could not be written and wait in the recovery copy.
    recovery: Option<String>,
}

/// A project opened from outside the interface (dropped on the window, opened by the system).
#[derive(Clone, Serialize)]
struct ExternalOpen {
    opened: Option<Opened>,
    error: Option<String>,
}

type Answer = Result<Opened, String>;

fn lock<'a>(state: &'a State<'_, AppState>) -> Result<std::sync::MutexGuard<'a, Project>, String> {
    state.project.lock().map_err(|_| String::from("engine_poisoned"))
}

#[tauri::command]
fn dispatch(state: State<'_, AppState>, request: String) -> Result<String, String> {
    Ok(lock(&state)?.engine.dispatch(&request))
}

/// Called once by the interface when it is ready.
#[tauri::command]
async fn startup(app: AppHandle, state: State<'_, AppState>) -> Result<Startup, String> {
    if let Ok(mut ready) = state.ready.lock() {
        *ready = true;
    }
    let unclean = session_file(&app).and_then(|f| fs::read_to_string(f).ok()).map(PathBuf::from).filter(|p| p.is_file());
    mark_closed(&app);
    let pending = state.pending.lock().ok().and_then(|mut p| p.take());
    let opened = match pending {
        Some(path) => open_path(&app, &state, path).ok(),
        None => None,
    };
    let recovery = config_dir(&app).and_then(|d| recovery_of(&d)).and_then(|p| p.file_stem().map(|s| s.to_string_lossy().into_owned()));
    Ok(Startup {
        opened,
        unclean_name: unclean.as_deref().and_then(Path::file_stem).map(|s| s.to_string_lossy().into_owned()),
        unclean: unclean.map(|p| p.display().to_string()),
        recovery,
    })
}

/// Takes back the work kept in the recovery copy: the project's file as it is, then that work as one step,
/// so that "Annuler" brings back the file's version. If the file is gone, the copy is opened alone, under the
/// same name. The interface then writes the project to its file (`save_project`).
#[tauri::command]
async fn resume_recovery(app: AppHandle, state: State<'_, AppState>) -> Answer {
    let dir = config_dir(&app).ok_or_else(|| String::from("file_read_failed"))?;
    let original = recovery_of(&dir).ok_or_else(|| String::from("file_read_failed"))?;
    // Untrusted like any file: size bounded here, content checked by the core (`file::validate`).
    let text = read_file(&dir.join(RECOVERY))?;
    let mut project = lock(&state)?;
    save_if_dirty(&app, &mut project);
    let from_file = read_file(&original).ok().map(|file| project.engine.dispatch(&json!({ "op": "open", "file": file }).to_string())).is_some_and(|r| ok(&r));
    let op = if from_file { "import" } else { "open" };
    let reply = project.engine.dispatch(&json!({ "op": op, "file": text }).to_string());
    if !ok(&reply) {
        // A copy the core refuses would be proposed at every launch: it goes. The project's file is untouched.
        clear_recovery(&dir);
        if !from_file {
            return Ok(answer(&app, &project, reply));
        }
    }
    if let Ok(mut mine) = state.recovery_mine.lock() {
        *mine = true;
    }
    project.path = Some(original.clone());
    remember(&app, &mut project, &original, &reply);
    mark_open(&app, &original);
    Ok(answer(&app, &project, reply))
}

/// The user does not take back the work of the recovery copy: it is removed.
#[tauri::command]
async fn discard_recovery(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    if let Some(dir) = config_dir(&app) {
        clear_recovery(&dir);
    }
    if let Ok(mut mine) = state.recovery_mine.lock() {
        *mine = false;
    }
    Ok(())
}

/// Back to the home screen: the project is written, it is no longer "open".
#[tauri::command]
async fn home(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    let mut project = lock(&state)?;
    save_if_dirty(&app, &mut project);
    project.path = None;
    set_title(&app, None);
    mark_closed(&app);
    Ok(())
}

/// The home screen's list: pinned projects first, then the most recent, whether their file still exists or not.
#[tauri::command]
fn recent_projects(app: AppHandle) -> Vec<RecentView> {
    let home = app.path().home_dir().ok();
    let mut list = recent_list(&app);
    list.sort_by_key(|r| !r.pinned); // stable: keeps the recent order inside each group
    list.into_iter().map(|r| {
        let meta = fs::metadata(&r.path).ok();
        let folder = r.path.parent().map(|d| match home.as_deref().and_then(|h| d.strip_prefix(h).ok()) {
            Some(rest) if rest.as_os_str().is_empty() => String::from("~"),
            Some(rest) => format!("~/{}", rest.display()),
            None => d.display().to_string(),
        }).unwrap_or_default();
        let thumbnail = thumb_file(&app, &r.path)
            .filter(|f| fs::metadata(f).is_ok_and(|m| m.len() <= MAX_THUMB_BYTES))
            .and_then(|f| fs::read_to_string(f).ok());
        RecentView {
            name: r.path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default(),
            folder,
            path: r.path.display().to_string(),
            address: r.address,
            client: r.client,
            number: r.number,
            version: r.version,
            circuits: r.circuits,
            errors: r.errors,
            pinned: r.pinned,
            modified: meta.as_ref().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_secs()),
            exists: meta.is_some_and(|m| m.is_file()),
            thumbnail,
        }
    }).collect()
}

/// A path of the recent list, or an error: the interface cannot make the shell touch any other file.
fn known(app: &AppHandle, path: &str) -> Result<PathBuf, String> {
    let path = PathBuf::from(path);
    if recent_list(app).iter().any(|r| r.path == path) { Ok(path) } else { Err(String::from("file_read_failed")) }
}

#[tauri::command]
async fn open_recent(app: AppHandle, state: State<'_, AppState>, path: String) -> Answer {
    let path = known(&app, &path)?;
    open_path(&app, &state, path)
}

/// Removes a project from the recent list. The file itself is not touched.
#[tauri::command]
fn forget_recent(app: AppHandle, path: String) -> Result<(), String> {
    let path = known(&app, &path)?;
    if let Some(f) = thumb_file(&app, &path) {
        let _ = fs::remove_file(f);
    }
    let list: Vec<Recent> = recent_list(&app).into_iter().filter(|r| r.path != path).collect();
    save_recent(&app, &list);
    Ok(())
}

/// A pinned project stays at the top of the list.
#[tauri::command]
fn pin_recent(app: AppHandle, path: String, pinned: bool) -> Result<(), String> {
    let path = known(&app, &path)?;
    let list: Vec<Recent> = recent_list(&app).into_iter().map(|r| if r.path == path { Recent { pinned, ..r } } else { r }).collect();
    save_recent(&app, &list);
    Ok(())
}

/// Renames the project's file in its folder. Refuses to overwrite another file.
#[tauri::command]
async fn rename_recent(app: AppHandle, state: State<'_, AppState>, path: String, stem: String) -> Result<(), String> {
    let old = known(&app, &path)?;
    let dir = old.parent().ok_or_else(|| String::from("file_write_failed"))?;
    let new = dir.join(format!("{}.{EXTENSION}", clean_stem(&stem)));
    if new == old {
        return Ok(());
    }
    if new.exists() {
        return Err(String::from("file_exists"));
    }
    let mut project = lock(&state)?;
    fs::rename(&old, &new).map_err(|_| String::from("file_write_failed"))?;
    if let (Some(from), Some(to)) = (thumb_file(&app, &old), thumb_file(&app, &new)) {
        let _ = fs::rename(from, to);
    }
    let list: Vec<Recent> = recent_list(&app).into_iter().map(|r| if r.path == old { Recent { path: new.clone(), ..r } } else { r }).collect();
    save_recent(&app, &list);
    if project.path.as_deref() == Some(old.as_path()) {
        project.path = Some(new.clone());
        set_title(&app, Some(&new));
    }
    Ok(())
}

/// Opens a copy of a recent project, next to it: the next version of the same dossier ("version"),
/// or the same drawing for another client ("client").
#[tauri::command]
async fn duplicate_recent(app: AppHandle, state: State<'_, AppState>, path: String, mode: String, date: String, stem: String) -> Answer {
    let source = known(&app, &path)?;
    let text = read_file(&source)?;
    let dir = source.parent().ok_or_else(|| String::from("file_write_failed"))?.to_path_buf();
    let mut project = lock(&state)?;
    save_if_dirty(&app, &mut project);
    let reply = project.engine.dispatch(&json!({ "op": "duplicate", "file": text, "mode": mode, "date": date }).to_string());
    if !ok(&reply) {
        return Ok(answer(&app, &project, reply));
    }
    let target = free_path(&dir, &clean_stem(&stem));
    let reply = save_to(&app, &mut project, &target)?;
    project.path = Some(target.clone());
    remember(&app, &mut project, &target, &reply);
    mark_open(&app, &target);
    Ok(answer(&app, &project, reply))
}

/// Shows the project's file in the Finder, the Explorer or the file manager.
#[tauri::command]
fn reveal_recent(app: AppHandle, path: String) -> Result<(), String> {
    let path = known(&app, &path)?;
    let spawned = if cfg!(target_os = "macos") {
        Process::new("open").arg("-R").arg(&path).spawn()
    } else if cfg!(target_os = "windows") {
        let mut arg = OsString::from("/select,");
        arg.push(&path);
        Process::new("explorer").arg(arg).spawn()
    } else {
        Process::new("xdg-open").arg(path.parent().unwrap_or(&path)).spawn()
    };
    spawned.map(|_| ()).map_err(|_| String::from("file_read_failed"))
}

/// Opens an official source of the RGIE (Livre 1, Moniteur belge) in the default browser. Only an address the
/// core lists (`rules::REFERENCE.url`, optionally with `#page=N`, or the `url` of an entry of `rules::CHANGES`):
/// the webview cannot make the app open anything else. The address is one argument of the system opener, never
/// a shell line.
#[tauri::command]
fn open_source(url: String) -> Result<(), String> {
    if !is_source(&url) {
        return Err(String::from("invalid_url"));
    }
    browse(&url)
}

/// The author's site, shown in "À propos". Fixed here: the webview passes no address.
const AUTHOR_SITE: &str = "https://alexianmoins.be";

/// Opens the author's site in the default browser (the app itself makes no request).
#[tauri::command]
fn open_author_site() -> Result<(), String> {
    browse(AUTHOR_SITE)
}

/// The system opener, with the address as its one argument.
fn browse(url: &str) -> Result<(), String> {
    let spawned = if cfg!(target_os = "macos") {
        Process::new("open").arg(url).spawn()
    } else if cfg!(target_os = "windows") {
        Process::new("rundll32").arg("url.dll,FileProtocolHandler").arg(url).spawn()
    } else {
        Process::new("xdg-open").arg(url).spawn()
    };
    spawned.map(|_| ()).map_err(|_| String::from("open_failed"))
}

/// An address given by the core, compared exactly; the only suffix allowed is a page of the Livre 1.
fn is_source(url: &str) -> bool {
    let (base, fragment) = url.split_once('#').map_or((url, None), |(b, f)| (b, Some(f)));
    let livre = base == REFERENCE.url;
    let known = livre || CHANGES.iter().any(|c| !c.url.is_empty() && c.url == base);
    let page = |f: &str| f.strip_prefix("page=").is_some_and(|n| (1..=4).contains(&n.len()) && n.bytes().all(|b| b.is_ascii_digit()));
    known && fragment.is_none_or(|f| livre && page(f))
}

/// A project moved or renamed outside Unifil: the user shows where it is now. `false` if cancelled.
#[tauri::command]
async fn locate_recent(app: AppHandle, path: String) -> Result<bool, String> {
    let old = known(&app, &path)?;
    let mut dialog = app.dialog().file().add_filter("Unifil", &[EXTENSION]);
    match old.parent().filter(|d| d.is_dir()) {
        Some(dir) => dialog = dialog.set_directory(dir),
        None => {
            if let Ok(dir) = default_folder(&app) {
                dialog = dialog.set_directory(dir);
            }
        }
    }
    let Some(new) = dialog.blocking_pick_file().and_then(|p| p.into_path().ok()) else { return Ok(false) };
    let mut list = recent_list(&app);
    let found = list.iter().find(|r| r.path == old).cloned();
    list.retain(|r| r.path != old && r.path != new);
    if let Some(entry) = found {
        list.insert(0, Recent { path: new, ..entry });
    }
    save_recent(&app, &list);
    Ok(true)
}

/// Text size of the whole interface (1.0 to 1.5): the webview's own zoom, so that every measure stays right.
#[tauri::command]
fn set_zoom(app: AppHandle, scale: f64) -> Result<(), String> {
    let window = app.get_webview_window("main").ok_or_else(|| String::from("generic"))?;
    window.set_zoom(scale.clamp(1.0, 1.5)).map_err(|_| String::from("generic"))
}

#[tauri::command]
fn get_profile(app: AppHandle) -> Profile {
    profile(&app)
}

#[tauri::command]
fn set_profile(app: AppHandle, profile: Profile) -> Result<(), String> {
    let file = config_file(&app, PROFILE).ok_or_else(|| String::from("file_write_failed"))?;
    let text = serde_json::to_string_pretty(&profile).map_err(|_| String::from("file_write_failed"))?;
    write_atomic(&file, &text).map_err(|_| String::from("file_write_failed"))
}

fn profile(app: &AppHandle) -> Profile {
    config_file(app, PROFILE).and_then(|f| fs::read_to_string(f).ok()).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

/// What « Ma licence » shows.
#[derive(Debug, PartialEq, Serialize)]
struct LicenceView {
    /// `none` (free offer), `pro`, or `too_old` (a real licence whose updates ended before this version: free offer).
    state: &'static str,
    holder: Option<String>,
    issued: Option<String>,
    updates_until: Option<String>,
    release: &'static str,
}

/// The licence in `text` (the stored file), if it is one; anything else is no licence.
fn licence_from(text: Option<&str>) -> Option<core_license::Licence> {
    text.and_then(|t| core_license::read(t, core_license::PRODUCTION_KEYS).ok())
}

fn licence_view(licence: Option<&core_license::Licence>) -> LicenceView {
    let state = match licence {
        None => "none",
        Some(l) if l.covers(RELEASE_DATE) => "pro",
        Some(_) => "too_old",
    };
    LicenceView {
        state,
        holder: licence.map(|l| l.holder.clone()),
        issued: licence.map(|l| l.issued.clone()),
        updates_until: licence.map(|l| l.updates_until.clone()),
        release: RELEASE_DATE,
    }
}

/// The stored licence; a missing, oversized or unreadable file is no licence (free offer, nothing else refused).
fn stored_licence(app: &AppHandle) -> Option<core_license::Licence> {
    let file = config_file(app, LICENCE)?;
    let size = fs::metadata(&file).ok()?.len();
    if size > core_license::MAX_TEXT as u64 {
        return None;
    }
    licence_from(fs::read_to_string(file).ok().as_deref())
}

/// Gives the core the offer of the stored licence, at launch and after each change. The interface never chooses it.
fn apply_licence(app: &AppHandle) -> LicenceView {
    let licence = stored_licence(app);
    if let Ok(mut project) = app.state::<AppState>().project.lock() {
        project.engine.set_entitlements(core_license::entitlements(licence.as_ref(), RELEASE_DATE));
    }
    licence_view(licence.as_ref())
}

#[tauri::command]
fn licence(app: AppHandle) -> LicenceView {
    licence_view(stored_licence(&app).as_ref())
}

/// A key pasted in « Ma licence ». Kept only if it is a licence signed by Unifil (even one for older versions, to
/// say so); otherwise refused, and the licence already there stays.
#[tauri::command]
fn set_licence(app: AppHandle, key: String) -> Result<LicenceView, String> {
    if licence_from(Some(&key)).is_none() {
        return Err(String::from("licence_not_recognised"));
    }
    let text: String = key.chars().filter(|c| !c.is_whitespace()).collect();
    let file = config_file(&app, LICENCE).ok_or_else(|| String::from("licence_write_failed"))?;
    write_atomic(&file, &text).map_err(|_| String::from("licence_write_failed"))?;
    Ok(apply_licence(&app))
}

/// « Retirer la licence de cet ordinateur »: back to the free offer. The key can be pasted again from the e-mail.
#[tauri::command]
fn remove_licence(app: AppHandle) -> Result<LicenceView, String> {
    if let Some(file) = config_file(&app, LICENCE) {
        match fs::remove_file(file) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(String::from("licence_write_failed")),
            _ => {}
        }
    }
    Ok(apply_licence(&app))
}

/// A new project, in a new file of the documents folder (`Projet 2026-11-11 (2).unifil`), from a template
/// (built-in: its key; personal: its id) or empty, with the person's profile in its title block.
#[tauri::command]
async fn new_project(app: AppHandle, state: State<'_, AppState>, date: String, stem: String, template: Option<String>, personal: Option<String>) -> Answer {
    let dir = default_folder(&app)?;
    let profile = profile(&app);
    let template_file = match personal {
        Some(id) => Some(read_file(&template_path(&app, &id)?).map_err(|_| String::from("template_read_failed"))?),
        None => None,
    };
    let mut project = lock(&state)?;
    save_if_dirty(&app, &mut project);
    let request = json!({ "op": "new", "date": date, "template": template, "template_file": template_file, "profile": profile });
    let reply = project.engine.dispatch(&request.to_string());
    if ok(&reply) {
        let path = free_path(&dir, &clean_stem(&stem));
        mark_open(&app, &path);
        project.path = Some(path);
    }
    Ok(answer(&app, &project, reply))
}

/// The templates for the home screen: the core's reply to `templates`, with the personal templates of the
/// configuration folder, most recent first. The core reads and checks each one.
/// A file too large, or beyond `TEMPLATES_BUDGET`, is not read: it goes to the core empty, which lists it as
/// unreadable.
#[tauri::command]
async fn list_templates(app: AppHandle, state: State<'_, AppState>) -> Result<String, String> {
    let mut budget = TEMPLATES_BUDGET;
    let personal: Vec<Value> = template_ids(&app).into_iter().take(MAX_PERSONAL).filter_map(|id| {
        let path = template_path(&app, &id).ok()?;
        let size = fs::metadata(&path).ok()?.len();
        let file = if size <= MAX_TEMPLATE_BYTES as u64 && size <= budget {
            budget -= size;
            read_file(&path).unwrap_or_default()
        } else {
            String::new()
        };
        Some(json!({ "id": id, "file": file }))
    }).collect();
    Ok(lock(&state)?.engine.dispatch(&json!({ "op": "templates", "personal": personal }).to_string()))
}

/// Saves the open project's installation as a personal template, in a new file. Answers the core's reply:
/// a refusal (no circuit, no name) comes back with `ok: false` and nothing is written.
#[tauri::command]
async fn save_template(app: AppHandle, state: State<'_, AppState>, name: String) -> Result<String, String> {
    let reply = lock(&state)?.engine.dispatch(&json!({ "op": "save_template", "name": name }).to_string());
    if let Some(text) = reply_file(&reply) {
        let dir = config_file(&app, TEMPLATES).ok_or_else(|| String::from("template_write_failed"))?;
        write_atomic(&dir.join(format!("{}.{TEMPLATE_EXTENSION}", new_template_id(&dir))), &text).map_err(|_| String::from("template_write_failed"))?;
    }
    Ok(reply)
}

/// Gives a personal template another name: the core rewrites its content, the file keeps its id.
#[tauri::command]
async fn rename_template(app: AppHandle, state: State<'_, AppState>, id: String, name: String) -> Result<String, String> {
    let path = template_path(&app, &id)?;
    let file = read_file(&path).map_err(|_| String::from("template_read_failed"))?;
    let reply = lock(&state)?.engine.dispatch(&json!({ "op": "rename_template", "file": file, "name": name }).to_string());
    if let Some(text) = reply_file(&reply) {
        write_atomic(&path, &text).map_err(|_| String::from("template_write_failed"))?;
    }
    Ok(reply)
}

/// Deletes a personal template. Projects started from it are not touched: they hold their own copy.
#[tauri::command]
async fn delete_template(app: AppHandle, id: String) -> Result<(), String> {
    fs::remove_file(template_path(&app, &id)?).map_err(|_| String::from("template_write_failed"))
}

/// The ids of the personal templates (their file names), most recent first.
fn template_ids(app: &AppHandle) -> Vec<String> {
    let Some(dir) = config_file(app, TEMPLATES) else { return Vec::new() };
    let mut ids: Vec<String> = fs::read_dir(dir).into_iter().flatten().flatten()
        .filter_map(|e| e.file_name().to_str().and_then(|n| n.strip_suffix(&format!(".{TEMPLATE_EXTENSION}"))).map(str::to_string))
        .filter(|id| is_template_id(id))
        .collect();
    ids.sort_unstable_by(|a, b| b.cmp(a));
    ids
}

/// An id is a name this shell gave (`new_template_id`): digits and dashes only, so that the interface can
/// never make it reach another file.
fn is_template_id(id: &str) -> bool {
    (1..=40).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_digit() || b == b'-')
}

/// The file of an existing personal template, or an error.
fn template_path(app: &AppHandle, id: &str) -> Result<PathBuf, String> {
    let path = config_file(app, TEMPLATES).filter(|_| is_template_id(id)).map(|d| d.join(format!("{id}.{TEMPLATE_EXTENSION}")));
    path.filter(|p| p.is_file()).ok_or_else(|| String::from("template_read_failed"))
}

/// A new id: the time in milliseconds, so that the most recent sorts first, with a suffix if it is taken.
/// Zero-padded so that the order of the names is the order of the times.
fn new_template_id(dir: &Path) -> String {
    let ms = std::time::SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis());
    let base = format!("{ms:016}");
    (1..1000).map(|n| if n == 1 { base.clone() } else { format!("{base}-{n:03}") })
        .find(|id| !dir.join(format!("{id}.{TEMPLATE_EXTENSION}")).exists())
        .unwrap_or(base)
}

/// The `file` of a reply that succeeded.
fn reply_file(reply: &str) -> Option<String> {
    serde_json::from_str::<Value>(reply).ok().filter(|r| r["ok"] == true).and_then(|r| r["file"].as_str().map(str::to_string))
}

/// Opens a file chosen by the user. `None`: the user cancelled. A file the core refuses comes back
/// as a reply with `ok: false`, and the current project stays open.
#[tauri::command]
async fn open_project(app: AppHandle, state: State<'_, AppState>) -> Result<Option<Opened>, String> {
    let start_dir = match lock(&state)?.path.as_deref().and_then(Path::parent) {
        Some(dir) => Some(dir.to_path_buf()),
        None => default_folder(&app).ok().filter(|d| d.is_dir()),
    };
    let mut dialog = app.dialog().file().add_filter("Unifil", &[EXTENSION]);
    if let Some(dir) = start_dir {
        dialog = dialog.set_directory(dir);
    }
    let Some(path) = dialog.blocking_pick_file().and_then(|p| p.into_path().ok()) else { return Ok(None) };
    open_path(&app, &state, path).map(Some)
}

/// Opens a project file: the one in progress is written first.
fn open_path(app: &AppHandle, state: &State<'_, AppState>, path: PathBuf) -> Answer {
    let text = read_file(&path)?;
    let mut project = lock(state)?;
    save_if_dirty(app, &mut project);
    let reply = project.engine.dispatch(&json!({ "op": "open", "file": text }).to_string());
    if ok(&reply) {
        project.path = Some(path.clone());
        remember(app, &mut project, &path, &reply);
        mark_open(app, &path);
    }
    Ok(answer(app, &project, reply))
}

/// A project dropped on the window or opened by the system while Unifil runs: opened, then announced.
fn open_from_system(app: &AppHandle, path: PathBuf) {
    let state = app.state::<AppState>();
    if !state.ready.lock().is_ok_and(|r| *r) {
        if let Ok(mut pending) = state.pending.lock() {
            *pending = Some(path);
        }
        return;
    }
    let event = match open_path(app, &state, path) {
        Ok(opened) => ExternalOpen { opened: Some(opened), error: None },
        Err(error) => ExternalOpen { opened: None, error: Some(error) },
    };
    let _ = app.emit("external-open", event);
}

/// Writes the project to its file. Called by the interface shortly after each change.
#[tauri::command]
async fn save_project(app: AppHandle, state: State<'_, AppState>) -> Answer {
    let mut project = lock(&state)?;
    let path = project.path.clone().ok_or_else(|| String::from("file_write_failed"))?;
    let reply = save_to(&app, &mut project, &path)?;
    remember(&app, &mut project, &path, &reply);
    Ok(answer(&app, &project, reply))
}

/// Saves a copy where the user chooses; that copy becomes the open project. `None`: cancelled.
#[tauri::command]
async fn save_project_as(app: AppHandle, state: State<'_, AppState>, stem: String) -> Result<Option<Opened>, String> {
    let current = lock(&state)?.path.clone();
    let dir = match current.as_deref().and_then(Path::parent) {
        Some(dir) => dir.to_path_buf(),
        None => default_folder(&app)?,
    };
    let name = current.as_deref().and_then(Path::file_name).map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| format!("{}.{EXTENSION}", clean_stem(&stem)));
    let chosen = app.dialog().file().add_filter("Unifil", &[EXTENSION]).set_directory(dir).set_file_name(name).blocking_save_file();
    let Some(path) = chosen.and_then(|p| p.into_path().ok()) else { return Ok(None) };
    let path = with_extension(path, EXTENSION);
    let mut project = lock(&state)?;
    let reply = save_to(&app, &mut project, &path)?;
    project.path = Some(path.clone());
    remember(&app, &mut project, &path, &reply);
    mark_open(&app, &path);
    Ok(Some(answer(&app, &project, reply)))
}

/// Writes the dossier as a PDF where the user chooses (by default next to the project). Answers the
/// name of the file written, or `None` if the user cancelled.
#[tauri::command]
async fn export_pdf(app: AppHandle, state: State<'_, AppState>, stem: String) -> Result<Option<String>, String> {
    let (pdf, dir) = {
        let mut project = lock(&state)?;
        let reply: Value = serde_json::from_str(&project.engine.dispatch(r#"{"op":"pdf"}"#)).map_err(|_| String::from("pdf_write_failed"))?;
        let pdf = reply["file"].as_str().ok_or_else(|| String::from("pdf_write_failed"))?.to_string();
        (pdf, project.path.as_deref().and_then(Path::parent).map(Path::to_path_buf))
    };
    let dir = match dir {
        Some(dir) => dir,
        None => default_folder(&app)?,
    };
    let chosen = app.dialog().file().add_filter("PDF", &["pdf"]).set_directory(dir).set_file_name(format!("{}.pdf", clean_stem(&stem))).blocking_save_file();
    let Some(path) = chosen.and_then(|p| p.into_path().ok()) else { return Ok(None) };
    let path = with_extension(path, "pdf");
    write_atomic(&path, &pdf).map_err(|_| String::from("pdf_write_failed"))?;
    Ok(path.file_name().map(|n| n.to_string_lossy().into_owned()))
}

/// Asks the core for the file content, writes it, then tells the core it is saved.
/// If the file cannot be written, unsaved work goes to the recovery copy; once written, a copy this run made
/// for the same project is no longer needed (docs/adr/0021-copie-de-secours.md).
fn save_to(app: &AppHandle, project: &mut Project, path: &Path) -> Result<String, String> {
    let reply: Value = serde_json::from_str(&project.engine.dispatch(r#"{"op":"save"}"#)).map_err(|_| String::from("file_write_failed"))?;
    let text = reply["file"].as_str().ok_or_else(|| String::from("file_write_failed"))?;
    let state = app.state::<AppState>();
    let dir = config_dir(app);
    if write_atomic(path, text).is_err() {
        // Only work that is in no file yet: a copy of a document already saved would announce a loss that is not one.
        let dirty = serde_json::from_str::<Value>(&project.engine.dispatch(r#"{"op":"get"}"#)).is_ok_and(|r| r["view"]["dirty"] == true);
        if let (true, Some(dir)) = (dirty, dir) {
            if write_recovery(&dir, project.path.as_deref().unwrap_or(path), text).is_ok() {
                if let Ok(mut mine) = state.recovery_mine.lock() {
                    *mine = true;
                }
            }
        }
        return Err(String::from("file_write_failed"));
    }
    if let (Some(dir), Ok(mut mine)) = (dir, state.recovery_mine.lock()) {
        if *mine && recovery_of(&dir).is_none_or(|p| p == path || project.path.as_deref() == Some(p.as_path())) {
            clear_recovery(&dir);
            *mine = false;
        }
    }
    Ok(project.engine.dispatch(r#"{"op":"saved"}"#))
}

/// Writes what the interface had not saved yet (it saves after a short delay), before switching or closing.
fn save_if_dirty(app: &AppHandle, project: &mut Project) {
    let Some(path) = project.path.clone() else { return };
    let dirty = serde_json::from_str::<Value>(&project.engine.dispatch(r#"{"op":"get"}"#)).is_ok_and(|r| r["view"]["dirty"] == true);
    if dirty {
        if let Ok(reply) = save_to(app, project, &path) {
            remember(app, project, &path, &reply);
        }
    }
}

fn set_title(app: &AppHandle, path: Option<&Path>) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.set_title(&match path.and_then(Path::file_stem) {
            Some(name) => format!("{} — Unifil", name.to_string_lossy()),
            None => String::from("Unifil"),
        });
    }
}

fn answer(app: &AppHandle, project: &Project, reply: String) -> Opened {
    set_title(app, project.path.as_deref());
    Opened { reply, name: project.path.as_deref().and_then(Path::file_stem).map(|s| s.to_string_lossy().into_owned()) }
}

fn ok(reply: &str) -> bool {
    serde_json::from_str::<Value>(reply).is_ok_and(|r| r["ok"] == true)
}

/// Reads a file the user pointed at: size checked before reading, text only.
fn read_file(path: &Path) -> Result<String, String> {
    let size = fs::metadata(path).map_err(|_| String::from("file_read_failed"))?.len();
    if size > MAX_FILE_BYTES as u64 {
        return Err(String::from("file_too_large"));
    }
    // Bounded read too: a file that grew since, or a special file announcing no size, never goes past the limit.
    let mut bytes = Vec::new();
    fs::File::open(path)
        .and_then(|f| f.take(MAX_FILE_BYTES as u64 + 1).read_to_end(&mut bytes))
        .map_err(|_| String::from("file_read_failed"))?;
    if bytes.len() > MAX_FILE_BYTES {
        return Err(String::from("file_too_large"));
    }
    String::from_utf8(bytes).map_err(|_| String::from("not_a_project"))
}

/// Writes next to the target then renames, so that a crash never leaves a half-written project.
fn write_atomic(path: &Path, text: &str) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let name = path.file_name().ok_or(std::io::ErrorKind::InvalidInput)?;
    let mut temp_name = OsString::from(".");
    temp_name.push(name);
    temp_name.push(".tmp");
    let temp = path.with_file_name(temp_name);
    let written = (|| {
        let mut file = fs::File::create(&temp)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        fs::rename(&temp, path)
    })();
    if written.is_err() {
        let _ = fs::remove_file(&temp);
    }
    written
}

fn default_folder(app: &AppHandle) -> Result<PathBuf, String> {
    app.path().document_dir().map(|d| d.join(FOLDER)).map_err(|_| String::from("file_write_failed"))
}

/// A file name built from user text: no path separators nor characters Windows refuses.
fn clean_stem(stem: &str) -> String {
    let cleaned: String = stem.chars().filter(|c| !c.is_control() && !r#"/\:*?"<>|"#.contains(*c)).take(80).collect();
    let cleaned = cleaned.trim().trim_end_matches('.').trim();
    if cleaned.is_empty() { String::from("Unifil") } else { cleaned.to_string() }
}

/// `stem.unifil`, or `stem (2).unifil`… if the name is taken: a new project never overwrites a file.
fn free_path(dir: &Path, stem: &str) -> PathBuf {
    (1..1000)
        .map(|n| if n == 1 { format!("{stem}.{EXTENSION}") } else { format!("{stem} ({n}).{EXTENSION}") })
        .map(|name| dir.join(name))
        .find(|p| !p.exists())
        .unwrap_or_else(|| dir.join(format!("{stem} (1000).{EXTENSION}")))
}

/// Adds the extension when the user typed another one or none (`maison.v2` → `maison.v2.unifil`).
fn with_extension(path: PathBuf, extension: &str) -> PathBuf {
    if path.extension().is_some_and(|e| e.eq_ignore_ascii_case(extension)) {
        return path;
    }
    let mut name = path.into_os_string();
    name.push(format!(".{extension}"));
    PathBuf::from(name)
}

fn config_file(app: &AppHandle, name: &str) -> Option<PathBuf> {
    config_dir(app).map(|d| d.join(name))
}

fn config_dir(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_config_dir().ok()
}

/// Keeps `text`, the content of the project `project`, as the recovery copy of `dir` (the configuration
/// folder). The project's name is removed first and written last: it never goes with another project's copy.
fn write_recovery(dir: &Path, project: &Path, text: &str) -> std::io::Result<()> {
    match fs::remove_file(dir.join(RECOVERY_PATH)) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e),
        _ => {}
    }
    write_atomic(&dir.join(RECOVERY), text)?;
    write_atomic(&dir.join(RECOVERY_PATH), &project.display().to_string())
}

/// The project file a recovery copy of `dir` belongs to, if there is one. Only an absolute `.unifil` path
/// counts: the name is read from a file, and the work is written back there.
fn recovery_of(dir: &Path) -> Option<PathBuf> {
    if !dir.join(RECOVERY).is_file() {
        return None;
    }
    let mut text = String::new();
    fs::File::open(dir.join(RECOVERY_PATH)).ok()?.take(4096).read_to_string(&mut text).ok()?;
    let path = PathBuf::from(text);
    (path.is_absolute() && path.extension().is_some_and(|e| e.eq_ignore_ascii_case(EXTENSION))).then_some(path)
}

fn clear_recovery(dir: &Path) {
    let _ = fs::remove_file(dir.join(RECOVERY_PATH));
    let _ = fs::remove_file(dir.join(RECOVERY));
}

fn session_file(app: &AppHandle) -> Option<PathBuf> {
    config_file(app, SESSION_LOCK)
}

fn mark_open(app: &AppHandle, path: &Path) {
    if let Some(f) = session_file(app) {
        let _ = write_atomic(&f, &path.display().to_string());
    }
}

fn mark_closed(app: &AppHandle) {
    if let Some(f) = session_file(app) {
        let _ = fs::remove_file(f);
    }
}

fn thumb_file(app: &AppHandle, project: &Path) -> Option<PathBuf> {
    let mut h = DefaultHasher::new();
    project.hash(&mut h);
    config_file(app, THUMBS).map(|d| d.join(format!("{:016x}.svg", h.finish())))
}

/// The recent list as stored; empty if it is missing or unreadable.
fn recent_list(app: &AppHandle) -> Vec<Recent> {
    config_file(app, RECENT).and_then(|f| fs::read_to_string(f).ok()).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

/// Best effort: if the list cannot be written, the home screen simply shows fewer projects.
fn save_recent(app: &AppHandle, list: &[Recent]) {
    if let (Some(file), Ok(text)) = (config_file(app, RECENT), serde_json::to_string_pretty(list)) {
        let _ = write_atomic(&file, &text);
    }
}

/// `entry` goes first, keeping whether it was pinned; the same file never appears twice; the list keeps
/// `MAX_RECENT` projects.
fn push_recent(mut list: Vec<Recent>, mut entry: Recent) -> Vec<Recent> {
    if let Some(old) = list.iter().find(|r| r.path == entry.path) {
        entry.pinned = old.pinned;
    }
    list.retain(|r| r.path != entry.path);
    list.insert(0, entry);
    list.truncate(MAX_RECENT);
    list
}

/// Puts the project at the top of the recent list, with what the core answered about it (title block,
/// number of circuits, errors left) and a picture of its diagram.
fn remember(app: &AppHandle, project: &mut Project, path: &Path, reply: &str) {
    let view = serde_json::from_str::<Value>(reply).map(|r| r["view"].clone()).unwrap_or(Value::Null);
    let meta = &view["document"]["meta"];
    let text = |key: &str| meta[key].as_str().unwrap_or("").to_string();
    let errors = view["findings"].as_array().map_or(0, |f| f.iter().filter(|x| x["severity"] == "error").count()) as u32;
    let circuits = view["document"]["circuits"].as_array().map_or(0, |c| c.len()) as u32;
    let entry = Recent { path: path.to_path_buf(), address: view["address"].as_str().unwrap_or("").to_string(), client: text("client"), number: text("number"), version: text("version"), circuits, errors, pinned: false };
    save_recent(app, &push_recent(recent_list(app), entry));
    let picture = serde_json::from_str::<Value>(&project.engine.dispatch(r#"{"op":"thumbnail"}"#)).ok().and_then(|r| r["file"].as_str().map(str::to_string));
    if let (Some(svg), Some(file)) = (picture, thumb_file(app, path)) {
        if fs::read_to_string(&file).ok().as_deref() != Some(svg.as_str()) {
            let _ = write_atomic(&file, &svg);
        }
    }
}

/// A `.unifil` path among command-line arguments (double-click on Windows and Linux).
fn project_argument() -> Option<PathBuf> {
    std::env::args_os().skip(1).map(PathBuf::from).find(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case(EXTENSION)))
}

/// The window only ever shows the application itself: its packaged pages (`tauri://localhost`, or
/// `http(s)://tauri.localhost` on Windows) and, in a development build, the Vite server. Any other address is
/// refused, so that no link, redirect or script can replace Unifil with a web page (docs/adr/0006-sans-reseau.md).
fn stays_in_app(url: &tauri::Url) -> bool {
    match (url.scheme(), url.host_str()) {
        ("tauri", Some("localhost")) => true,
        ("http" | "https", Some("tauri.localhost")) => true,
        ("http", Some("localhost")) => cfg!(debug_assertions) && url.port() == Some(5173),
        ("about", None) => url.path() == "blank",
        _ => false,
    }
}

fn main() {
    // Free offer until the stored licence is read, before the window shows anything (`setup` below).
    let engine = Engine::new(Entitlements { watermark: true, holder: None });
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri::plugin::Builder::<tauri::Wry>::new("stay-in-app").on_navigation(|_webview, url| stays_in_app(url)).build())
        .manage(AppState { project: Mutex::new(Project { engine, path: None }), pending: Mutex::new(project_argument()), ready: Mutex::new(false), recovery_mine: Mutex::new(false) })
        .invoke_handler(tauri::generate_handler![
            dispatch, startup, home, recent_projects, open_recent, forget_recent, pin_recent, rename_recent, duplicate_recent,
            reveal_recent, locate_recent, open_source, set_zoom, get_profile, set_profile, new_project, open_project, save_project, save_project_as, export_pdf,
            list_templates, save_template, rename_template, delete_template, open_author_site, licence, set_licence, remove_licence,
            resume_recovery, discard_recovery
        ])
        .setup(|app| {
            apply_licence(app.handle());
            Ok(())
        })
        .on_window_event(|window, event| match event {
            WindowEvent::CloseRequested { .. } => {
                let app = window.app_handle();
                if let Ok(mut project) = app.state::<AppState>().project.lock() {
                    save_if_dirty(app, &mut project);
                }
            }
            // A project dropped on the window: the first `.unifil` file is opened.
            WindowEvent::DragDrop(DragDropEvent::Drop { paths, .. }) => {
                if let Some(path) = paths.iter().find(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case(EXTENSION))) {
                    open_from_system(window.app_handle(), path.clone());
                }
            }
            _ => {}
        })
        .build(tauri::generate_context!())
        .expect("failed to start Unifil");
    app.run(|app, event| match event {
        // A normal end: nothing to report at the next launch.
        RunEvent::Exit => mark_closed(app),
        // Double-click on a `.unifil` file in the Finder.
        #[cfg(target_os = "macos")]
        RunEvent::Opened { urls } => {
            if let Some(path) = urls.iter().filter_map(|u| u.to_file_path().ok()).find(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case(EXTENSION))) {
                open_from_system(app, path);
            }
        }
        _ => {}
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_never_leaves_the_application() {
        let url = |s: &str| tauri::Url::parse(s).unwrap();
        assert!(stays_in_app(&url("tauri://localhost/")) && stays_in_app(&url("tauri://localhost/index.html")));
        assert!(stays_in_app(&url("http://tauri.localhost/")) && stays_in_app(&url("https://tauri.localhost/")));
        assert!(stays_in_app(&url("about:blank")));
        // The Vite server, in a development build only (tests are one).
        assert_eq!(stays_in_app(&url("http://localhost:5173/")), cfg!(debug_assertions));
        for outside in ["https://example.com/", "http://localhost:8080/", "http://localhost/", "https://tauri.localhost.example.com/", "tauri://example.com/", "file:///etc/passwd", "data:text/html,x", "javascript:alert(1)"] {
            assert!(!stays_in_app(&url(outside)), "{outside}");
        }
    }

    #[test]
    fn only_a_source_given_by_the_core_opens() {
        let livre = REFERENCE.url;
        let decree = CHANGES.iter().find(|c| !c.url.is_empty() && c.url != livre).map(|c| c.url).unwrap();
        assert!(is_source(livre) && is_source(&format!("{livre}#page=179")) && is_source(decree));
        for url in [
            String::from("https://economie.fgov.be/"),
            format!("{livre}x"),
            format!("{livre}#page="),
            format!("{livre}#page=12a"),
            format!("{livre}#page=12345"),
            format!("{decree}#page=2"),
            String::from("file:///etc/passwd"),
            String::from("https://example.com/"),
        ] {
            assert!(!is_source(&url), "{url}");
        }
    }

    #[test]
    fn the_release_date_is_a_date() {
        assert!(core_license::is_date(RELEASE_DATE), "RELEASE_DATE: YYYY-MM-DD");
    }

    #[test]
    fn without_a_licence_the_desktop_is_free_and_says_so() {
        for stored in [None, Some(""), Some("bonjour"), Some("UNIFIL1-AAAA"), Some("{\"watermark\":false}")] {
            let licence = licence_from(stored);
            assert_eq!(licence, None, "{stored:?}");
            assert_eq!(core_license::entitlements(licence.as_ref(), RELEASE_DATE), Entitlements { watermark: true, holder: None });
            assert_eq!(licence_view(None).state, "none");
        }
    }

    #[test]
    fn a_licence_is_pro_for_this_version_or_too_old() {
        let licence = |until: &str| core_license::Licence { key_id: 1, id: "ab".into(), holder: "Dupont".into(), issued: "2026-01-01".into(), updates_until: until.into() };
        let pro = licence_view(Some(&licence(RELEASE_DATE)));
        assert_eq!((pro.state, pro.holder.as_deref()), ("pro", Some("Dupont")));
        assert_eq!(licence_view(Some(&licence("2000-01-01"))).state, "too_old");
    }

    #[test]
    fn a_file_name_never_escapes_its_folder() {
        assert_eq!(clean_stem("../../etc/passwd"), "....etcpasswd");
        assert_eq!(clean_stem("Rue: 12 / B?"), "Rue 12  B");
        assert_eq!(clean_stem("  ...  "), "Unifil");
        assert_eq!(clean_stem("Maison."), "Maison");
    }

    #[test]
    fn a_template_id_never_names_another_file() {
        assert!(is_template_id("0001762860000000") && is_template_id("0001762860000000-002"));
        for id in ["", "../recent", "..", "a", "1/2", "1.json", &"1".repeat(41)] {
            assert!(!is_template_id(id), "{id}");
        }
        let dir = std::env::temp_dir().join(format!("unifil-templates-{}", std::process::id()));
        let first = new_template_id(&dir);
        assert!(is_template_id(&first) && first.len() == 16);
        write_atomic(&dir.join(format!("{first}.{TEMPLATE_EXTENSION}")), "{}").unwrap();
        let second = new_template_id(&dir);
        assert!(is_template_id(&second) && second != first);
        fs::remove_dir_all(&dir).unwrap();
    }

    fn r(p: &str) -> Recent {
        Recent { path: PathBuf::from(p), address: String::new(), client: String::new(), number: String::new(), version: String::new(), circuits: 0, errors: 0, pinned: false }
    }

    #[test]
    fn the_recent_list_puts_the_last_project_first_once() {
        let list = push_recent(vec![r("/a"), r("/b"), r("/c")], r("/b"));
        assert_eq!(list, vec![r("/b"), r("/a"), r("/c")]);
        let long = (0..20).fold(Vec::new(), |l, i| push_recent(l, r(&format!("/p{i}"))));
        assert_eq!(long.len(), MAX_RECENT);
        assert_eq!(long[0], r("/p19"));
    }

    #[test]
    fn saving_a_pinned_project_keeps_it_pinned() {
        let list = push_recent(vec![Recent { pinned: true, ..r("/a") }, r("/b")], Recent { errors: 2, ..r("/a") });
        assert!(list[0].pinned && list[0].errors == 2);
    }

    #[test]
    fn the_extension_is_added_when_missing() {
        assert_eq!(with_extension(PathBuf::from("/a/maison"), EXTENSION), PathBuf::from("/a/maison.unifil"));
        assert_eq!(with_extension(PathBuf::from("/a/maison.v2"), EXTENSION), PathBuf::from("/a/maison.v2.unifil"));
        assert_eq!(with_extension(PathBuf::from("/a/maison.UNIFIL"), EXTENSION), PathBuf::from("/a/maison.UNIFIL"));
        assert_eq!(with_extension(PathBuf::from("/a/dossier"), "pdf"), PathBuf::from("/a/dossier.pdf"));
    }

    #[test]
    fn a_recovery_copy_names_its_project_and_goes_when_cleared() {
        let dir = std::env::temp_dir().join(format!("unifil-recovery-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        assert_eq!(recovery_of(&dir), None, "nothing to take back");
        let house = dir.join("Maison.unifil");
        write_recovery(&dir, &house, "{\"a\":1}").unwrap();
        assert_eq!(recovery_of(&dir), Some(house.clone()));
        assert_eq!(fs::read_to_string(dir.join(RECOVERY)).unwrap(), "{\"a\":1}");
        // Another project's copy replaces it whole.
        let flat = dir.join("Appartement.unifil");
        write_recovery(&dir, &flat, "{\"b\":2}").unwrap();
        assert_eq!(recovery_of(&dir), Some(flat));
        assert_eq!(fs::read_to_string(dir.join(RECOVERY)).unwrap(), "{\"b\":2}");
        clear_recovery(&dir);
        assert_eq!(recovery_of(&dir), None);
        assert!(!dir.join(RECOVERY).exists() && !dir.join(RECOVERY_PATH).exists());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_recovery_copy_without_a_project_file_name_is_ignored() {
        let dir = std::env::temp_dir().join(format!("unifil-recovery-bad-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        // A copy cut short before its name was written.
        write_atomic(&dir.join(RECOVERY), "{}").unwrap();
        assert_eq!(recovery_of(&dir), None);
        // A name that is not a project file, or not a full path: never read nor written back.
        let elsewhere = if cfg!(windows) { "C:\\Windows\\win.ini" } else { "/etc/passwd" };
        for name in ["Maison.unifil", elsewhere, ""] {
            write_atomic(&dir.join(RECOVERY_PATH), name).unwrap();
            assert_eq!(recovery_of(&dir), None, "{name}");
        }
        // A name without its copy.
        fs::remove_file(dir.join(RECOVERY)).unwrap();
        write_atomic(&dir.join(RECOVERY_PATH), &dir.join("Maison.unifil").display().to_string()).unwrap();
        assert_eq!(recovery_of(&dir), None);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_new_project_never_takes_an_existing_name_and_writes_atomically() {
        let dir = std::env::temp_dir().join(format!("unifil-test-{}", std::process::id()));
        let first = free_path(&dir, "Projet");
        assert_eq!(first, dir.join("Projet.unifil"));
        write_atomic(&first, "{}").unwrap();
        assert_eq!(fs::read_to_string(&first).unwrap(), "{}");
        assert_eq!(free_path(&dir, "Projet"), dir.join("Projet (2).unifil"));
        assert!(!dir.join(".Projet.unifil.tmp").exists());
        fs::remove_dir_all(&dir).unwrap();
    }
}
