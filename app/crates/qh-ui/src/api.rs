//! Thin bridge to the Tauri backend. These are the only calls that cross from
//! the webview into Rust; everything else stays in this crate.

use serde::{de::DeserializeOwned, Serialize};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"], catch)]
    async fn invoke(cmd: &str, args: JsValue) -> Result<JsValue, JsValue>;

    /// The dialog plugin's file picker. Resolves to a path string or null
    /// when the user cancels.
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "dialog"], catch)]
    pub async fn open(options: JsValue) -> Result<JsValue, JsValue>;
}

/// Shows the open dialog restricted to images; `None` when cancelled.
pub async fn pick_image_path() -> Result<Option<String>, String> {
    let opts = serde_wasm_bindgen::to_value(&serde_json::json!({
        "multiple": false,
        "filters": [{ "name": "Images", "extensions": ["png", "jpg", "jpeg", "webp", "gif"] }],
    }))
    .map_err(|e| e.to_string())?;
    let out = open(opts).await.map_err(|e| format!("{e:?}"))?;
    serde_wasm_bindgen::from_value::<Option<String>>(out).map_err(|e| e.to_string())
}

/// Calls a backend command. Errors come back as strings because that is what
/// the UI shows the user anyway.
pub async fn call<A: Serialize, T: DeserializeOwned>(cmd: &str, args: &A) -> Result<T, String> {
    let args = serde_wasm_bindgen::to_value(args).map_err(|e| e.to_string())?;
    let out = invoke(cmd, args)
        .await
        .map_err(|e| serde_wasm_bindgen::from_value::<String>(e.clone())
            .unwrap_or_else(|_| format!("{e:?}")))?;
    serde_wasm_bindgen::from_value(out).map_err(|e| e.to_string())
}

/// Opens one of the fixed project pages in the default browser.
pub async fn open_link(url: &str) -> Result<(), String> {
    call("open_link", &serde_json::json!({ "url": url })).await
}

/// Like `Set::set`/`Update::update`, but no-ops once the signal's owner is
/// gone. Async continuations outlive panels; touching a disposed signal
/// panics and poisons the whole reactive runtime (the random "hang").
pub trait SafeSet: leptos::prelude::Set {
    fn sset(&self, value: Self::Value) {
        let _ = self.try_set(value);
    }
}
impl<T: leptos::prelude::Set> SafeSet for T {}

pub trait SafeUpdate: leptos::prelude::Update {
    fn supdate<U>(&self, fun: impl FnOnce(&mut Self::Value) -> U) {
        let _ = self.try_update(fun);
    }
}
impl<T: leptos::prelude::Update> SafeUpdate for T {}
