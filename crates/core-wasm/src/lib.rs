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
    /// `entitlements_json` describes the offer (`docs/adr/0008-licence.md`). Invalid JSON falls back to the free offer.
    #[wasm_bindgen(constructor)]
    pub fn new(entitlements_json: &str) -> WasmEngine {
        let entitlements = serde_json::from_str::<Entitlements>(entitlements_json)
            .unwrap_or(Entitlements { watermark: true, holder: None });
        WasmEngine { inner: Engine::new(entitlements) }
    }

    pub fn dispatch(&mut self, request_json: &str) -> String {
        self.inner.dispatch(request_json)
    }
}
