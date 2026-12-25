# Lisensi dependensi kjsheet

Audit 25 Desember 2026 dari `Cargo.lock` (788 paket) terhadap metadata lokal yang tersedia (registry crates.io terunduh + checkout git dependensi). Lisensi yang tidak terbaca dari metadata lokal ditandai **tidak diketahui** — bukan ditebak. Paket tidak diketahui umumnya dependensi platform lain (macOS/Android/WASM/Windows target lain) yang tidak terunduh di mesin build ini; periksa di crates.io sebelum distribusi biner untuk platform tersebut.

## Ringkasan

| Lisensi (SPDX, apa adanya dari metadata) | Paket |
|---|---:|
| MIT OR Apache-2.0 | 301 |
| **tidak diketahui (metadata lokal tidak ada)** | 145 |
| MIT | 111 |
| Apache-2.0 OR MIT | 63 |
| Unicode-3.0 | 30 |
| MIT OR Apache-2.0 (workspace kjsheet/GridCraft) | 21 |
| Apache-2.0 | 17 |
| MIT/Apache-2.0 | 16 |
| Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | 13 |
| BSD-3-Clause | 12 |
| MIT OR Apache-2.0 OR Zlib | 6 |
| Unlicense OR MIT | 5 |
| ISC | 5 |
| Apache-2.0/MIT | 4 |
| Zlib OR Apache-2.0 OR MIT | 3 |
| BSL-1.0 | 3 |
| Zlib | 3 |
| BSD-2-Clause | 2 |
| MPL-2.0 | 2 |
| CC0-1.0 OR MIT-0 OR Apache-2.0 | 2 |
| MIT OR Zlib OR Apache-2.0 | 2 |
| BSD-3-Clause OR Apache-2.0 | 2 |
| Apache-2.0 OR ISC OR MIT | 2 |
| Unlicense/MIT | 2 |
| Apache-2.0 WITH LLVM-exception | 2 |
| (MIT OR Apache-2.0) AND Unicode-3.0 | 2 |
| BSD-2-Clause OR Apache-2.0 OR MIT | 2 |
| 0BSD OR MIT OR Apache-2.0 | 1 |
| BSD-3-Clause AND MIT | 1 |
| BSD-3-Clause/MIT | 1 |
| Apache-2.0 AND MIT | 1 |
| (Apache-2.0 OR MIT) AND BSD-3-Clause | 1 |
| (MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0 | 1 |
| CC0-1.0 | 1 |
| Apache-2.0 AND ISC | 1 |
| Apache-2.0 OR BSD-3-Clause | 1 |
| Apache-2.0 OR GPL-2.0-only | 1 |

## Perlu perhatian

- `colored 2.2.0` — **MPL-2.0** (copyleft lemah per berkas; modifikasi pada berkas MPL harus tetap MPL).
- `option-ext 0.2.0` — **MPL-2.0** (idem).
- `clipboard-win 5.4.1`, `error-code 3.4.0`, `xxhash-rust 0.8.21` — **BSL-1.0** (Boost Software License, permisif; bukan Business Source License).
- `self_cell 1.3.0` — `Apache-2.0 OR GPL-2.0-only`; proyek memakai pilihan **Apache-2.0**.
- `epaint_default_fonts` — `(MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0` (font tertanam upstream egui; teks lisensi di `NOTICE`/`ATTRIBUTION.md`).
- 30 paket `Unicode-3.0` (data Unicode/ICU) dan 2 paket `(MIT OR Apache-2.0) AND Unicode-3.0` — permisif dengan atribusi.
- Tidak ditemukan GPL/AGPL/LGPL murni, SSPL, EPL, atau lisensi sumber-tertutup di antara 643 paket yang lisensinya terbaca.
- Kode proyek sendiri dan fork GridCraft: **MIT OR Apache-2.0** (`LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`, `ATTRIBUTION.md`). Token Astryx: MIT. Font Plus Jakarta Sans & IBM Plex Mono: SIL OFL 1.1. Nama/logo ArtCraft adalah merek dagang pemiliknya, tidak termasuk dalam repo ini.

## Tidak diketahui (145 paket)

Metadata lisensi tidak ada di cache lokal mesin audit (paket tidak terunduh untuk target ini). Daftar lengkap:

- `accesskit_ios 0.2.1`
- `accesskit_macos 0.27.1`
- `android-activity 0.6.1`
- `android-properties 0.2.2`
- `android_system_properties 0.1.6`
- `anstream 1.0.1`
- `anstyle-parse 1.0.1`
- `anstyle-query 1.1.6`
- `anstyle-wincon 3.0.12`
- `block2 0.5.1`
- `block2 0.6.2`
- `cgl 0.3.2`
- `clap 4.6.7`
- `clap_builder 4.6.7`
- `clap_complete 4.6.12`
- `clap_derive 4.6.7`
- `clap_lex 1.1.2`
- `clap_mangen 0.2.33`
- `colorchoice 1.0.6`
- `combine 4.6.8`
- `core-foundation 0.9.4`
- `core-foundation 0.10.1`
- `core-foundation-sys 0.8.7`
- `core-graphics 0.23.2`
- `core-graphics-types 0.1.3`
- `crossbeam-channel 0.5.17`
- `crunchy 0.2.4`
- `deranged 0.5.9`
- `dispatch 0.2.0`
- `dispatch2 0.3.1`
- `fiat-crypto 0.3.0`
- `fmv-macos-events 0.1.0`
- `foreign-types 0.5.0`
- `foreign-types-macros 0.2.4`
- `foreign-types-shared 0.3.1`
- `hermit-abi 0.5.3`
- `iana-time-zone-haiku 0.1.2`
- `is_terminal_polyfill 1.70.2`
- `jni 0.22.4`
- `jni-macros 0.22.4`
- `jni-sys 0.3.1`
- `jni-sys 0.4.1`
- `jni-sys-macros 0.4.1`
- `js-sys 0.3.106`
- `keyboard-types 0.8.3`
- `kqueue 1.2.1`
- `kqueue-sys 1.1.2`
- `libredox 0.1.25`
- `muda 0.21.2`
- `ndk 0.9.0`
- `ndk-context 0.1.1`
- `ndk-sys 0.6.0+11769913`
- `num-conv 0.2.2`
- `num_enum 0.7.6`
- `num_enum_derive 0.7.6`
- `objc-sys 0.3.5`
- `objc2 0.5.3`
- `objc2 0.6.5`
- `objc2-app-kit 0.2.2`
- `objc2-app-kit 0.3.2`
- `objc2-av-foundation 0.3.2`
- `objc2-avf-audio 0.3.2`
- `objc2-cloud-kit 0.2.2`
- `objc2-cloud-kit 0.3.2`
- `objc2-contacts 0.2.2`
- `objc2-core-audio 0.3.2`
- `objc2-core-audio-types 0.3.2`
- `objc2-core-data 0.2.2`
- `objc2-core-data 0.3.2`
- `objc2-core-foundation 0.3.2`
- `objc2-core-graphics 0.3.2`
- `objc2-core-image 0.2.2`
- `objc2-core-image 0.3.2`
- `objc2-core-location 0.2.2`
- `objc2-core-media 0.3.2`
- `objc2-core-services 0.3.2`
- `objc2-core-text 0.3.2`
- `objc2-core-video 0.3.2`
- `objc2-encode 4.1.0`
- `objc2-foundation 0.2.2`
- `objc2-foundation 0.3.2`
- `objc2-image-io 0.3.2`
- `objc2-io-kit 0.3.2`
- `objc2-io-surface 0.3.2`
- `objc2-link-presentation 0.2.2`
- `objc2-media-toolbox 0.3.2`
- `objc2-metal 0.2.2`
- `objc2-metal 0.3.2`
- `objc2-quartz-core 0.2.2`
- `objc2-quartz-core 0.3.2`
- `objc2-symbols 0.2.2`
- `objc2-ui-kit 0.2.2`
- `objc2-ui-kit 0.3.2`
- `objc2-uniform-type-identifiers 0.2.2`
- `objc2-user-notifications 0.2.2`
- `once_cell_polyfill 1.70.2`
- `orbclient 0.3.55`
- `pin-project 1.1.13`
- `pin-project-internal 1.1.13`
- `plain 0.2.3`
- `plist 1.10.3`
- `portable-atomic 1.15.0`
- `portable-atomic-util 0.2.8`
- `powerfmt 0.2.1`
- `r-efi 5.3.0`
- `r-efi 6.0.0`
- `raw-window-metal 1.1.0`
- `redox_syscall 0.4.1`
- `redox_syscall 0.5.18`
- `redox_syscall 0.9.4`
- `redox_users 0.5.3`
- `roff 1.1.1`
- `rustls-platform-verifier-android 0.2.0`
- `security-framework 3.7.0`
- `security-framework-sys 2.17.0`
- `send_wrapper 0.6.0`
- `simd_cesu8 1.2.0`
- `slotmap 1.1.1`
- `strsim 0.11.1`
- `time 0.3.55`
- `time-core 0.1.9`
- `time-macros 0.2.32`
- `tokio 1.53.2`
- `utf8parse 0.2.2`
- `wasi 0.11.1+wasi-snapshot-preview1`
- `wasip2 1.0.4+wasi-0.2.12`
- `wasm-bindgen 0.2.129`
- `wasm-bindgen-futures 0.4.79`
- `wasm-bindgen-macro 0.2.129`
- `wasm-bindgen-macro-support 0.2.129`
- `wasm-bindgen-shared 0.2.129`
- `web-sys 0.3.106`
- `webpki-root-certs 1.0.9`
- `wgpu-core-deps-apple 30.0.1`
- `wgpu-core-deps-emscripten 30.0.1`
- `wgpu-core-deps-wasm 30.0.1`
- `winapi-i686-pc-windows-gnu 0.4.0`
- `windows_aarch64_gnullvm 0.52.6`
- `windows_aarch64_msvc 0.52.6`
- `windows_i686_gnu 0.52.6`
- `windows_i686_gnullvm 0.52.6`
- `windows_i686_msvc 0.52.6`
- `windows_x86_64_gnullvm 0.52.6`
- `windows_x86_64_msvc 0.52.6`
- `wit-bindgen 0.57.1`

Audit ini inventaris metadata, bukan nasihat hukum.

