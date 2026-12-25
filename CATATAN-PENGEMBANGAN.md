# kjsheet — prototipe Fase 1

Aplikasi spreadsheet Rust lokal/offline untuk remedial dan operasional, dibangun di atas
fork GridCraft (MIT OR Apache-2.0; lihat `LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`,
`ATTRIBUTION.md` — merek ArtCraft tidak dipakai; logo kjsheet adalah karya orisinal proyek ini;
README upstream disimpan sebagai `README-gridcraft-upstream.md`). Antarmuka mengikuti pola
Excel/WPS yang familiar dengan token design system Astryx dari Meta (lihat 0.22.0), tanpa akun, tanpa iklan, dan tanpa tombol Share cloud
(Save lokal + Export PDF). Pembaruan sederhana atas keputusan Ilham: Bantuan > Periksa
Pembaruan menampilkan versi terpasang dan tombol Unduh Versi Terbaru yang membuka halaman
GitHub Releases proyek (lihat bagian 0.21.0). AI Assistant
**tersembunyi secara default**: hanya muncul bila diaktifkan di Settings dengan API key
milik pengguna sendiri; prototipe ini tidak menyimpan kunci dan tidak melakukan panggilan
jaringan AI.

> Status: irisan pertama Fase 1 yang terverifikasi. Fase 1 penuh diperkirakan 1–2 minggu;
> tabel di bawah membedakan yang selesai, sebagian, dan belum.

## Build & run (terkandung, tanpa sudo)

Toolchain Rust 1.95 terpasang di dalam folder ini (`.rustup/`, `.cargo-home/`):

```bash
cd <folder proyek>
export RUSTUP_HOME=$PWD/.rustup CARGO_HOME=$PWD/.cargo-home \
       CARGO_TARGET_DIR=$PWD/target PATH=$PWD/.cargo-home/bin:$PATH
cargo build -p gridcraft -j2          # binary: target/debug/gridcraft (204 MB, dev+optimized)
./target/debug/gridcraft --version    # kjsheet 0.28.0
./target/debug/gridcraft --sample remedial
```

Build asli GridCraft sebelum perubahan: `cargo build -p gridcraft -j2`, 43m45s, exit 0
(log: `build-original.log`). Build IlhamzarSheet: exit 0 (log: `build-ilhamzarsheet.log`,
`build-app.log`); peringatan hanya patch egui yang tidak terpakai dari upstream.

Screenshot aplikasi sungguhan (render offscreen wgpu/lavapipe, bukan mockup):

```bash
cargo build -p gridcraft-ui-egui --example snapshot -j2
VK_ICD_FILENAMES=$PWD/.syslibs/lvp_icd.json ./target/debug/examples/snapshot \
  --sample remedial --size 1600x900 --scale 1 screenshots/editor-remedial.png
VK_ICD_FILENAMES=$PWD/.syslibs/lvp_icd.json ./target/debug/examples/snapshot \
  --sample remedial --backstage home --size 1600x900 --scale 1 screenshots/beranda.png
```

Catatan VM ini: tidak ada driver Vulkan/EGL dan `libxkbcommon-x11` hilang, jadi screenshot
memakai Mesa lavapipe yang diekstrak terkandung di `.syslibs/` (bukan bagian aplikasi).
Di komputer normal dengan GPU/driver biasa, binary berjalan tanpa itu.

## Status kriteria Fase 1

| Kriteria | Status | Bukti / catatan |
|---|---|---|
| Build asli GridCraft lulus | Selesai | exit 0, 43m45s, `-j2`, Rust 1.95 terkandung |
| Aplikasi berjalan + screenshot sungguhan | Selesai | `screenshots/editor-remedial.png`, `screenshots/beranda.png` (render aplikasi, bukan mockup) |
| Rebrand IlhamzarSheet + logo izs | Selesai | nama/judul/versi, ikon `assets/app-icon/ilhamzarsheet-*.png`, app id `id.ilhamzar.sheet` |
| Tema token Meta `#0064e0` | Selesai | accent/accent_dark/accent_soft di `crates/ui-egui/src/theme.rs` |
| Update tanpa ArtCraft | Selesai | cek otomatis/startup mati; Bantuan > Periksa Pembaruan membuka halaman GitHub Releases proyek (dapat diubah di Pengaturan > Pembaruan) |
| Editor familiar (File–Home–Insert–Draw–Page Layout–Formulas–Data–Review–View–Automate–Help) | Selesai | tab Help baru; ribbon Home berkelompok, Name Box/formula bar, tab sheet, status bar dari upstream |
| Tanpa tab/panel Assistant | Selesai | tidak ada tab/panel AI secara default |
| Beranda profesional | Selesai (irisan ini) | judul + Workbook Baru/Buka File + strip shortcut + galeri templat + tabel Terakhir Dibuka lengkap: kolom Nama/Lokasi/Terakhir Diubah/Ukuran dari metadata berkas sungguhan, ikon berkas, pin/sematkan (tersimpan di prefs, perintah `ui.pinRecentFile`), menu overflow per baris (Buka/Sematkan-Lepas/Hapus dari daftar), filter tab Semua/Disematkan (tanpa Dibagikan: aplikasi lokal tanpa akun), tanggal Indonesia (21 Des 2026, 06.14), ukuran koma desimal (6,1 KB), berkas hilang tampil redup "Tidak tersedia" tanpa crash; bukti `screenshots/beranda-id.png` |
| Template remedial Indonesia kolom U–Z | Selesai | sample `remedial`: Sheet0 (U TGL PLN, V NOMINAL, W PENANGAN, X UNIT, Y STATUS, Z historis) + DASHBOARD KPI formula hidup, data fiktif |
| Impor CSV locale Indonesia | Selesai | region `id-ID` baru; titik koma, desimal koma, titik ribuan, Rp, `dd/mm/yyyy`; test `indonesian_csv_reads_with_id_id_region` lulus; contoh `contoh/remedial-contoh.csv` |
| Settings > AI Assistant off, API key bertopeng | Selesai (prototipe) | toggle off default, provider/model, field password; kunci tidak disimpan (`serde(skip)`), tombol Test nonaktif, tanpa jaringan |
| Buka/simpan XLSX contoh | Selesai | buka `contoh/remedial-contoh.xlsx` terverifikasi via render; template disimpan ke `contoh/template-remedial.xlsx` dan terbaca kembali (Sheet0+DASHBOARD, formula KPI utuh) |
| Multi-dokumen tabs | Sebagian | perilaku upstream ada; belum diverifikasi visual di irisan ini |
| Bahasa UI Indonesia | Sebagian besar permukaan utama | katalog `crates/ui-egui/src/i18n/id.rs` (899 entri, generator `tools/id_translations.py`) di atas infrastruktur i18n upstream (kunci Inggris, fallback Inggris); default aplikasi desktop Bahasa Indonesia, bisa diganti di Pengaturan > Bahasa antarmuka; tercakup Beranda/sidebar Berkas, galeri templat, Terakhir Dibuka, tab ribbon Berkas–Bantuan (Otomatisasi untuk Automate), perintah ribbon Beranda/Sisipkan/Rumus/Data/Tinjau/Tampilan yang terlihat, title bar, status bar (Siap, Rata-rata/Jumlah/Total), Pengaturan termasuk Asisten AI, dialog simpan-perubahan; nama fungsi tetap Inggris (SUM, SUMIFS). Belum: dialog dalam yang lebih dalam, panel pivot/bagan, menu konteks grid sebagian, bantuan fungsi — masih fallback Inggris |
| AI berfungsi (formula/assistant) | Belum | sengaja: menunggu desain keychain + diff preview/undo (Fase 3) |
| Merek/domain kjsheet | Belum | nama kjsheet belum dicek merek/domain; cek trademark/domain wajib sebelum distribusi publik |

## Test yang dijalankan

- `cargo test -p gridcraft-core region` — 12 lulus (termasuk region id-ID baru).
- `cargo test -p gridcraft-xlsx indonesian_csv` — 1 lulus.
- `cargo test -p gridcraft-ui-egui --lib` — 466 lulus, 2 gagal yang sudah ada sejak irisan
  pertama akibat keputusan produk: `conditional_number_format_reaches_the_cell_text`
  mengharapkan `3.00` tetapi region bawaan id-ID menampilkan `3,00`, dan
  `manual_update_check_links_open_through_the_host` menguji cek update manual yang sengaja
  dimatikan. Keduanya tidak dilemahkan; perlu keputusan apakah tes upstream disesuaikan.
- `cargo clippy` belum dijalankan: komponen clippy tidak terpasang di toolchain terkandung.
- Suite penuh (±6.384 test upstream) belum dijalankan; RAM VM terbatas.

## Batas jujur

- Ini fork alpha GridCraft (±50% siap menurut upstream): fidelitas XLSX dunia nyata,
  workbook sangat besar, dan recalculation satu thread masih batas upstream.
- Input tanggal diketik di sel masih mengikuti parser kanonik upstream; template memakai
  serial Excel agar tanggal contoh tepat, dan impor CSV sudah day-first untuk id-ID.
- Kunci API belum disimpan di keychain OS; field Settings hanya draf sesi.
- Paket rilis pertama dibuat 21 Des 2026 (lihat bagian Paket rilis di bawah);
  installer belum ditandatangani digital.

## Perbaikan 0.20.1 dari uji Windows 11 Ilham (21 Des 2026)

Ilham menginstal 0.20.0 di Windows 11 dan melaporkan tombol minimize/maximize/close
tidak terlihat saat workbook baru, antarmuka tampil Bahasa Inggris, dan header perlu
dirapikan. Akar masalah dan perbaikannya:

- **Tombol jendela**: di Windows aplikasi memakai dekorasi native di atas title bar
  kustomnya sendiri; tombol caption native tampil nyaris hitam di title bar native gelap
  sementara konten terang, sehingga terlihat hilang (dan ada dua title bar bertumpuk).
  Jendela anak workbook baru juga dipaksa dekorasi native oleh driver viewport.
  Sekarang Windows seperti Linux: jendela frameless, title bar aplikasi menggambar
  minimize/maximize-restore/close sendiri di paling kanan dengan kontras tema aplikasi,
  untuk jendela awal maupun workbook baru. Konsekuensi: hover snap-layout Windows 11 pada
  tombol maximize tidak ada (kontrol kustom); snap lewat seret tepi/Win+panah tetap urusan
  Windows. `GRIDCRAFT_SYSTEM_TITLEBAR=1` mengembalikan frame sistem.
- **Bahasa default**: folder prefs masih folder upstream (`%APPDATA%\GridCraft`), sehingga
  `ui.json` lama dari GridCraft/ArtCraft berbahasa Inggris ikut terbaca. Folder prefs kini
  milik IlhamzarSheet sendiri (`%APPDATA%\IlhamzarSheet`, Linux `~/.config/ilhamzarsheet`),
  instalasi baru default Bahasa Indonesia, dan pilihan bahasa tersimpan pengguna tetap
  menang dan tidak ditimpa. Catatan: daftar Terakhir Dibuka dari folder lama tidak dimigrasi.
- **Header dirapikan** ala Excel/WPS: logo izs hijau + Quick Access Toolbar (Beranda, Simpan,
  Urungkan, Ulangi, dropdown kustomisasi) di kiri, Simpan Otomatis dengan status
  Aktif/Nonaktif, judul dokumen di tengah (elipsis + tooltip nama penuh dan status belum
  tersimpan), kanan Cari, tombol Simpan, lalu minimize/maximize/close. Ikon tema/komentar
  yang tidak jelas dipindah ke dropdown kustomisasi dengan label Indonesia.
  Bukti render aplikasi: `screenshots/header-0.20.1.png`.
- Uji ulang tetap di Windows 11 Ilham: instal 0.20.1 di atas 0.20.0, buka workbook baru
  dan berkas xlsx, cek tombol jendela, bahasa, dan header.

## Perbaikan 0.21.0 dari screenshot Windows 11 Ilham (21 Des 2026)

Dari dialog Tentang dan 4 screenshot berkas pivot sungguhan (1.049.919 sel) Ilham:
"tampilan tentang, hapus terkait artcraft", menu perlu diperbaiki, logo jangan IZ,
pivot kurang menarik, dropdown filter pivot tidak memunculkan pilihan, dan menu update
langsung di aplikasi terinstal. Keputusan lanjutan Ilham soal update: "juga untuk update
arahkan link download saja".

- **Tentang baru**: tab Tentang/Kontributor/Lisensi Bahasa Indonesia, logo izs hijau,
  versi dinamis dari versi aplikasi (0.21.0), deskripsi Indonesia, tombol Periksa
  Pembaruan. Tab Models upstream dihapus. Tidak ada "Part of ArtCraft", tautan
  getartcraft, atau Discord.
- **Sapuan branding**: ±93 string terlihat pengguna diganti dari ArtCraft/GridCraft
  menjadi IlhamzarSheet (UI, dialog, bantuan, menu native, installer/wizard, shortcut,
  entri Apps, VERSIONINFO, README paket, metadata PDF/XLSX, pesan engine/MCP/CLI).
  Atribusi hukum tetap utuh di `LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`,
  `ATTRIBUTION.md`; tab Lisensi menyebut komponen open-source MIT OR Apache-2.0 secara
  faktual tanpa branding/tautan promosi.
- **Logo baru izs**: vektor orisinal `assets/app-icon/ilhamzarsheet.svg` — kotak membulat
  gradasi hijau spreadsheet, buku/workbook terbuka putih bergaris grid, monogram "izs"
  putih. PNG 512/256/128 + ICO multi-ukuran (16–256) dipakai di exe, installer,
  shortcut, taskbar, header, dan Tentang. Logo IZ biru lama tidak dipakai lagi.
  Bukti: `screenshots/logo-izs.png`, `screenshots/header-0.21.0.png`,
  `screenshots/tentang-0.21.0.png`.
- **Statistik Workbook**: JSON mentah Inggris diganti kartu Indonesia Lembar aktif +
  Workbook (Sel berisi data format ribuan Indonesia, Rumus, Tabel, Bagan, Komentar,
  Nama terdefinisi, Akhir lembar, Jumlah lembar). Bukti:
  `screenshots/statistik-0.21.0.png`.
- **Pivot lebih menarik**: header berwarna tegas, banded rows, subtotal/total tegas
  dengan garis, indentasi hierarki, angka rata kanan berkelompok ribuan menurut region
  (2.000.000), garis pemisah halus, label filter jelas. Nilai/hasil pivot tidak diubah.
  Bukti: `screenshots/pivot-0.21.0.png` (data fiktif `contoh/pivot-contoh.csv`).
- **Bug dropdown filter pivot diperbaiki**: akar masalahnya sel nilai filter laporan
  pivot tidak pernah digambar tombolnya dan kliknya tidak ditangani (tombol filter
  hanya untuk autofilter/tabel). Sekarang panah pada sel filter dan header label
  membuka daftar nilai unik lengkap (perintah query baru `pivot.items`) dengan
  checkbox, (Pilih Semua), pencarian bila banyak, OK/Batal Bahasa Indonesia, diterapkan
  lewat `pivot.filter`. Bukti dropdown terbuka: `screenshots/pivot-filter-0.21.0.png`;
  test pivot engine 99 lulus (1 gagal lama akibat format tanggal id-ID, lihat Test).
- **Menu update sederhana**: Bantuan > Periksa Pembaruan (juga tombol di Tentang dan
  Pengaturan > Pembaruan) menampilkan versi terpasang dan tombol **Unduh Versi
  Terbaru** yang membuka tautan unduhan di browser. Tautan bawaan adalah halaman GitHub Releases proyek
  (https://github.com/ilhamzaralheranda-jpg/kjsheet/releases), tetap
  sama untuk rilis berikutnya dan dapat diubah di Pengaturan > Pembaruan. Tidak ada
  pemeriksaan versi otomatis/manifes dan aplikasi tidak mengganti dirinya sendiri;
  installer terbaru diunduh dan dijalankan manual dari halaman itu. Bukti:
  `screenshots/periksa-pembaruan-0.21.0.png`.
- Uji ulang tetap di Windows 11 Ilham: instal 0.21.0 di atas versi lama, cek logo,
  Tentang, Statistik, pivot + dropdown filternya pada berkas sungguhannya, dan tombol
  Unduh Versi Terbaru.

## Perbaikan 0.21.1 performa + popup filter (21 Des 2026)

Ilham menguji 0.21.0 di Windows 11 dengan workbook besar dan melaporkan: hide/unhide
Not Responding, menu filter Not Responding, hapus lama, tambah sheet lama, membuka file
perlu loading, baris header tabel tiba-tiba sangat tinggi ("ada tabel tiba tiba besar
sendiri"), dan popup filter kasar campur bahasa ("tombol tombol menu seperti ini di
perhalus, tipe tulisan di perlengkap"). Akar masalah dan perbaikannya:

- **Hide/unhide/filter/grouping/ukuran baris**: semuanya ditandai `structural`, yang
  berarti hitung ulang seluruh workbook (bangun ulang graf dependensi + evaluasi semua
  rumus) hanya karena visibilitas baris berubah. Sekarang ada jalur
  `visibility_changed`: Calc mengindeks rumus yang membaca visibilitas
  (SUBTOTAL/AGGREGATE, termasuk lewat defined name) dan hanya rumus itu + dependennya
  yang dihitung ulang. Nilai SUBTOTAL tetap benar (test regresi lama + baru).
- **Tambah sheet**: sheet kosong baru juga memicu hitung ulang penuh dan guard
  defined-names membandingkan puluhan ribu definisi. Sekarang graf dependensi digeser
  indeksnya (`Calc::sheet_inserted`) tanpa evaluasi, dan guard nama hanya diambil bila
  ada nama scoped yang benar-benar bergeser.
- **Hapus/sisip baris-kolom**: tiga lapis O(workbook) bertumpuk — tulis ulang referensi
  mem-parse+print semua defined name dan meng-clone pohon setiap rumus, lalu hitung
  ulang penuh. Sekarang rewrite hanya membangun ulang referensi yang benar-benar
  berubah (`adjust_if_changed` + parse tersimpan defined name), graf digeser mengikuti
  garis (`Calc::lines_edited`), dan hanya rumus yang membaca garis yang diedit
  (rentang membesar/menyusut/#REF!) yang dihitung ulang. Defined names juga kini
  shared copy-on-write, jadi clone workbook per commit tidak lagi menyalin puluhan
  ribu nama.
- **Menu filter autofilter**: daftar nilai memformat setiap baris (bukan per nilai
  unik), di-clone tiga kali per frame, pencarian me-lowercase semua label per frame,
  dan daftar checkbox di-layout seluruhnya. Sekarang: dedup sebelum formatting di
  engine, cache pilihan per (dokumen, revisi, sheet, kolom), indeks pencarian
  ter-cache, daftar virtual (`show_rows`), dan instalasi autofilter tabel tidak lagi
  menjalankan `data.filter` dua kali / memutasi sheet langsung. Popup pivot tidak lagi
  mematerialisasi seluruh sumber pivot — hanya kolom field-nya yang dibaca, dan
  dedup item sebelum formatting.
- **Popup filter diperhalus** (autofilter + pivot konsisten): Bahasa Indonesia lengkap
  (Urutkan A ke Z/Z ke A, Cari, (Pilih Semua), (Kosong), Hapus Filter, Terapkan,
  Batal/OK), hierarki tipografi judul/isi/keterangan, sudut membulat, bayangan lembut,
  hitungan "x dari y terpilih", tombol utama hijau izs dan tombol sekunder tenang.
  Bahasa desain yang sama untuk menu konteks kolom/baris/sel/objek; Unhide menjadi
  "Tampilkan Kembali" dan item konteks lain yang masih Inggris diterjemahkan
  (katalog Indonesia 899 → 927 entri).
- **Loading saat membuka file besar** (>1 MB): baca/parse/hitung pertama berjalan di
  thread latar (`prepare_open`/`attach_open` di engine), overlay profesional tampil
  (logo izs, nama file, tahap Membaca file…/Menghitung rumus…/Menyiapkan tampilan…,
  progress bar hijau izs), jendela tidak Not Responding, dan workbook langsung
  responsif begitu tampil karena pekerjaan berat selesai selama loading. File kecil
  tetap dibuka sinkron tanpa kedipan loading. Perintah berat (hapus baris/kolom,
  terapkan filter, urutkan) pada workbook besar antre di belakang satu frame
  indikator sibuk "Memproses…".
- **Baris header tiba-tiba besar**: dua sebab. (1) Saat membuka file, tinggi baris
  tersimpan non-custom dari XLSX di-fit ulang dengan metrik teks perkiraan kami dan
  boleh tumbuh — sekarang tinggi dari file dihormati persis, auto-fit impor hanya
  untuk baris tanpa tinggi tersimpan. (2) Sel wrap di kolom tersembunyi diukur dengan
  lebar kolom 0, sehingga teks dihitung ratusan baris dan tinggi baris meledak ke
  batas 409 pt saat sel lain di baris itu diedit — konten tak terlihat kini tidak
  menggerakkan tinggi baris. Test regresi untuk keduanya.
- **Astryx**: Ilham menyetujui install terkandung + penerapan token Astryx
  (github.com/meta/astryx, MIT) untuk 0.21.1, tetapi pemeriksaan risiko eksekusi
  sistem menghentikan langkah itu sebelum clone/install apa pun dan meminta
  persetujuan eksplisit melewati peringatan tersebut. Jadi 0.21.1 belum memasang
  Astryx dan tidak mengklaim tokennya; gaya popup/dialog di atas adalah token
  Meta-standard + hijau izs yang ditulis sendiri di Rust/egui (token `brand`,
  `popup_frame`, `menu_frame`, tombol utama/sekunder di `crates/ui-egui/src/theme.rs`).
  Aplikasi tetap Rust native, bukan React/webview. Folder `vendor/astryx/` masih
  kosong menunggu persetujuan melewati peringatan itu.
- **Benchmark** (workbook sintetis fiktif `crates/engine/examples/perf_big.rs`:
  100.000 baris data × 10 kolom ≈ 1.000.014 sel, ±400 ribu rumus, 40.000 defined
  names, autofilter, SUBTOTAL; release, median 3x, VM bersama 1,5 CPU — angka
  indikatif, bukan janji di Windows 11 Ilham):
  buka file 5,9 dtk → 4,4 dtk (kini di thread latar di belakang loading);
  hide kolom 1,7 dtk → 35 ms; unhide kolom 1,8 dtk → 30 ms; hide baris 1,6 dtk →
  32 ms (sisa waktu = evaluasi SUBTOTAL atas rentang 1 juta baris);
  daftar nilai filter 110 ms → 35 ms (dan ter-cache saat dibuka lagi);
  terapkan filter 1,3 dtk → 97 ms; hapus baris tengah 1,7 dtk → 0,69 dtk;
  hapus kolom yang dirujuk 100 ribu rumus 1,6 dtk → 0,83 dtk (100 ribu rumus itu
  memang harus menjadi #REF!); tambah sheet 1,2 dtk → 9 ms;
  hapus isi 10 ribu sel 142 ms → 139 ms (dependennya memang dihitung ulang);
  edit satu sel 67 ms → 61 ms (dependen SUM/SUBTOTAL rentang penuh).
  Sel yang dihitung ulang per operasi turun dari 400.002 menjadi 1–2 untuk
  hide/unhide/filter/tambah sheet/hapus baris.
- Batas jujur: membuka workbook 1 juta sel tetap butuh waktu parse+hitung (loading
  membuatnya tidak terlihat macet, bukan instan); hapus kolom/baris pada workbook
  sangat padat rumus tetap memindai referensi untuk menemukan yang berubah;
  installer belum ditandatangani (SmartScreen mungkin memperingatkan); uji ulang
  tetap di Windows 11 Ilham dengan workbook sungguhannya.

## Rilis 0.22.0 — token Astryx resmi (22 Des 2026)

Ilham menyetujui eksplisit melanjutkan install Astryx terkandung melewati peringatan
risiko eksekusi. Astryx (github.com/meta/astryx, design system Meta, MIT, beta,
React 19 + StyleX) diinstall terkandung di `vendor/astryx/` sebagai referensi token:
`@astryxdesign/core@0.7.32` + `@astryxdesign/theme-neutral@0.7.32` via
`npm install --ignore-scripts` (script `postinstall` core/cli diperiksa dan TIDAK
dijalankan; CLI tidak dipasang karena berat dan tidak dibutuhkan untuk token; tanpa
sudo/kredensial/install global). 288 token efektif diekstrak ke
`vendor/astryx/tokens.json`; pemetaan lengkap di `docs/astryx-token-mapping.md`.

Yang diterapkan ke UI Rust/egui (`crates/ui-egui/src/theme.rs`), menggantikan token
Meta-standard buatan sendiri di 0.21.1:

- **Warna neutral Astryx**: body `#f1f1f1`/`#1b1b1b`, surface `#ffffff`/`#262626`,
  text-secondary `#474747`/`#9e9e9e`, text-disabled `#919191`/`#525252`,
  border-emphasized/control `#d4d4d4`/`#525252`, hover/pressed overlay 5%/10%
  (versi solid), error `#c9303a`/`#ff705d`, warning `#ffce2f`, shadow-med.
- **Aksen**: biru core Astryx `#0064e0` (light; dark info `#6d9cfe`) tetap aksen,
  hijau izs tetap warna aksi utama (tombol primer, progress loading) — aksen nyaris
  hitam theme-neutral tidak dipakai.
- **Radius/spacing/kontrol**: radius inner 6 / element 8 / container 12, spacing
  basis 4px, tinggi kontrol 28 (sm) di luar ribbon dan 32 (md) tombol primer/
  sekunder, padding tombol 12×6, tipografi chrome 13px / supporting 12px /
  heading 20px (skala Astryx disesuaikan kepadatan spreadsheet).
- **Visuals egui lengkap**: fill/stroke widget inactive/hovered/active/open,
  window stroke/shadow, kursor teks aksen 2px, faint/code/warn/error colour —
  checkbox, radio, combo box, TextEdit, tombol polos dan tooltip kini satu bahasa
  desain. Popup filter autofilter+pivot, menu konteks, dialog (Tentang, Statistik,
  Periksa Pembaruan tombol primer hijau, Pengaturan), loading, toast, header/ribbon
  dan Beranda memakai token yang sama. Bahasa Indonesia, logo izs, dan performa
  0.21.1 dipertahankan (jalur render tidak diubah; test UI 466 lulus, 1 gagal lama
  id-ID `3,00` vs `3.00`; test kontras WCAG lulus kedua tema).
- **Atribusi**: baris Astryx (MIT) di `ATTRIBUTION.md` yang ikut paket; tab Lisensi
  dialog Tentang menyebutnya. Nama/logo Meta/Astryx tidak dipakai sebagai branding.
  Komponen React Astryx tidak diimpor — yang dipakai token + pola komponennya,
  diterapkan di Rust; aplikasi tetap Rust native, bukan webview.
- Drift versi diperbaiki: `installer.nsi` (APPVERSION kini diteruskan
  `build-paket.sh`, VIProductVersion mengikuti) dan README paket kini 0.22.0.
- Bukti screenshot data fiktif: `screenshots/beranda-0.22.0.png`,
  `editor-0.22.0.png`, `filter-popup-0.22.0.png`, `filter-popup-gelap-0.22.0.png`,
  `menu-konteks-0.22.0.png`, `periksa-pembaruan-0.22.0.png`, `tentang-0.22.0.png`,
  `pengaturan-0.22.0.png`, `loading-0.22.0.png`.

## Rilis 0.23.0 — membuka file besar lebih cepat + smooth (22 Des 2026)

Ilham mencoba 0.22.0 di Windows 11: membuka file besar masih lemot, dan loading
diminta dipercepat atau tidak dipakai bila tidak berguna. Domain/merek/GitHub/
template ditunda, fokus fitur/performa. Diagnosis per tahap pada dua workbook
sintetis fiktif (`crates/engine/examples/perf_open.rs`, median 3x, release, VM
bersama 1,5 CPU — indikatif, bukan janji Windows): varian "ilham" 1.000.014 sel/
±400 ribu rumus/40.000 defined names (XLSX 8,06 MB) dan varian "excel" 935.098
sel, shared strings besar, ±48 kombinasi style, merged/CF/validation/freeze/
autofilter, 5 sheet, PivotTable (XLSX 12,75 MB).

Akar masalah dan perbaikannya:

- **Recalc penuh saat membuka** adalah biaya hitung terbesar (recalc_all ±1,4 dtk
  pada sintetis ilham). Sekarang membuka memakai **cached values** file seperti
  Excel: hanya rumus volatil (NOW/TODAY/RAND/INDIRECT/OFFSET/dll, termasuk lewat
  defined name), rumus tanpa nilai tersimpan, anchor array/dynamic-array, dan
  cache `#VALUE!` yang dievaluasi beserta dependennya (`Calc::open_cached`,
  scan ±78 ms); graf dependensi (±488 ms) tidak dibangun di muka, melainkan di
  thread latar setelah workbook tampil atau saat edit pertama — edit pertama
  tetap benar (test regresi). Flag `fullCalcOnLoad` kini dibaca, dihormati
  (recalc penuh), lalu dibersihkan. Nilai cache basi non-volatil tetap tampil
  sampai edit/F9 — semantik Excel tanpa flag itu.
- **Parse sheet**: setiap rumus di-parse+print dua kali dan semua baris
  dikumpulkan sebelum dikonversi. Sekarang rumus sekali parse, konversi
  streaming dengan pipeline 2 thread untuk sheet besar (parse XML craft-xlsx di
  thread kedua, konversi tertutup di belakangnya), cache bentuk `apply_legacy`,
  defined name referensi polos kanonis tidak di-parse ulang, shared strings
  tanpa salinan/UTF-16 sia-sia. Bottleneck tersisa adalah parse XML sheet
  craft-xlsx (±93% wall sheet; dependensi eksternal, lever berikutnya upstream
  atau parser sendiri — besar dan berisiko, belum dikerjakan).
- **Loading tidak menghambat**: overlay hanya muncul bila membuka belum selesai
  setelah **400 ms**; selesai sebelum itu berarti tidak ada overlay sama sekali.
  Tanpa minimum display time, tanpa pulse/animasi palsu, bar = tahap nyata,
  hilang seketika saat siap, overhead ~nol. Selama graf dependensi dibangun di
  latar, status bar menampilkan **"Menghitung…"** kecil di samping "Siap".
- **Smooth setelah buka**: statistik status bar tidak lagi memindai ulang seleksi
  100 ribu sel tiap frame (ter-cache; rescan yang dihindari 34,24 ms/frame) dan
  dropdown Name Box tidak lagi meng-clone 40.000 defined name tiap frame
  (3,23 ms/frame). Frame scroll workbook 1 jt sel ±9,9–11,0 ms (harness
  `examples/frame_bench.rs`, profil dev).

Angka membuka (median, mesin tenang): reader ilham 2.321 ms, excel 2.099 ms;
`file.open` penuh ilham 2.597 ms, excel 2.613 ms; benchmark lama `perf_big`
open.xlsx **4,4 dtk (0.21.1) → 2,6 dtk**. Perbaikan 0.21.1 dipertahankan
(hide kolom 32,8 ms, tambah sheet 8,0 ms, terapkan filter 100,8 ms). Test:
xlsx 700 lulus, calc 270, model 82, UI 468 lulus + 1 gagal lama id-ID, engine
1.471 lulus + 27 gagal lama keputusan produk (id-ID/branding/golden) yang tidak
dilemahkan. Bukti screenshot data fiktif: `screenshots/editor-besar-0.23.0.png`,
`loading-0.23.0.png`, `tanpa-overlay-menghitung-0.23.0.png`. Batas jujur:
parse XML sheet masih dominan; satu sel volatil di workbook besar memaksa
bangun graf di muka (di thread latar); uji ulang tetap di Windows 11 Ilham.

## Rilis 0.24.0 — menu Masuk, Tanda Tangan, menu bar khas izs (23 Des 2026)

Arahan Ilham: "tambah menu insert sign in" dan "tampilan menu bar kasih ui menarik
dan sedikit perbedaan dengan gridcraft/excel". Dua tafsir frasa pertama dicakup:

- **Menu Masuk (profil lokal, jujur)**: pill hijau "Masuk" di kanan atas header
  (sebelum tombol jendela) dan kartu di Beranda/Berkas > Akun. Belum ada backend
  akun IlhamzarSheet, jadi ini **profil lokal opsional**: nama tampilan + email
  opsional tersimpan hanya di `ui.json` folder prefs IlhamzarSheet di perangkat
  ini, avatar inisial hijau izs, status "Profil lokal — tanpa akun cloud, data
  tetap di perangkat ini", info "Masuk dengan akun cloud belum tersedia" sebagai
  teks (bukan tombol mati). Tanpa kata sandi, tanpa tombol Google/Microsoft
  palsu; aplikasi berfungsi penuh tanpa masuk dan AI Assistant tetap tersembunyi
  dengan API key sendiri. Menu profil: Profil Saya, Pengaturan, Keluar (konfirmasi
  hapus profil lokal). Nama profil dipakai sebagai penulis komentar baru dan
  workbook baru; workbook lama tidak diubah. Perintah `ui.profile`
  (`cloudAvailable:false`). Prefs lama tanpa field profil terbaca normal; nama
  panjang/Unicode terpotong rapi dengan tooltip. Bukti:
  `screenshots/masuk-0.24.0.png`, `screenshots/profil-masuk-0.24.0.png`.
- **Sisipkan > Tanda Tangan**: tombol besar di tab Sisipkan grup Teks, ikon
  orisinal pena+coretan. Dialog Indonesia: mode Gambar (kanvas mouse/pena,
  Bersihkan, Urungkan coretan) dan mode Ketik nama (huruf coretan miring orisinal
  buatan aplikasi — tidak ada font tulisan tangan di repo dan tidak mengunduh
  font; dialog menyatakannya apa adanya), tinta biru tua/hitam/biru/hijau,
  ketebalan Tipis/Sedang/Tebal, nama tercetak opsional di bawah tanda tangan,
  pratinjau, dan "Simpan untuk dipakai lagi hanya di perangkat ini" opt-in
  (tersimpan teks biasa di prefs lokal, bisa dihapus, tidak dikirim ke mana pun).
  Hasilnya PNG transparan sebagai gambar melayang di sel aktif: bisa dipindah,
  diubah ukuran, dihapus, undo; tersimpan ke XLSX sebagai gambar dan terbuka
  kembali (test round-trip: PNG byte-identik, anchor dan ukuran terjaga).
  Perintah terdaftar `insert.signature` untuk automation/headless. Ini tanda
  tangan gambar, **bukan** tanda tangan digital kriptografis/sertifikat. Bukti:
  `screenshots/tanda-tangan-dialog-0.24.0.png`,
  `screenshots/tanda-tangan-tersisip-0.24.0.png`.
- **Menu bar identitas izs**: header band gradasi hijau pucat + strip aksen
  gradasi 3px, tab ribbon bentuk pill (tab aktif kartu hijau lembut + border +
  indikator, bukan garis bawah biru Excel), tab Berkas pill hijau brand serasi
  pill Masuk, kartu ribbon radius Astryx 12 + strip aksen, grup ribbon kartu
  permukaan lembut radius 8 dengan label grup Indonesia di bawahnya (Papan Klip,
  Font, Perataan, Angka, Gaya, Sel, Pengeditan, dst.), state perintah
  hover/pressed/on hijau konsisten + focus ring hijau. Urutan tab/grup/perintah
  dan shortcut Excel tidak berubah; tinggi chrome 164 → 172px (label grup).
  Terang+gelap lulus test kontras WCAG token (teks tab aktif 6,66:1 terang /
  6,75:1 gelap); teks Indonesia tidak terpotong pada 1280/1600/1920. Tambahan
  per frame konstan (3 mesh gradasi + 2 shape per grup), tidak diskalakan
  dokumen, sehingga performa 0.23.0 tidak regresi. Bukti sebelum/sesudah:
  `screenshots/menu-bar-sebelum-0.24.0.png` (+ `-gelap`),
  `screenshots/menu-bar-0.24.0.png`, `menu-bar-gelap-0.24.0.png`,
  `menu-bar-1280-0.24.0.png`, `menu-bar-1920-0.24.0.png`. Katalog Indonesia
  kini 1.007 entri (termasuk Aktif/Nonaktif untuk Simpan Otomatis).
- Test: UI 477 lulus + 1 gagal lama id-ID (`3,00` vs `3.00`, tidak
  dilemahkan); profil 8 test baru, tanda tangan engine 4 + UI 1 test baru
  termasuk round-trip XLSX. Batas: label grup dipetakan urutan grup per tab
  (tabel di `ribbon/controls.rs` harus diperbarui bila grup berubah) dan tidak
  masuk accessibility tree; ribbon collapse logikanya tidak berubah tetapi
  belum terverifikasi klik visual; uji ulang tetap di Windows 11 Ilham (klik
  Masuk → simpan profil → avatar, Keluar; gambar tanda tangan dengan mouse,
  sisip, pindah/resize, simpan XLSX dan buka lagi; menu bar terang/gelap dan
  collapse ribbon).

## Rilis 0.25.0 — ganti nama menjadi kjsheet (23 Des 2026)

Arahan Ilham: nama aplikasi diubah menjadi **kjsheet** (ejaan kecil persis itu
sebagai brand) dengan tampilan desain baru. Nama lama IlhamzarSheet di bawah ini
tetap disebut sebagai sejarah rilis <=0.24.0.

- **Rename menyeluruh permukaan terlihat pengguna**: header/Beranda/Tentang/
  dialog/Pengaturan/bantuan, katalog Bahasa Indonesia + generatornya
  (`tools/id_translations.py`, regenerasi tidak mengembalikan nama lama),
  pesan engine/CLI/MCP, metadata PDF/XLSX, app id `app.kjsheet`, binary
  `kjsheet`/`kjsheet.exe`, installer (wizard/shortcut/entri Apps-uninstall/
  VERSIONINFO), README paket. `--version` menjawab `kjsheet 0.25.0`.
  Logo baru `assets/app-icon/kjsheet.svg` (+ PNG 16–512, ICO) dipakai di
  jendela, exe, installer, dan paket. Lisensi/atribusi GridCraft + Astryx
  tetap utuh; folder proyek internal tidak berubah namanya.
- **Migrasi pengguna lama**: pengaturan di folder lama
  (`%APPDATA%\IlhamzarSheet`, Linux `~/.config/ilhamzarsheet`) disalin sekali
  ke folder kjsheet baru saat pertama dibuka — profil Masuk, Terakhir Dibuka
  + pin, bahasa/tema, tanda tangan tersimpan, URL pembaruan — tanpa menimpa
  pengaturan kjsheet yang sudah ada dan tanpa menghapus/mengubah folder lama
  (penanda `.migrated-from-ilhamzarsheet` mencegah penyalinan ulang; log dan
  token agen tidak dibawa). Teruji dengan prefs fiktif.
- **Installer vs instalasi lama**: memasang ke
  `%LOCALAPPDATA%\Programs\kjsheet`, shortcut Start Menu/Desktop kjsheet,
  shortcut IlhamzarSheet lama dihapus/diganti, entri uninstall kjsheet.
  Folder program lama dan entri uninstall lamanya **tidak dihapus
  diam-diam** — tertinggal agar pengguna menghapusnya sendiri lewat
  Settings > Apps > IlhamzarSheet setelah kjsheet berjalan baik (dijelaskan
  di README paket). Asosiasi .xlsx/.csv tetap opsional lewat OpenWithProgids
  dan tidak merebut default; memilihnya mengganti pendaftaran ProgID lama.
  URL unduhan bawaan menunjuk halaman GitHub Releases proyek.
- **Tampilan "Kertas & Tinta"** dari file desain Ilham
  (`ilhamzarsheet-uidesign.html`, dipelajari penuh; token/layout/pemetaan di
  `docs/kjsheet-desain-kertas-tinta.md`, screenshot referensi HTML
  `screenshots/ref-html-terang.png`/`ref-html-gelap.png`): chrome tinta biru
  malam gelap, kanvas kertas hangat, aksen stabilo kunyit, tab aktif menyatu
  ke ribbon terang, rel kiri 52px dan Inspektur kanan ±300px yang berfungsi
  dari seleksi nyata (tertutup default, diingat di prefs), grid zebra halus
  dan warna tipe data hanya bila tidak menimpa warna eksplisit file, dialog
  Masuk 460px strip gradasi kunyit, tema gelap dari token HTML yang sama.
  Font Plus Jakarta Sans + IBM Plex Mono (SIL OFL 1.1, lisensi ikut paket)
  tertanam untuk UI/mono; font sel tetap font workbook. Bukti berdampingan:
  `screenshots/kjsheet-editor-terang-1600.png`,
  `kjsheet-editor-gelap-1600.png`, `kjsheet-editor-1280.png`,
  `kjsheet-editor-1920.png`, `kjsheet-beranda.png`, `kjsheet-masuk.png`,
  `kjsheet-filter-popup.png`, `kjsheet-inspektur.png`. Yang tidak bisa sama
  di egui: backdrop blur, transisi CSS, letter-spacing label grup, bayangan
  berlapis persis, tabular-nums Jakarta (angka UI memakai Plex Mono).
- **Batas**: nama kjsheet **belum dicek merek/domain**; installer belum
  ditandatangani; uji ulang tetap di Windows 11 Ilham (instal di atas
  IlhamzarSheet lama, cek profil/Recent terbawa, shortcut lama hilang,
  program lama masih bisa dihapus lewat Apps).

## Rilis 0.26.0 — tab Tanda Tangan + perpustakaan signature (23 Des 2026)

Arahan Ilham: "Tambahkan signature atau ttd sebelum menu bantuan, jd menu
signature bisa tambah ttd atau mengelola signature".

- **Tab ribbon baru "Tanda Tangan" tepat sebelum "Bantuan"** (urutan tab lain
  tidak berubah), grup TAMBAH / SISIPKAN / KELOLA: Tanda Tangan Baru (dialog
  gambar/ketik), Dari Gambar (PNG/JPEG hasil pindaian/foto, latar putih/terang
  dibuat transparan, dipotong ke tinta, maks 960px), Sisipkan Tanda Tangan
  (tanda tangan utama ke sel aktif, panah membuka daftar tersimpan berpratinjau),
  Kelola (manajer) + pemilih tanda tangan utama. Sisipkan > Tanda Tangan lama
  tetap membuka dialog yang sama. Keytip Alt untuk tab ini belum ada (sama
  seperti Otomatisasi/Bantuan; generator keytip butuh rustfmt).
- **Perpustakaan banyak tanda tangan** tersimpan hanya di prefs lokal perangkat
  (`signatures` di `ui.json` folder kjsheet, tidak dikirim ke mana pun):
  manajer Kelola Tanda Tangan berisi kartu pratinjau di atas kertas, nama,
  tanggal tersimpan, lencana Utama, aksi Sisipkan / Jadikan Utama / Ganti Nama /
  Duplikat / Hapus (konfirmasi, benar-benar terhapus dari prefs), Tambah Baru,
  keadaan kosong yang mengajak membuat yang pertama. Tanda tangan tersimpan
  tunggal dari 0.24/0.25 bermigrasi otomatis menjadi "Tanda Tangan Saya" dan
  jadi Utama, tanpa hilang (test migrasi + idempotent).
- **Dialog tambah** tiga mode (Gambar / Ketik nama / Dari gambar) dengan kolom
  Nama tanda tangan terpisah dari nama tercetak dan centang simpan ke
  perpustakaan (menyala bila dibuka dari tab/manajer; membuka dari Sisipkan
  terisi tanda tangan utama tanpa menduplikatnya). Hasil tetap PNG transparan
  gambar melayang: pindah/resize/hapus/undo, round-trip XLSX terbukti test
  untuk coretan maupun gambar (`pngBase64` pada `insert.signature`, validasi
  PNG dan batas ukuran; perintah lama tetap bekerja). Ini tanda tangan
  gambar, **bukan** tanda tangan digital kriptografis/sertifikat — dinyatakan
  di dialog dan manajer. Katalog Indonesia 1.062 entri.
- Test: UI lib 456 lulus + 1 gagal lama id-ID (`3,00` vs `3.00`, tidak
  dilemahkan), signature UI 8 + engine 7 lulus (migrasi, kelola, sisip+undo,
  round-trip, gambar putih→transparan, tab tepat sebelum Bantuan). Bukti
  screenshot data fiktif: `screenshots/kjsheet-tab-ttd-0.26.0.png` (+ `-gelap`,
  `-1280`), `kjsheet-kelola-ttd-0.26.0.png` (+ `-gelap`),
  `kjsheet-tambah-ttd-0.26.0.png`, `kjsheet-ttd-tersisip-0.26.0.png`.
  Batas: foto berlatar gelap menghasilkan blok gelap (pratinjau menunjukkannya,
  bisa batal); installer belum ditandatangani; uji Windows 11 Ilham: instal di
  atas 0.25.0, cek tab sebelum Bantuan, tambah dari gambar pindaian, kelola,
  sisip, simpan XLSX dan buka lagi.

## Rilis 0.27.0 — bekas copy bersih, login dihapus, Ganti Jendela di atas, dataBar, Enter cepat (24 Des 2026)

Lima laporan Ilham dari uji Windows 11 (screenshot data sungguhan tidak dipakai
di contoh/test; semua bukti data fiktif):

- **Garis putus-putus bekas copy hilang**: akar masalahnya marquee tidak punya
  state sendiri — digambar selama clipboard ada, dan paste copy biasa tidak
  pernah mengosongkannya. Sekarang visibilitas marquee terpisah dari payload
  (`Clipboard.marquee`): ants hanya selama menunggu paste, hilang seketika
  setelah paste (Ctrl+V/menu/Enter/Paste Special/gambar/teks eksternal), Esc,
  mulai edit sel, cut selesai, copy baru, ganti sheet/dokumen. Paste berulang
  tetap bisa tanpa ants menggantung. Test regresi engine + UI baru. Bukti:
  `screenshots/kjsheet-copy-bersih-0.27.0.png`.
- **Menu login dihapus total** atas arahan Ilham: pill Masuk/avatar header,
  kartu Beranda, Berkas › Akun, dialog Masuk/profil, Profil Saya/Keluar,
  perintah `ui.profile`, 20 string katalog terkait, dan nama profil sebagai
  penulis (kembali default "Pengguna kjsheet"). Prefs lama berprofil terbaca
  dan field profil hilang saat ditulis ulang; migrasi lama tidak lagi membawa
  profil; Recent/pin/bahasa/tema/perpustakaan Tanda Tangan/URL update utuh
  (test). Perpustakaan Tanda Tangan dan AI Assistant hidden + API key tetap.
  Bukti: `screenshots/kjsheet-beranda-tanpa-masuk-0.27.0.png`.
- **Switch Windows pindah ke paling atas sendiri**: pill kunyit "Ganti
  Jendela" di header kanan menggantikan tempat pill Masuk, ikon orisinal dua
  jendela kertas, dropdown daftar dokumen terbuka (✓ aktif, "• Belum
  tersimpan", klik berpindah sungguhan, keytip Alt,W,W membuka daftar header
  tanpa pindah tab). Di ribbon tab Tampilan grup WINDOW menjadi JENDELA
  (Jendela Baru, Susun Semua, Bekukan Panel, Tema tampilan, Animasi) tanpa
  Switch Windows dan tanpa ikon grid hijau asing; label Inggris sekelasnya
  diterjemahkan. Bukti: `screenshots/kjsheet-ganti-jendela-0.27.0.png`
  (+ `-gelap`), `kjsheet-daftar-jendela-0.27.0.png`,
  `kjsheet-tab-tampilan-0.27.0.png`.
- **dataBar Excel 2010 (x14) didukung sungguhan**, bukan lagi dialog modal
  Inggris "partly skiped": parse + render bilah relatif ambang
  num/percent/percentile/formula/otomatis, gradasi/padat, negatif + sumbu
  (otomatis/none/tengah) + warna negatif/border/sumbu, arah, showValue,
  min/maxLength; statistik rentang ter-cache per revisi, bukan scan per
  frame. Round-trip XLSX buka→simpan→buka utuh tanpa peringatan kembali
  (test). Peringatan kompatibilitas buka file kini satu ringkasan non-modal
  Bahasa Indonesia di info-bar dengan tombol Lihat rincian; modal hanya
  kegagalan sungguhan. Contoh fiktif `contoh/databar-contoh.xlsx` +
  `contoh/databar-peringatan-contoh.xlsx` (generator
  `tools/buat_contoh_databar.py`). Bukti:
  `screenshots/kjsheet-databar-0.27.0.png`,
  `kjsheet-databar-peringatan-0.27.0.png`. Batas: set ikon/skala warna
  khusus-x14 masih dilewati dengan peringatan non-modal; dialog edit aturan
  dataBar belum ada.
- **Enter/input di file besar dipercepat** (harness fiktif `perf_enter`:
  1.000.021 sel, ±400 ribu rumus, 40 ribu defined names, agregat kolom
  penuh, CF dataBar; median 5x, release, VM bersama 1,5 CPU — baseline load
  lebih tinggi, angka indikatif bukan janji Windows): Enter tanpa dependen
  6,94 → 0,22 ms; Enter memicu 5 agregat kolom penuh 487 → 120 ms; 20 Enter
  beruntun per edit 403 → 132 ms; undo/redo ±1 dtk → di bawah 1 ms; edit
  pertama graf pending 1,11 dtk → 403 ms. Akar yang diperbaiki: agregat
  kriteria/SUBTOTAL/AGGREGATE streaming sparse (tidak materialisasi array
  1 juta slot per Enter), daftar sparse ter-cache per pass recalc, undo/redo
  sinkronisasi graf hanya sel berubah, bangun graf lebih murah, dan autosave
  serialisasi XLSX pindah ke thread latar setelah 2 detik quiet (sebelumnya
  ±1,5 dtk di thread UI setelah Enter). Batas jujur: agregat kolom penuh
  masih ±120 ms di VM ini dan volatil per baris memang recalc semua
  (semantik Excel); delta-cache agregat belum dikerjakan.
- Test integrasi: UI lib 459 lulus + 1 gagal lama id-ID (`3,00` vs `3.00`,
  tidak dilemahkan); xlsx 702, model 82, calc 271, functions 231 lulus.
  Uji Windows 11 Ilham: copy-paste tanpa sisa garis, header tanpa Masuk dan
  Ganti Jendela berpindah dokumen, buka file dataBar tanpa dialog modal,
  Enter beruntun di file besar terasa.

## Rilis 0.28.0 — Ctrl+V tempel gambar, Ctrl+Shift+V tulisan saja (24 Des 2026)

Permintaan Ilham: "cntrl+c cell pilihan langsung berubah menjadi gambar jika
cntrl+v saja, jika cntrl+shift+v maka tulisan saja yang tercopy". Perilaku
bawaan baru (data bukti fiktif):

- **Ctrl+C** menyalin seperti biasa (payload internal + teks TSV + HTML ke
  clipboard sistem) dan sekaligus merender snapshot PNG rentang terpilih yang
  dibekukan saat copy — edit sumber sesudahnya tidak mengubah gambar. Di
  Windows clipboard sistem kini multi-format (teks + HTML + PNG + CF_DIB via
  clipboard-win, backend arboard sendiri): tempel ke WhatsApp/Word jadi
  gambar, ke Notepad jadi teks. Linux/web tetap teks+HTML (arboard satu
  format); kegagalan gambar tidak pernah menggagalkan copy.
- **Ctrl+V** di grid menempel GAMBAR melayang snapshot itu ter-jangkar di sel
  aktif, ukuran mengikuti lebar kolom/tinggi baris sumber, langsung terpilih,
  bisa digeser/ubah ukuran/hapus/undo, round-trip XLSX utuh, ants bersih,
  paste berulang bisa. Render setia: teks terformat id-ID (Rp/tanggal),
  bold/italic/warna/underline, fill, border, alignment/wrap/merge, dataBar +
  colour scale + CF, gambar dalam rentang, latar kertas putih. Cap piksel
  sisi 4096/total 16 MP dengan penskalaan + toast non-modal bila diperkecil;
  rentang raksasa tidak freeze. Batas: keluarga font diaproksimasi (Jakarta
  Sans/Plex Mono OFL), tanpa shaping RTL, rich-text runs/chart/sparkline
  tidak digambar. Bukti: `screenshots/kjsheet-tempel-gambar-0.28.0.png`,
  `kjsheet-sumber-copy-0.28.0.png`.
- **Ctrl+Shift+V** menempel TULISAN/NILAI saja: rumus menjadi hasil, tanpa
  format sumber, teks tetap teks, angka/tanggal nilai, multi-sel, undo, ants
  bersih. Bukti: `screenshots/kjsheet-tempel-tulisan-0.28.0.png`.
- **Jalan keluar paste lengkap**: Paste Special (Ctrl+Alt+V) tetap semua opsi
  lama + opsi baru "Gambar (P)" dan label "Nilai/tulisan saja (V)"; menu
  ribbon/konteks "Tempel Gambar"/"Tempel Nilai/Tulisan Saja"; Pengaturan >
  Pengeditan sakelar "Tempel sebagai gambar (Ctrl+V)" (bawaan aktif, prefs
  `pasteAsPicture`) untuk kembali ke Ctrl+V lengkap standar Excel. Bukti:
  `screenshots/kjsheet-tempel-khusus-0.28.0.png`,
  `kjsheet-pengaturan-tempel-0.28.0.png`.
- Pengecualian: Ctrl+X lalu Ctrl+V/Ctrl+Shift+V tetap memindah sel sungguhan;
  paste eksternal teks/gambar normal (teks clipboard yang berubah sejak copy
  tidak pernah jadi gambar lama); edit teks dalam sel tetap teks; sheet
  terproteksi gagal dengan toast Indonesia dan ants tetap menunggu; Enter
  saat marquee tetap paste lengkap ala Excel.
- Test: engine 6 test baru picture/values/cut/proteksi/round-trip/scaled
  lulus (engine lib 1487 lulus, 27 gagal lama kelas id-ID); UI lib 462 lulus
  + 1 gagal lama id-ID `3,00` vs `3.00`; integrasi clipboard/paste-special
  35/35. Uji Windows 11 Ilham: copy rentang lalu Ctrl+V jadi gambar,
  Ctrl+Shift+V tulisan, tempel ke WhatsApp/Word jadi gambar dan Notepad jadi
  teks, sakelar Pengaturan, simpan XLSX buka lagi.

## Paket rilis 0.28.0 (24 Des 2026)

Arsip di folder arsip lokal bernama `kjsheet-0.28.0-*`
(installer Windows, zip portabel Windows, tar.gz/zip Linux; checksum di
`SHA256SUMS.txt` di sana). Installer diterbitkan di halaman GitHub Releases proyek.

## Paket rilis 0.27.0 (24 Des 2026)

Arsip di folder arsip lokal bernama `kjsheet-0.27.0-*`
(installer Windows, zip portabel Windows, tar.gz/zip Linux; checksum di
`SHA256SUMS.txt` di sana). Installer diterbitkan di halaman GitHub Releases proyek.

## Paket rilis 0.26.0 (23 Des 2026)

Arsip di folder arsip lokal bernama `kjsheet-0.26.0-*`
(installer Windows, zip portabel Windows, tar.gz/zip Linux; checksum di
`SHA256SUMS.txt` di sana). Installer diterbitkan di halaman GitHub Releases proyek.

## Paket rilis 0.25.0 (23 Des 2026)

Arsip di folder arsip lokal bernama `kjsheet-0.25.0-*`
(installer Windows, zip portabel Windows, tar.gz/zip Linux; checksum di
`SHA256SUMS.txt` di sana).

## Paket rilis 0.24.0 (23 Des 2026)

Arsip di folder arsip lokal bernama `IlhamzarSheet-0.24.0-*`
(installer Windows, zip portabel Windows, tar.gz/zip Linux; checksum di
`SHA256SUMS.txt` di sana). Installer diterbitkan di halaman GitHub Releases proyek.

## Paket rilis 0.23.0 (22 Des 2026)

Arsip di folder arsip lokal bernama `IlhamzarSheet-0.23.0-*`
(installer Windows, zip portabel Windows, tar.gz/zip Linux; checksum di
`SHA256SUMS.txt` di sana). Installer diterbitkan di halaman GitHub Releases proyek.

## Paket rilis 0.22.0 (22 Des 2026)

Arsip di folder arsip lokal bernama `IlhamzarSheet-0.22.0-*`
(installer Windows, zip portabel Windows, tar.gz/zip Linux; checksum di
`SHA256SUMS.txt` di sana). Installer diterbitkan di halaman GitHub Releases proyek.

## Paket rilis 0.21.1 (21 Des 2026)

Arsip di folder arsip lokal bernama `IlhamzarSheet-0.21.1-*`
(installer Windows, zip portabel Windows, tar.gz/zip Linux; checksum di
`SHA256SUMS.txt` di sana). Installer diterbitkan di halaman GitHub Releases proyek.

## Paket rilis 0.21.0 (21 Des 2026)

Arsip terbaru di folder arsip lokal bernama `IlhamzarSheet-0.21.0-*`
(installer Windows, zip portabel Windows, tar.gz Linux; checksum di `SHA256SUMS.txt`
di sana, termasuk arsip lama). Installer diterbitkan di halaman GitHub Releases proyek agar tautan Unduh Versi Terbaru selalu menunjuk rilis terbaru.

## Paket rilis 0.20.1 (21 Des 2026)

Arsip terbaru di folder arsip lokal bernama `IlhamzarSheet-0.20.1-*`
(installer Windows, zip portabel Windows, tar.gz/zip Linux; checksum semua arsip termasuk
0.20.0 sebagai arsip lama di `SHA256SUMS.txt` di sana). Skrip reproduksi dan installer sama
seperti di bawah dengan `VERSION=0.20.1`.

## Paket rilis 0.20.0 (21 Des 2026)

Arsip di folder arsip lokal (checksum di `SHA256SUMS.txt` di sana);
skrip reproduksi `packaging/ilhamzarsheet/build-paket.sh`, skrip installer
`packaging/ilhamzarsheet/installer.nsi`.

- **Windows 11 installer** `IlhamzarSheet-0.20.0-windows-x64-setup.exe` (±20 MB, NSIS 3.13
  terkandung): instal per-pengguna ke `%LOCALAPPDATA%\Programs\IlhamzarSheet` tanpa admin,
  shortcut Start Menu, shortcut Desktop opsional, entri uninstall Settings > Apps,
  asosiasi .xlsx/.csv opsional lewat OpenWithProgids (tidak merebut default Excel),
  contoh template + lisensi. Belum ditandatangani digital (SmartScreen: More info >
  Run anyway hanya bila checksum cocok); uji instal sungguhan menunggu Windows 11 Ilham.
- **Windows portabel** `IlhamzarSheet-0.20.0-windows-x64-portable.zip` (±31 MB):
  `IlhamzarSheet.exe` (PE32+ GUI x86-64, ikon IZ + VERSIONINFO tersemat, hanya DLL
  sistem Windows) + contoh + lisensi + README-CARA-COBA.
- **Linux portabel** `IlhamzarSheet-0.20.0-linux-x86_64.tar.gz` / `.zip` (±31 MB):
  binary release 95 MB → 77 MB setelah strip, hanya terhubung ke libc/libm/libgcc_s,
  `.desktop`, ikon, contoh, lisensi; ekstrak bersih teruji `--version` →
  `IlhamzarSheet 0.20.0`.
- Build release Linux: 27m37s exit 0. Cross-build Windows gnu + llvm-mingw terkandung
  (tanpa SDK Microsoft): perlu vendor `hayro-syntax`/`hayro-jbig2` dari craft-libs rev
  yang sama (lihat `vendor/README.md`) karena `craft-print` Windows mengaktifkan fitur
  `content` yang memakai `TypedIter::committed()`, plus shim `libgcc.a`/`libgcc_eh.a`
  di folder mingw terkandung.

## Langkah berikutnya

1. Kategori templat Beranda (Semua/Bisnis/Kolektor/Keuangan/Pribadi) + templat Antrean WA Blast/Dashboard Kolektor.
2. Uji simpan-buka ulang XLSX + CSV Indonesia end-to-end, lalu suite test relevan lebih luas.
3. Sisa i18n dialog dalam/panel/menu konteks + sesi recovery (Fase 2).
4. Desain AI bring-your-own-key: keychain OS, diff preview, undo (Fase 3).
5. Cek trademark/domain untuk nama kjsheet (belum dicek); uji installer di Windows 11 asli, lalu pertimbangkan code signing.
