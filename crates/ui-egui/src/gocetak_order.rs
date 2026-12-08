//! The page's `window.gocetakOrder(pdfBase64, meta)` helper: POST the exported PDF to gocetak and
//! follow the checkout URL. Web only; the desktop build has no checkout bridge.

#[cfg(target_arch = "wasm32")]
pub fn order(pdf_base64: &str, meta: serde_json::Value) -> Result<(), String> {
    use wasm_bindgen::{JsCast, JsValue};

    let window = web_sys::window().ok_or("no browser window")?;
    let helper = js_sys::Reflect::get(&window, &JsValue::from_str("gocetakOrder"))
        .map_err(|_| "gocetakOrder tidak tersedia")?;
    let helper: js_sys::Function = helper.dyn_into().map_err(|_| "gocetakOrder bukan function")?;
    let meta = js_sys::JSON::parse(&meta.to_string()).map_err(|_| "metadata order bukan JSON")?;
    helper
        .call2(&JsValue::NULL, &JsValue::from_str(pdf_base64), &meta)
        .map_err(|e| format!("gocetakOrder gagal: {e:?}"))?;
    Ok(())
}

#[cfg(not(target_arch = "wasm32"))]
pub fn order(_pdf_base64: &str, _meta: serde_json::Value) -> Result<(), String> {
    Err("Cetak via gocetak tersedia di web".to_string())
}
