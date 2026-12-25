# kjsheet 0.25.0 — paket coba Linux x86_64

Aplikasi spreadsheet Rust lokal/offline untuk remedial dan operasional:
tanpa akun, tanpa iklan. Antarmuka Bahasa Indonesia,
format region Indonesia (Rp, dd/mm/yyyy, desimal koma), templat remedial
kolom U–Z + DASHBOARD. Asisten AI tersembunyi dan mati secara default;
hanya bisa diaktifkan di Pengaturan dengan API key milikmu sendiri
(prototipe ini belum menyimpan kunci dan tidak memanggil jaringan AI).
Semua data tetap di komputermu.

## Cara menjalankan

1. Ekstrak arsip ini ke folder mana pun.
2. Jalankan berkas `kjsheet` (klik dua kali di pengelola berkas, atau
   dari terminal: `./kjsheet`).
3. Coba templatnya: di Beranda pilih **Template Remedial**, atau buka
   berkas contoh di folder `contoh/` (`template-remedial.xlsx`,
   `remedial-contoh.xlsx`, `remedial-contoh.csv` — data fiktif).

Opsional: salin `kjsheet.desktop` ke `~/.local/share/applications/`
dan sesuaikan baris `Exec=`/`Icon=` ke lokasi ekstrakmu agar muncul di menu
aplikasi. Tidak ada instalasi dan tidak perlu hak admin.

## Pindah dari IlhamzarSheet (nama lama)

Sejak 0.25.0 aplikasi ini bernama **kjsheet** (sebelumnya IlhamzarSheet).
Pengaturanmu (profil Masuk, daftar Terakhir Dibuka + pin, bahasa/tema, tanda
tangan tersimpan, tautan pembaruan) disalin otomatis sekali dari
`~/.config/ilhamzarsheet` ke `~/.config/kjsheet` saat kjsheet pertama
dibuka; folder lama tidak diubah atau dihapus. Ekstrak lama IlhamzarSheet
boleh dihapus manual bila kjsheet sudah berjalan baik.

## Kebutuhan sistem

Linux x86_64 dengan pustaka grafis umum (X11 dan/atau Wayland, OpenGL/Vulkan
dari driver GPU). Binary hanya terhubung dinamis ke `libc`, `libm`, dan
`libgcc_s` (hasil `ldd` saat paket dibuat); pustaka jendela/grafis
(X11/Wayland, OpenGL/Vulkan, xkbcommon) dimuat saat berjalan, jadi distro
desktop umum (Ubuntu, Debian, Fedora, Arch) dengan driver GPU biasa sudah
cukup. Bila muncul galat pustaka hilang, pasang paket pustaka tersebut dari
manajer paket distromu.

Cek versi dari terminal: `./kjsheet --version`
→ `kjsheet 0.25.0`.

## Pembaruan

Di aplikasi: **Bantuan > Periksa Pembaruan**, lalu **Unduh Versi Terbaru**.
Tombol itu membuka halaman rilis kjsheet di GitHub
(https://github.com/ilhamzaralheranda-jpg/kjsheet/releases)
di browser; unduh installer terbaru dari sana dan jalankan untuk memperbarui.
Tautan unduhan dapat diubah di Pengaturan > Pembaruan. Aplikasi tidak
memperbarui dirinya sendiri secara diam-diam.

## Batas versi alpha ini

- Ini prototipe Fase 1 yang masih alpha. Jangan jadikan satu-satunya salinan data
  penting: simpan cadangan berkasmu, dan periksa hasil simpan XLSX sebelum
  dipakai untuk pekerjaan resmi.
- Dialog yang lebih dalam, panel pivot/bagan, dan sebagian menu konteks
  masih berbahasa Inggris.
- Asisten AI belum berfungsi; kolom API key di Pengaturan hanya draf sesi.
- Belum ada installer dan belum ditandatangani digital; paket ini portabel.

## Lisensi

kjsheet dibangun di atas komponen open-source berlisensi
MIT OR Apache-2.0. Lihat `LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`, dan
`ATTRIBUTION.md` di paket ini. Logo kjsheet adalah karya orisinal proyek ini.
