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
use std::time::{SystemTime, UNIX_EPOCH};

use core_model::engine::Profile;
use core_model::file::{MAX_FILE_BYTES, MAX_TEMPLATE_BYTES};
use core_model::rules::{CHANGES, REFERENCE};
use core_model::templates::MAX_PERSONAL;
use core_model::Engine;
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
/// The trash of Unifil, in the configuration folder (docs/adr/0034-corbeille-des-projets.md).
const TRASH: &str = "trash";
/// Days a project stays in the trash; older ones are removed for good when the trash is read.
const TRASH_DAYS: u64 = 30;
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
    state
        .project
        .lock()
        .map_err(|_| String::from("engine_poisoned"))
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
    let unclean = session_file(&app)
        .and_then(|f| fs::read_to_string(f).ok())
        .map(PathBuf::from)
        .filter(|p| p.is_file());
    mark_closed(&app);
    let pending = state.pending.lock().ok().and_then(|mut p| p.take());
    let opened = match pending {
        Some(path) => open_path(&app, &state, path).ok(),
        None => None,
    };
    let recovery = config_dir(&app)
        .and_then(|d| recovery_of(&d))
        .and_then(|p| p.file_stem().map(|s| s.to_string_lossy().into_owned()));
    Ok(Startup {
        opened,
        unclean_name: unclean
            .as_deref()
            .and_then(Path::file_stem)
            .map(|s| s.to_string_lossy().into_owned()),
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
    let from_file = read_file(&original)
        .ok()
        .map(|file| {
            project
                .engine
                .dispatch(&json!({ "op": "open", "file": file }).to_string())
        })
        .is_some_and(|r| ok(&r));
    let op = if from_file { "import" } else { "open" };
    let reply = project
        .engine
        .dispatch(&json!({ "op": op, "file": text }).to_string());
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
    list.into_iter()
        .map(|r| {
            let meta = fs::metadata(&r.path).ok();
            let folder = shown_folder(home.as_deref(), &r.path);
            let thumbnail = thumb_file(&app, &r.path)
                .filter(|f| fs::metadata(f).is_ok_and(|m| m.len() <= MAX_THUMB_BYTES))
                .and_then(|f| fs::read_to_string(f).ok());
            RecentView {
                name: r
                    .path
                    .file_stem()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_default(),
                folder,
                path: r.path.display().to_string(),
                address: r.address,
                client: r.client,
                number: r.number,
                version: r.version,
                circuits: r.circuits,
                errors: r.errors,
                pinned: r.pinned,
                modified: meta
                    .as_ref()
                    .and_then(|m| m.modified().ok())
                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                    .map(|d| d.as_secs()),
                exists: meta.is_some_and(|m| m.is_file()),
                thumbnail,
            }
        })
        .collect()
}

/// The folder of `path` as the home screen writes it, with the home folder written `~`.
fn shown_folder(home: Option<&Path>, path: &Path) -> String {
    path.parent()
        .map(|d| match home.and_then(|h| d.strip_prefix(h).ok()) {
            Some(rest) if rest.as_os_str().is_empty() => String::from("~"),
            Some(rest) => format!("~/{}", rest.display()),
            None => d.display().to_string(),
        })
        .unwrap_or_default()
}

/// A path of the recent list, or an error: the interface cannot make the shell touch any other file.
fn known(app: &AppHandle, path: &str) -> Result<PathBuf, String> {
    let path = PathBuf::from(path);
    if recent_list(app).iter().any(|r| r.path == path) {
        Ok(path)
    } else {
        Err(String::from("file_read_failed"))
    }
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
    let list: Vec<Recent> = recent_list(&app)
        .into_iter()
        .filter(|r| r.path != path)
        .collect();
    save_recent(&app, &list);
    Ok(())
}

/// A pinned project stays at the top of the list.
#[tauri::command]
fn pin_recent(app: AppHandle, path: String, pinned: bool) -> Result<(), String> {
    let path = known(&app, &path)?;
    let list: Vec<Recent> = recent_list(&app)
        .into_iter()
        .map(|r| {
            if r.path == path {
                Recent { pinned, ..r }
            } else {
                r
            }
        })
        .collect();
    save_recent(&app, &list);
    Ok(())
}

/// Renames the project's file in its folder. Refuses to overwrite another file.
#[tauri::command]
async fn rename_recent(
    app: AppHandle,
    state: State<'_, AppState>,
    path: String,
    stem: String,
) -> Result<(), String> {
    let old = known(&app, &path)?;
    let dir = old
        .parent()
        .ok_or_else(|| String::from("file_write_failed"))?;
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
    let list: Vec<Recent> = recent_list(&app)
        .into_iter()
        .map(|r| {
            if r.path == old {
                Recent {
                    path: new.clone(),
                    ..r
                }
            } else {
                r
            }
        })
        .collect();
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
async fn duplicate_recent(
    app: AppHandle,
    state: State<'_, AppState>,
    path: String,
    mode: String,
    date: String,
    stem: String,
) -> Answer {
    let source = known(&app, &path)?;
    let text = read_file(&source)?;
    let dir = source
        .parent()
        .ok_or_else(|| String::from("file_write_failed"))?
        .to_path_buf();
    let mut project = lock(&state)?;
    save_if_dirty(&app, &mut project);
    let reply = project.engine.dispatch(
        &json!({ "op": "duplicate", "file": text, "mode": mode, "date": date }).to_string(),
    );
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
        Process::new("xdg-open")
            .arg(path.parent().unwrap_or(&path))
            .spawn()
    };
    spawned
        .map(|_| ())
        .map_err(|_| String::from("file_read_failed"))
}

// ---------------------------------------------------------------- trash (docs/adr/0034-corbeille-des-projets.md)

/// What the trash keeps beside a project's file (`<id>.json`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Trashed {
    /// Where the file was.
    path: PathBuf,
    /// When it was put in the trash, in seconds since 1970.
    deleted: u64,
    /// Its line of the recent list, given back when it is restored.
    recent: Recent,
}

/// A project of the trash as the home screen shows it. The interface only ever gives back its `id`.
#[derive(Serialize)]
struct TrashView {
    id: String,
    name: String,
    folder: String,
    address: String,
    client: String,
    deleted: u64,
    thumbnail: Option<String>,
}

/// Puts a project of the recent list in the trash of Unifil; returns its identifier there, for "Annuler".
#[tauri::command]
fn trash_recent(
    app: AppHandle,
    state: State<'_, AppState>,
    path: String,
) -> Result<String, String> {
    let path = known(&app, &path)?;
    let failed = || String::from("trash_failed");
    if !path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(EXTENSION))
        || !path.is_file()
    {
        return Err(failed());
    }
    // From the home screen nothing is open; the open project is never taken from under the engine.
    if lock(&state)?.path.as_deref() == Some(path.as_path()) {
        return Err(failed());
    }
    let config = config_dir(&app).ok_or_else(failed)?;
    let recent = recent_list(&app)
        .into_iter()
        .find(|r| r.path == path)
        .ok_or_else(failed)?;
    let thumb = thumb_file(&app, &path);
    let id = trash_project(
        &config.join(TRASH),
        &config,
        &path,
        recent,
        thumb.as_deref(),
        now_secs(),
    )
    .map_err(|_| failed())?;
    let list: Vec<Recent> = recent_list(&app)
        .into_iter()
        .filter(|r| r.path != path)
        .collect();
    save_recent(&app, &list);
    Ok(id)
}

/// The projects in the trash, the most recently deleted first. Those kept longer than `TRASH_DAYS` go for good.
#[tauri::command]
fn list_trash(app: AppHandle) -> Vec<TrashView> {
    let Some(config) = config_dir(&app) else {
        return vec![];
    };
    let trash = config.join(TRASH);
    let home = app.path().home_dir().ok();
    trash_entries(&trash, now_secs())
        .into_iter()
        .map(|(id, t)| {
            let svg = trash.join(format!("{id}.svg"));
            let thumbnail = fs::metadata(&svg)
                .is_ok_and(|m| m.len() <= MAX_THUMB_BYTES)
                .then(|| fs::read_to_string(&svg).ok())
                .flatten();
            TrashView {
                name: t
                    .path
                    .file_stem()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_default(),
                folder: shown_folder(home.as_deref(), &t.path),
                address: t.recent.address,
                client: t.recent.client,
                deleted: t.deleted,
                thumbnail,
                id,
            }
        })
        .collect()
}

/// Puts a project of the trash back where it was, at the top of the recent list.
#[tauri::command]
fn restore_trash(app: AppHandle, id: String) -> Result<(), String> {
    let failed = || String::from("trash_failed");
    if !is_trash_id(&id) {
        return Err(failed());
    }
    let config = config_dir(&app).ok_or_else(failed)?;
    let trash = config.join(TRASH);
    let (target, t) =
        restore_project(&trash, &config, &id, &default_folder(&app)?).map_err(|_| failed())?;
    if let Some(thumb) = thumb_file(&app, &target) {
        let _ = move_file(&trash.join(format!("{id}.svg")), &thumb);
    }
    save_recent(
        &app,
        &push_recent(
            recent_list(&app),
            Recent {
                path: target,
                pinned: false,
                ..t.recent
            },
        ),
    );
    remove_trashed(&trash, &id);
    Ok(())
}

/// Removes for good one project of the trash (`id`), or all of them.
#[tauri::command]
fn purge_trash(app: AppHandle, id: Option<String>) -> Result<(), String> {
    let config = config_dir(&app).ok_or_else(|| String::from("trash_failed"))?;
    let trash = config.join(TRASH);
    match id {
        Some(id) if is_trash_id(&id) => remove_trashed(&trash, &id),
        Some(_) => return Err(String::from("trash_failed")),
        None => {
            for e in fs::read_dir(&trash).into_iter().flatten().flatten() {
                let name = e.file_name().to_string_lossy().into_owned();
                if name.split('.').next().is_some_and(is_trash_id) {
                    let _ = fs::remove_file(e.path());
                }
            }
        }
    }
    Ok(())
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// An identifier of the trash: digits only, so that it can never name another file.
fn is_trash_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 32 && id.bytes().all(|b| b.is_ascii_digit())
}

/// Moves a file, to another disk too (copy, then remove the original).
fn move_file(from: &Path, to: &Path) -> std::io::Result<()> {
    if fs::rename(from, to).is_ok() {
        return Ok(());
    }
    fs::copy(from, to)?;
    if let Err(e) = fs::remove_file(from) {
        let _ = fs::remove_file(to);
        return Err(e);
    }
    Ok(())
}

/// Puts the project file `path` in `trash`, with what the list knew of it, its picture and, when it is this
/// project's, the recovery copy of `config`. Returns its identifier.
fn trash_project(
    trash: &Path,
    config: &Path,
    path: &Path,
    recent: Recent,
    thumb: Option<&Path>,
    now: u64,
) -> std::io::Result<String> {
    fs::create_dir_all(trash)?;
    let mut n = now.saturating_mul(1000);
    let id = loop {
        let id = format!("{n:016}");
        if !trash.join(format!("{id}.json")).exists()
            && !trash.join(format!("{id}.unifil")).exists()
        {
            break id;
        }
        n += 1;
    };
    // The description first: a file in the trash without it could not be shown nor restored.
    let entry = Trashed {
        path: path.to_path_buf(),
        deleted: now,
        recent,
    };
    write_atomic(
        &trash.join(format!("{id}.json")),
        &serde_json::to_string_pretty(&entry).map_err(std::io::Error::other)?,
    )?;
    if let Err(e) = move_file(path, &trash.join(format!("{id}.unifil"))) {
        let _ = fs::remove_file(trash.join(format!("{id}.json")));
        return Err(e);
    }
    if let Some(t) = thumb.filter(|t| t.is_file()) {
        let _ = move_file(t, &trash.join(format!("{id}.svg")));
    }
    if recovery_of(config).as_deref() == Some(path)
        && move_file(
            &config.join(RECOVERY),
            &trash.join(format!("{id}.recovery.unifil")),
        )
        .is_ok()
    {
        clear_recovery(config);
    }
    Ok(id)
}

/// The description of the project `id` of the trash.
fn trashed(trash: &Path, id: &str) -> Option<Trashed> {
    let mut text = String::new();
    fs::File::open(trash.join(format!("{id}.json")))
        .ok()?
        .take(64 * 1024)
        .read_to_string(&mut text)
        .ok()?;
    serde_json::from_str(&text).ok()
}

/// Removes every file of the project `id` from the trash.
fn remove_trashed(trash: &Path, id: &str) {
    for ext in ["unifil", "svg", "recovery.unifil", "json"] {
        let _ = fs::remove_file(trash.join(format!("{id}.{ext}")));
    }
}

/// The projects of the trash, the most recently deleted first. One kept `TRASH_DAYS` or more, or that cannot be
/// read back, is removed for good.
fn trash_entries(trash: &Path, now: u64) -> Vec<(String, Trashed)> {
    let mut out = Vec::new();
    for e in fs::read_dir(trash).into_iter().flatten().flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        let Some(id) = name.strip_suffix(".json").filter(|id| is_trash_id(id)) else {
            continue;
        };
        match trashed(trash, id) {
            Some(t)
                if now.saturating_sub(t.deleted) < TRASH_DAYS * 86_400
                    && trash.join(format!("{id}.unifil")).is_file() =>
            {
                out.push((id.to_string(), t))
            }
            _ => remove_trashed(trash, id),
        }
    }
    out.sort_by(|a, b| b.1.deleted.cmp(&a.1.deleted).then_with(|| b.0.cmp(&a.0)));
    out
}

/// Puts the project `id` of the trash back in its folder, under its name or `name (2)` when the place is taken;
/// in `fallback` when its folder is gone. Its recovery copy comes back too, unless another one waits. Returns
/// where it went and what the trash kept of it; the entry stays until the caller removes it.
fn restore_project(
    trash: &Path,
    config: &Path,
    id: &str,
    fallback: &Path,
) -> std::io::Result<(PathBuf, Trashed)> {
    let t = trashed(trash, id).ok_or(std::io::ErrorKind::NotFound)?;
    let stem = t
        .path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let dir = t
        .path
        .parent()
        .filter(|d| d.is_dir())
        .map(Path::to_path_buf)
        .unwrap_or_else(|| fallback.to_path_buf());
    fs::create_dir_all(&dir)?;
    let target = if t.path.parent() == Some(dir.as_path()) && !t.path.exists() {
        t.path.clone()
    } else {
        free_path(&dir, &clean_stem(&stem))
    };
    move_file(&trash.join(format!("{id}.unifil")), &target)?;
    let copy = trash.join(format!("{id}.recovery.unifil"));
    if copy.is_file() && recovery_of(config).is_none() {
        if let Ok(text) = fs::read_to_string(&copy) {
            if write_recovery(config, &target, &text).is_ok() {
                let _ = fs::remove_file(&copy);
            }
        }
    }
    Ok((target, t))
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
        Process::new("rundll32")
            .arg("url.dll,FileProtocolHandler")
            .arg(url)
            .spawn()
    } else {
        Process::new("xdg-open").arg(url).spawn()
    };
    spawned.map(|_| ()).map_err(|_| String::from("open_failed"))
}

/// An address given by the core, compared exactly; the only suffix allowed is a page of the Livre 1.
fn is_source(url: &str) -> bool {
    let (base, fragment) = url
        .split_once('#')
        .map_or((url, None), |(b, f)| (b, Some(f)));
    let livre = base == REFERENCE.url;
    let known = livre || CHANGES.iter().any(|c| !c.url.is_empty() && c.url == base);
    let page = |f: &str| {
        f.strip_prefix("page=")
            .is_some_and(|n| (1..=4).contains(&n.len()) && n.bytes().all(|b| b.is_ascii_digit()))
    };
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
    let Some(new) = dialog.blocking_pick_file().and_then(|p| p.into_path().ok()) else {
        return Ok(false);
    };
    let mut list = recent_list(&app);
    let found = list.iter().find(|r| r.path == old).cloned();
    list.retain(|r| r.path != old && r.path != new);
    if let Some(entry) = found {
        list.insert(0, Recent { path: new, ..entry });
    }
    save_recent(&app, &list);
    Ok(true)
}

/// Text size of the whole interface (1.0 to 2.0): the webview's own zoom, so that every measure stays right.
#[tauri::command]
fn set_zoom(app: AppHandle, scale: f64) -> Result<(), String> {
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| String::from("generic"))?;
    window
        .set_zoom(text_zoom(scale))
        .map_err(|_| String::from("generic"))
}

/// Text size asked for in Settings, from 100 to 200 % (WCAG 1.4.4); anything else falls back inside that range.
fn text_zoom(scale: f64) -> f64 {
    if scale.is_finite() {
        scale.clamp(1.0, 2.0)
    } else {
        1.0
    }
}

#[tauri::command]
fn get_profile(app: AppHandle) -> Profile {
    profile(&app)
}

#[tauri::command]
fn set_profile(app: AppHandle, profile: Profile) -> Result<(), String> {
    let file = config_file(&app, PROFILE).ok_or_else(|| String::from("file_write_failed"))?;
    let text =
        serde_json::to_string_pretty(&profile).map_err(|_| String::from("file_write_failed"))?;
    write_atomic(&file, &text).map_err(|_| String::from("file_write_failed"))
}

fn profile(app: &AppHandle) -> Profile {
    config_file(app, PROFILE)
        .and_then(|f| fs::read_to_string(f).ok())
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

/// A new project, in a new file of the documents folder (`Projet 2026-11-11 (2).unifil`), from a template
/// (built-in: its key; personal: its id) or empty, with the person's profile in its title block.
#[tauri::command]
async fn new_project(
    app: AppHandle,
    state: State<'_, AppState>,
    date: String,
    stem: String,
    template: Option<String>,
    personal: Option<String>,
) -> Answer {
    let dir = default_folder(&app)?;
    let profile = profile(&app);
    let template_file = match personal {
        Some(id) => Some(
            read_file(&template_path(&app, &id)?)
                .map_err(|_| String::from("template_read_failed"))?,
        ),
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
    let personal: Vec<Value> = template_ids(&app)
        .into_iter()
        .take(MAX_PERSONAL)
        .filter_map(|id| {
            let path = template_path(&app, &id).ok()?;
            let size = fs::metadata(&path).ok()?.len();
            let file = if size <= MAX_TEMPLATE_BYTES as u64 && size <= budget {
                budget -= size;
                read_file(&path).unwrap_or_default()
            } else {
                String::new()
            };
            Some(json!({ "id": id, "file": file }))
        })
        .collect();
    Ok(lock(&state)?
        .engine
        .dispatch(&json!({ "op": "templates", "personal": personal }).to_string()))
}

/// Saves the open project's installation as a personal template, in a new file. Answers the core's reply:
/// a refusal (no circuit, no name) comes back with `ok: false` and nothing is written.
#[tauri::command]
async fn save_template(
    app: AppHandle,
    state: State<'_, AppState>,
    name: String,
) -> Result<String, String> {
    let reply = lock(&state)?
        .engine
        .dispatch(&json!({ "op": "save_template", "name": name }).to_string());
    if let Some(text) = reply_file(&reply) {
        let dir =
            config_file(&app, TEMPLATES).ok_or_else(|| String::from("template_write_failed"))?;
        write_atomic(
            &dir.join(format!("{}.{TEMPLATE_EXTENSION}", new_template_id(&dir))),
            &text,
        )
        .map_err(|_| String::from("template_write_failed"))?;
    }
    Ok(reply)
}

/// What a personal template holds, for the screen where one is chosen. Answers the core's reply.
#[tauri::command]
async fn view_template(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<String, String> {
    let path = template_path(&app, &id)?;
    let size = fs::metadata(&path).map_or(u64::MAX, |m| m.len());
    if size > MAX_TEMPLATE_BYTES as u64 {
        return Err(String::from("template_read_failed"));
    }
    let file = read_file(&path).map_err(|_| String::from("template_read_failed"))?;
    Ok(lock(&state)?
        .engine
        .dispatch(&json!({ "op": "view_template", "template_file": file }).to_string()))
}

/// Gives a personal template another name: the core rewrites its content, the file keeps its id.
#[tauri::command]
async fn rename_template(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    name: String,
) -> Result<String, String> {
    let path = template_path(&app, &id)?;
    let file = read_file(&path).map_err(|_| String::from("template_read_failed"))?;
    let reply = lock(&state)?
        .engine
        .dispatch(&json!({ "op": "rename_template", "file": file, "name": name }).to_string());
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
    let Some(dir) = config_file(app, TEMPLATES) else {
        return Vec::new();
    };
    let mut ids: Vec<String> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            e.file_name()
                .to_str()
                .and_then(|n| n.strip_suffix(&format!(".{TEMPLATE_EXTENSION}")))
                .map(str::to_string)
        })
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
    let path = config_file(app, TEMPLATES)
        .filter(|_| is_template_id(id))
        .map(|d| d.join(format!("{id}.{TEMPLATE_EXTENSION}")));
    path.filter(|p| p.is_file())
        .ok_or_else(|| String::from("template_read_failed"))
}

/// A new id: the time in milliseconds, so that the most recent sorts first, with a suffix if it is taken.
/// Zero-padded so that the order of the names is the order of the times.
fn new_template_id(dir: &Path) -> String {
    let ms = std::time::SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis());
    let base = format!("{ms:016}");
    (1..1000)
        .map(|n| {
            if n == 1 {
                base.clone()
            } else {
                format!("{base}-{n:03}")
            }
        })
        .find(|id| !dir.join(format!("{id}.{TEMPLATE_EXTENSION}")).exists())
        .unwrap_or(base)
}

/// The `file` of a reply that succeeded.
fn reply_file(reply: &str) -> Option<String> {
    serde_json::from_str::<Value>(reply)
        .ok()
        .filter(|r| r["ok"] == true)
        .and_then(|r| r["file"].as_str().map(str::to_string))
}

/// Opens a file chosen by the user. `None`: the user cancelled. A file the core refuses comes back
/// as a reply with `ok: false`, and the current project stays open.
#[tauri::command]
async fn open_project(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Option<Opened>, String> {
    let start_dir = match lock(&state)?.path.as_deref().and_then(Path::parent) {
        Some(dir) => Some(dir.to_path_buf()),
        None => default_folder(&app).ok().filter(|d| d.is_dir()),
    };
    let mut dialog = app.dialog().file().add_filter("Unifil", &[EXTENSION]);
    if let Some(dir) = start_dir {
        dialog = dialog.set_directory(dir);
    }
    let Some(path) = dialog.blocking_pick_file().and_then(|p| p.into_path().ok()) else {
        return Ok(None);
    };
    open_path(&app, &state, path).map(Some)
}

/// Starts a new project from a Trikker file chosen by the user (docs/adr/0030-import-trikker.md): the project in
/// progress is written first and never replaced. The new project goes to a new `.unifil` file of the default
/// folder, named after the Trikker file; what was approached is in the reply's `report`. `None`: the user cancelled.
#[tauri::command]
async fn open_trikker(
    app: AppHandle,
    state: State<'_, AppState>,
    date: String,
) -> Result<Option<Opened>, String> {
    let dir = default_folder(&app)?;
    let mut dialog = app.dialog().file().add_filter("Trikker", &["trik"]);
    if dir.is_dir() {
        dialog = dialog.set_directory(&dir);
    }
    let Some(source) = dialog.blocking_pick_file().and_then(|p| p.into_path().ok()) else {
        return Ok(None);
    };
    let text = read_file(&source)?;
    let stem = source
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut project = lock(&state)?;
    save_if_dirty(&app, &mut project);
    let reply = project
        .engine
        .dispatch(&json!({ "op": "open_trikker", "file": text, "date": date }).to_string());
    if ok(&reply) {
        let path = free_path(&dir, &clean_stem(&stem));
        mark_open(&app, &path);
        project.path = Some(path);
    }
    Ok(Some(answer(&app, &project, reply)))
}

/// Opens a project file: the one in progress is written first.
fn open_path(app: &AppHandle, state: &State<'_, AppState>, path: PathBuf) -> Answer {
    let text = read_file(&path)?;
    let mut project = lock(state)?;
    save_if_dirty(app, &mut project);
    let reply = project
        .engine
        .dispatch(&json!({ "op": "open", "file": text }).to_string());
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
        Ok(opened) => ExternalOpen {
            opened: Some(opened),
            error: None,
        },
        Err(error) => ExternalOpen {
            opened: None,
            error: Some(error),
        },
    };
    let _ = app.emit("external-open", event);
}

/// Writes the project to its file. Called by the interface shortly after each change.
#[tauri::command]
async fn save_project(app: AppHandle, state: State<'_, AppState>) -> Answer {
    let mut project = lock(&state)?;
    let path = project
        .path
        .clone()
        .ok_or_else(|| String::from("file_write_failed"))?;
    let reply = save_to(&app, &mut project, &path)?;
    remember(&app, &mut project, &path, &reply);
    Ok(answer(&app, &project, reply))
}

/// Saves a copy where the user chooses; that copy becomes the open project. `None`: cancelled.
#[tauri::command]
async fn save_project_as(
    app: AppHandle,
    state: State<'_, AppState>,
    stem: String,
) -> Result<Option<Opened>, String> {
    let current = lock(&state)?.path.clone();
    let dir = match current.as_deref().and_then(Path::parent) {
        Some(dir) => dir.to_path_buf(),
        None => default_folder(&app)?,
    };
    let name = current
        .as_deref()
        .and_then(Path::file_name)
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| format!("{}.{EXTENSION}", clean_stem(&stem)));
    let chosen = app
        .dialog()
        .file()
        .add_filter("Unifil", &[EXTENSION])
        .set_directory(dir)
        .set_file_name(name)
        .blocking_save_file();
    let Some(path) = chosen.and_then(|p| p.into_path().ok()) else {
        return Ok(None);
    };
    let path = with_extension(path, EXTENSION);
    let mut project = lock(&state)?;
    let reply = save_to(&app, &mut project, &path)?;
    project.path = Some(path.clone());
    remember(&app, &mut project, &path, &reply);
    mark_open(&app, &path);
    Ok(Some(answer(&app, &project, reply)))
}

/// Writes the dossier, or the labels of its boards alone, as a PDF where the user chooses (by default next to the
/// project). Answers the name of the file written, or `None` if the user cancelled.
#[tauri::command]
async fn export_pdf(
    app: AppHandle,
    state: State<'_, AppState>,
    stem: String,
    labels: bool,
) -> Result<Option<String>, String> {
    let request = if labels {
        r#"{"op":"pdf_labels"}"#
    } else {
        r#"{"op":"pdf"}"#
    };
    let (pdf, dir) = {
        let mut project = lock(&state)?;
        let reply: Value = serde_json::from_str(&project.engine.dispatch(request))
            .map_err(|_| String::from("pdf_write_failed"))?;
        let pdf = reply["file"]
            .as_str()
            .ok_or_else(|| String::from("pdf_write_failed"))?
            .to_string();
        (
            pdf,
            project
                .path
                .as_deref()
                .and_then(Path::parent)
                .map(Path::to_path_buf),
        )
    };
    let dir = match dir {
        Some(dir) => dir,
        None => default_folder(&app)?,
    };
    let chosen = app
        .dialog()
        .file()
        .add_filter("PDF", &["pdf"])
        .set_directory(dir)
        .set_file_name(format!("{}.pdf", clean_stem(&stem)))
        .blocking_save_file();
    let Some(path) = chosen.and_then(|p| p.into_path().ok()) else {
        return Ok(None);
    };
    let path = with_extension(path, "pdf");
    write_atomic(&path, &pdf).map_err(|_| String::from("pdf_write_failed"))?;
    Ok(path.file_name().map(|n| n.to_string_lossy().into_owned()))
}

/// Writes an image of the 3D view where the user chooses (by default next to the project). The interface draws it, the
/// core only lets a PNG of a sane size through. Answers the name of the file, or `None` if the user cancelled.
#[tauri::command]
async fn save_image(
    app: AppHandle,
    state: State<'_, AppState>,
    stem: String,
    png: String,
) -> Result<Option<String>, String> {
    let failed = || String::from("image_write_failed");
    let image = core_model::picture::png(&png).ok_or_else(failed)?;
    let dir = lock(&state)?
        .path
        .as_deref()
        .and_then(Path::parent)
        .map(Path::to_path_buf);
    let dir = match dir {
        Some(dir) => dir,
        None => default_folder(&app)?,
    };
    let chosen = app
        .dialog()
        .file()
        .add_filter("PNG", &["png"])
        .set_directory(dir)
        .set_file_name(format!("{}.png", clean_stem(&stem)))
        .blocking_save_file();
    let Some(path) = chosen.and_then(|p| p.into_path().ok()) else {
        return Ok(None);
    };
    let path = with_extension(path, "png");
    write_atomic(&path, &image).map_err(|_| failed())?;
    Ok(path.file_name().map(|n| n.to_string_lossy().into_owned()))
}

/// Writes the installation as a Trikker file where the user chooses (by default next to the project), one way only
/// (docs/adr/0029-export-trikker.md). `date` and `lang` come from the interface. Answers the name of the file written
/// and what the file says differently, or `None` if the user cancelled.
#[tauri::command]
async fn export_trikker(
    app: AppHandle,
    state: State<'_, AppState>,
    stem: String,
    date: String,
    lang: String,
) -> Result<Option<Value>, String> {
    let (text, report, dir) = {
        let mut project = lock(&state)?;
        let request =
            serde_json::json!({ "op": "trikker", "date": date, "lang": lang }).to_string();
        let reply: Value = serde_json::from_str(&project.engine.dispatch(&request))
            .map_err(|_| String::from("file_write_failed"))?;
        let text = reply["file"]
            .as_str()
            .ok_or_else(|| String::from("file_write_failed"))?
            .to_string();
        (
            text,
            reply["report"].clone(),
            project
                .path
                .as_deref()
                .and_then(Path::parent)
                .map(Path::to_path_buf),
        )
    };
    let dir = match dir {
        Some(dir) => dir,
        None => default_folder(&app)?,
    };
    let chosen = app
        .dialog()
        .file()
        .add_filter("Trikker", &["trik"])
        .set_directory(dir)
        .set_file_name(format!("{}.trik", clean_stem(&stem)))
        .blocking_save_file();
    let Some(path) = chosen.and_then(|p| p.into_path().ok()) else {
        return Ok(None);
    };
    let path = with_extension(path, "trik");
    write_atomic(&path, &text).map_err(|_| String::from("file_write_failed"))?;
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned());
    Ok(Some(serde_json::json!({ "name": name, "report": report })))
}

/// Asks the core for the file content, writes it, then tells the core it is saved.
/// If the file cannot be written, unsaved work goes to the recovery copy; once written, a copy this run made
/// for the same project is no longer needed (docs/adr/0021-copie-de-secours.md).
fn save_to(app: &AppHandle, project: &mut Project, path: &Path) -> Result<String, String> {
    let reply: Value = serde_json::from_str(&project.engine.dispatch(r#"{"op":"save"}"#))
        .map_err(|_| String::from("file_write_failed"))?;
    let text = reply["file"]
        .as_str()
        .ok_or_else(|| String::from("file_write_failed"))?;
    let state = app.state::<AppState>();
    let dir = config_dir(app);
    if write_atomic(path, text).is_err() {
        // Only work that is in no file yet: a copy of a document already saved would announce a loss that is not one.
        let dirty = serde_json::from_str::<Value>(&project.engine.dispatch(r#"{"op":"get"}"#))
            .is_ok_and(|r| r["view"]["dirty"] == true);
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
        if *mine
            && recovery_of(&dir)
                .is_none_or(|p| p == path || project.path.as_deref() == Some(p.as_path()))
        {
            clear_recovery(&dir);
            *mine = false;
        }
    }
    Ok(project.engine.dispatch(r#"{"op":"saved"}"#))
}

/// Writes what the interface had not saved yet (it saves after a short delay), before switching or closing.
fn save_if_dirty(app: &AppHandle, project: &mut Project) {
    let Some(path) = project.path.clone() else {
        return;
    };
    let dirty = serde_json::from_str::<Value>(&project.engine.dispatch(r#"{"op":"get"}"#))
        .is_ok_and(|r| r["view"]["dirty"] == true);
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
    Opened {
        reply,
        name: project
            .path
            .as_deref()
            .and_then(Path::file_stem)
            .map(|s| s.to_string_lossy().into_owned()),
    }
}

fn ok(reply: &str) -> bool {
    serde_json::from_str::<Value>(reply).is_ok_and(|r| r["ok"] == true)
}

/// Reads a file the user pointed at: size checked before reading, text only.
fn read_file(path: &Path) -> Result<String, String> {
    let size = fs::metadata(path)
        .map_err(|_| String::from("file_read_failed"))?
        .len();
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
fn write_atomic(path: &Path, content: impl AsRef<[u8]>) -> std::io::Result<()> {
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
        file.write_all(content.as_ref())?;
        file.sync_all()?;
        fs::rename(&temp, path)
    })();
    if written.is_err() {
        let _ = fs::remove_file(&temp);
    }
    written
}

fn default_folder(app: &AppHandle) -> Result<PathBuf, String> {
    app.path()
        .document_dir()
        .map(|d| d.join(FOLDER))
        .map_err(|_| String::from("file_write_failed"))
}

/// A file name built from user text: no path separators nor characters Windows refuses.
fn clean_stem(stem: &str) -> String {
    let cleaned: String = stem
        .chars()
        .filter(|c| !c.is_control() && !r#"/\:*?"<>|"#.contains(*c))
        .take(80)
        .collect();
    let cleaned = cleaned.trim().trim_end_matches('.').trim();
    if cleaned.is_empty() {
        String::from("Unifil")
    } else {
        cleaned.to_string()
    }
}

/// `stem.unifil`, or `stem (2).unifil`… if the name is taken: a new project never overwrites a file.
fn free_path(dir: &Path, stem: &str) -> PathBuf {
    (1..1000)
        .map(|n| {
            if n == 1 {
                format!("{stem}.{EXTENSION}")
            } else {
                format!("{stem} ({n}).{EXTENSION}")
            }
        })
        .map(|name| dir.join(name))
        .find(|p| !p.exists())
        .unwrap_or_else(|| dir.join(format!("{stem} (1000).{EXTENSION}")))
}

/// Adds the extension when the user typed another one or none (`maison.v2` → `maison.v2.unifil`).
fn with_extension(path: PathBuf, extension: &str) -> PathBuf {
    if path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(extension))
    {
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
    write_atomic(&dir.join(RECOVERY_PATH), project.display().to_string())
}

/// The project file a recovery copy of `dir` belongs to, if there is one. Only an absolute `.unifil` path
/// counts: the name is read from a file, and the work is written back there.
fn recovery_of(dir: &Path) -> Option<PathBuf> {
    if !dir.join(RECOVERY).is_file() {
        return None;
    }
    let mut text = String::new();
    fs::File::open(dir.join(RECOVERY_PATH))
        .ok()?
        .take(4096)
        .read_to_string(&mut text)
        .ok()?;
    let path = PathBuf::from(text);
    (path.is_absolute()
        && path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case(EXTENSION)))
    .then_some(path)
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
        let _ = write_atomic(&f, path.display().to_string());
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
    config_file(app, RECENT)
        .and_then(|f| fs::read_to_string(f).ok())
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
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
    let view = serde_json::from_str::<Value>(reply)
        .map(|r| r["view"].clone())
        .unwrap_or(Value::Null);
    let meta = &view["document"]["meta"];
    let text = |key: &str| meta[key].as_str().unwrap_or("").to_string();
    let errors = view["findings"]
        .as_array()
        .map_or(0, |f| f.iter().filter(|x| x["severity"] == "error").count())
        as u32;
    let circuits = view["document"]["circuits"]
        .as_array()
        .map_or(0, |c| c.len()) as u32;
    let entry = Recent {
        path: path.to_path_buf(),
        address: view["address"].as_str().unwrap_or("").to_string(),
        client: text("client"),
        number: text("number"),
        version: text("version"),
        circuits,
        errors,
        pinned: false,
    };
    save_recent(app, &push_recent(recent_list(app), entry));
    let picture = serde_json::from_str::<Value>(&project.engine.dispatch(r#"{"op":"thumbnail"}"#))
        .ok()
        .and_then(|r| r["file"].as_str().map(str::to_string));
    if let (Some(svg), Some(file)) = (picture, thumb_file(app, path)) {
        if fs::read_to_string(&file).ok().as_deref() != Some(svg.as_str()) {
            let _ = write_atomic(&file, &svg);
        }
    }
}

/// A `.unifil` path among command-line arguments (double-click on Windows and Linux).
fn project_argument() -> Option<PathBuf> {
    std::env::args_os().skip(1).map(PathBuf::from).find(|p| {
        p.extension()
            .is_some_and(|e| e.eq_ignore_ascii_case(EXTENSION))
    })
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
    let engine = Engine::new();
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(
            tauri::plugin::Builder::<tauri::Wry>::new("stay-in-app")
                .on_navigation(|_webview, url| stays_in_app(url))
                .build(),
        )
        .manage(AppState {
            project: Mutex::new(Project { engine, path: None }),
            pending: Mutex::new(project_argument()),
            ready: Mutex::new(false),
            recovery_mine: Mutex::new(false),
        })
        .invoke_handler(tauri::generate_handler![
            dispatch,
            startup,
            home,
            recent_projects,
            open_recent,
            forget_recent,
            pin_recent,
            rename_recent,
            duplicate_recent,
            reveal_recent,
            locate_recent,
            trash_recent,
            list_trash,
            restore_trash,
            purge_trash,
            open_source,
            set_zoom,
            get_profile,
            set_profile,
            new_project,
            open_project,
            open_trikker,
            save_project,
            save_project_as,
            export_pdf,
            save_image,
            export_trikker,
            list_templates,
            save_template,
            view_template,
            rename_template,
            delete_template,
            open_author_site,
            resume_recovery,
            discard_recovery
        ])
        .on_window_event(|window, event| match event {
            WindowEvent::CloseRequested { .. } => {
                let app = window.app_handle();
                if let Ok(mut project) = app.state::<AppState>().project.lock() {
                    save_if_dirty(app, &mut project);
                }
            }
            // A project dropped on the window: the first `.unifil` file is opened.
            WindowEvent::DragDrop(DragDropEvent::Drop { paths, .. }) => {
                if let Some(path) = paths.iter().find(|p| {
                    p.extension()
                        .is_some_and(|e| e.eq_ignore_ascii_case(EXTENSION))
                }) {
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
            if let Some(path) = urls.iter().filter_map(|u| u.to_file_path().ok()).find(|p| {
                p.extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case(EXTENSION))
            }) {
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
    fn text_grows_up_to_twice_its_size() {
        assert_eq!(text_zoom(2.0), 2.0);
        assert_eq!(text_zoom(1.75), 1.75);
        assert_eq!(text_zoom(3.0), 2.0);
        assert_eq!(text_zoom(0.5), 1.0);
        assert_eq!(text_zoom(f64::NAN), 1.0);
    }

    #[test]
    fn the_window_never_leaves_the_application() {
        let url = |s: &str| tauri::Url::parse(s).unwrap();
        assert!(
            stays_in_app(&url("tauri://localhost/"))
                && stays_in_app(&url("tauri://localhost/index.html"))
        );
        assert!(
            stays_in_app(&url("http://tauri.localhost/"))
                && stays_in_app(&url("https://tauri.localhost/"))
        );
        assert!(stays_in_app(&url("about:blank")));
        // The Vite server, in a development build only (tests are one).
        assert_eq!(
            stays_in_app(&url("http://localhost:5173/")),
            cfg!(debug_assertions)
        );
        for outside in [
            "https://example.com/",
            "http://localhost:8080/",
            "http://localhost/",
            "https://tauri.localhost.example.com/",
            "tauri://example.com/",
            "file:///etc/passwd",
            "data:text/html,x",
            "javascript:alert(1)",
        ] {
            assert!(!stays_in_app(&url(outside)), "{outside}");
        }
    }

    #[test]
    fn only_a_source_given_by_the_core_opens() {
        let livre = REFERENCE.url;
        let decree = CHANGES
            .iter()
            .find(|c| !c.url.is_empty() && c.url != livre)
            .map(|c| c.url)
            .unwrap();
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
        Recent {
            path: PathBuf::from(p),
            address: String::new(),
            client: String::new(),
            number: String::new(),
            version: String::new(),
            circuits: 0,
            errors: 0,
            pinned: false,
        }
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
        let list = push_recent(
            vec![
                Recent {
                    pinned: true,
                    ..r("/a")
                },
                r("/b"),
            ],
            Recent {
                errors: 2,
                ..r("/a")
            },
        );
        assert!(list[0].pinned && list[0].errors == 2);
    }

    #[test]
    fn the_extension_is_added_when_missing() {
        assert_eq!(
            with_extension(PathBuf::from("/a/maison"), EXTENSION),
            PathBuf::from("/a/maison.unifil")
        );
        assert_eq!(
            with_extension(PathBuf::from("/a/maison.v2"), EXTENSION),
            PathBuf::from("/a/maison.v2.unifil")
        );
        assert_eq!(
            with_extension(PathBuf::from("/a/maison.UNIFIL"), EXTENSION),
            PathBuf::from("/a/maison.UNIFIL")
        );
        assert_eq!(
            with_extension(PathBuf::from("/a/dossier"), "pdf"),
            PathBuf::from("/a/dossier.pdf")
        );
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
        let elsewhere = if cfg!(windows) {
            "C:\\Windows\\win.ini"
        } else {
            "/etc/passwd"
        };
        for name in ["Maison.unifil", elsewhere, ""] {
            write_atomic(&dir.join(RECOVERY_PATH), name).unwrap();
            assert_eq!(recovery_of(&dir), None, "{name}");
        }
        // A name without its copy.
        fs::remove_file(dir.join(RECOVERY)).unwrap();
        write_atomic(
            &dir.join(RECOVERY_PATH),
            dir.join("Maison.unifil").display().to_string(),
        )
        .unwrap();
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

    fn recent(path: &Path) -> Recent {
        Recent {
            path: path.to_path_buf(),
            address: String::from("Rue Haute 1, Namur"),
            client: String::from("Dupont"),
            number: String::new(),
            version: String::new(),
            circuits: 3,
            errors: 0,
            pinned: true,
        }
    }

    #[test]
    fn a_project_goes_to_the_trash_and_comes_back_where_it_was() {
        let root = std::env::temp_dir().join(format!("unifil-trash-{}", std::process::id()));
        let (config, folder) = (root.join("config"), root.join("Projets"));
        let trash = config.join(TRASH);
        let file = folder.join("Maison.unifil");
        write_atomic(&file, "{\"maison\":1}").unwrap();
        let thumb = config.join("thumbs").join("x.svg");
        write_atomic(&thumb, "<svg/>").unwrap();
        // Its recovery copy goes with it.
        write_recovery(&config, &file, "work").unwrap();
        let id = trash_project(&trash, &config, &file, recent(&file), Some(&thumb), 1_000).unwrap();
        assert!(is_trash_id(&id));
        assert!(!file.exists() && !thumb.exists());
        assert_eq!(recovery_of(&config), None);
        let entries = trash_entries(&trash, 1_000 + 86_400);
        assert_eq!(entries.len(), 1);
        assert_eq!(
            (
                entries[0].1.path.clone(),
                entries[0].1.recent.client.as_str()
            ),
            (file.clone(), "Dupont")
        );
        let (back, t) = restore_project(&trash, &config, &id, &root.join("Défaut")).unwrap();
        assert_eq!(back, file);
        assert_eq!(fs::read_to_string(&file).unwrap(), "{\"maison\":1}");
        assert_eq!(t.recent.address, "Rue Haute 1, Namur");
        assert_eq!(recovery_of(&config), Some(file.clone()));
        assert_eq!(fs::read_to_string(config.join(RECOVERY)).unwrap(), "work");
        remove_trashed(&trash, &id);
        assert!(trash_entries(&trash, 1_000).is_empty());

        // The name taken meanwhile: "Maison (2)". The folder gone: the default folder.
        clear_recovery(&config);
        let id = trash_project(&trash, &config, &file, recent(&file), None, 2_000).unwrap();
        write_atomic(&file, "other").unwrap();
        let (back, _) = restore_project(&trash, &config, &id, &root.join("Défaut")).unwrap();
        assert_eq!(back, folder.join("Maison (2).unifil"));
        assert_eq!(fs::read_to_string(&file).unwrap(), "other");
        remove_trashed(&trash, &id);
        let id = trash_project(&trash, &config, &back, recent(&back), None, 3_000).unwrap();
        fs::remove_dir_all(&folder).unwrap();
        let (back, _) = restore_project(&trash, &config, &id, &root.join("Défaut")).unwrap();
        assert_eq!(back, root.join("Défaut").join("Maison (2).unifil"));
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn the_trash_forgets_after_thirty_days_and_takes_only_its_identifiers() {
        let root = std::env::temp_dir().join(format!("unifil-trash-old-{}", std::process::id()));
        let trash = root.join(TRASH);
        let file = root.join("Vieux.unifil");
        write_atomic(&file, "{}").unwrap();
        let id = trash_project(&trash, &root, &file, recent(&file), None, 0).unwrap();
        // Two projects in the same second get two identifiers.
        write_atomic(&file, "{}").unwrap();
        let other = trash_project(&trash, &root, &file, recent(&file), None, 0).unwrap();
        assert_ne!(id, other);
        assert_eq!(trash_entries(&trash, TRASH_DAYS * 86_400 - 1).len(), 2);
        assert!(trash_entries(&trash, TRASH_DAYS * 86_400).is_empty());
        assert!(
            !trash.join(format!("{id}.unifil")).exists()
                && !trash.join(format!("{other}.json")).exists()
        );
        for bad in [
            "",
            "../recent",
            "12a",
            "1.json",
            "123456789012345678901234567890123",
        ] {
            assert!(!is_trash_id(bad), "{bad}");
        }
        fs::remove_dir_all(&root).unwrap();
    }
}
