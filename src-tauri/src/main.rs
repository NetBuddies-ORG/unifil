// Desktop shell: one command, `dispatch`, forwarded to the shared core.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::Mutex;

use core_model::{Engine, Entitlements};
use tauri::State;

struct AppState(Mutex<Engine>);

#[tauri::command]
fn dispatch(state: State<'_, AppState>, request: String) -> Result<String, String> {
    let mut engine = state.0.lock().map_err(|_| String::from("engine_poisoned"))?;
    Ok(engine.dispatch(&request))
}

fn main() {
    // The desktop app is the professional offer: no circuit limit, no watermark.
    let engine = Engine::new(Entitlements { max_circuits: None, watermark: false });
    tauri::Builder::default()
        .manage(AppState(Mutex::new(engine)))
        .invoke_handler(tauri::generate_handler![dispatch])
        .run(tauri::generate_context!())
        .expect("failed to start Unifil");
}
