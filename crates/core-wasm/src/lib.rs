//! Web shell: the same engine as the desktop app, compiled to WebAssembly.
//! It adds nothing to the core; it only forwards `dispatch`.

use core_model::{Engine, Entitlements};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct WasmEngine {
    inner: Engine,
}

#[wasm_bindgen]
impl WasmEngine {
    /// `entitlements_json` describes the offer (free, student...). Invalid JSON falls back to the most restrictive default.
    #[wasm_bindgen(constructor)]
    pub fn new(entitlements_json: &str) -> WasmEngine {
        let entitlements = serde_json::from_str::<Entitlements>(entitlements_json)
            .unwrap_or(Entitlements { max_circuits: Some(5), watermark: true });
        WasmEngine { inner: Engine::new(entitlements) }
    }

    pub fn dispatch(&mut self, request_json: &str) -> String {
        self.inner.dispatch(request_json)
    }
}
