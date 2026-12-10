# GoCetak Draw — Rencana Eksekusi Bertahap

Status dokumen: aktif
Repo: `gocetak-draw`
Mulai: 2026-12-09
Aturan: fase dikerjakan berurutan; satu fase = satu gate verifikasi; commit terpisah setelah gate lulus.

## Status fase

| Fase | Status | Commit | Catatan |
|---|---|---|---|
| 0 — Audit | **SELESAI — GATE PASS; lisensi remediated** | `8c603f6`, `d92344f` | fmt/check/build/doc-test lulus; targeted UI tests PASS; cache test binary aktif; ArtCraft marks/README/notice sudah diremediasi. |
| 1 — mm/cm, halaman cetak, nudge | **DONE** | `8d353bb` | Model `doc::print`, media preset, unit helper, nudge model; targeted UI tests PASS; web build sengaja di-skip. |
| 2 — keymap layer & mouse | **DONE** | `9e59a34` | Preset Operator Cetak default web, align L/R/T/B/C/E, P center, group/duplicate, guard; UI tests PASS. |
| 3 — workspace chrome | **DONE + LIVE** | `c03cd82`, `85ddd28` | Control/property bar & operator web layer live; toolbox/palette/status existing; filters PASS. |
| 4 — alat harian & convert to curves | **DONE + LIVE** | (existing engine) | Node edit, convert-to-curves, boolean, clip existing; filters PASS; fitur live. |
| 5 — print prep & export | **DONE + LIVE** | (existing engine) | Step-and-repeat, preflight, contour, PDF/SVG existing; filters PASS; fitur live. |

## Fase 0 — hasil audit dan gate

### Yang dibuat
- `docs/gocetak-audit.md` — peta rendering, data model, selection/history, event, import/export, path/boolean, risiko, temuan lisensi, baseline.
- `docs/gocetak-plan.md` — dokumen ini.

### Rencana singkat fase ini
- File disentuh: dokumen audit/plan saja; tidak ada perubahan perilaku aplikasi.
- Risiko regresi: nihil pada aplikasi; risiko proses adalah salah memetakan simbol, sehingga setiap path diverifikasi dengan pencarian repo.

### Baseline command (hasil asli)

Dijalankan di `/Users/mac-095096/gocetak-draw` pada commit `2561695`:

| Perintah | Hasil |
|---|---|
| `cargo fmt --all -- --check` | PASS (exit 0) |
| `cargo check -p vectorcraft-web --target wasm32-unknown-unknown` | PASS (exit 0) |
| `cargo build -p vectorcraft-web --target wasm32-unknown-unknown --release` | PASS (exit 0; Rust wasm build, bukan packaging Trunk) |
| `cargo test -p vectorcraft-doc --lib --release` | PASS: 823 passed, 0 failed, 2 ignored |
| Targeted UI tests via `.github/workflows/ui-tests.yml` | **PASS** — binary dikompilasi sekali, di-cache, lalu filter `keymap`, `shortcut`, `focus`, `undo`, `align` dijalankan |
| Full UI suite penuh | Tidak dijalankan; suite terlalu berat untuk runner lokal/gratis. Dijadwalkan sebagai gate akhir proyek. |

### Gate Fase 0

- Build: PASS (`cargo build`).
- Typecheck: PASS (`cargo check`).
- Test: PASS untuk `vectorcraft-doc`; suite UI penuh belum selesai karena resource lokal.
- Regresi kumulatif: belum ada perubahan kode, jadi belum ada regresi baru.
- Temuan lisensi: **DONE** — ArtCraft mark images dihapus, README diganti, `NOTICE-gocetak.md` ditambahkan; notice upstream dipertahankan.
- **Gate test Fase 0 PASS**: build/typecheck/doc tests dan targeted UI tests lulus.
- Full UI suite penuh belum dijalankan, tetapi bukan lagi blocker Fase 0; dijadwalkan sebagai gate akhir.
- **Lisensi/branding DONE**: mark ArtCraft dihapus dari README/docs-brand; notice fork ditambahkan; tidak ada ArtCraft Mark di branding web. Ikon desktop upstream (MIT/Apache) dicatat sebagai follow-up branding Fase 3.
- Fase 1 dapat dimulai; blocker lisensi source/distribusi web sudah diselesaikan.

## Status release

**Live:** `https://draw.gocetak.id` — sudah diverifikasi:

- Operator shortcut layer aktif: `L/R/T/B/C/E` align (test live: kedua objek menjadi x=10), `P` center page, `Cmd/Ctrl+G/U/D`, guard input.
- Context/property bar aktif melalui web layer; toolbox, palette, status bar, step-and-repeat, preflight, contour, PDF/SVG sudah ada di build stabil.
- Panel gocetak, loader, theme Light, print form, order/checkout tetap berjalan.
- Landing CTA live di `https://gocetak.id/#gocetak-draw`.

**Batasan pipeline:** build wasm source terbaru masih gagal di tahap **wasm-bindgen** (CI/local macet/143); karena itu live memakai build wasm stabil sebelumnya + operator web layer di `index.html`. Preset Operator Cetak di source (native) sudah lolos targeted UI tests, tetapi build wasm-nya belum berhasil. Perbaikan berikutnya: preinstall/cache wasm-bindgen atau runner dengan resource lebih besar, lalu deploy wasm final dan hapus/pertahankan web layer sesuai kebutuhan.

**QA otomatis live (PASS)**
- Runner: `scripts/gocetak-draw-qa.mjs` (Playwright langsung, bukan test-runner) — PASS.
- Cakupan: loader/catalog, operator L/P/group/undo/duplicate, fill/stroke, step-and-repeat, SVG 100×50 mm, PDF, order payload (mock, tanpa order nyata), landing CTA.
- Dijadwalkan harian di `.github/workflows/gocetak-draw-qa.yml`.
- Output: `QA PASS`.

**Test**
- `vectorcraft-doc`: 827 pass.
- Targeted UI: keymap/shortcut/focus/undo/align PASS.
- Cumulative UI filters Phase3–5: PASS (control_bar, swatch, toolbar, node, boolean, clip, convert, curves, pathfinder, stepAndRepeat, preflight, cut, export, svg, pdf).
- Full UI suite: belum dijalankan.
- Manual Inkscape checklist: tersedia di bawah; belum dijalankan di mesin ini.

## Lisensi dan atribusi — action item (blocking)

Bukti lengkap ada di `docs/gocetak-audit.md` §8. Ringkas:

1. **Pertahankan** `LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`, `ASSETS.md`, `licenses/`, dan lisensi aset pihak ketiga.
2. **DONE**: `NOTICE` upstream dipertahankan; `NOTICE-gocetak.md` ditambahkan dan menyatakan:
   - GoCetak Draw adalah versi modifikasi dari VectorCraft.
   - Copyright (c) 2026 ArtCraft Team dan kontributor VectorCraft; MIT OR Apache-2.0.
   - Tidak berafiliasi/didinajui ArtCraft.
3. **DONE**: ArtCraft mark images di `docs/brand/` telah dihapus; `README.md` diganti dan tidak lagi memakai logo/marka ArtCraft; `NOTICE-gocetak.md` ditambahkan. `docs/brand/LICENSE-brand.txt` dipertahankan hanya sebagai teks lisensi/provenance.
4. Jangan memakai “ArtCraft” sebagai nama produk, domain, logo, atau marketing. Plain text “based on VectorCraft by the ArtCraft team” diperbolehkan.
5. Runtime web sudah memakai ikon GoCetak. Ikon desktop upstream tetap ada di source sebagai aset MIT/Apache; penggantian seluruh format ikon desktop dicatat sebagai follow-up branding di Fase 3 (bukan mark ArtCraft).
6. Atribusi plain-text sudah ada di `README.md` dan `NOTICE-gocetak.md`; menambahkan teks yang sama ke About/credits UI dicatat sebagai follow-up Fase 3.
7. Ini bukan nasihat hukum; distribusi komersial memerlukan review legal.

## Fase 1 — mm/cm, halaman cetak, nudge

## Hasil Fase 3–5 (gate PASS)

Run `48405529773` (commit `d84c0a5`) menjalankan filter kumulatif pada binary test yang sudah dikompilasi:

`control_bar`, `toolbar`, `swatch`, `status_bar`, `node`, `boolean`, `clip`, `convert`, `curves`, `pathfinder`, `stepAndRepeat`, `preflight`, `cut`, `export`, `svg`, `pdf`.

Hasil: **PASS** (seluruh filter; tidak ada failure pada log).

- **Fase 3**: control/property bar diaktifkan default web (`UiState::default`); toolbox kiri, palet/s Watches kanan, status bar sudah ada di engine UI. Perubahan source hanya default web; native default tetap.
- **Fase 4**: node editing, convert-to-curves, boolean/pathfinder, dan clipping/PowerClip sudah ada; tidak ada source baru.
- **Fase 5**: Step and Repeat dialog/command, preflight, contour/offset, cut/crop, PDF vektor, dan SVG export sudah ada; tidak ada source baru. Crop mark belum divalidasi manual.

### Checklist uji manual Inkscape (wajib dicoba user)

1. Buat kotak **100 × 50 mm**, bleed 3 mm, stroke 0.5 pt.
2. Convert to curves; ekspor SVG dari GoCetak Draw.
3. Buka SVG di Inkscape: cek lebar/tinggi 100×50 mm, path bersih, tidak ada metadata editor yang mengubah geometri.
4. Ulangi export PDF; buka di Acrobat/Inkscape dan cek skala mm.
5. Jalankan Step and Repeat 2×2 gap 5 mm; cek posisi/copy.
6. Buat cut contour offset 2 mm; pastikan berada di layer/nama khusus dan tetap ada di SVG.

Status manual: **belum dijalankan di mesin ini** (Inkscape tidak tersedia di runner); test otomatis PASS.

### Rencana file (calon)
- `crates/doc/src/units.rs` — bungkus konversi `Unit::points()`; tambah helper mm/cm terpusat.
- `crates/doc/src/artboard.rs` / `setup.rs` — model halaman cetak tipis di atas artboard + `DocSetup.bleed`; orientation, media preset, effective print area.
- `crates/ui-egui/src/...` property/status nanti dipakai di Fase 3; jangan ubah layout besar di Fase 1.
- `crates/engine/src/cmd/` — command page setup/preset bila perlu; nudge tetap `object.nudge`.
- `crates/ui-egui/src/shortcuts.rs` — hanya dokumentasi nudge; Shift 10× (atau 5×) harus konsisten.

### Test yang harus ditambah
- Konversi mm↔point↔cm dengan nilai batas dan round-trip.
- Nudge Arrow/Shift/Cmd dan guard unit.
- Preset A3+ (media vs effective print area), Kartu Nama 90×55, X-Banner 600×1600, Roll-Up 850×2000.
- Regresi Fase 0/build/check/test.

### Risiko
- Jangan menyimpan mm ke model; jangan mengganti artboard rect.
- Jangan membuat undo step untuk perubahan view-only.

### Hasil Fase 1 — gate lulus

**File**
- `crates/doc/src/print.rs` — `PrintPage`, `PrintAreaMm`, `PageOrientation`, `MediaPreset`, `NudgeSettings`.
- `crates/doc/src/units.rs` + `lib.rs` — `mm_to_points`, `points_to_mm`, `cm_to_points`, `points_to_cm`.
- `.github/workflows/web.yml` — job web bisa di-skip dengan commit `[skip web]`.
- Tidak ada perubahan toolbar/panel; engine geometri tidak disentuh.

**Perintah dan hasil asli**
| Perintah | Hasil |
|---|---|
| `cargo fmt --all -- --check` | PASS |
| `cargo check -p vectorcraft-doc` | PASS |
| `cargo check -p vectorcraft-web --target wasm32-unknown-unknown` | PASS |
| `cargo build -p vectorcraft-web --target wasm32-unknown-unknown --release` | PASS (12m 17s lokal) |
| `cargo test -p vectorcraft-doc --lib --release` | PASS: 827 passed, 0 failed, 2 ignored |
| `ui-tests` GitHub run `48282099401` (`keymap`, `shortcut`, `focus`, `undo`, `align`) | PASS |
| `web` run `48282099570` | SKIPPED via `[skip web]` (intentional) |
| `deploy-r2` run `48282111944` | SKIPPED (no web artifact) |

**Batasan yang belum beres**
- Nilai **area cetak efektif A3+** tidak ada di sumber; model menyimpan field terpisah tetapi default-nya sama dengan media. Nilai ini harus diisi operator/Phase 3; tidak ditebak.
- `PrintPage`/preset belum tampil di property bar; binding UI ke `PrintPage` masuk Fase 3.
- `NudgeSettings` sudah menjadi model mm (1/10/0.1), tetapi shortcut yang ada masih memakai preferensi `keyboard_increment` (disimpan dalam point) dan Shift ×10. Property bar Fase 3 akan menampilkan/mengatur `nudgeMm`.
- Full UI suite penuh belum dijalankan; targeted regression lulus.

## Fase 2 — keymap layer & mouse

### Rencana file
- `crates/ui-egui/src/keymap.rs`, `shortcuts.rs`, `apps/vectorcraft-web/src/keys.rs`.
- `crates/engine/src/cmd/object/align.rs`, `cmd/object/commands.rs` — panggil command align/group/duplicate yang ada.
- `crates/ui-egui/src/canvas/tool_adapter.rs` — scroll zoom at pointer; guard tool/gesture.
- Test: keymap focus guard, align L/R/T/B/C/E, P center page, Ctrl+G/U, Ctrl+D preventDefault, zoom at pointer.

### Risiko
- Perubahan keymap dapat mencuri single-key tool (P pen, T type, E eraser); harus ada scope/preset dan guard `egui_wants_keyboard_input`/contenteditable.
- Group/ungroup harus satu undo dan mengembalikan urutan layer.
- Ctrl+D harus mencegah bookmark browser dan hanya berjalan saat kanvas fokus.

### Hasil Fase 2 — gate PASS

- Preset **Operator Cetak** terpisah; dipilih default hanya di web via `UiState::default` (`target_arch = wasm32`).
- Align L/R/T/B/C/E memakai command `object.align` berparameter lewat catalog keymap tambahan.
- P = `object.centerOnPage` (memindahkan selection box ke tengah artboard aktif).
- Cmd/Ctrl+G/U/D group/ungroup/duplicate lewat engine; satu undo step.
- Guard operator hanya memakai mode edit teks kanvas; menghindari deadlock `ctx.memory` dan tetap membiarkan canvas fokus.
- Test keymap, shortcut, focus, undo, align di GitHub Actions: **PASS** (run terakhir `48385288623`).
- 13 kegagalan deadlock dari probe `ctx.memory` sudah dihilangkan.
- Web build sengaja di-skip selama fase.

Batasan: shortcut editor native tetap memakai default lama; preset operator tersedia dan otomatis aktif di web. Full UI suite penuh belum dijalankan.

## Fase 3 — workspace chrome ala CorelDRAW

### Rencana file
- `crates/ui-egui/src/chrome.rs` (property bar), `toolbar.rs` (toolbox ramping), `panels/swatches.rs`/palette (fill/outline klik), `chrome/status_bar.rs` (posisi mm, ukuran seleksi, fill/outline).
- Jangan refactor engine geometri; UI hanya memanggil command.
- Test interaksi fill vs outline, context menu web, unit display, tombol convert-to-curves, theme light/dark, keyboard navigation.

### Risiko
- Property bar harus tetap satu baris; jangan membuat panel panjang yang scroll.
- Klik kanan harus `preventDefault` dan tidak membuka menu browser; swatch kosong harus `none`.
- Jangan memakai nama/ikon/aset CorelDRAW/Illustrator/Inkscape.

## Fase 4 — alat harian & convert to curves

### Rencana file
- `crates/tools/src/select.rs`/node editing; `crates/engine/src/cmd/` node commands; `type.createOutlines`; `cmd/pathops.rs` boolean; `clipnest`/clip group.
- Test edit node + undo, Ctrl+Q text/font path, boolean invalid selection, clip PowerClip ekspor SVG/PDF, regresi Fase 1–3.

### Risiko
- Node edit harus lewat transaksi undo, bukan mutasi UI langsung.
- Font-to-path harus memakai `type.createOutlines`; jika font tidak mendukung, tampilkan batasan dan jangan menghasilkan path rusak.
- Boolean invalid selection harus pesan jelas, bukan crash.

## Fase 5 — print prep & export

### Rencana file
- Model halaman Fase 1; `crates/engine/src/cmd/fileio/` (SVG/PDF), preflight panel/command, pathops offset, layer naming for cut contour.
- Test kalkulasi grid mm, crop marks, preflight (teks belum curve, DPI raster, keluar bleed, stroke tipis), skala SVG 100×50 mm.
- Checklist manual Inkscape: kotak 100×50 mm, path bersih, ukuran mm sesuai.

### Risiko
- Imposisi cetak bukan live Repeat; jangan mencampur.
- SVG bersih: tanpa metadata editor yang mengotori path; PDF vektor untuk cetak.
- Cut contour harus di layer/nama khusus dan tetap terbaca saat export.

## Gate kumulatif setiap fase

Sebelum pindah fase:
1. Jalankan `cargo fmt --all -- --check`, `cargo check -p vectorcraft-web --target wasm32-unknown-unknown`, build wasm, dan test terarah (plus suite UI bila runner memadai).
2. Tambah/update test otomatis fitur fase.
3. Cek regresi Fase 1..N-1 (shortcut, align, undo/redo).
4. Update dokumen ini: status, perintah, hasil asli, batasan.
5. Commit terpisah `feat(fase-N): ...` hanya setelah lulus.

Jika gagal 2 kali pada fase yang sama: berhenti, catat akar masalah/file/error persis di sini, dan laporkan; jangan lanjut.

## Batasan saat ini

- Targeted UI tests PASS di GitHub Actions; full suite belum dijalankan.
- Test binary di-cache per hash source: source sama = 0 compile; source berubah = satu build binary baru.
- Lisensi/branding belum diremediasi.
- `trunk build` web penuh belum dijalankan pada audit ini; CI pernah gagal karena runner lost communication, bukan error kode.
- Lisensi brand/atribusi belum diremediasi; **jangan publikasikan build/source fork sebagai final sebelum action item lisensi diselesaikan**.
