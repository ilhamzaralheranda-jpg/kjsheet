# kjsheet 0.25.0 — paket coba Windows x86_64

Aplikasi spreadsheet Rust lokal/offline untuk remedial dan operasional:
tanpa akun, tanpa iklan. Antarmuka Bahasa Indonesia,
format region Indonesia (Rp, dd/mm/yyyy, desimal koma), templat remedial
kolom U–Z + DASHBOARD. Asisten AI tersembunyi dan mati secara default;
hanya bisa diaktifkan di Pengaturan dengan API key milikmu sendiri
(prototipe ini belum menyimpan kunci dan tidak memanggil jaringan AI).
Semua data tetap di komputermu.

## Cara memasang (installer, disarankan)

1. Jalankan `kjsheet-0.25.0-windows-x64-setup.exe`.
2. Installer memasang per-pengguna ke
   `%LOCALAPPDATA%\Programs\kjsheet`, tanpa hak admin. Ada pilihan
   shortcut Desktop dan pendaftaran menu "Open with" untuk .xlsx/.csv
   (tidak merebut aplikasi default Excel).
3. Setelah terpasang, buka dari Start Menu: **kjsheet**. Hapus lewat
   Settings > Apps > kjsheet > Uninstall.
4. Coba templatnya: di Beranda pilih **Template Remedial**, atau shortcut
   Start Menu "Contoh Template Remedial".

## Pindah dari IlhamzarSheet (nama lama)

Sejak 0.25.0 aplikasi ini bernama **kjsheet** (sebelumnya IlhamzarSheet).
Installer memasang ke folder baru `%LOCALAPPDATA%\Programs\kjsheet` dan
menghapus shortcut lama IlhamzarSheet di Start Menu/Desktop, diganti shortcut
kjsheet. Folder program lama `%LOCALAPPDATA%\Programs\IlhamzarSheet`
**tidak dihapus diam-diam**: ia tertinggal beserta entri
Settings > Apps > IlhamzarSheet, jadi hapus sendiri lewat entri itu bila
kjsheet sudah berjalan baik. Pengaturanmu (profil Masuk, daftar Terakhir
Dibuka + pin, bahasa/tema, tanda tangan tersimpan, tautan pembaruan)
disalin otomatis sekali dari `%APPDATA%\IlhamzarSheet` ke
`%APPDATA%\kjsheet` saat kjsheet pertama dibuka; folder lama tidak diubah
atau dihapus.

## Cara menjalankan versi portabel (ZIP cadangan)

1. Ekstrak file ZIP ke folder mana pun (mis. `Dokumen\kjsheet`).
2. Klik dua kali `kjsheet.exe`. Tidak ada instalasi, tidak perlu
   hak admin.
3. Berkas contoh ada di folder `contoh\` (`template-remedial.xlsx`,
   `remedial-contoh.xlsx`, `remedial-contoh.csv` — data fiktif).

Kebutuhan: Windows 10/11 64-bit dengan driver grafis biasa
(DirectX 12/Vulkan/OpenGL dari driver GPU). Tidak perlu memasang runtime
tambahan.

## Peringatan SmartScreen (penting)

Paket ini **belum ditandatangani digital** (code signing), jadi Windows
SmartScreen kemungkinan menampilkan "Windows protected your PC" saat pertama
kali dijalankan. Itu peringatan umum untuk aplikasi baru tanpa sertifikat,
bukan bukti berkas ini berbahaya — tetapi jangan abaikan begitu saja.

Hanya lanjutkan bila kamu percaya berkas ini memang berasal dari kami dan
checksum SHA-256 arsipnya cocok dengan yang kami kirim. Bila yakin:
klik **More info** → **Run anyway**. Bila ragu atau checksum tidak cocok,
jangan jalankan dan tanyakan dulu ke pengirimnya.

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
- Paket ini hasil cross-compile dari Linux dan belum diuji langsung di
  mesin Windows oleh kami; laporkan bila ada yang tidak berjalan.

## Lisensi

kjsheet dibangun di atas komponen open-source berlisensi
MIT OR Apache-2.0. Lihat `LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`, dan
`ATTRIBUTION.md` di paket ini. Logo kjsheet adalah karya orisinal proyek ini.
