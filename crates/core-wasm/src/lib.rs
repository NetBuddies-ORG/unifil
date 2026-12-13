//! Web shell: the same engine as the desktop app, compiled to WebAssembly.
//! It adds nothing to the core; it only forwards `dispatch`.

use core_model::Engine;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct WasmEngine {
    inner: Engine,
}

#[wasm_bindgen]
impl WasmEngine {
    #[wasm_bindgen(constructor)]
    pub fn new() -> WasmEngine {
        WasmEngine {
            inner: Engine::new(),
        }
    }

    pub fn dispatch(&mut self, request_json: &str) -> String {
        self.inner.dispatch(request_json)
    }
}

impl Default for WasmEngine {
    fn default() -> Self {
        Self::new()
    }
}
