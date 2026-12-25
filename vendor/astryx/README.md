# Astryx — referensi token terkandung (bukan dependensi runtime)

Install terkandung 22 Desember 2026 atas persetujuan eksplisit Ilham, untuk
mengambil token desain resmi Astryx (design system Meta) sebagai acuan
`crates/ui-egui/src/theme.rs` IlhamzarSheet 0.22.0. Aplikasi Rust/egui tidak
memakai React/StyleX dan tidak membaca folder ini saat build atau runtime.

## Isi

- `package.json` / `package-lock.json` — paket privat
  `ilhamzarsheet-astryx-reference`, versi dipin persis:
  `@astryxdesign/core@0.7.32`, `@astryxdesign/theme-neutral@0.7.32`.
- `node_modules/` — hasil install (diabaikan git, lihat `.gitignore` di sini).
  npm ikut memasang peer dependency-nya (react, react-dom,
  `@stylexjs/stylex`, lucide-react, dll.; total 12 paket, ±112 MB di disk /
  86.980.157 byte apparent). Itu hanya bahan bacaan token, bukan untuk
  dijalankan. Folder ini boleh dihapus kapan pun dan dipasang ulang dengan
  perintah di bawah; `tokens.json` + `tokens-extract/` adalah hasil yang
  dipertahankan.
- `tokens.json` — 288 token efektif terstruktur (`core_defaults`,
  `theme_neutral_overrides`, `effective_neutral`), light/dark terpisah.
- `tokens-extract/` — salinan mentah CSS tema/core yang relevan plus
  `extract-tokens.py` (parser teks biasa, tidak menjalankan kode paket)
  untuk membuat ulang `tokens.json`.
- `LICENSE-astryx` — catatan lisensi (paket npm tidak menyertakan file
  LICENSE; field `license: MIT` ada di package.json kedua paket).

## Cara install ulang (terkandung)

```sh
cd vendor/astryx
npm install --ignore-scripts --no-audit --no-fund \
  @astryxdesign/core@0.7.32 @astryxdesign/theme-neutral@0.7.32
python3 tokens-extract/extract-tokens.py   # setelah menyalin ulang CSS mentah
```

Aturan yang dipakai dan harus dipertahankan:

- Selalu `--ignore-scripts`: `@astryxdesign/core` punya
  `postinstall: node scripts/postinstall.mjs` (juga `@astryxdesign/cli`,
  yang sengaja tidak dipasang — 27,1 MB unpacked plus Babel/esbuild-wasm,
  tidak dibutuhkan untuk token). Script itu tidak pernah dijalankan di sini.
- Tanpa sudo, tanpa install global, tanpa kredensial/API key, tanpa menulis
  di luar folder proyek.
- Jangan menjalankan wizard/init CLI Astryx di repo ini; token dibaca dari
  CSS terpasang saja.
- Pemetaan token ke Rust ada di `docs/astryx-token-mapping.md`.
