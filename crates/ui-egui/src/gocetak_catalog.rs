//! The page's `window.gocetakCatalogState`: the Canva catalog bootstrap, read by the gocetak panel.
//! The page starts the fetch before the editor; this module only observes it and can ask for a retry.

/// What the page has for the catalog.
///
/// `Pending` and `Ready` are constructed only by the browser bootstrap; native builds expose only
/// `Failed`, so the test build sees those variants as dead code.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
#[derive(Clone, Debug)]
pub enum CatalogState {
    /// The page is still fetching.
    Pending,
    /// The catalog JSON.
    Ready(String),
    /// The fetch failed.
    Failed(String),
}

#[cfg(target_arch = "wasm32")]
pub fn state() -> CatalogState {
    use wasm_bindgen::JsValue;
    let Some(window) = web_sys::window() else { return CatalogState::Failed("no browser window".into()) };
    let Ok(root) = js_sys::Reflect::get(&window, &JsValue::from_str("gocetakCatalogState")) else {
        return CatalogState::Pending;
    };
    if root.is_undefined() || root.is_null() {
        return CatalogState::Pending;
    }
    let field = |name: &str| js_sys::Reflect::get(&root, &JsValue::from_str(name)).ok();
    let status = field("status").and_then(|v| v.as_string()).unwrap_or_default();
    match status.as_str() {
        "ready" => match field("data").and_then(|v| js_sys::JSON::stringify(&v).ok()).and_then(|v| v.as_string()) {
            Some(json) => CatalogState::Ready(json),
            None => CatalogState::Failed("Katalog tidak bisa dibaca".into()),
        },
        "error" => CatalogState::Failed(field("error").and_then(|v| v.as_string()).unwrap_or_else(|| "Gagal memuat katalog".into())),
        _ => CatalogState::Pending,
    }
}

#[cfg(target_arch = "wasm32")]
pub fn reload() {
    use wasm_bindgen::{JsCast, JsValue};
    let Some(window) = web_sys::window() else { return };
    let Ok(f) = js_sys::Reflect::get(&window, &JsValue::from_str("gocetakCatalogReload")) else { return };
    if let Ok(f) = f.dyn_into::<js_sys::Function>() {
        let _ = f.call0(&JsValue::NULL);
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn state() -> CatalogState {
    CatalogState::Failed("Katalog gocetak tersedia di web".into())
}

#[cfg(not(target_arch = "wasm32"))]
pub fn reload() {}
