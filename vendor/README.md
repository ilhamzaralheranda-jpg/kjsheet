# Vendor

`hayro-syntax/` dan `hayro-jbig2/` (dependensi path-nya) adalah salinan vendor dari `vendor/` di
storytold/craft-libs rev d525cf04982a102cd219b437c96f4823b831d436
(hayro-syntax 0.7.2, Apache-2.0 OR MIT; lihat LICENSE-* di dalamnya dan
SOURCE.json untuk asal-usulnya). Diperlukan agar build Windows terkompilasi:
`craft-print` di Windows mengaktifkan fitur `content` pada `craft-pdf`, yang
memakai `TypedIter::committed()` — metode yang hanya ada di salinan vendor
upstream ini, bukan di hayro-syntax 0.7.2 dari crates.io. Patch-nya
didaftarkan di `[patch.crates-io]` pada Cargo.toml akar.
