//! gocetak panel: the Canva product form, document setup and the "Cetak via gocetak" order.
//!
//! The catalog is fetched by the page (`window.gocetakCatalogState`); this panel reads it, lets
//! the user choose a product, variant, quantity and finishing, then creates a print document and
//! hands the exported PDF to `window.gocetakOrder`.

use std::collections::BTreeSet;
use std::time::Duration;

use egui::{Color32, RichText, Ui};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::VectorcraftApp;
use crate::gocetak_catalog::{self, CatalogState};

/// The panel id, as the dock and `window.panel` name it.
pub const ID: &str = "gocetak";

const LIME: Color32 = Color32::from_rgb(0xD4, 0xF3, 0x6B);
const INK: Color32 = Color32::from_rgb(0x0F, 0x10, 0x35);

#[derive(Clone, Debug, Deserialize)]
struct Catalog {
    #[serde(default)]
    products: Vec<Product>,
    #[serde(default)]
    addons: Vec<Addon>,
}

#[derive(Clone, Debug, Deserialize)]
struct Product {
    slug: String,
    name: String,
    #[serde(default)]
    unit: String,
    #[serde(default)]
    variants: Vec<Variant>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Variant {
    id: String,
    name: String,
    #[serde(default)]
    unit: String,
    #[serde(default = "one")]
    min_qty: i64,
    #[serde(default)]
    price: i64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Addon {
    id: String,
    name: String,
    #[serde(default)]
    basis: String,
    #[serde(default)]
    unit: String,
    #[serde(default)]
    price: i64,
    #[serde(default)]
    product_slug: Option<String>,
    #[serde(default)]
    applies_to: Vec<String>,
}

fn one() -> i64 {
    1
}

#[derive(Clone)]
struct State {
    catalog: Option<Catalog>,
    error: String,
    product: usize,
    variant: usize,
    qty: i64,
    selected_addons: BTreeSet<String>,
    status: String,
}

impl Default for State {
    fn default() -> Self {
        State { catalog: None, error: String::new(), product: 0, variant: 0, qty: 1, selected_addons: BTreeSet::new(), status: String::new() }
    }
}

fn base64_of(v: &Value) -> Option<&str> {
    v.get("dataBase64")
        .and_then(Value::as_str)
        .or_else(|| v.get("files").and_then(Value::as_array)?.first()?.get("dataBase64").and_then(Value::as_str))
}

fn rupiah(n: i64) -> String {
    let digits = n.max(0).to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push('.');
        }
        out.push(c);
    }
    format!("Rp {}", out.chars().rev().collect::<String>())
}

fn document_size(product: &str, variant: &str) -> (f64, f64, f64) {
    let s = format!("{product} {variant}").to_lowercase();
    let bleed = if s.contains("x-banner") {
        10.0
    } else if s.contains("spanduk") || s.contains("banner") {
        20.0
    } else {
        3.0
    };
    if let Some((w, h)) = parse_dims(&s) {
        return (w, h, bleed);
    }
    if s.contains("a3+") || s.contains("a3 plus") {
        (320.0, 480.0, bleed)
    } else if s.contains("a3") {
        (297.0, 420.0, bleed)
    } else if s.contains("a4") {
        (210.0, 297.0, bleed)
    } else if s.contains("kartu nama") {
        (90.0, 55.0, bleed)
    } else {
        (210.0, 297.0, bleed)
    }
}

fn parse_dims(s: &str) -> Option<(f64, f64)> {
    let sep = s.find('×').or_else(|| s.find('x'))?;
    let left = &s[..sep];
    let right = &s[sep + 1..];
    let w =
        left.split(|c: char| !(c.is_ascii_digit() || c == '.' || c == ',')).filter_map(|part| part.replace(',', ".").parse::<f64>().ok()).last()?;
    let h =
        right.split(|c: char| !(c.is_ascii_digit() || c == '.' || c == ',')).filter_map(|part| part.replace(',', ".").parse::<f64>().ok()).next()?;
    let factor = if s.contains("cm") {
        10.0
    } else if s.contains("mm") {
        1.0
    } else if s.contains("m") {
        1000.0
    } else {
        1.0
    };
    Some((w * factor, h * factor))
}

fn applicable<'a>(addons: &'a [Addon], product: &Product) -> Vec<&'a Addon> {
    addons
        .iter()
        .filter(|a| {
            let by_product = a.product_slug.as_deref().is_some_and(|slug| slug == product.slug);
            let by_list = a.applies_to.iter().any(|slug| slug == &product.slug);
            let global = a.product_slug.is_none() && a.applies_to.is_empty();
            by_product || by_list || global
        })
        .collect()
}

/// The gocetak dock tab.
pub fn show(app: &mut VectorcraftApp, ui: &mut Ui) {
    let memory = egui::Id::unique("gocetak.panel");
    let mut st = ui.ctx().data(|d| d.get_temp::<State>(memory)).unwrap_or_default();
    egui::ScrollArea::vertical().id_salt("gocetak.scroll").auto_shrink([false, false]).show(ui, |ui| {
        body(app, ui, &mut st);
    });
    ui.ctx().data_mut(|d| d.insert_temp(memory, st));
}

fn body(app: &mut VectorcraftApp, ui: &mut Ui, st: &mut State) {
    let accent = ui.visuals().hyperlink_color;
    let weak = ui.visuals().weak_text_color();
    let error_color = ui.visuals().error_fg_color;
    let card = ui.visuals().faint_bg_color;
    ui.label(RichText::new("gocetak.id").size(18.0).strong().color(accent));
    ui.label(RichText::new("Cetak desain vektor").color(weak));
    ui.separator();

    if st.catalog.is_none() && st.error.is_empty() {
        match gocetak_catalog::state() {
            CatalogState::Pending => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("Memuat katalog gocetak…");
                });
                ui.ctx().request_repaint_after(Duration::from_millis(500));
                return;
            }
            CatalogState::Ready(json) => match serde_json::from_str::<Catalog>(&json) {
                Ok(cat) if !cat.products.is_empty() => st.catalog = Some(cat),
                Ok(_) => st.error = "Katalog gocetak kosong.".to_string(),
                Err(e) => st.error = format!("Katalog gocetak tidak valid: {e}"),
            },
            CatalogState::Failed(e) => st.error = e,
        }
    }

    if let Some(error) = (!st.error.is_empty()).then_some(st.error.clone()) {
        ui.colored_label(error_color, error);
        if ui.button("Coba lagi").clicked() {
            gocetak_catalog::reload();
            st.error.clear();
            st.catalog = None;
            ui.ctx().request_repaint_after(Duration::from_millis(300));
        }
        return;
    }

    let Some(catalog) = st.catalog.as_ref() else { return };
    let product_names: Vec<String> = catalog.products.iter().map(|p| p.name.clone()).collect();

    let mut selected = st.product.min(product_names.len() - 1);
    ui.label("Produk");
    egui::ComboBox::from_id_salt("gocetak-product").selected_text(product_names[selected].clone()).show_ui(ui, |ui| {
        for (i, name) in product_names.iter().enumerate() {
            ui.selectable_value(&mut selected, i, name);
        }
    });
    if selected != st.product {
        st.product = selected;
        st.variant = 0;
        st.selected_addons.clear();
        st.qty = 1;
        return;
    }

    let product = catalog.products[st.product].clone();
    let variants: Vec<String> = product
        .variants
        .iter()
        .map(|v| {
            format!(
                "{} — {}{}{}",
                v.name,
                rupiah(v.price),
                if v.unit.is_empty() { String::new() } else { format!(" / {}", v.unit) },
                if v.min_qty > 1 { format!(" · min {}", v.min_qty) } else { String::new() }
            )
        })
        .collect();
    if variants.is_empty() {
        ui.colored_label(error_color, "Varian produk belum tersedia.");
        return;
    }
    let mut selected_variant = st.variant.min(variants.len() - 1);
    ui.label("Varian / Ukuran");
    egui::ComboBox::from_id_salt("gocetak-variant").selected_text(variants[selected_variant].clone()).show_ui(ui, |ui| {
        for (i, name) in variants.iter().enumerate() {
            ui.selectable_value(&mut selected_variant, i, name);
        }
    });
    if selected_variant != st.variant {
        st.variant = selected_variant;
        st.qty = st.qty.max(product.variants[st.variant].min_qty.max(1));
        return;
    }

    let variant = product.variants[st.variant].clone();
    let min_qty = variant.min_qty.max(1);
    if st.qty < min_qty {
        st.qty = min_qty;
    }

    ui.label("Jumlah");
    ui.horizontal(|ui| {
        if ui.add_enabled(st.qty > min_qty, egui::Button::new("−")).clicked() {
            st.qty -= 1;
        }
        ui.add(egui::DragValue::new(&mut st.qty).range(min_qty..=1_000_000).speed(1));
        if ui.button("+").clicked() {
            st.qty += 1;
        }
        if !variant.unit.is_empty() {
            ui.label(variant.unit.clone());
        }
    });
    if min_qty > 1 {
        ui.label(RichText::new(format!("Minimal {min_qty} {}.", variant.unit)).size(11.0).color(weak));
    }

    let addons = applicable(&catalog.addons, &product);
    if !addons.is_empty() {
        ui.label("Finishing (opsional)");
        for addon in &addons {
            let mut checked = st.selected_addons.contains(&addon.id);
            let label = format!(
                "{}  {}",
                addon.name,
                if addon.basis == "per_unit" { format!("{} / {}", rupiah(addon.price), addon.unit) } else { rupiah(addon.price) }
            );
            if ui.checkbox(&mut checked, label).changed() {
                if checked {
                    st.selected_addons.insert(addon.id.clone());
                } else {
                    st.selected_addons.remove(&addon.id);
                }
            }
        }
    }

    let base = variant.price.saturating_mul(st.qty);
    let addon_total: i64 = addons
        .iter()
        .filter(|a| st.selected_addons.contains(&a.id))
        .map(|a| if a.basis == "per_unit" { a.price.saturating_mul(st.qty) } else { a.price })
        .sum();
    let total = base.saturating_add(addon_total);

    ui.add_space(8.0);
    egui::Frame::NONE.fill(card).corner_radius(8).inner_margin(10).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(format!("Item ({} × {})", st.qty, rupiah(variant.price)));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.label(rupiah(base)));
        });
        if addon_total > 0 {
            ui.horizontal(|ui| {
                ui.label("Finishing");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.label(rupiah(addon_total)));
            });
        }
        ui.separator();
        ui.horizontal(|ui| {
            ui.label("Estimasi total (nasional)");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(RichText::new(rupiah(total)).size(17.0).strong().color(accent));
            });
        });
    });
    ui.label(
        RichText::new("Harga estimasi nasional. Harga final (termasuk ongkir & penyesuaian kota) dikonfirmasi admin gocetak via WhatsApp.")
            .size(11.0)
            .color(weak),
    );

    ui.add_space(6.0);
    if ui.add_sized([ui.available_width(), 30.0], egui::Button::new("Buat dokumen")).clicked() {
        let size_hint = format!("{} {}", variant.name, variant.unit);
        let (w, h, bleed) = document_size(&product.name, &size_hint);
        let params = json!({
            "width": format!("{w} mm"),
            "height": format!("{h} mm"),
            "units": "Millimeters",
            "bleed": bleed * 72.0 / 25.4,
            "colorMode": "cmyk",
            "name": format!("gocetak — {} {}", product.name, variant.name),
        });
        st.status = match app.run("file.new", params) {
            Ok(_) => format!("Dokumen {} {} siap.", product.name, variant.name),
            Err(e) => format!("Gagal membuat dokumen: {e}"),
        };
    }
    if ui.add_sized([ui.available_width(), 30.0], egui::Button::new("Impor CDR / AI / PDF")).clicked() {
        st.status = "Pilih file di dialog…".to_string();
        if let Err(e) = app.run("file.open", json!({})) {
            st.status = format!("Gagal membuka file: {e}");
        }
    }

    ui.add_space(6.0);
    let submit = egui::Button::new(RichText::new("Kirim ke gocetak & Checkout").strong().color(INK)).fill(LIME);
    if ui.add_sized([ui.available_width(), 34.0], submit).clicked() {
        st.status = "Mengekspor PDF…".to_string();
        match app.run("document.export", json!({ "format": "pdf" })) {
            Ok(v) => match base64_of(&v) {
                Some(pdf) => {
                    let finishing: Vec<String> = addons.iter().filter(|a| st.selected_addons.contains(&a.id)).map(|a| a.name.clone()).collect();
                    let addon_json: Vec<Value> = addons
                        .iter()
                        .filter(|a| st.selected_addons.contains(&a.id))
                        .map(|a| {
                            json!({
                                "id": a.id,
                                "name": a.name,
                                "basis": a.basis,
                                "price": a.price,
                                "amount": if a.basis == "per_unit" { a.price * st.qty } else { a.price },
                            })
                        })
                        .collect();
                    let meta = json!({
                        "fileName": format!("draw-{}.pdf", product.slug),
                        "productSlug": product.slug,
                        "productName": product.name,
                        "variantId": variant.id,
                        "variantName": variant.name,
                        "qty": st.qty,
                        "unitPrice": variant.price,
                        "addonsTotal": addon_total,
                        "specs": {
                            "ukuran": variant.name,
                            "satuan": if variant.unit.is_empty() { product.unit } else { variant.unit.clone() },
                            "jumlah": st.qty,
                            "produk": product.name,
                            "finishing": finishing.join(", "),
                            "addons": addon_json,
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
}
