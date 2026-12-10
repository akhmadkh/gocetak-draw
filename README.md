# gocetak Vector

gocetak Vector adalah editor vektor berbasis web untuk alur produksi cetak, dibangun dari fork VectorCraft.

> gocetak Vector adalah versi modifikasi berdasarkan **VectorCraft** oleh **ArtCraft team**. Proyek ini tidak berafiliasi dengan, tidak disponsori oleh, dan tidak didukung secara resmi oleh ArtCraft.

## Fokus

- Layout cetak: mm/cm, halaman/bleed, preset media.
- Alur operator: align, group, nudge, fill/outline, palet, status bar.
- Produksi: node edit, convert-to-curves, boolean, clip, step-and-repeat, cut contour, preflight, PDF vektor, SVG bersih.
- Target jangka panjang: alur operator percetakan yang sederhana dan terintegrasi dengan gocetak.

## Dokumentasi

- [Audit Fase 0](docs/gocetak-audit.md)
- [Rencana fase](docs/gocetak-plan.md)
- [Panduan development](docs/development.md)
- [Atribusi aset](ASSETS.md)

## Build dan cek

```bash
cargo fmt --all -- --check
cargo check -p vectorcraft-web --target wasm32-unknown-unknown
cargo test -p vectorcraft-doc --lib --release
```

Build web penuh menggunakan Trunk dari `apps/vectorcraft-web`:

```bash
cd apps/vectorcraft-web
trunk build --release
```

## Lisensi dan atribusi

Kode ini dilisensikan di bawah **MIT OR Apache-2.0**, sesuai pilihan Anda.
Copyright (c) 2026 ArtCraft Team dan kontributor VectorCraft.

Notice upstream wajib dipertahankan:

- [LICENSE-MIT](LICENSE-MIT)
- [LICENSE-APACHE](LICENSE-APACHE)
- [NOTICE](NOTICE)
- [ASSETS.md](ASSETS.md)
- [licenses/](licenses/)

Lihat juga [NOTICE-gocetak.md](NOTICE-gocetak.md) untuk atribusi fork ini.

**ArtCraft Marks** (nama, wordmark, dan logo ArtCraft) tidak digunakan sebagai branding proyek ini dan telah dihapus dari dokumentasi fork. Aset pihak ketiga tetap membawa lisensi masing-masing. Ikon aplikasi runtime web memakai aset gocetak; penggantian ikon desktop upstream adalah pekerjaan branding lanjutan, bukan penggunaan mark ArtCraft.
