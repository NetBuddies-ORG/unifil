// Desktop shell: forwards `dispatch` to the shared core and does what the core cannot do itself,
// reading and writing `.unifil` files and saving the PDF the core writes. No business rule here
// (docs/adr/0003-fichier-unifil.md, docs/adr/0004-pdf-vectoriel.md).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::ffi::OsString;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use core_model::file::MAX_FILE_BYTES;
use core_model::{Engine, Entitlements};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tauri::{AppHandle, Manager, State, WindowEvent};
use tauri_plugin_dialog::DialogExt;

const EXTENSION: &str = "unifil";
/// Folder created in the user's documents for projects not yet saved elsewhere.
const FOLDER: &str = "Unifil";
const SESSION: &str = "session.json";

/// The open project: every project is a file, written again after each change (no "save?" question).
/// `path` is reserved as soon as the project starts; the file appears with the first change.
struct Project {
    engine: Engine,
    path: Option<PathBuf>,
}

struct AppState(Mutex<Project>);

/// What the file commands answer: the core reply, and the name of the project's file.
#[derive(Serialize)]
struct Opened {
    reply: String,
    name: Option<String>,
}

/// Remembered between launches: the project to reopen.
#[derive(Serialize, Deserialize)]
struct Session {
    path: PathBuf,
}

type Answer = Result<Opened, String>;

fn lock<'a>(state: &'a State<'_, AppState>) -> Result<std::sync::MutexGuard<'a, Project>, String> {
    state.0.lock().map_err(|_| String::from("engine_poisoned"))
}

#[tauri::command]
fn dispatch(state: State<'_, AppState>, request: String) -> Result<String, String> {
    Ok(lock(&state)?.engine.dispatch(&request))
}

/// At launch: the last project if it still opens, otherwise a new one.
#[tauri::command]
async fn start(app: AppHandle, state: State<'_, AppState>, date: String, stem: String) -> Answer {
    if let Some(path) = last_project(&app) {
        if let Ok(text) = read_file(&path) {
            let mut project = lock(&state)?;
            let reply = project.engine.dispatch(&json!({ "op": "open", "file": text }).to_string());
            if ok(&reply) {
                project.path = Some(path);
                return Ok(answer(&app, &project, reply));
            }
        }
    }
    new_project(app, state, date, stem).await
}

/// A new project, in a new file of the documents folder (`Projet 2026-11-11 (2).unifil`).
#[tauri::command]
async fn new_project(app: AppHandle, state: State<'_, AppState>, date: String, stem: String) -> Answer {
    let dir = default_folder(&app)?;
    let mut project = lock(&state)?;
    let reply = project.engine.dispatch(&json!({ "op": "new", "date": date }).to_string());
    project.path = Some(free_path(&dir, &clean_stem(&stem)));
    Ok(answer(&app, &project, reply))
}

/// Opens a file chosen by the user. `None`: the user cancelled. A file the core refuses comes back
/// as a reply with `ok: false`, and the current project stays open.
#[tauri::command]
async fn open_project(app: AppHandle, state: State<'_, AppState>) -> Result<Option<Opened>, String> {
    let start_dir = lock(&state)?.path.as_deref().and_then(Path::parent).map(Path::to_path_buf);
    let mut dialog = app.dialog().file().add_filter("Unifil", &[EXTENSION]);
    if let Some(dir) = start_dir {
        dialog = dialog.set_directory(dir);
    }
    let Some(path) = dialog.blocking_pick_file().and_then(|p| p.into_path().ok()) else { return Ok(None) };
    let text = read_file(&path)?;
    let mut project = lock(&state)?;
    let reply = project.engine.dispatch(&json!({ "op": "open", "file": text }).to_string());
    if ok(&reply) {
        project.path = Some(path.clone());
        remember(&app, &path);
    }
    Ok(Some(answer(&app, &project, reply)))
}

/// Writes the project to its file. Called by the interface shortly after each change.
#[tauri::command]
async fn save_project(app: AppHandle, state: State<'_, AppState>) -> Answer {
    let mut project = lock(&state)?;
    let path = project.path.clone().ok_or_else(|| String::from("file_write_failed"))?;
    let reply = save_to(&mut project, &path)?;
    remember(&app, &path);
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
    let reply = save_to(&mut project, &path)?;
    project.path = Some(path.clone());
    remember(&app, &path);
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
fn save_to(project: &mut Project, path: &Path) -> Result<String, String> {
    let reply: Value = serde_json::from_str(&project.engine.dispatch(r#"{"op":"save"}"#)).map_err(|_| String::from("file_write_failed"))?;
    let text = reply["file"].as_str().ok_or_else(|| String::from("file_write_failed"))?;
    write_atomic(path, text).map_err(|_| String::from("file_write_failed"))?;
    Ok(project.engine.dispatch(r#"{"op":"saved"}"#))
}

fn answer(app: &AppHandle, project: &Project, reply: String) -> Opened {
    let name = project.path.as_deref().and_then(Path::file_stem).map(|s| s.to_string_lossy().into_owned());
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.set_title(&match &name {
            Some(name) => format!("{name} — Unifil"),
            None => String::from("Unifil"),
        });
    }
    Opened { reply, name }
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
    let bytes = fs::read(path).map_err(|_| String::from("file_read_failed"))?;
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

fn session_file(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_config_dir().ok().map(|d| d.join(SESSION))
}

fn last_project(app: &AppHandle) -> Option<PathBuf> {
    let text = fs::read_to_string(session_file(app)?).ok()?;
    serde_json::from_str::<Session>(&text).ok().map(|s| s.path)
}

/// Best effort: if the session cannot be written, the next launch simply starts a new project.
fn remember(app: &AppHandle, path: &Path) {
    if let (Some(file), Ok(text)) = (session_file(app), serde_json::to_string(&Session { path: path.to_path_buf() })) {
        let _ = write_atomic(&file, &text);
    }
}

/// Closing the window writes what the interface had not saved yet (it saves after a short delay).
fn save_before_closing(app: &AppHandle) {
    let state = app.state::<AppState>();
    let Ok(mut project) = state.0.lock() else { return };
    let Some(path) = project.path.clone() else { return };
    let dirty = serde_json::from_str::<Value>(&project.engine.dispatch(r#"{"op":"get"}"#)).is_ok_and(|r| r["view"]["dirty"] == true);
    if dirty && save_to(&mut project, &path).is_ok() {
        remember(app, &path);
    }
}

fn main() {
    // The desktop app is the professional offer: no circuit limit, no watermark.
    let engine = Engine::new(Entitlements { max_circuits: None, watermark: false });
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState(Mutex::new(Project { engine, path: None })))
        .invoke_handler(tauri::generate_handler![dispatch, start, new_project, open_project, save_project, save_project_as, export_pdf])
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { .. } = event {
                save_before_closing(window.app_handle());
            }
        })
        .run(tauri::generate_context!())
        .expect("failed to start Unifil");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_name_never_escapes_its_folder() {
        assert_eq!(clean_stem("../../etc/passwd"), "....etcpasswd");
        assert_eq!(clean_stem("Rue: 12 / B?"), "Rue 12  B");
        assert_eq!(clean_stem("  ...  "), "Unifil");
        assert_eq!(clean_stem("Maison."), "Maison");
    }

    #[test]
    fn the_extension_is_added_when_missing() {
        assert_eq!(with_extension(PathBuf::from("/a/maison"), EXTENSION), PathBuf::from("/a/maison.unifil"));
        assert_eq!(with_extension(PathBuf::from("/a/maison.v2"), EXTENSION), PathBuf::from("/a/maison.v2.unifil"));
        assert_eq!(with_extension(PathBuf::from("/a/maison.UNIFIL"), EXTENSION), PathBuf::from("/a/maison.UNIFIL"));
        assert_eq!(with_extension(PathBuf::from("/a/dossier"), "pdf"), PathBuf::from("/a/dossier.pdf"));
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
