# gocetak Vector — Fase 0 Audit

Tanggal audit: 2026-12-09
Repo: `gocetak-draw` (fork kerja gocetak Vector; bukan repo website `gocetak`)
Commit saat audit: `2561695` (sebelum dokumen ini)
Metode: pembacaan kode, pencarian simbol dengan `rg`/`find`, dan baseline command. Tidak ada perubahan perilaku aplikasi pada fase ini.

## Ringkasan eksekutif

gocetak Vector adalah aplikasi Rust + egui/eframe. Kanvas dirender oleh host `craft`/egui melalui wgpu (WebGPU, fallback WebGL2 di web), bukan SVG atau Canvas 2D. Model geometri disimpan dalam **document points** (1 pt = 1/72 inci); `Unit` hanya lapisan tampilan/konversi. Dokumen sudah memiliki artboard dan bleed, tetapi **belum** memiliki model “halaman cetak” terpisah dengan `widthMm`, `heightMm`, `orientation`, `bleedMm`, preset media, dan batas halaman cetak. Fitur align, group/ungroup, duplicate, nudge, boolean, text-to-outlines, contour, preflight, dan import/export SVG/PDF/PNG sudah ada dan harus dibungkus, bukan ditulis ulang.

Temuan lisensi bersifat **blocking sebelum publikasi ulang**: lisensi kode MIT/Apache mewajibkan notice dipertahankan, sedangkan lisensi brand ArtCraft mewajibkan ArtCraft Marks dihapus dari fork. Detail di bagian “Lisensi dan atribusi”.

## 1. Rendering dan sistem koordinat

| Hal | Path / simbol | Temuan |
|---|---|---|
| Entry web | `apps/vectorcraft-web/src/main.rs`; `apps/vectorcraft-web/src/web.rs:120` `run`, `web.rs:202` `web_options`, `web.rs:412` `WebShell` | Web memakai eframe `WebRunner`; wgpu WebGPU/WebGL2. `?webgl` memaksa WebGL2. |
| Entry desktop | `apps/vectorcraft/src/` | Aplikasi desktop memakai app UI yang sama; bukan target perubahan fase 0. |
| Host kanvas | `crates/ui-egui/src/canvas.rs:1` modul kanvas; `Canvas::new("Document")`; `craft::behavior::CanvasView` | Kanvas adalah host `craft`/egui, bukan komponen SVG/DOM. |
| View / zoom | `crates/ui-egui/src/app/view.rs` `navigation`, `zoom_scheme`, `CanvasView`; `crates/ui-egui/src/canvas.rs` `pan_to`, `CanvasSpace` | Zoom/pan adalah state view; koordinat layar dikonversi ke document point lewat `CanvasView::to_doc`. |
| Satuan internal | `crates/doc/src/units.rs:1` `Unit`, `Unit::points()` | Model selalu point. `Millimeters => 72.0 / 25.4`, `Centimeters => 72.0 / 2.54`. Ini satu sumber kebenaran konversi yang ada; Fase 1 harus memakai/membungkusnya. |
| Halaman / artboard | `crates/doc/src/artboard.rs:3` `Artboard { rect, ... }`; `crates/doc/src/setup.rs:295` `DocSetup { bleed, ... }`; `setup.rs:368` `bleed_rect` | Artboard sudah punya rect dalam document points; bleed ada di `DocSetup` (4 sisi, point). Belum ada tipe “print page” terpisah. |
| Batas halaman di kanvas | `crates/ui-egui/src/canvas/artboards.rs`, `canvas/overlays.rs`, `canvas/marks.rs` | Gambar artboard/bleed dan selection marks ada; batas halaman cetak baru harus memakai model artboard/bleed yang ada, bukan koordinat layar. |
| Render output | `crates/render/`, `crates/pdf/src/export/`, `crates/svg/src/export.rs`, `crates/engine/src/cmd/fileio/` | Render/export memakai model dokumen; jangan menambah renderer baru. |

Catatan: “halaman cetak” dalam arti `widthMm/heightMm/orientation/bleedMm` **tidak ditemukan** sebagai tipe tersendiri. Yang ada adalah artboard + bleed. Fase 1 harus menambahkan model tipis di atas artboard, bukan mengganti `Artboard`.

## 2. Struktur data, selection, dan history

| Hal | Path / simbol | Temuan |
|---|---|---|
| Dokumen | `crates/doc/src/lib.rs:186` `Document` | Berisi `units`, `artboards`, `layers`, swatches, styles, symbols, guides, setup, dan resource lain. |
| Node/objek | `crates/doc/src/node/kind.rs:32` `NodeKind` | Layer, Group, Path, Compound, Text, Image, SymbolInstance, Blend, Envelope, Intertwine, Repeat, dll. |
| Group/clip | `NodeKind::Group { clip, ... }`; `crates/doc/src/clipnest.rs:20` `Clip`; `NodeKind::Path.clipping` | PowerClip/clipping sudah dimodelkan sebagai clip group/layer, tidak perlu tipe baru. |
| Teks | `crates/doc/src/text.rs:56` `TextObject`; `NodeKind::Text` | Teks adalah node; convert-to-outlines sudah ada (`type.createOutlines`). |
| Selection | `crates/doc/src/selection.rs:19` `Selection` | Berisi objects, anchors, segments, `key` (acuan align), `key_guide`, `key_anchor`, `target`, slices, guides, symbol part, on-path member. |
| Artboard | `crates/doc/src/artboard.rs:3` `Artboard` | `id`, `name`, `rect` (document points), lock, center/cross-hair flags, color, guide label. |
| History | `crates/engine/src/history.rs` `History`; `crates/engine/src/session/undo.rs:10` `begin_undo_group`, `:92` `end_undo_group`, `:252` `begin_undo_scope`; `crates/engine/src/interaction.rs:187` `UndoGroup`, `:216` `UndoScope` | Undo adalah snapshot/structural sharing per document; group/scope untuk satu transaksi. Command registry menjalankan perubahan melalui session. |
| Existing commands | `crates/engine/src/cmd/object/commands.rs:132` `object.group`, `:150` `object.ungroup`; `cmd/object/align.rs:219` `object.align`; `cmd/object/transform.rs:447` `object.nudge`; `cmd/edit` `edit.duplicate`; `cmd/panelcmds.rs` artboard duplicate/copy | Sudah ada. Fase 2/4 harus memetakan shortcut ke command ini dan menjaga satu undo step. |
| Nudge sekarang | `crates/ui-egui/src/shortcuts.rs:226` `nudge` → `object.nudge` dengan `big: Shift`, `fine: Cmd`, `copy: Alt` | Shift saat ini ×10, Cmd ÷10. Fase 1 harus memutuskan 5× atau 10× dan mendokumentasikannya; jangan mengubah artboard/selection langsung. |

## 3. Shortcut keyboard dan event mouse

| Hal | Path / simbol | Temuan |
|---|---|---|
| Keymap | `crates/ui-egui/src/keymap.rs` | Keymap dibangun dari menu/command registry; ada konsep tool group, command kind, dan chord. Tidak ada file preset operator-cetak terpisah; Fase 2 menambahkan preset di sini. |
| Shortcut stage | `crates/ui-egui/src/shortcuts.rs:10` `run_fired`, `:125` `run_dimmed` | Gate memakai `app.any_dialog_open()` dan `ctx.egui_wants_keyboard_input()`; tool gesture dan release key ditangani di sini. |
| Web browser defaults | `apps/vectorcraft-web/src/keys.rs:32` `chord_of_press`, `:36` `kept_from_browser`, `:94` `keep_app_keys` | Cmd/Ctrl chord yang di-bind dicegah `preventDefault`; Ctrl+D/Ctrl+G/Ctrl+U/Ctrl+Q harus terdaftar di keymap agar browser tidak membuka bookmark/aksi lain. |
| Tool key claims | `crates/tools/src/catalog.rs` tool catalog; `crates/tools/src/*` `claims_key`, `ToolKey` | Tool dapat mengklaim tombol (mis. pen, type). Single-key L/R/T/B/C/E/P berpotensi bertabrakan dengan shortcut tool dan harus di-scope/guard. |
| Pointer/gesture | `crates/ui-egui/src/canvas/tool_adapter.rs:70` pointer event, `:383` drag; `crates/ui-egui/src/canvas.rs:300` context menu; `canvas.rs:540` hover doc point | Pointer diteruskan ke tool aktif; context menu lewat `context_menu::Request`. Scroll/zoom diatur `app/view.rs` `navigation` (zoom at pointer). |
| Fill/outline proxy | `crates/ui-egui/src/toolbar.rs` fill/stroke proxy; `crates/ui-egui/src/panels/swatches.rs` apply swatch; `paint.setFill`, `paint.setStroke` commands | Klik kiri/kanan palet harus memetakan ke fill/stroke aktif; `preventDefault` contextmenu perlu di web. |

## 4. Import/export dan library path/boolean

| Hal | Path / simbol | Temuan |
|---|---|---|
| Command export | `crates/engine/src/cmd/fileio/export.rs`, `formats.rs`, `commands.rs`; `crates/engine/src/cmd/menucmds.rs` raster PNG | `document.export`, `document.exportPdf`, raster export; PDF/X tests ada. |
| SVG | `crates/svg/src/export.rs`, `import.rs`, `css.rs`, `entities.rs`; `crates/engine/src/cmd/fileio/` | SVG reader/writer sudah ada; fase 5 harus memastikan SVG bersih tanpa metadata editor yang mengotori path (cek opsi export). |
| PDF | `crates/pdf/src/export/`, `import/`, `pdfx.rs`; `crates/engine/src/cmd/fileio/pdf.rs`, `pdfimport.rs` | PDF import/export dan PDF/X ada. |
| PNG | `crates/engine/src/cmd/menucmds.rs:765` `render_png`, `encode.rs`, `crates/render` | PNG export/rasterisasi ada. |
| Boolean/path | `crates/pathops/src/boolean.rs`, `pathfinder.rs`, `offset.rs`, `edit.rs`, `crates/engine/src/cmd/pathops.rs` | Exact-ish curve boolean/fit/offset sudah ada (`BoolOp`, `PathfinderOp`, `try_boolean`). Jangan menulis geometri baru; adapter command `object.pathfinder.*`, `object.offsetPath`, dll. |
| Text → curves | `crates/engine/src/cmd/` `type.createOutlines`; `crates/ui-egui/src/type_editing.rs:157` | Sudah ada; fase 4 harus membungkus dan menangani batasan font/outline. |
| Preflight | `crates/ui-egui/src/panels/preflight.rs`; test/preflight docs | Panel Production Preflight sudah ada; fase 5 menambahkan preflight non-blocking sebelum export jika belum tercakup. |
| Contour | `crates/tools/src/addons/contour.rs`; `crates/engine/src/cmd/` `addon.contour.set`; `crates/ui-egui/src/canvas/contour_bar.rs` | Contour tool dan live outline offset ada. |
| Step & repeat cetak | “print imposition/step-and-repeat grid” **tidak ditemukan**; yang ada adalah `RepeatSpec` live repeat untuk art, bukan imposisi cetak dengan crop mark. | Fase 5 perlu menambahkan kalkulasi grid/mm di atas model dokumen + export; jangan menganggap live Repeat sebagai imposisi cetak. |
| Cut contour khusus | “cut contour layer/nama khusus” **tidak ditemukan** sebagai pipeline khusus; contour/offset path ada. | Fase 5 perlu membuat offset path + layer/nama khusus dan memastikan SVG/PDF mempertahankannya. |

## 5. Lima titik paling rawan saat UI diganti ke gaya CorelDRAW

1. **Koordinat dan unit**: document points vs mm/cm dan zoom. Semua field properti harus memakai `Unit::points()` dan `CanvasView`; jangan menyimpan mm ke model. Risiko: angkanya benar di 100% zoom tetapi salah saat zoom/rotasi.
2. **Undo/redo**: align, group/ungroup, nudge, fill/outline, step-and-repeat, convert-to-curves, node edit harus lewat command session dan `UndoGroup`/`UndoScope`. Risiko: UI menulis langsung ke `Document`, menghasilkan dua undo step atau undo yang tidak mengembalikan urutan layer.
3. **Konflik keymap & fokus input**: single-key L/R/T/B/C/E/P bertabrakan dengan tool T/P/E dan shortcut browser. Risiko: shortcut mencuri ketikan atau gagal saat fokus di input/contenteditable. Guard `ctx.egui_wants_keyboard_input()` dan gate keymap harus diuji.
4. **Arsitektur halaman vs artboard**: artboard + bleed sudah ada; menambah model halaman baru tanpa memetakan ke artboard berisiko membuat batas halaman, export, dan guides tidak sinkron. Risiko: bleed/area cetak efektif A3+ dan X-Banner salah.
5. **Clip/boolean/text outline di export**: semua fitur UI harus menghasilkan node yang sudah ada (`Clip`, `Compound`, `Path`, `Text`) dan command pathops; jangan membuat path “preview” yang hanya benar di kanvas tetapi rusak di SVG/PDF. Risiko: PowerClip/hasil weld hilang atau SVG mendapat metadata editor yang mengotori cutting.

## 6. Blok bangunan yang sudah ada (jangan ditulis ulang)

- `Unit` dan `Unit::points()` di `crates/doc/src/units.rs`.
- Artboard + `DocSetup.bleed`/`bleed_rect` di `crates/doc/src/artboard.rs` dan `setup.rs`.
- `object.align`, `object.distribute`, `object.group`, `object.ungroup`, `edit.duplicate`, `object.nudge`, artboard commands.
- `object.pathfinder.*`, `object.offsetPath`, `addon.contour.set`, `type.createOutlines`.
- SVG/PDF/PNG import/export dan PDF/X.
- Preflight panel `panels/preflight.rs`.
- `Selection` dengan `key`/`key_anchor` sebagai acuan align.
- Tool catalog dan `claims_key`.

## 7. Yang “tidak ditemukan”

- Tipe/model **print page** `widthMm/heightMm/orientation/bleedMm` terpisah: tidak ditemukan.
- Preset media mm A3+/Kartu Nama/X-Banner/Roll-Up dalam satu sumber: tidak ditemukan.
- Property Bar operator-cetak, toolbox ramping operator, palet tempel kiri/kanan sebagai satu workspace: tidak ditemukan.
- Imposisi cetak step-and-repeat dengan crop mark: tidak ditemukan (live `RepeatSpec` bukan imposisi).
- Layer/nama cut contour khusus: tidak ditemukan.
- Preset keymap bernama `operator-cetak`: tidak ditemukan.
- Model UI “halaman cetak” yang sudah memisahkan area cetak efektif A3+ dari media: tidak ditemukan.

## 8. Lisensi dan atribusi (bukan nasihat hukum)

Sumber yang diperiksa:

- `LICENSE-MIT`: MIT License, Copyright (c) 2026 ArtCraft Team and the VectorCraft contributors.
- `LICENSE-APACHE`: Apache License 2.0.
- `NOTICE`: notice VectorCraft, ArtCraft marks, dan daftar material pihak ketiga; memuat kewajiban notice MIT/Apache danlisensi aset.
- `docs/brand/LICENSE-brand.txt`: ArtCraft Marks adalah trademark, bukan open source; fork/modified version **wajib menghapus** marks (atau menggantinya dengan milik sendiri), tidak boleh menyebut produk sebagai ArtCraft; **boleh** menyatakan plain-text bahwa karya berdasarkan VectorCraft oleh ArtCraft team.
- `README.md:385-401`: pernyataan lisensi dan brand yang sama; logo ArtCraft dan VectorCraft masih ada di README.
- `Cargo.toml`: `license = "MIT OR Apache-2.0"`.
- `ASSETS.md`, `assets/icons/LICENSE-lucide.txt`, lisensi font/OFL, `licenses/`, `NOTICE`: aset pihak ketiga harus tetap membawa lisensi masing-masing.

Kesimpulan kepatuhan:

1. **MIT/Apache**: notice copyright + permission + `NOTICE` harus disertakan pada salinan/distribusi; Apache juga mensyaratkan `NOTICE` dipertahankan. Ini bukan sekadar “attribution di UI”, tetapi notice harus ada di source/distribusi.
2. **Brand ArtCraft**: fork yang dipublikasikan **tidak boleh** memakai ArtCraft Marks/logo; `docs/brand/` dan logo README saat ini masih ada dan harus dihapus/diganti. Nama produk tidak boleh “ArtCraft”; “VectorCraft” sebagai nama produk juga tidak boleh dipakai sebagai brand baru. Plain text “based on VectorCraft by the ArtCraft team” diperbolehkan.
3. **Status fork saat audit**: README masih memakai logo ArtCraft/VectorCraft dan docs/brand masih ada; app icon upstream masih ada. Ini **belum patuh** untuk distribusi publik. UI About sudah di-rebrand tetapi atribusi upstream belum dikembalikan dalam bentuk plain text.
4. **Tindakan minimum**: pertahankan `LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`, `ASSETS.md`; tambahkan `NOTICE-gocetak.md`/attribution plain text; hapus/ganti ArtCraft Marks di README/docs/brand dan app icon; jangan memakai nama/marka ArtCraft; cantumkan “based on VectorCraft by the ArtCraft team, MIT OR Apache-2.0” di About/credits atau halaman notices.
5. Ini bukan nasihat hukum; jika distribusi komersial, minta review legal.

## 8a. Status remediasi lisensi (setelah audit)

- `README.md` diganti; logo dan mark ArtCraft di README dihapus.
- File gambar mark ArtCraft di `docs/brand/` dihapus; `LICENSE-brand.txt` dipertahankan sebagai teks lisensi/provenance.
- `NOTICE-gocetak.md` ditambahkan: fork dari VectorCraft, copyright ArtCraft Team/contributors, MIT OR Apache-2.0, tidak berafiliasi, mark ArtCraft dihapus.
- Notice upstream (`NOTICE`, `LICENSE-MIT`, `LICENSE-APACHE`, `ASSETS.md`, `licenses/`) tidak diubah.
- Runtime web sudah memakai ikon gocetak; ikon desktop upstream tetap aset MIT/Apache dan dicatat sebagai follow-up branding, bukan ArtCraft Mark.
- Atribusi plain-text tersedia di README/NOTICE; teks About/credits UI ditambahkan pada Fase 3.

## 9. Baseline command (hasil asli)

Dijalankan di `gocetak-draw`, commit `2561695`:

| Perintah | Hasil |
|---|---|
| `cargo fmt --all -- --check` | **PASS**, exit 0 |
| `cargo check -p vectorcraft-web --target wasm32-unknown-unknown` | **PASS**, exit 0, `Finished dev profile` |
| `cargo build -p vectorcraft-web --target wasm32-unknown-unknown --release` | **PASS**, exit 0, `Finished release profile` (artifact Rust build; Trunk packaging tidak dijalankan) |
| `cargo test -p vectorcraft-doc --lib --release` | **PASS**: 823 passed, 0 failed, 2 ignored |
| Target UI tests di `.github/workflows/ui-tests.yml` (`keymap`, `shortcut`, `focus`, `undo`, `align`) | **PASS**: test binary build sekali + cache; semua filter lulus di GitHub Actions |
| Full UI suite penuh | Tidak dijalankan; suite penuh terlalu berat untuk runner lokal/gratis. Fokus gate Fase 0 adalah filter regresi di atas. |

Batasan baseline:

- Suite UI penuh sangat berat di mesin lokal 8 GB (timeout lalu SIGKILL/OOM). Gate memakai targeted UI tests di GitHub Actions.
- Full suite penuh belum menjadi gate otomatis; rencananya dijalankan di akhir proyek/runner yang memadai.
- Test binary sekarang di-cache per hash source; run dengan source sama tidak mengompilasi ulang. Run source baru tetap membangun binary sekali.
- `trunk build --release` penuh tidak dijalankan ulang pada audit ini; packaging web sebelumnya terkena `wasm-bindgen` lokal yang lambat dan runner CI lost communication. `cargo build` di atas memvalidasi kompilasi Rust wasm, bukan packaging Trunk.
- Fase berikutnya harus menambah test terarah dan menjalankan regresi kumulatif; suite UI penuh perlu runner/CI atau waktu yang memadai.
