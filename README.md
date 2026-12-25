# kjsheet

Repositori resmi: <https://github.com/ilhamzaralheranda-jpg/kjsheet> · Unduhan rilis: <https://github.com/ilhamzaralheranda-jpg/kjsheet/releases>

kjsheet adalah aplikasi spreadsheet desktop berbahasa Indonesia yang berjalan
lokal/offline, dibangun dengan Rust di atas fork **GridCraft**
(MIT OR Apache-2.0). Antarmukanya familiar seperti Excel/WPS Sheet — ribbon,
formula bar, tab sheet, shortcut Excel — dengan identitas visual sendiri
"Kertas & Tinta" (chrome tinta biru malam, kanvas kertas hangat, aksen kunyit),
tanpa akun, tanpa iklan, dan tanpa tombol berbagi cloud: simpan lokal dan
ekspor PDF.

Versi saat ini **0.28.0** (24 Desember 2026). Tombol **Unduh Versi Terbaru** di aplikasi membuka halaman GitHub Releases di atas (dapat diganti di Pengaturan > Pembaruan).
Catatan pengembangan lengkap per versi ada di `CATATAN-PENGEMBANGAN.md`;
README upstream GridCraft disimpan sebagai `README-gridcraft-upstream.md`.

![Editor kjsheet](screenshots/kjsheet-editor-terang-1600.png)

## Fitur utama 0.28.0

- **Bahasa Indonesia + locale id-ID**: UI Bahasa Indonesia secara default
  (nama fungsi tetap Inggris, seperti `SUM`/`SUMIFS`), format Rp, tanggal
  `dd/mm/yyyy`, desimal koma dan ribuan titik, impor CSV titik koma.
- **Desain Kertas & Tinta**: tema terang/gelap, huruf Plus Jakarta Sans dan
  IBM Plex Mono tertanam, rail kiri dan Inspektur kanan yang berfungsi.
- **Tanda Tangan**: tab khusus sebelum Bantuan — tambah tanda tangan dengan
  menggambar, mengetik nama, atau dari gambar hasil pindai/foto; kelola
  perpustakaan tanda tangan lokal; sisipkan ke sel aktif. Ini tanda tangan
  gambar (PNG transparan), bukan tanda tangan digital bersertifikat.
- **Ganti Jendela** di header paling atas untuk berpindah antar dokumen yang
  terbuka. Tidak ada menu login/akun.
- **Data bar Excel 2010 (x14)** didukung: digambar di grid dan cetak/PDF,
  termasuk nilai negatif dan sumbu, dan tersimpan kembali saat file disimpan.
  Peringatan kompatibilitas saat membuka file tampil sebagai ringkasan kecil
  Bahasa Indonesia yang tidak menghalangi, bukan dialog modal.
- **Tempel gambar / tulisan saja**: Ctrl+C lalu Ctrl+V menempel pilihan
  sebagai gambar melayang (setia pada teks, warna, garis, format angka, dan
  data bar; bisa digeser/diubah ukuran/undo dan tersimpan di XLSX);
  Ctrl+Shift+V menempel tulisan/nilai saja tanpa rumus dan format.
  Ctrl+Alt+V (Tempel Khusus) tetap menyediakan tempel lengkap ala Excel, dan
  ada sakelar di Pengaturan untuk mengembalikan Ctrl+V standar.
  Di Windows, salinan juga masuk clipboard sistem sebagai gambar + teks.
- **File besar**: membuka workbook memakai nilai tersimpan di file seperti
  Excel (bukan hitung ulang penuh), graf dependensi dibangun di latar
  belakang, overlay loading hanya bila membuka melewati 400 ms, dan jalur
  Enter dioptimalkan agar input data terasa seketika.
- **Mesin spreadsheet GridCraft**: 500+ fungsi worksheet, dynamic array,
  PivotTable, bagan, conditional formatting, validasi data, cetak/PDF,
  baca/tulis XLSX, CSV/TSV, baca XLS lama, impor nilai XLSB/ODS.
- **Template remedial Indonesia** (kolom update U–Z + DASHBOARD formula
  hidup) dan contoh fiktif di folder `contoh/`.
- **AI Assistant tersembunyi secara default**: hanya diaktifkan lewat
  Pengaturan dengan API key milik pengguna sendiri. Saat ini belum berfungsi
  dan kunci tidak disimpan; tidak ada akun AI bawaan.

## Cara build dari source

Prasyarat:

- Rust **1.95** (edition 2024) lewat [rustup](https://rustup.rs), beserta
  komponen standar. Di Linux perlu pustaka sistem GUI biasa (X11/Wayland,
  fontconfig, dsb. sesuai distro); di Windows perlu toolchain MSVC
  (Visual Studio Build Tools) atau GNU.
- Koneksi internet pada build pertama untuk mengunduh dependensi dari
  crates.io dan repositori git berikut (revisi terpin di
  `Cargo.toml`/`Cargo.lock`):

  | Repositori git | Revisi terpin |
  |---|---|
  | `storytold/craft-libs` | `d525cf04982a102cd219b437c96f4823b831d436` |
  | `storytold/egui` | `2bb73d8a200c75634e547460124e6ed1b280547f` |
  | `storytold/winit` | `60d49bec0ab21a0f085dd0f89587771d42fdeda4` |
  | `storytold/craft-ai-integrations` | `d94a3593adcff504eaaad9e5aee4c84fd2f07a72` |
  | `storytold/winprint.rs` | `ec99944368d268c88e65fa9372312e7d89b3db2a` dan `74f630be45b711594abf990c76f9c5fac0d61b00` |

Perintah:

```bash
# build aplikasi desktop (debug)
cargo build -p gridcraft

# jalankan
cargo run -p gridcraft -- --version   # kjsheet 0.28.0
cargo run -p gridcraft -- --sample remedial

# build rilis
cargo build --release -p gridcraft

# test per crate, contoh:
cargo test -p gridcraft-ui-egui --lib
cargo test -p gridcraft-engine
```

Catatan:

- Nama paket/binary internal masih `gridcraft` (warisan upstream); nama
  produk yang tampil ke pengguna adalah kjsheet.
- Build pertama lama (workspace besar, ±900 file Rust) dan butuh RAM/disk
  yang cukup; gunakan `-j` sesuai jumlah core bila perlu.
- Paket installer Windows/Linux dibuat dengan skrip di
  `packaging/ilhamzarsheet/` (NSIS untuk installer Windows; lihat
  `CATATAN-PENGEMBANGAN.md` untuk detail dan batasnya). Installer hasil
  build proyek ini belum ditandatangani digital, jadi Windows SmartScreen
  mungkin memperingatkan.
- Screenshot aplikasi tanpa membuka jendela:
  `cargo run -p gridcraft-ui-egui --example snapshot -- --sample remedial out.png`

## Struktur folder

| Folder | Isi |
|---|---|
| `apps/` | Aplikasi desktop (`gridcraft`), CLI/headless + MCP (`gridcraft-cli`), web/WASM (`gridcraft-web`) |
| `crates/` | Mesin dan UI: `core`, `numfmt`, `formula`, `functions`, `model`, `calc`, `xlsx`, `chart`, `engine`, `ui-egui`, `pdf`, `mcp`, `dax`, `math`, `sandbox` |
| `assets/` | Logo/ikon kjsheet (karya orisinal proyek) dan font tertanam + lisensinya |
| `contoh/` | Contoh dan template fiktif (remedial, data bar, pivot) |
| `docs/` | Dokumentasi arsitektur, paritas fitur, desain Kertas & Tinta, pemetaan token Astryx |
| `packaging/` | Skrip paket/installer Windows dan Linux |
| `tools/` | Generator katalog Bahasa Indonesia dan pembuat contoh |
| `vendor/` | Dependensi yang di-vendor: `hayro-syntax`/`hayro-jbig2` (patch crates-io) dan token Astryx (`vendor/astryx/tokens.json`; node_modules tidak disertakan) |
| `screenshots/` | Beberapa screenshot resmi kjsheet (data fiktif) |
| `xtask/` | Tugas build/pemeriksaan workspace |

## Lisensi dan atribusi

- Kode kjsheet/GridCraft: **MIT OR Apache-2.0** — lihat `LICENSE-MIT`,
  `LICENSE-APACHE`, `NOTICE`, dan `ATTRIBUTION.md`. Atribusi upstream wajib
  dipertahankan. Nama/logo ArtCraft dan GridCraft adalah merek pemiliknya
  dan tidak dipakai sebagai merek kjsheet; logo kjsheet adalah karya
  orisinal proyek ini.
- Token design system Astryx (Meta): MIT — lihat
  `vendor/astryx/LICENSE-astryx` dan `docs/astryx-token-mapping.md`.
- Font Plus Jakarta Sans dan IBM Plex Mono: SIL Open Font License 1.1 —
  lisensi ada di `assets/fonts/`.
- Dependensi lain mengikuti lisensi masing-masing; inventaris audit
  lisensi per dependensi ada di `docs/LISENSI-DEPENDENSI.md` (termasuk
  paket MPL-2.0/BSL-1.0 dan yang lisensinya belum terbaca dari metadata
  lokal).
- Fitur yang terinspirasi WPS Sheet dibuat clean-room dari dokumentasi
  publik; tidak ada kode/aset WPS yang disalin atau dibedah.

## Status dan batas jujur

- kjsheet masih **alpha** (fork dari GridCraft yang oleh upstream dinilai
  ±50% siap untuk kerja nyata). Fidelitas XLSX pada file dunia nyata,
  workbook sangat besar, dan hitung ulang satu thread masih punya batas.
- Sebagian dialog dalam/panel masih fallback Bahasa Inggris.
- AI Assistant belum berfungsi (menunggu penyimpanan kunci di keychain OS
  dan pratinjau perubahan).
- Nama "kjsheet" belum terdaftar merek; ada produk spreadsheet lain bernama
  mirip (kSheet). Cek merek/domain sebelum distribusi publik.
- Repositori ini tidak berisi data pengguna, workbook asli, kredensial,
  hasil build, atau toolchain — hanya source, aset, dokumentasi, dan contoh
  fiktif.
