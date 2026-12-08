//! gocetak panel: print product presets, CDR/AI/PDF import and “Cetak via gocetak”.
//!
//! It runs engine commands only (`file.new`, `file.open`, `document.export`), so the panel and an
//! agent drive the document the same way. The final order POST is handed to the page's
//! `window.gocetakOrder` helper, which owns the HTTP call and the checkout redirect.

use egui::Ui;
use serde_json::{Value, json};

use crate::VectorcraftApp;

/// The panel id, as the dock and `window.panel` name it.
pub const ID: &str = "gocetak";

struct Preset {
    label: &'static str,
    slug: &'static str,
    product: &'static str,
    unit: &'static str,
    width: f64,
    height: f64,
    bleed: f64,
    qty: i64,
}

const PRESETS: [Preset; 5] = [
    Preset { label: "Kartu Nama 90×55 mm", slug: "kartu-nama", product: "Kartu Nama", unit: "box", width: 90.0, height: 55.0, bleed: 3.0, qty: 1 },
    Preset { label: "Stiker A3+ 320×480 mm", slug: "stiker-vinyl", product: "Stiker Vinyl", unit: "lembar A3", width: 320.0, height: 480.0, bleed: 3.0, qty: 1 },
    Preset { label: "Spanduk 1×3 m", slug: "spanduk", product: "Spanduk & Banner", unit: "m²", width: 1000.0, height: 3000.0, bleed: 20.0, qty: 3 },
    Preset { label: "X-Banner 60×160 cm", slug: "x-banner", product: "X-Banner", unit: "set", width: 600.0, height: 1600.0, bleed: 10.0, qty: 1 },
    Preset { label: "Poster A3 297×420 mm", slug: "poster", product: "Poster", unit: "lembar A3", width: 297.0, height: 420.0, bleed: 3.0, qty: 1 },
];

#[derive(Clone)]
struct State {
    preset: usize,
    qty: i64,
    status: String,
}

impl Default for State {
    fn default() -> Self {
        State { preset: 0, qty: PRESETS[0].qty, status: String::new() }
    }
}

fn base64_of(v: &Value) -> Option<&str> {
    v.get("dataBase64")
        .and_then(Value::as_str)
        .or_else(|| v.get("files").and_then(Value::as_array)?.first()?.get("dataBase64").and_then(Value::as_str))
}

/// The gocetak dock tab.
pub fn show(app: &mut VectorcraftApp, ui: &mut Ui) {
    let memory = egui::Id::unique("gocetak.panel");
    let mut st = ui.ctx().data(|d| d.get_temp::<State>(memory)).unwrap_or_default();

    ui.heading("gocetak.id");
    ui.label("Cetak desain vektor");
    ui.separator();

    ui.label("Produk");
    let old = st.preset;
    for (i, p) in PRESETS.iter().enumerate() {
        if ui.selectable_label(st.preset == i, p.label).clicked() {
            st.preset = i;
        }
    }
    if st.preset != old {
        st.qty = PRESETS[st.preset.min(PRESETS.len() - 1)].qty;
    }
    let preset = &PRESETS[st.preset.min(PRESETS.len() - 1)];

    ui.horizontal(|ui| {
        ui.label("Jumlah");
        ui.add(egui::DragValue::new(&mut st.qty));
        ui.label(preset.unit);
    });
    if st.qty < 1 {
        st.qty = 1;
    }

    ui.separator();
    if ui.button("Buat dokumen").clicked() {
        let params = json!({
            "width": format!("{} mm", preset.width),
            "height": format!("{} mm", preset.height),
            "units": "Millimeters",
            "bleed": preset.bleed * 72.0 / 25.4,
            "colorMode": "cmyk",
            "name": format!("gocetak — {}", preset.label),
        });
        st.status = match app.run("file.new", params) {
            Ok(_) => format!("Dokumen {} siap.", preset.label),
            Err(e) => format!("Gagal membuat dokumen: {e}"),
        };
    }

    if ui.button("Impor CDR / AI / PDF").clicked() {
        st.status = "Pilih file di dialog…".to_string();
        if let Err(e) = app.run("file.open", json!({})) {
            st.status = format!("Gagal membuka file: {e}");
        }
    }

    ui.separator();
    if ui.button("Cetak via gocetak").clicked() {
        st.status = "Mengekspor PDF…".to_string();
        match app.run("document.export", json!({ "format": "pdf" })) {
            Ok(v) => match base64_of(&v) {
                Some(pdf) => {
                    let meta = json!({
                        "fileName": format!("draw-{}.pdf", preset.slug),
                        "productSlug": preset.slug,
                        "productName": preset.product,
                        "qty": st.qty,
                        "specs": {
                            "ukuran": preset.label,
                            "satuan": preset.unit,
                            "jumlah": st.qty,
                            "produk": preset.product,
                        },
                    });
                    st.status = match crate::gocetak_order::order(pdf, meta) {
                        Ok(()) => "Membuka checkout gocetak…".to_string(),
                        Err(e) => format!("Gagal order: {e}"),
                    };
                }
                None => st.status = "Ekspor tidak mengembalikan PDF.".to_string(),
            },
            Err(e) => st.status = format!("Gagal ekspor: {e}"),
        }
    }

    ui.add_space(6.0);
    if !st.status.is_empty() {
        ui.label(&st.status);
    }
    ui.label("Harga estimasi nasional. Harga final & ongkir dikonfirmasi admin via WhatsApp.");

    ui.ctx().data_mut(|d| d.insert_temp(memory, st));
}
