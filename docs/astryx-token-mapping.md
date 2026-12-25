# Pemetaan token Astryx → kjsheet

Sumber token resmi Astryx (design system Meta) yang dipasang terkandung untuk
acuan tema kjsheet 0.22.0, dan rencana pemetaannya ke token Rust di
`crates/ui-egui/src/theme.rs` (`Tokens::palette`, `apply`, `popup_frame`,
`menu_frame`, `primary_button`, `secondary_button`). Dokumen ini rencana
pemetaan; perubahan kode Rust dilakukan terpisah dan tetap harus lulus
`contrast_tests` (WCAG 4,5:1 teks, 3:1 glyph, kedua tema).

## Sumber dan cara install terkandung

- Tanggal: 22 Desember 2026, atas persetujuan eksplisit Ilham untuk install
  terkandung melewati peringatan risiko eksekusi.
- Paket terpasang persis (dipin di `vendor/astryx/package.json` +
  `package-lock.json`): `@astryxdesign/core@0.7.32` dan
  `@astryxdesign/theme-neutral@0.7.32`, lisensi MIT (field `license` di
  package.json; tidak ada file LICENSE di dalam tarball npm — lihat
  `vendor/astryx/LICENSE-astryx`).
- Lokasi: `vendor/astryx/` saja. Tanpa sudo, tanpa install global, tanpa
  kredensial/API key, tanpa menulis di luar folder proyek.
- Perintah: `npm install --ignore-scripts --no-audit --no-fund
  @astryxdesign/core@0.7.32 @astryxdesign/theme-neutral@0.7.32`
  (Node v24.22.1, npm 10.9.4).
- Script paket yang ditemukan lewat `npm view … scripts` sebelum install:
  - `@astryxdesign/core`: `postinstall: node scripts/postinstall.mjs`
    (tidak dijalankan, `--ignore-scripts` selalu dipakai). Tidak ada
    `preinstall`/`prepare`.
  - `@astryxdesign/theme-neutral`: tidak ada script install
    (hanya `build`). Tidak ada `preinstall`/`postinstall`/`prepare`.
  - `@astryxdesign/cli@0.7.32`: `postinstall: node scripts/postinstall.mjs`,
    unpacked 27.144.891 byte dengan dependensi berat (Babel, esbuild-wasm,
    jscodeshift, postcss, …). **Tidak dipasang** — tidak dibutuhkan untuk
    membaca token, dan wizard/init-nya memang tidak boleh dijalankan di repo
    ini.
- Ukuran: core unpacked 40.095.576 byte, theme-neutral 377.021 byte
  (angka registry). Hasil install 12 paket (npm ikut memasang peer:
  react 19.3.1, react-dom 19.3.1, `@stylexjs/stylex` 0.19.2,
  lucide-react 1.94.0, intl-messageformat 11.2.15 + 3 paket `@formatjs`,
  scheduler 0.28.0, styleq 0.2.1) — `node_modules` ±112 MB di disk
  (86.980.157 byte apparent; lucide-react ±50 MB dan core+theme ±54 MB
  penyumbang terbesar). `node_modules` diabaikan git
  (`vendor/astryx/.gitignore`) dan boleh dihapus; yang dipertahankan
  `tokens.json` + `tokens-extract/`.
- Hasil ekstraksi: `vendor/astryx/tokens.json` (288 token efektif:
  268 `core_defaults`, 257 `theme_neutral_overrides`) dari CSS mentah di
  `vendor/astryx/tokens-extract/` (`core-astryx.css`,
  `theme-neutral-theme.css`, `theme-neutral-fonts.css`,
  `core-tailwind-theme.css`, `theme-neutral-palette.config.json`) dengan
  parser teks `tokens-extract/extract-tokens.py`. Nilai light/dark di CSS
  ter-encode sebagai `light-dark(light, dark)` dan sudah dipisah di JSON.

### Dua lapisan yang harus dibedakan

Astryx punya nilai **core default** (aksen biru Meta `#0064E0`) dan tema
**neutral** yang menimpanya (aksen nyaris hitam, font Figtree, radius lebih
bulat, bayangan lebih kuat, durasi lebih cepat). "Efektif neutral" =
core ditimpa neutral. Untuk kjsheet, lapisan yang diadopsi adalah
permukaan/border/state/tipografi neutral, sedangkan aksen diambil dari core
(lihat "Disesuaikan").

## Token kunci Astryx (nilai persis, efektif neutral kecuali disebut core)

### Warna permukaan, teks, border, aksen

| Token Astryx | Light | Dark | Core default (bila beda) |
|---|---|---|---|
| `--color-background-body` | `#f1f1f1` | `#1b1b1b` | `#F1F4F7` / `#111112` |
| `--color-background-surface` | `#ffffff` | `#262626` | `#FFFFFF` / `#1F1F22` |
| `--color-background-card` | `#ffffff` | `#1b1b1b` | `#FFFFFF` / `#1F1F22` |
| `--color-background-popover` | `#ffffff` | `#1b1b1b` | `#FFFFFF` / `#28292C` |
| `--color-background-muted` | `#f1f1f1` | `#1b1b1b` | `#0536590C` / `#1111127F` |
| `--color-background-inverted` | `#1b1b1b` | `#ffffff` | `#0A1317` / `#FFFFFF` |
| `--color-text-primary` | `#000000` | `#ffffff` | `#0A1317` / `#DFE2E5` |
| `--color-text-secondary` | `#474747` | `#9e9e9e` | `#445564` / `#B0B5BB` |
| `--color-text-disabled` | `#919191` | `#525252` | `#A4B0BC` / `#6F747C` |
| `--color-icon-primary` | `#000000` | `#ffffff` | `#0A1317` / `#DFE2E5` |
| `--color-icon-secondary` | `#6a6a6a` | `#9e9e9e` | `#4E606F` / `#AAAFB5` |
| `--color-icon-disabled` | `#919191` | `#525252` | `#A4B0BC` / `#6F747C` |
| `--color-border` | `#00000014` (hitam 8%) | `#ffffff1A` (putih 10%) | `#05365919` / `#F2F4F619` |
| `--color-border-emphasized` | `#d4d4d4` | `#525252` | `#CCD3DB` / `#494D53` |
| `--color-border-control` | `#d4d4d4` | `#525252` | `#878D95` / `#666A70` |
| `--color-accent` | `#1b1b1b` | `#f1f1f1` | **`#0064E0` / `#0171E3`** |
| `--color-on-accent` | `#ffffff` | `#111111` | `#FFFFFF` / `#FFFFFF` |
| `--color-accent-muted` | `#0000000e` (6%) | `#ffffff0c` (5%) | `#0082FB33` / `#0082FB3F` |
| `--color-neutral` | `#0000000F` (6%) | `#ffffff1A` (10%) | `rgba(5,54,89,.1)` / `rgba(223,226,229,.2)` |
| `--color-overlay` | `#00000080` (50%) | `#000000CC` (80%) | `#01122866` / `#11111299` |
| `--color-info` | `#0074e2` | `#6d9cfe` | `#0064E0` / `#0064E0` |
| `--color-success` | `#198100` | `#64af4c` | `#0D8626` / `#0D8626` |
| `--color-warning` | `#ffce2f` | `#ffce2f` | `#E9AF08` / `#F2C00B` |
| `--color-error` | `#c9303a` | `#ff705d` | `#E3193B` / `#F5394F` |
| `--color-text-info` | `#0067ce` | `#a1caff` | via `--color-text-blue` |
| `--color-text-success` | `#2f7d33` | `#90ca90` | via `--color-text-green` |
| `--color-text-warning` | `#836700` | `#eec448` | via `--color-text-yellow` |
| `--color-text-error` | `#c0262c` | `#ffaea7` | via `--color-text-red` |

Keluarga status muted/pasangan teksnya juga lengkap di `tokens.json`:
`--color-{info,success,warning,error}-muted`, `--color-on-*-muted`,
`--color-background-{red,orange,yellow,green,teal,cyan,blue,purple,pink,gray}`
beserta `--color-border-*`, `--color-icon-*`, `--color-text-*` per warna,
palet data `--color-data-categorical-*` (10 warna) dan ramp
`--color-data-{blue,shamrock,orange,pink,purple,red,teal,yellow,gray}-1..5`,
serta `--color-syntax-*` (keyword `#6b187c`/`#efa8ff`, string
`#0b5615`/`#a4d6a3`, number `#733100`/`#ffb37e`, comment
`#525252`/`#b9b9b9`, function `#00458c`/`#a1caff`, background
`#ffffff`/`#111111`, dll.).

### State: hover, pressed, focus, disabled, selected

| Token Astryx | Light | Dark |
|---|---|---|
| `--color-overlay-hover` | `#0000000D` (hitam 5%) | `#ffffff0D` (putih 5%) |
| `--color-overlay-pressed` | `#0000001A` (hitam 10%) | `#ffffff1A` (putih 10%) |
| `--shadow-inset-hover` | `inset 0 0 0 2px #0074e24D` (biru info 30%) | sama |
| `--shadow-inset-selected` | `inset 0 0 0 2px #0074e280` (biru info 50%) | sama |
| `--shadow-inset-success/-warning/-error` | `inset 0 0 0 2px #2f7d334D` / `#f8d36a4D` / `#de47454D` | sama |
| `--focus-outline-width/-style/-offset` (core) | `2px` / `solid` / `3px` | sama |
| `--focus-outline-color` (core) | `var(--color-accent)` | `var(--color-accent)` |
| `--color-text-disabled` / `--color-icon-disabled` | `#919191` | `#525252` |
| `--color-track` / `--color-skeleton` | `#c6c6c6` / `#d4d4d4` | `#5e5e5e` / `#525252` |

Catatan: tidak ada token `--color-*-selected` khusus; seleksi dinyatakan
dengan ring inset 2px di atas (dan `--color-accent-muted`/`--color-neutral`
sebagai isian lembut). Hover/pressed adalah overlay alpha di atas permukaan,
bukan warna solid — di atas putih, hover ≈ `#F2F2F2`, pressed ≈ `#E6E6E6`.

### Radius, spacing, ukuran kontrol, border

| Token Astryx | Nilai | Core default |
|---|---|---|
| `--radius-none` | `0px` | `0px` |
| `--radius-inner` | `0.375rem` = 6px | `4px` |
| `--radius-element` | `0.625rem` = 10px | `8px` |
| `--radius-container` | `0.75rem` = 12px | `12px` |
| `--radius-page` | `1.75rem` = 28px | `28px` |
| `--radius-chat` | `28px` | `var(--radius-container)` |
| `--radius-full` | `9999px` | `9999px` |
| `--spacing-0 / -0-5 / -1 / -1-5 / -2 / -3 / -4` | 0 / 2 / 4 / 6 / 8 / 12 / 16px (`0`, `0.125`, `0.25`, `0.375`, `0.5`, `0.75`, `1rem`) | sama (core) |
| `--spacing-5 … -12` | 20 / 24 / 28 / 32 / 36 / 40 / 44 / 48px (`1.25rem` … `3rem`) | sama (core) |
| `--size-element-sm / -md / -lg` (core) | `28px` / `32px` / `36px` | — |
| `--border-width` (core) | `1px` | — |

Skala spacing berbasis 4px; padding kartu neutral `--spacing-3` (12px),
padding section `--spacing-3`, padding kontrol segmented `--spacing-1` (4px)
terlihat dari override komponen di `theme.css`.

### Tipografi

- Keluarga: neutral `--font-family-body`/`-heading` =
  `Figtree, -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Helvetica,
  Arial, sans-serif`; `--font-family-code` =
  `ui-monospace, "SF Mono", Monaco, Consolas, "Liberation Mono",
  "Courier New", monospace`. Core tanpa Figtree (langsung `-apple-system, …`).
  Figtree ter-bundle sebagai woff2 400/500/600/700 latin + latin-ext
  (SIL OFL 1.1, `fonts/figtree.LICENSE.txt` di paket).
- Skala ukuran (base rem, sebelum dynamic-type scaling neutral; px pada
  root 16px): `4xs` 6, `3xs` 7, `2xs` 8, `xs` 10, `sm` 12, `base` 14,
  `lg` 17, `xl` 20, `2xl` 24, `3xl` 29, `4xl` 35, `5xl` 42px
  (`0.375` … `2.625rem`). Neutral membungkusnya dengan
  `min(calc(<rem> * var(--_dynamic-type-…, 1)), <ukuran berikutnya>)`.
- Berat (core): normal 400, medium 500, semibold 600, bold 700.
- Peran teks (ukuran / berat / line-height): body 14/400/1,4286;
  supporting 12/400/1,6667; label 14/500/1,4286; large 17/600/1,4118;
  code 14/400/1,4286; heading-1 24/600/1,3333; heading-2 20/600/1,4;
  heading-3 17/**700**/1,4118; heading-4 14/**700**/1,4286;
  heading-5 12/600/1,6667; heading-6 10/600/1,6;
  display-1 42/400/1,2381; display-2 35/400/1,2571; display-3 29/400/1,3793.
  (Heading-3/4 bold adalah override neutral; core semibold. Display-3
  leading core 1,2414.)

### Bayangan / elevasi

Neutral (lebih kuat dari core, plus ring inset 1px di dark):

- `--shadow-low`: `0 2px 4px oklch(0 0 0/5%)`, `0 4px 8px oklch(0 0 0/10%)`,
  inset ring transparan (light); dark 25%/40% + ring putih 8%.
- `--shadow-med`: `0 2px 4px /5%`, `0 4px 12px /10%` (light);
  dark 35%/50% + ring putih 12%.
- `--shadow-high`: `0 4px 6px /10%`, `0 12px 24px /15%` (light);
  dark 50%/70% + ring putih 15%.
- `--color-shadow`: `#0000001A` (10%) light, `#0000004D` (30%) dark.
- Core default lebih lembut, mis. low =
  `0 1px 1px rgba(0,0,0,.1)`, `0 2px 8px rgba(0,0,0,.1)` (dark `.2`).

### Gerak

Durasi neutral: fast 125ms (min 95, max 165), medium 300ms (225–400),
slow 700ms (525–935), exit = fast. Core lebih lambat (175/410/975ms).
Easing (core): standard/entrance/move `cubic-bezier(0.24, 1, 0.4, 1)`,
exit `cubic-bezier(0.3, 0, 0.6, 0.6)`.

## Pemetaan ke token Rust saat ini (`crates/ui-egui/src/theme.rs`)

Nilai "saat ini" dari `Tokens::palette` (light/dark). Keputusan:
**adopsi** = pakai nilai Astryx apa adanya; **sesuaikan** = pakai struktur/
peran Astryx dengan nilai kjsheet; **tidak dipakai** = alasannya di
bagian berikutnya.

### Warna chrome

| Token Rust | Saat ini (light/dark) | Token Astryx | Rencana |
|---|---|---|---|
| `window`, `tab_bar`, `status_bar` | `#F3F3F3` / `#292929` | `--color-background-body` `#f1f1f1`/`#1b1b1b` | **Adopsi** |
| `ribbon` | `#FFFFFF` / `#333333` | `--color-background-surface` `#ffffff`/`#262626` | **Adopsi** |
| `menu_bg` | `#FFFFFF` / `#303030` | `--color-background-popover` `#ffffff`/`#1b1b1b` | **Sesuaikan**: dark popover neutral sama gelap dengan body; pakai surface dark `#262626` agar popup tetap terangkat dari window, ditambah ring border + shadow-med |
| `input_bg` | `#FFFFFF` / `#1F1F1F` | `--color-background-card`/`-surface` | **Adopsi** surface (`#ffffff`/`#262626`); di dark input sedikit lebih terang dari window |
| `tab_active` | `#FFFFFF` / `#3A3A3A` | `--color-background-surface` | **Sesuaikan**: light adopsi putih; dark pertahankan lebih terang dari tab_bar (mis. `#333333`) agar tab aktif terbaca |
| `desk` (Page Layout) | `#DEDEDE` / `#3A3A3A` | `--color-background-muted` `#f1f1f1`/`#1b1b1b` | **Sesuaikan**: pertahankan kontras meja vs halaman putih; muted neutral terlalu dekat ke body |
| `text` | `#242424` / `#EEEEEE` | `--color-text-primary` `#000000`/`#ffffff` | **Sesuaikan**: adopsi peran, lunakkan sedikit (mis. `#111111`/`#F5F5F5`, sejalan `--color-on-light`/`--color-background-body` dark) agar tidak sekeras hitam-putih murni di chrome padat; wajib cek kontras |
| `text_dim` | `#616161` / `#B0B0B0` | `--color-text-secondary` `#474747`/`#9e9e9e` | **Adopsi**, cek `contrast_tests` (light jadi lebih gelap = aman; dark lebih redup) |
| `text_disabled` | `#B0B0B0` / `#707070` | `--color-text-disabled` `#919191`/`#525252` | **Adopsi** |
| `separator`, `ribbon_border` | `#E0E0E0`/`#484848`, `#E3E3E3`/`#404040` | `--color-border` hitam 8% / putih 10% | **Adopsi** sebagai alpha (`Color32::from_black_alpha(20)` ≈ 8%, putih alpha 26 ≈ 10%) agar bekerja di atas semua permukaan |
| `input_border` | `#D1D1D1` / `#505050` | `--color-border-control` `#d4d4d4`/`#525252` | **Adopsi** (hampir identik) |
| `hover` | `#EBEBEB` / `#424242` | `--color-overlay-hover` 5% | **Adopsi** sebagai overlay alpha hitam 13 / putih 13 |
| `pressed` | `#DDDDDD` / `#4D4D4D` | `--color-overlay-pressed` 10% | **Adopsi** sebagai overlay alpha hitam 26 / putih 26 |
| `accent` | `#0064E0` / `#4DA3FF` | core `--color-accent` `#0064E0`/`#0171E3`; neutral `#1b1b1b`/`#f1f1f1` | **Sesuaikan**: pertahankan biru Meta core (light sudah persis sama); dark pertahankan `#4DA3FF` yang lebih terang dari `#0171E3` demi kontras glyph di permukaan gelap. Aksen nyaris hitam neutral **tidak** dipakai — akan menghilangkan sinyal interaktif dan bertabrakan dengan teks primer |
| `accent_dark` | `#0050B3` / `#2F86E8` | `--color-text-info` `#0067ce`/`#a1caff` | **Sesuaikan**: pertahankan turunan aksen saat ini |
| `accent_soft` | `#E7F0FE` / `#17365D` | core `--color-accent-muted` `#0082FB33`/`#0082FB3F`; neutral `--color-background-blue` `#b9d7ff`/`#253c5a` | **Sesuaikan**: pertahankan isian lembut biru saat ini (muted neutral terlalu jenuh untuk seleksi baris/menu) |
| `on_accent` | `#FFFFFF` / `#0A1F3D` | `--color-on-accent` | **Sesuaikan** mengikuti aksen biru, bukan aksen neutral |
| `brand`, `brand_dark`, `brand_soft`, `on_brand` | hijau izs `#0E7A3D`/`#35B25F`, `#0A5C2C`/`#2FA84F`, `#E6F4EA`/`#173D28`, putih/`#0B1F17` | — (merek sendiri); terdekat `--color-success` `#198100`/`#64af4c`, `--color-background-green` `#bce0bb`/`#2b422b` | **Sesuaikan**: aksen merek tetap hijau izs apa adanya; success semantik boleh memakai nilai Astryx terpisah dari brand |
| `danger` | `#C42B1C` / `#FF9585` | `--color-error` `#c9303a`/`#ff705d`, teks error `#c0262c`/`#ffaea7` | **Adopsi** peran error; pilih varian teks untuk teks, varian fill untuk isian — cek kontras dark |
| `warning`, `on_warning` | `#F2C32E`, `#1F1F1F` | `--color-warning` `#ffce2f`, `--color-on-warning` `#111111` | **Adopsi** |
| `notice_warn_bg/border`, `notice_info_bg/border` | `#FFF4CE`/`#F0C36E`, `#EAF2FB`/`#B9D2EC` (dark menyusul) | `--color-background-yellow` `#fae19e`/`#453a1c` + `--color-border-yellow` `#e3c36c`/`#c29900`; `--color-background-blue` `#b9d7ff`/`#253c5a` + `--color-border-blue` `#a1caff`/`#5aa0f8` | **Sesuaikan**: adopsi pasangan dark Astryx; light pertahankan yang lebih pucat agar strip info tidak berteriak di atas ribbon |
| `cat[8]` (ikon kategori) | palet sendiri | `--color-data-categorical-*` | **Sesuaikan**: kandidat adopsi — blue `#1e81f0`/`#5aa0f8`, green `#4a984c`/`#85bb85`, orange `#d97000`/`#eb9352`, red `#ed5753`/`#ee736c`, purple `#9f3cb5`/`#b870c9`, teal `#009986`/`#4fb1a0`, amber dari `--color-data-yellow-3` `#b18c00`, slate dari `--color-data-neutral` `#848484`/`#9e9e9e`. Wajib lulus glyph 3:1 di ribbon/menu/hover; beberapa warna light (orange, amber) berisiko |
| `syntax` | keyword/string/number/comment/builtin sendiri | `--color-syntax-*` neutral | **Adopsi** kandidat: keyword `#6b187c`/`#efa8ff`, string `#0b5615`/`#a4d6a3`, number `#733100`/`#ffb37e`, comment `#525252`/`#b9b9b9`, builtin = function `#00458c`/`#a1caff`; cek kontras di `input_bg` baru |
| `shadow` | hitam alpha 40 / 90 | `--color-shadow` 10% / 30% + `--shadow-low/med/high` | **Sesuaikan**: lihat elevasi di bawah |
| `paper`, `ref_colors`, `recording`, `breakpoint`, `badge_py`, `error_check_green`, `warning_fill/ink` | khusus spreadsheet/makro | — | **Tidak dipakai** dari Astryx; pertahankan (tidak ada padanan semantik) |

### Warna di atas sheet — tidak diganti Astryx

Sheet tetap putih di kedua tema (keputusan yang sudah tertanam di
`theme.rs` dan diuji `sheet_tokens_follow_the_sheet_not_the_theme`).
`grid_bg`, `gridline`, `page_break`, `header_*`, `sel_fill`, `active_row`,
`sel_border` (hijau Excel `#107C41`), `cell_text`, `sheet_control_*`,
`sheet_track/thumb/fill/focus`, `sheet_ref_colors`, `sheet_macro_*`,
`sheet_trace_*`, `sheet_py_tag` **tidak** dipetakan ke token Astryx:
kepadatan dan kebiasaan Excel/WPS di area grid dipertahankan, dan warna
seleksi sel tetap hijau, bukan ring biru `--shadow-inset-selected`.
Ring inset Astryx hanya kandidat untuk kartu/list terpilih di dialog/home.

### Radius, spacing, kontrol, elevasi, fokus

| Aspek Rust saat ini | Astryx | Rencana |
|---|---|---|
| Widget radius 2–3px (`apply`), menu 8px, window 10px | inner 6, element 10 (core 8), container 12 | **Sesuaikan**: ribbon/grid tetap 2–3px (kepadatan Excel/WPS); tombol/input dialog pakai inner 6px; tombol primer dialog/home element core 8px (neutral 10px terlalu bulat untuk chrome desktop padat) |
| `popup_frame` radius 12, margin 14 | container 12, spacing-4 = 16 | **Adopsi** radius 12; margin naik ke 16 |
| `menu_frame` radius 10, margin 6 | container 12, spacing-1/2 = 4/8 | **Sesuaikan**: radius 12 agar satu bahasa dengan popup; margin 6 dipertahankan (menu padat) |
| `primary_button`/`secondary_button` radius 8 | element 10 / core 8 | **Adopsi** core 8 (sudah sama) |
| `item_spacing (6,4)`, `button_padding (6,3)`, `interact_size.y = 22` | spacing 4px base; element sm/md/lg 28/32/36 | **Sesuaikan**: skala 4px diadopsi sebagai kosakata (4/6/8/12/16); tinggi interaksi ribbon tetap 22px, kontrol dialog 28px (sm), tombol primer dialog 32px (md), 36px (lg) hanya home/hero |
| `popup_shadow` offset `[0,4]` blur 16, satu alpha | shadow-low/med/high berlapis + ring inset dark | **Sesuaikan**: egui hanya satu shadow; pakai geometri med (offset `[0,4]`, blur 12) dengan alpha ±10% light / ±50% dark, dan stroke separator 1px yang sudah ada berperan sebagai ring inset. Bila nanti token dipecah: low = menu, med = popup/dialog, high = modal |
| `popup_focus_ring()` = accent, `sheet_focus` hijau | focus outline 2px, offset 3px, warna accent | **Adopsi** ketebalan 2px + offset 3px untuk kontrol dialog/popup; warna tetap accent biru (bukan aksen neutral); fokus di sheet tetap hijau |
| Scrim dialog (belum token khusus) | `--color-overlay` 50% / 80% | **Adopsi** kandidat token `overlay` baru |

### Tipografi

| Rust saat ini (`apply`) | Astryx | Rencana |
|---|---|---|
| Body/Button 13px, Small 11px, Heading bold 18px, Mono 12px | body 14/400/1,4286; supporting 12/400/1,6667; label 14/500; heading-3 17/700; heading-2 20/600 | **Sesuaikan**: chrome ribbon/sheet tetap 13px (kepadatan); body dialog/home 14px; supporting naik 11 → 12px; heading dialog 17px bold, judul home 20px semibold; line-height body 1,4286 sebagai acuan jarak baris teks dialog |
| Font UI platform + fallback egui; sel mengikuti font workbook | Figtree (OFL) + fallback `-apple-system, "Segoe UI", …` | **Tidak dipakai** untuk sekarang: jangan embed/redistribusi file Figtree tanpa keputusan lisensi/font terpisah (aturan craft-fonts di `theme.rs`); urutan fallback Astryx menguatkan pilihan font UI platform saat ini (Segoe UI di Windows). Nama Figtree hanya dicatat sebagai acuan rasa |
| Berat regular/bold saja | 400/500/600/700 | **Sesuaikan**: medium 500 → regular, semibold 600 → bold, sampai ada face UI berbobot menengah |

### Gerak

**Sesuaikan**: durasi neutral fast 125ms / medium 300ms dan easing
`cubic-bezier(0.24, 1, 0.4, 1)` hanya untuk transisi popup/home, bukan
interaksi grid/ribbon (harus instan), dan tetap menghormati reduced-motion.
Slow 700ms tidak dipakai di chrome spreadsheet.

## Tidak dipakai + alasan

- `--color-accent` neutral nyaris hitam (`#1b1b1b`/`#f1f1f1`) dan
  `--color-text-accent`/`--color-icon-accent` turunannya: menghilangkan
  sinyal interaktif, bertabrakan dengan teks primer, dan mengalahkan aksen
  biru Meta core + hijau merek izs yang sudah mapan.
- `--radius-page` 28px, `--radius-chat` 28px, `--radius-full` (kecuali
  badge pill yang sudah ada): bahasa aplikasi konsumen/chat, bukan chrome
  spreadsheet desktop.
- Display 29–42px dan heading-1 24px untuk chrome: hanya kandidat judul
  home kosong/hero, bukan dialog/ribbon.
- Dynamic-type scaling neutral (`--_scaled-font-size-*`,
  `--_dynamic-type-*`): mekanisme web/iOS; egui memakai ukuran titik tetap
  + zoom aplikasi sendiri.
- Ramp data 1–5 per warna (`--color-data-*-1..5`): hanya bila chart
  membutuhkan skala sekuensial; kategori cukup categorical. Jangan
  mengganti palet chart/table-style yang sudah diuji paritas Excel.
- Token chat/segmented/card/section spesifik komponen
  (`--astryx-card-padding`, dll. di override komponen `theme.css`):
  bukan token tema; padding kartu/section cukup dirujuk sebagai
  spacing-3 = 12px.
- File font Figtree dan ikon Lucide dari theme-neutral: di luar ruang
  lingkup token; ikon kjsheet digambar sendiri di kode dan font
  mengikuti aturan craft-fonts/platform. (Lucide-react juga penyumbang
  ±50 MB dari install terkandung — alasan lain `node_modules` tidak
  dipertahankan di git.)
- React/StyleX/CLI Astryx sebagai dependensi: aplikasi Rust native;
  Astryx di sini referensi token saja.

## Ringkasan keputusan

Diadopsi apa adanya: permukaan body/surface, teks sekunder/disabled,
border alpha + border-control, overlay hover/pressed, warning, radius
container 12, skala spacing 4px, fokus 2px/offset 3, scrim overlay.
Disesuaikan: aksen biru core + hijau izs (bukan aksen neutral), teks primer
dilunakkan, menu dark memakai surface, radius element core 8, tinggi
kontrol mengikuti kepadatan ribbon/dialog, tipografi 13px chrome /
14px dialog, bayangan med satu lapis egui, palet kategori/syntax sebagai
kandidat yang wajib lulus kontras. Tidak dipakai: aksen neutral, radius
page/chat, display besar di chrome, dynamic type, ramp data penuh, font/
ikon ter-bundle, dan seluruh warna di atas sheet tetap milik spreadsheet.
