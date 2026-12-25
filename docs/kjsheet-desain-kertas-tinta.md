# kjsheet — Desain “Kertas & Tinta” (acuan tema 0.25.0)

Dokumen acuan untuk menerapkan konsep desain dari Ilham ke aplikasi
kjsheet (Rust/egui). Nilai yang bertanda **persis HTML** disalin apa adanya
dari file sumber; nilai bertanda **turunan** tidak ada di HTML dan
diturunkan di sini agar permukaan aplikasi yang tidak digambar HTML tetap
konsisten — turunan boleh diubah koordinator, nilai persis HTML jangan
diubah diam-diam.

## Sumber & bukti render

- Sumber: `~/workspace/user/files/ilhamzarsheet-uidesign.html`
  (1.225 baris, judul “Lembar — Konsep Desain Antarmuka Spreadsheet
  (Rust)”, 23 Desember 2026). Script-nya hanya presentasi: scaling
  frame 1440px, clone frame untuk dialog Masuk, toggle tema
  terang/gelap (`#dark` di hash juga bekerja).
- Screenshot referensi jendela utama 1440×904 (crop persis `.frame`,
  bukan full page):
  - `screenshots/ref-html-terang.png`
    (sha256 `e7872ff25ddb5fd3249de4ccb53a258b52953bde952589781d573d7ed2f6f60f`)
  - `screenshots/ref-html-gelap.png`
    (sha256 `6db7b9a99a1d0508873a46664703877224a04b38cf947335665fda2b8004b0a3`)
- Cara render: Chrome Headless Shell 158.0.8127.107 yang sudah ada di
  cache mesin (`~/.cache/hyperframes/.../chrome-headless-shell`),
  `--window-size=1440,904`, salinan HTML di `/tmp` dengan CSS presentasi
  tambahan yang menyembunyikan deck dan menampilkan `.frame` pertama
  tanpa scaling. Tidak ada install baru. Font Google (Plus Jakarta Sans
  + IBM Plex Mono) termuat dari jaringan saat render, jadi screenshot
  memakai font aslinya, bukan fallback.
- Catatan dari screenshot gelap: beberapa token gelap di HTML belum
  lengkap (teks lencana semantik, border amber-200, batang mini) —
  terlihat kontrasnya jatuh. Perbaikannya dirinci di §3.3 sebagai
  turunan wajib, bukan pilihan.

## 1. Prinsip (persis HTML §05)

1. **Kertas hangat, bukan putih dingin** — kanvas `#FFFEFB`, garis grid
   krem; menurunkan silau, membedakan dari Excel.
2. **Pilihan berwarna stabilo** — seleksi kunyit, konsisten: tab aktif,
   tombol utama, fokus input, penanda aktif.
3. **Kolom sadar tipe data** — kepala kolom punya garis warna 2px +
   lencana tipe (Teks/Angka/Rp/Tgl/Status); warna teks sel mengikuti
   tipenya.
4. **Inspektur di kanan** — ringkasan rentang, statistik, grafik mini,
   catatan selalu terlihat tanpa dialog.
5. **Bilah atas gelap sebagai bingkai** — titlebar + tabstrip tinta;
   tab aktif menyatu dengan ribbon terang di bawahnya.
6. **Kebiasaan tetap dijaga** — ribbon, bar rumus, kotak nama, tab
   sheet, status bar di tempat yang dikenal pengguna Excel.

Nama konsep di HTML adalah “Lembar”; nama produk rilis ini **kjsheet**
(logo §9). Teks “Lembar” di titlebar HTML diganti “kjsheet”.

## 2. Token primitif (persis HTML)

### 2.1 Tinta — biru malam (struktur & teks)

| Token | Hex | Peran di HTML |
|---|---|---|
| ink-950 | `#10141C` | teks terkuat, teks di atas kunyit, glyph logo |
| ink-900 | `#181E2A` | bg-chrome (titlebar + tabstrip) |
| ink-800 | `#232B3A` | teks utama, bg-chrome-2 |
| ink-700 | `#323E54` | teks tipe Teks |
| ink-600 | `#48566F` | teks sekunder (turunan AA, §3.3) |
| ink-500 | `#66748C` | text-muted |
| ink-400 | `#8B97AB` | text-faint, ikon pasif, stripe Teks |
| ink-300 | `#B3BCCB` | batang mini Inspektur (terang) |
| ink-200 | `#D2D8E1` | (cadangan) |
| ink-100 | `#E7EAEF` | (cadangan) |

### 2.2 Kertas — netral hangat (kanvas)

| Token | Hex | Peran |
|---|---|---|
| paper-50 | `#FFFEFB` | bg-surface: sel, ribbon |
| paper-100 | `#FBF8F1` | bg-sunken: panel, zebra, hover |
| paper-200 | `#F4F0E6` | bg-app: latar aplikasi, bar rumus, sheetbar |
| paper-300 | `#EAE3D5` | line-soft |
| paper-400 | `#DAD1BF` | line (garis grid/panel) |
| paper-500 | `#C4B9A2` | line-strong (border input, kepala grid) |
| paper-600 | `#9C917A` | (cadangan; glyph di atas kertas 3,09:1) |

### 2.3 Kunyit — aksen stabilo

| Token | Hex | Peran |
|---|---|---|
| amber-50 | `#FEF8E8` | active (latar tombol ribbon on, stat hl) |
| amber-100 | `#FDEFC6` | header kolom/baris terpilih, halo fokus, avatar dialog |
| amber-200 | `#FBE08E` | border keadaan on, border stat hl, gradasi dialog |
| amber-300 | `#F7CC57` | hover tombol utama, inset toggle ribbon kecil |
| amber-400 | `#F0B429` | **aksen utama**: tombol utama, penanda aktif, logo, handle |
| amber-500 | `#DF9E10` | sel-line terang (garis seleksi) |
| amber-600 | `#B57908` | accent-ink: glyph/border aksen, caret rumus |
| amber-700 | `#875706` | accent-text: teks aksen di atas kertas |

### 2.4 Semantik & tipe data (primitif)

| Token | Hex | Token | Hex |
|---|---|---|---|
| moss-50 | `#EAF5F0` | clay-50 | `#FBEFE9` |
| moss-100 | `#CFE8DD` | clay-100 | `#F6D9CE` |
| moss-500 | `#0E7C5A` | clay-500 | `#C0452B` |
| moss-700 | `#0A5B43` | clay-700 | `#8E2F1B` |
| sea-50 | `#E9F1F8` | ochre-50 | `#FAF1E0` |
| sea-100 | `#CFDFEE` | ochre-100 | `#F1DFBC` |
| sea-500 | `#1D5E9E` | ochre-600 | `#8F5A12` |
| sea-700 | `#15477A` | plum-50 | `#F1ECF8` |
|  |  | plum-500 | `#6B4FA8` |

Moss = berhasil/Lunas/Rupiah, clay = bahaya/Menunggak, sea = info/Angka,
ochre = peringatan/Jatuh tempo/Tanggal, plum = Status.

## 3. Token semantik

### 3.1 Terang (persis HTML, var sudah di-resolve)

| Token | Nilai | Token | Nilai |
|---|---|---|---|
| bg-app | `#F4F0E6` | text | `#232B3A` |
| bg-chrome | `#181E2A` | text-strong | `#10141C` |
| bg-chrome-2 | `#232B3A` | text-muted | `#66748C` |
| bg-surface | `#FFFEFB` | text-faint | `#8B97AB` |
| bg-sunken | `#FBF8F1` | on-chrome | `#E8E6E0` |
| bg-raised | `#FFFFFF` | on-chrome-muted | `#98A1B2` |
| line | `#DAD1BF` | accent | `#F0B429` |
| line-soft | `#EAE3D5` | accent-ink | `#B57908` |
| line-strong | `#C4B9A2` | accent-text | `#875706` |
| sel-fill | `#FDF0CC` | sel-line | `#DF9E10` |
| hover | `#FBF8F1` | active | `#FEF8E8` |
| t-teks | `#323E54` | t-angka | `#1D5E9E` |
| t-rupiah | `#0E7C5A` | t-tanggal | `#8F5A12` |
| t-status | `#6B4FA8` | zebra (baris genap) | `#FBF8F1` |

Bayangan terang: sh-1 `0 1px 2px rgba(16,20,28,.06)`;
sh-2 `0 2px 8px rgba(16,20,28,.08), 0 1px 2px rgba(16,20,28,.06)`;
sh-3 `0 18px 40px rgba(16,20,28,.18), 0 2px 8px rgba(16,20,28,.10)`.

### 3.2 Gelap (persis HTML `[data-theme="dark"]`)

| Token | Nilai | Token | Nilai |
|---|---|---|---|
| bg-app | `#11141B` | text | `#E6E2D8` |
| bg-chrome | `#0C0F15` | text-strong | `#F6F3EC` |
| bg-chrome-2 | `#161B25` | text-muted | `#9DA3AE` |
| bg-surface | `#1A1F29` | text-faint | `#6B7282` |
| bg-sunken | `#151922` | on-chrome | `#E6E2D8` |
| bg-raised | `#212734` | on-chrome-muted | `#8D95A6` |
| line | `#2B313E` | accent | `#F0B429` |
| line-soft | `#232936` | accent-ink | `#F7CC57` |
| line-strong | `#3C4556` | accent-text | `#F7CC57` |
| sel-fill | `#39301A` | sel-line | `#F0B429` |
| hover | `#212734` | active | `#2A2A22` |
| t-teks | `#C9CFDA` | t-angka | `#7FB2E8` |
| t-rupiah | `#5FCBA3` | t-tanggal | `#E3B872` |
| t-status | `#B9A2EC` | zebra (baris genap) | `#1D222C` |

Override primitif gelap di HTML: moss-50 `#16281F`, moss-100 `#1D3529`,
clay-50 `#2E1C18`, clay-100 `#3D221C`, sea-50 `#16212E`,
sea-100 `#1C2C3D`, ochre-50 `#2A2216`, ochre-100 `#3A2E1B`,
amber-50 `#2B2616`, amber-100 `#3A3118`.
Bayangan gelap: sh-1 `0 1px 2px rgba(0,0,0,.4)`;
sh-2 `0 2px 10px rgba(0,0,0,.45)`; sh-3 `0 20px 50px rgba(0,0,0,.6)`.
Overlay dialog: terang `rgba(16,20,28,.46)`, gelap `rgba(0,0,0,.62)`.

Perhatikan: di gelap, bg-surface (`#1A1F29`) **lebih terang** dari
bg-sunken (`#151922`) dan bg-app (`#11141B`); hierarki kertas dibalik
menjadi hierarki elevasi. Ribbon gelap = bg-surface, grid gelap =
bg-surface, rail/Inspektur/status = bg-sunken.

### 3.3 Turunan wajib (celah HTML — jangan salin mentah)

Kontras dihitung ulang (WCAG 2.x) dari nilai HTML; klaim rasio di panel
HTML meleset sedikit (mis. teks sel diklaim 13,8:1, hitungan 14,09:1;
tinta di atas kunyit diklaim 10,4:1, hitungan 9,89:1) — pakai hitungan
di sini.

1. **Teks lencana semantik gelap tidak di-override HTML** sehingga
   moss-700/clay-700/ochre-600/sea-700 di atas latar gelapnya hanya
   1,71–2,72:1 (terlihat di screenshot gelap). Turunan teks lencana
   gelap: moss `#5FCBA3` (7,78:1, = t-rupiah gelap), clay `#F0A58E`
   (8,09:1), ochre `#E3B872` (8,49:1, = t-tanggal gelap), sea
   `#7FB2E8` (7,31:1, = t-angka gelap), plum `#B9A2EC` (= t-status
   gelap) di atas plum-50 gelap turunan `#241D33`.
2. **amber-200 gelap tidak di-override**: border keadaan on / stat hl /
   idcard dialog akan memakai `#FBE08E` terang di atas gelap. Turunan
   amber-200 gelap: `#57481F` (border), dan inset toggle kecil
   amber-300 gelap: `#8A6D1F`. Halo fokus gelap memakai amber-100 gelap
   `#3A3118` (sudah ada) dengan border accent `#F0B429`.
3. **Batang mini Inspektur gelap**: ink-300 `#B3BCCB` terlalu terang
   sebagai batang pasif. Turunan: batang pasif gelap `#3C4556`
   (= line-strong gelap), batang tertinggi tetap accent.
4. **text-faint bukan teks isi**: ink-400 di atas paper-50 = 2,93:1
   (gelap 3,42:1). Hanya untuk label uppercase besar/tebal, ikon
   pasif, placeholder, nomor baris — jangan untuk teks yang harus
   dibaca. Label grup ribbon 10px uppercase di HTML memakai
   text-faint; di aplikasi naikkan ke text-muted bila uji kontras
   4,5:1 untuk teks kecil diberlakukan ketat.
5. **text-muted di atas bg-app**: ink-500 di atas paper-200 = 4,15:1
   (< 4,5:1). Untuk teks kecil di bar rumus/sheetbar (bg-app) pakai
   ink-600 `#48566F` (6,51:1) sebagai text-muted-di-app turunan;
   ink-500 tetap untuk di atas bg-surface (4,69:1) dan bg-sunken.
6. **accent-ink amber-600 adalah warna glyph/border** (3,65:1 di atas
   paper-50), bukan teks. Teks aksen selalu accent-text amber-700
   (6,13:1). Di gelap keduanya `#F7CC57`.
7. **sel-line terang** `#DF9E10` terhadap sel-fill 2,05:1 dan terhadap
   paper-50 2,30:1 — garis seleksi 2px adalah penanda posisi, bukan
   satu-satunya sinyal (ada sel-fill + header amber-100 + handle).
   Bila uji glyph 3:1 diberlakukan, naikkan garis seleksi terang ke
   amber-600 `#B57908` (3,25:1 terhadap sel-fill) dan catat sebagai
   penyimpangan sadar dari HTML.
8. **line-strong gelap** `#3C4556` terhadap bg-surface hanya 1,71:1 —
   cukup untuk garis dekoratif, tidak untuk border kontrol yang harus
   teridentifikasi; border input gelap turunan `#4A5468`.

## 4. Tipografi, ruang, radius, elevasi (persis HTML)

- UI: **Plus Jakarta Sans** 400/500/600/700. Mono: **IBM Plex Mono**
  400/500 (rumus, kotak nama, angka statistik/status, label mono).
  Fallback HTML: `"Segoe UI", system-ui` dan `"Cascadia Mono", Consolas`
  — di aplikasi fallback sistem tetap dipertahankan untuk glif yang
  tidak dicakup kedua font (lihat §8).
- Skala ukuran: fs-10 `10.5`, fs-11 `11.5`, fs-12 `12.5`, fs-13 `13.5`,
  fs-15 `15`, fs-18 `18`, fs-22 `22` px; line-height isi 1,45.
  Peran: 22/700 judul dialog besar, 18/600 judul seksi/dialog,
  13,5/400 isi, 12,5/500 sel grid-tombol-tab, 11,5 label kecil,
  10–10,5/700 uppercase tracking 0,06–0,09em label grup/kartu.
  Nama file di titlebar 13,5/600, breadcrumb 12,5.
- Unit ruang dasar 4px; skala 4/8/12/16/24/32/48.
- Radius: xs 4, sm 6, md 9, lg 14, pill 999. Logo tile radius
  ≈21% sisi (8/30 di deck, 6/22 di titlebar, 108/512 ikon aplikasi).
- Elevasi: sh-1 tombol utama/tab sheet aktif/seg on; sh-2 panel/kartu;
  sh-3 **hanya dialog** (satu-satunya bayangan besar).
- Target klik: minimum 24px (padat), tombol umum 30px, tombol kecil
  26px.
- **Angka tabular**: HTML memakai `font-variant-numeric: tabular-nums`
  di sel angka. Plus Jakarta Sans memang punya fitur OpenType `tnum`,
  tetapi digit bawaannya proporsional (lebar digit Regular 371–732
  unit) dan egui/epaint umumnya tidak mengaktifkan fitur OpenType —
  **jangan asumsikan kolom angka Jakarta rata di aplikasi**. Angka UI
  (statistik, status bar, sum pill, kotak nama, rumus) wajib IBM Plex
  Mono (digit seragam 600 unit) seperti HTML. Untuk isi sel, font
  mengikuti workbook (§7.1); bila workbook memakai Jakarta, uji
  kerataan digit secara visual dan catat hasilnya.

## 5. Layout & ukuran komponen (persis HTML, frame 1440×904)

Urutan vertikal: titlebar 42 → tabstrip 36 → ribbon 82 → bar rumus 36 →
badan (rail 52 | grid | Inspektur 300) → sheetbar 34 → statusbar 26.

### 5.1 Titlebar — 42px, bg-chrome, teks on-chrome

Padding 0 8px 0 12px, gap 10. Isi kiri→kanan: logo 22×22 radius 6
(kunyit, glyph tinta) + nama aplikasi 600; QAT 26×26 radius 6 ikon 16
on-chrome-muted, hover bg-chrome-2 + on-chrome (Simpan, Urungkan,
Ulangi, Cetak); breadcrumb file: folder on-chrome-muted 12,5 + “/” +
nama file on-chrome 13,5/600 + titik belum-tersimpan 7px accent;
tengah: search pill 420×28 radius pill bg-chrome-2, ikon 14, teks
“Cari perintah, sel, atau rumus…”, kbd mono 10px `Ctrl K` latar
`rgba(255,255,255,.08)` radius 4; kanan: “Simpan otomatis” 11,5
on-chrome-muted + switch 28×16 (off `rgba(255,255,255,.16)` knob putih
12; on accent knob ink-950) dipisah border kanan
`rgba(255,255,255,.10)`; tombol Simpan chrome 28px radius 6 border
`rgba(255,255,255,.16)` ikon 14 + chevron; tombol Masuk pill amber
28px padding 0 12, teks ink-950 12,5/600, avatar lingkaran 16 ink-950
berisi inisial accent 9px/700; window controls 26×26 on-chrome-muted
radius 4 (min/max/close).

### 5.2 Tabstrip — 36px, bg-chrome, rata bawah

Padding 0 12, gap 2. Tab 30px padding 0 13 radius 8 8 0 0, teks 12,5/500
on-chrome-muted; hover on-chrome + bg-chrome-2; **aktif: bg-surface,
text-strong 600, inset atas 2px accent** (`box-shadow: 0 -2px 0 accent
inset`), menyatu ke ribbon. Tab baru ditandai titik 6px accent
(“Otomatisasi”). Tab HTML: Berkas, Beranda, Sisipkan, Gambar, Tata
Letak, Rumus, Data, Tinjau, Tampilan, Otomatisasi, Bantuan.

### 5.3 Ribbon — 82px, bg-surface, border bawah line

Padding 0 10. Grup: padding 7 12 5, border kanan line-soft (terakhir
tanpa), label grup 10px uppercase tracking 0,09em 600 text-faint rata
tengah margin-top 3. Tombol besar `.rb`: min-width 46, tinggi 50,
radius 6, ikon 20 + label 11,5/500; hover bg hover; on: bg active +
text-strong + inset 1px amber-200. Tombol kecil `.rbs`: tinggi 17,
ikon 14 + label 11,5, radius 4, hover. Select font/format: tinggi 24,
min-width 118 (sempit 52, format angka 74), border line, radius 4,
bg-raised, teks 12,5. Toggle kecil `.tb` 24×24 radius 4 12,5/600;
on: sel-fill + inset 1px amber-300; aksen teks accent-text.
Separator vertikal 1×18 line.
Grup contoh Beranda: Papan Klip (Tempel besar; Potong/Salin/Format
kecil), Font & Perataan (select “Jakarta Sans”, ukuran 12, B/I/U,
warna teks/isi; rata kiri/tengah/kanan, Bungkus, Gabung), Angka
(select “Umum”, Rp, %, koma, .00; Format angka, Urutkan), Gaya
(Bersyarat, Format Tabel, Gaya Sel), Sel (Sisipkan, Hapus, Format),
Pengeditan (Urutkan & Filter **on**, Cari & Pilih), Otomatis (Isi
Otomatis, Komentar).

### 5.4 Bar rumus — 36px, bg-app, border bawah line

Padding 0 12, gap 8. Kotak nama 92×26 bg-raised border line radius 6,
mono 12,5/500 text-strong + chevron 14. Tombol batal 26×26 clay-500,
terima moss-500, fx text-muted; hover bg-surface. Input rumus flex-1
26px bg-raised border line radius 6 mono 12,5 text-strong, awalan “=”
accent-text, caret 1,5×15 accent-ink. Kanan: chip tipe (22px pill,
latar moss-50 border moss-100 teks t-rupiah 11,5/600, swatch 7×7
radius 2) dan sum pill 26px radius 6 bg-surface border line: ikon
sigma 14 + “Jumlah” 11,5 text-muted + nilai mono 500 text-strong.

### 5.5 Rail kiri — 52px, bg-sunken, border kanan line

Padding 8 0, gap 4. Tombol 38×38 radius 9 ikon 20 text-muted; hover
bg hover + text; on: sel-fill + text-strong + **bilah kiri 3px accent**
(radius 0 3 3 0, inset vertikal 9). Isi: Pilih (on), Tabel, Filter,
Bagan, Komentar, Riwayat; spacer; Inspektur, Pengaturan.

### 5.6 Grid — bg-surface

- Sel: tinggi 24, padding 0 8, teks 12,5, garis kanan/bawah line-soft,
  ellipsis. Angka rata kanan.
- Kepala kolom (huruf): sticky, tinggi 26, bg-sunken, teks 11,5/600
  text-muted rata tengah, border bawah line-strong, kanan line.
  Kolom terpilih: amber-100 + text-strong + inset atas 2px accent.
  Sudut kiri-atas 38px berisi ikon grid 14.
- Nomor baris: sticky kiri, lebar 38, bg-sunken, 11,5/500 text-faint
  rata tengah, border kanan line. Baris terpilih: amber-100 +
  text-strong 700.
- Baris kepala tabel (baris 1): bg-sunken, 600 text-strong, border
  bawah line-strong, sticky di bawah kepala huruf; **stripe tipe 2px**
  di tepi atas sel (Teks ink-400, Angka t-angka, Rupiah t-rupiah,
  Tanggal t-tanggal, Status t-status); lencana tipe 9,5px/700
  uppercase tracking 0,04em padding 1 5 radius 3 bg-surface border
  line text-muted (mis. “TGL”, “RP”); chevron filter 14 text-faint di
  kanan, hover text-strong.
- Warna teks sel per tipe: c-teks/c-angka/c-rupiah/c-tanggal/c-status
  = token t-*. Total: 700 text-strong. Kosong: “—” text-faint.
  Catatan pada sel: penanda kotak 6×6 radius 2 amber-400 di kanan
  tengah.
- Zebra: baris data genap bg paper-100 (gelap `#1D222C`), kecuali sel
  terpilih. Kepala tabel tidak ikut zebra.
- Seleksi: isi sel-fill; tepi 2px sel-line (inset per sisi); handle
  8×8 accent border 1,5 bg-surface radius 2 di sudut kanan-bawah sel
  jangkar. Di contoh HTML seleksi H2:K8 dengan jangkar H2.
- Lencana status: tinggi 18 padding 0 7 pill 10,5/600, titik 5px
  sewarna teks. ok moss-50/moss-700, warn ochre-50/ochre-600, bad
  clay-50/clay-700, info sea-50/sea-700 (gelap: teks turunan §3.3.1).
- Scrollbar contoh: vertikal 11px bg-sunken border kiri line, thumb
  6px radius 3 line-strong; horizontal 11px serupa.

### 5.7 Inspektur kanan — 300px, bg-sunken, border kiri line

Kepala 38px padding 0 12 border bawah line: ikon panel 16 accent-ink +
“Inspektur” 12,5/700 text-strong; kanan tombol sematkan/tutup 26×26.
Segmented: margin 10 12 4, padding 3, bg-app border line-soft radius
6; tombol flex-1 24px radius 4 11,5/500 text-muted; on bg-raised
text-strong 600 sh-1 (Ringkasan/Format/Riwayat). Badan: padding
8 12 12, gap kartu 10, scroll. Kartu: bg-raised border line radius 9
padding 10 11; judul kartu 10px uppercase tracking 0,09em 700
text-faint. Kartu rentang: ref mono 15/500 text-strong + meta 11,5
text-muted + chip tipe. Statistik: grid 2 kolom gap 8; stat padding
8 9 radius 6 bg-sunken border line-soft; label 10px uppercase 700
text-faint; nilai mono 13,5/500 text-strong; stat sorotan amber-50
border amber-200 nilai accent-text. Batang mini: tinggi 58, gap 5,
batang radius 2 2 0 0 ink-300, tertinggi accent; label sumbu mono
9,5 text-faint. Properti: baris kv padding 5 0 border bawah dashed
line 12,5, label text-muted nilai 600 text-strong. Catatan: avatar
22 lingkaran ink-800 (atau sea-500) teks putih 9,5/700; teks 11,5
text-muted, nama 600 text-strong. Kaki: padding 10 12 border atas
line, tombol sekunder kecil full-width “Rapikan kolom”.

### 5.8 Sheetbar — 34px, bg-app, border atas line

Padding 0 10 gap 6. Navigasi 24×24 radius 4 text-muted hover.
Tab sheet 26px padding 0 12 radius 6 12,5/500 text-muted ikon 14;
aktif bg-raised text-strong 600 sh-1 border line + **garis bawah 2px
accent** (inset kiri/kanan 9) + ikon accent-ink; tombol tambah 26×26
text-faint. Kanan: alat 26×26 (garis grid, bekukan, tampilan).

### 5.9 Statusbar — 26px, bg-sunken, border atas line

Padding 0 12 gap 14, teks 11,5 text-muted. Kiri: LED 6px moss-500 +
“Siap”; dimensi seleksi; “Jumlah/Rata-rata/Hitung” dengan nilai mono
600 text-strong. Kanan: toggle tampilan 22×20 radius 4 (on sel-fill
text-strong), zoom: track 120×4 radius 2 line, isian line-strong,
knob 12 bg-raised border 2 accent-ink, persen mono.

### 5.10 Dialog Masuk — 460px, radius 14, sh-3

Overlay di atas frame. Dialog bg-raised border line-strong radius 14
overflow hidden; **strip atas 4px gradasi** `linear-gradient(90deg,
amber-400, amber-200 60%, paper-300)`. Isi padding 22 24 20. Judul
18/600 text-strong; sub 12,5 text-muted. Kartu identitas: flex gap 12
padding 12 radius 9 bg-sunken border line; avatar 38×38 radius 11
amber-100 border amber-200 ikon user 20 accent-text; judul 13,5
text-strong, teks 11,5 text-muted. Field: label 11,5/600 text-muted
margin-bottom 5; input 36px radius 6 border line-strong bg-surface
padding 0 11 teks 13,5 text-strong; fokus border accent + halo 3px
amber-100; placeholder text-faint. Hint 11,5 text-muted. Catatan
lokal: moss-50 border moss-100 teks moss-700 11,5 radius 6 padding
8 10 ikon kunci 14. Kaki: rata kanan gap 8, Batal ghost, Simpan Profil
primer (ikon check 14).

### 5.11 Tombol umum & keadaan

`.btn` 30px padding 0 13 radius 6 12,5/600 gap ikon 7. Primer: accent,
teks ink-950, sh-1, hover amber-300. Sekunder: bg-raised border
line-strong text-strong, hover hover. Ghost: text-muted, hover hover +
text. Danger: clay-50 teks clay-700 border clay-100. Kecil 26px
padding 0 10 11,5. Chip: 22px pill border line bg-surface text-muted
11,5/600 swatch 7×7 radius 2; varian rp moss. Input kecil contoh
30px radius 6 border line-strong bg-surface; fokus sama seperti
dialog. Switch §5.1. Keadaan yang digambar HTML: hover, on/aktif,
fokus input, seleksi, belum tersimpan, tab baru. **Tidak digambar**
(→ turunan §7.4): disabled, pressed, fokus keyboard, error input,
loading, drag.

## 6. Ikon (persis HTML)

Sprite SVG 40 simbol, viewBox 20×20, stroke currentColor, fill none,
**stroke-width 1,6**, linecap/linejoin round. Ukuran pakai: 20 (ribbon
besar, rail), 16 (standar), 14 (kecil: QAT pendamping, chevron, chip).
Logo pengecualian: stroke 2 pada glyph 18/13px.
Simbol: grid, search, save, undo, redo, print, chev, paste, cut, copy,
brush, al/ac/ar (rata), wrap, merge, pct, rp, sort, filter, find,
table, chart, comment, history, cursor, plus, x, check, fx, sigma,
panel, sliders, sparkle, pin, lock, user, eye, rows, bolt.
Warna ikon mengikuti teks konteksnya; ikon aktif/aksen accent-ink
(terang) / accent (gelap), ikon pasif text-faint/on-chrome-muted.
Di egui ikon digambar vektor di kode (bukan font ikon); pertahankan
geometri stroke 1,6/20 dan ujung membulat agar bahasa visual sama.
Ikon berwarna kategori (galeri dsb.) di luar HTML: pakai palet
semantik/tipe di §2.4, bukan hijau Excel/Meta biru.

## 7. Pemetaan ke permukaan aplikasi kjsheet

### 7.1 Aturan umum

- Token semantik §3 adalah sumber tunggal; primitif hanya untuk
  menurunkan token baru. Setiap pasangan teks/latar baru masuk uji
  kontras (4,5:1 teks, 3:1 glyph) kedua tema.
- **Warna & font workbook menang atas tema**: isi sel, warna font
  eksplisit, gaya tabel dari file tidak ditimpa token. Token tipe data
  (t-*) hanya untuk teks sel yang tidak menetapkan warna sendiri, dan
  stripe/lencana kepala kolom adalah lapisan UI di atas baris kepala —
  bukan format yang ditulis ke file.
- Chrome/UI memakai Plus Jakarta Sans; rumus/kotak nama/angka UI IBM
  Plex Mono. Isi sel mengikuti font workbook; workbook baru boleh
  berdefault Jakarta (keputusan koordinator) dengan catatan digit
  proporsional §4.
- Tema gelap bukan sekadar invert: chrome lebih gelap dari bg-app,
  permukaan naik = lebih terang, aksen kunyit tetap, seleksi cokelat
  gelap `#39301A` bergaris kunyit.

### 7.2 Editor (digambar HTML — ikuti §5 persis)

Titlebar+QAT+breadcrumb+search+autosave+Simpan+Masuk, tabstrip ribbon,
ribbon per tab (grup/label/keadaan on), bar rumus + chip tipe + sum
pill, rail kiri, grid (kepala huruf/nomor, stripe tipe, zebra,
seleksi+handle, lencana status, penanda catatan), Inspektur
(Ringkasan/Format/Riwayat), sheetbar, statusbar. Nama aplikasi di
titlebar: **kjsheet** + logo §9 ukuran 22.
Catatan perilaku yang tidak ditentukan HTML: search Ctrl K, autosave,
dan chip tipe/sum pill adalah elemen visual di HTML — fungsi nyatanya
mengikuti kemampuan aplikasi; jangan tampilkan kontrol yang tidak
berfungsi tanpa penanda jujur.

### 7.3 Beranda / backstage (tidak digambar HTML — turunan)

- Latar bg-app; panel/kartu bg-raised border line radius 14 sh-2;
  judul 22/700 text-strong, sub 13,5 text-muted.
- Navigasi kiri turunan rail+tabstrip: bila memakai band tinta,
  item aktif pill accent teks ink-950; bila di atas kertas, item aktif
  sel-fill + bilah kiri 3px accent seperti rail.
- Kartu file/template: bg-surface border line radius 9, hover border
  line-strong + sh-1, fokus halo amber-100 border accent; thumbnail
  grid mini memakai stripe tipe & zebra; meta mono 11,5 text-muted.
- Tombol utama (Buku kerja kosong/Buka) primer kunyit; sekunder
  seperti §5.11. Daftar Recent: baris hover, titik belum-tersimpan
  accent, pemisah line-soft.
- Strip gradasi amber 4px (§5.10) boleh dipakai sebagai penanda merek
  di kepala Beranda/dialog penting — jangan di setiap panel.

### 7.4 Dialog, menu, popup, tooltip, toast (sebagian turunan)

- Dialog umum mengikuti §5.10: radius 14, sh-3, overlay, judul 18,
  field 36 fokus kunyit, kaki Batal ghost + aksi primer; aksi
  destruktif memakai danger, bukan primer. Dialog kecil (konfirmasi)
  boleh 400–460px; dialog besar (Pengaturan) panel kiri bg-sunken +
  isi bg-raised, item aktif sel-fill + bilah accent.
- Menu/popup/filter: bg-raised border line radius 9 sh-2 padding 4;
  item 28–30px radius 6 teks 12,5; hover hover; terpilih active +
  check accent-ink; pemisah line-soft; shortcut mono 11 text-faint.
  Popup filter: kepala bg-sunken, checkbox aksen kunyit (centang
  ink-950 di atas accent).
- Tooltip: bg-chrome teks on-chrome 11,5 radius 6 padding 5 8 sh-2.
- Toast/notice: kartu bg-raised border line radius 9 sh-2, bilah kiri
  3px semantik (moss/ochre/clay/sea), teks 12,5; latar tint semantik
  hanya untuk banner di dalam jendela (moss-50 dsb., gelap §3.2/3.3).
- Keadaan turunan: disabled teks text-faint + latar bg-sunken tanpa
  bayangan; pressed active; fokus keyboard halo 2–3px amber-100 +
  border accent (gelap: halo `#3A3118`); error input border clay-500 +
  teks clay-700 (gelap `#F0A58E`); loading: overlay bg-app tembus +
  kartu bg-raised radius 14 + progress accent di atas line — tanpa
  overlay bila proses < ±400ms (keputusan performa 0.23.0 tetap
  berlaku).

### 7.5 Permukaan lain (turunan)

- Pivot/bagan/galeri gaya: permukaan bg-surface/bg-raised, seri warna
  dari palet tipe/semantik (sea, moss, ochre, plum, clay, kunyit),
  gridline line-soft, label text-muted, sorotan accent.
- Editor kode/makro: bg-surface, teks mono Plex, gutter bg-sunken
  nomor text-faint, baris aktif sel-fill, sintaks dari t-*/semantik.
- Cetak/pratinjau: halaman paper-50 di atas bg-app (gelap: halaman
  tetap terang seperti kertas, chrome mengikuti tema).
- Halaman web/WASM: token sama; font dibundel sama seperti desktop
  (§8) atau fallback sistem bila ukuran bundel jadi masalah —
  keputusan koordinator, catat di rilis.

## 8. Font — lisensi, sumber, checksum

Diunduh terkandung ke `assets/fonts/` (tanpa script, tanpa install
global). Keduanya **SIL Open Font License 1.1**; file lisensi ikut
disimpan dan wajib ikut terdistribusi bersama font.

| File | Bobot | Versi font | Ukuran | sha256 |
|---|---|---|---|---|
| PlusJakartaSans-Regular.ttf | 400 | 2.071 | 128.972 B | `bd6276d4060e3b1ebc45047469e0bb86b08f301ba681cdf1ceb6245ea10478d2` |
| PlusJakartaSans-Medium.ttf | 500 | 2.071 | 129.180 B | `c77bab757d7402ec6d9341d5f7ddaafb2474e17026792697ba4624c7dc89caf7` |
| PlusJakartaSans-SemiBold.ttf | 600 | 2.071 | 129.288 B | `65dbcedb6596a41c30869729eb31cb57d1f5edfe365684314bba8a1994eaa4cb` |
| PlusJakartaSans-Bold.ttf | 700 | 2.071 | 128.988 B | `5f5342ef76862b5b5365d1dff1a667629dfa484e388dd602552f647219c3870f` |
| IBMPlexMono-Regular.ttf | 400 | 2.3 | 135.580 B | `6a3412f058c7d8dfd9170c41e85ade48e5156ecb89356110ca57a0a27734af46` |
| IBMPlexMono-Medium.ttf | 500 | 2.3 | 136.704 B | `a9b4c49bb299e05b5f6c481e7fb5e78943d2793249a0c8874ab574a2d1ea6755` |
| PlusJakartaSans-OFL.txt | — | OFL 1.1 | 4.402 B | `995c7199cab65954f545996326755daee7b63cc6b42b06c13da1f9502ab08a99` |
| IBMPlexMono-OFL.txt | — | OFL 1.1 | 4.456 B | `7e6b2818edbd8f6a01ae80641cc8f16a51080d08fb4e532be3a0b6f74adb07da` |


Sumber resmi (diakses 23 Desember 2026):

- Plus Jakarta Sans statis:
  `https://raw.githubusercontent.com/googlefonts/PlusJakartaSans/master/fonts/ttf/PlusJakartaSans-{Regular,Medium,SemiBold,Bold}.ttf`
  (repo sumber yang dirujuk `METADATA.pb` google/fonts; lisensi
  “Copyright 2020 The Plus Jakarta Sans Project Authors”, OFL 1.1).
  Di google/fonts keluarga ini hanya ada sebagai variable font
  `PlusJakartaSans[wght].ttf`; statis diambil dari repo sumbernya agar
  tiap bobot bisa didaftarkan sebagai family egui tersendiri.
- IBM Plex Mono statis + lisensi:
  `https://raw.githubusercontent.com/google/fonts/main/ofl/ibmplexmono/IBMPlexMono-{Regular,Medium}.ttf`
  dan `.../OFL.txt` (“Copyright © 2017 IBM Corp. with Reserved Font
  Name "Plex"”, OFL 1.1). Nama “Plex” adalah Reserved Font Name —
  jangan rename font hasil modifikasi memakai nama itu.
- Lisensi Jakarta:
  `https://raw.githubusercontent.com/google/fonts/main/ofl/plusjakartasans/OFL.txt`.

Verifikasi isi font (fontTools): family/PS name benar, OS/2 weight
400/500/600/700 dan 400/500, unitsPerEm 1000, glif Jakarta 1.188,
Plex Mono 1.033. Jakarta punya fitur `tnum` (lihat §4), Plex Mono
digit seragam. Cakupan: kedua font **tidak** punya `✓` (Jakarta),
`✕`, `▢`, `Σ` — glif simbol/window-controls/centang harus dari ikon
vektor atau fallback sistem, jangan sampai jadi kotak tofu. Italic
tidak diunduh (HTML tidak memakainya selain tombol I miring sebagai
label): UI italic butuh fallback/sintetis atau unduhan italic resmi
terpisah. Catatan repo: aturan Craft menyarankan font lewat
craft-fonts; penempatan di `assets/fonts/` mengikuti instruksi rilis
0.25.0 — koordinator yang memutuskan jalur bundel final, lisensi OFL
tetap wajib menyertai.

## 9. Logo kjsheet

Baru, orisinal, mengikuti bahasa HTML: tile membulat kunyit `#F0B429`
(radius 108/512) + glyph grid tinta `#10141C` (rect outline stroke 40,
garis kepala & kolom stroke 36, geometri sama dengan logo HTML
rect+garis) + kotak kecil terisi di sel kanan-bawah sebagai echo
handle seleksi. Monogram “kj” tidak dipakai di ikon (kurang terbaca
di 16px dan glyph grid lebih khas spreadsheet); wordmark teks
“kjsheet” di samping logo memakai Plus Jakarta Sans 600/700.
Di titlebar logo tampil 22×22 radius 6 sesuai §5.1 (skala dari ikon
yang sama).

File di `assets/app-icon/` (logo lama izs tidak dihapus/diganti di
tahap ini):

- `kjsheet.svg` — sumber vektor tulisan tangan (viewBox 512).
- `kjsheet-{512,256,128,64,48,32,24,16}.png` — render PIL
  supersample 8× dari geometri SVG yang sama, resize Lanczos.
- `kjsheet.ico` — multi-ukuran 16/24/32/48/64/128/256 (7 entri,
  terverifikasi `file` + PIL).

Hasil render diperiksa visual pada 512/128/64/48/32/24/16: glyph dan
titik handle tetap terbaca sampai 16px. sha256 `kjsheet-512.png`
`e4ed54464cb747d7af05caf438720f12efa5f47f612c5b1ba31b1c391cd46d95`,
`kjsheet.ico` `42e2d92212c514f62e13f00c45e24be3770cf3dca09da5ff27b0fa073d506f3c`,
`kjsheet.svg` `5ff29f849e73a46471631c7770a53647e629319bcca094ff59f5968f528d08ec`.

## 10. Batas & keputusan terbuka

- HTML adalah rancangan visual statis satu frame 1440×904; perilaku
  responsif jendela sempit, multi-dokumen, dan keadaan §7.4 adalah
  turunan, belum divalidasi Ilham.
- Klaim kontras panel HTML diganti hitungan ulang §3.3.
- Digit Jakarta proporsional tanpa `tnum` aktif di egui (§4) — perlu
  uji visual angka sel sebelum menjanjikan kerataan kolom.
- Font italic, glif simbol, dan jalur bundel font final (§8) belum
  diputuskan; OFL wajib menyertai distribusi apa pun jalurnya.
- Penggantian pemakaian logo izs → kjsheet dan rename aplikasi adalah
  pekerjaan subagent rename, bukan dokumen ini.
