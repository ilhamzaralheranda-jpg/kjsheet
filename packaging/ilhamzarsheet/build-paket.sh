#!/usr/bin/env bash
# Paket rilis kjsheet (VERSION di bawah): Linux portabel + Windows 11 installer/portabel.
# Semua terkandung di folder proyek: toolchain .rustup/.cargo-home, llvm-mingw dan
# NSIS di .syslibs/ (llvm-mingw 20261215 ucrt; NSIS 3.13 dari paket Debian diekstrak,
# tanpa sudo). Hasil akhir di ~/workspace/your_files/kjsheet/.
set -euo pipefail
cd "$(dirname "$0")/../.."
export RUSTUP_HOME=$PWD/.rustup CARGO_HOME=$PWD/.cargo-home CARGO_TARGET_DIR=$PWD/target
export PATH=$PWD/.cargo-home/bin:$PATH
VERSION=0.28.0
OUT=$HOME/workspace/your_files/kjsheet
mkdir -p "$OUT" dist

# --- Linux release (27m37s saat pertama; inkremental sesudahnya) ---
cargo build --release -p gridcraft -j2
test "$(./target/release/gridcraft --version)" = "kjsheet $VERSION" \
  || { echo "--version tidak cocok: $(./target/release/gridcraft --version) != kjsheet $VERSION" >&2; exit 1; }
ICON_PNG=assets/app-icon/kjsheet-512.png;  [ -f "$ICON_PNG" ] || ICON_PNG=assets/app-icon/ilhamzarsheet-512.png
ICON_ICO=assets/app-icon/kjsheet.ico;  [ -f "$ICON_ICO" ] || ICON_ICO=assets/app-icon/ilhamzarsheet.ico
echo "Ikon paket: $ICON_PNG / $ICON_ICO"
rm -rf dist/kjsheet-$VERSION-linux-x86_64
mkdir -p dist/kjsheet-$VERSION-linux-x86_64/contoh
cp target/release/gridcraft dist/kjsheet-$VERSION-linux-x86_64/kjsheet
strip dist/kjsheet-$VERSION-linux-x86_64/kjsheet
cp "$ICON_PNG" dist/kjsheet-$VERSION-linux-x86_64/kjsheet.png
cp contoh/template-remedial.xlsx contoh/remedial-contoh.xlsx contoh/remedial-contoh.csv \
   dist/kjsheet-$VERSION-linux-x86_64/contoh/
cp LICENSE-MIT LICENSE-APACHE NOTICE ATTRIBUTION.md assets/fonts/PlusJakartaSans-OFL.txt assets/fonts/IBMPlexMono-OFL.txt dist/kjsheet-$VERSION-linux-x86_64/
cp tools/paket/README-CARA-COBA-linux.md dist/kjsheet-$VERSION-linux-x86_64/README-CARA-COBA.md
# Contoh manifes pembaruan (Bantuan > Periksa Pembaruan): untuk diunggah ke server rilis sendiri.
cat > dist/kjsheet-$VERSION-linux-x86_64/kjsheet.desktop <<'EOF'
[Desktop Entry]
Type=Application
Name=kjsheet
Comment=Spreadsheet lokal untuk remedial dan operasional
Exec=kjsheet %f
Icon=kjsheet
Terminal=false
Categories=Office;Spreadsheet;
MimeType=application/vnd.openxmlformats-officedocument.spreadsheetml.sheet;text/csv;
StartupWMClass=app.kjsheet
EOF
(cd dist && tar czf "$OUT/kjsheet-$VERSION-linux-x86_64.tar.gz" kjsheet-$VERSION-linux-x86_64 \
          && zip -qr "$OUT/kjsheet-$VERSION-linux-x86_64.zip" kjsheet-$VERSION-linux-x86_64)

# --- Windows x86_64 (cross-compile gnu + llvm-mingw terkandung) ---
# Catatan: rustc windows-gnu menautkan -lgcc_eh/-lgcc; llvm-mingw tidak menyediakannya,
# jadi buat shim di folder lib mingw terkandung:
M=$PWD/.syslibs/llvm-mingw-20261215-ucrt-ubuntu-22.04-x86_64
ln -sf libunwind.a "$M/x86_64-w64-mingw32/lib/libgcc_eh.a"
ln -sf "$M/lib/clang/23/lib/windows/libclang_rt.builtins-x86_64.a" "$M/x86_64-w64-mingw32/lib/libgcc.a"
export MINGW=$M/bin
export PATH=$MINGW:$PATH
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=$MINGW/x86_64-w64-mingw32-gcc
export CC_x86_64_pc_windows_gnu=$MINGW/x86_64-w64-mingw32-gcc
export CXX_x86_64_pc_windows_gnu=$MINGW/x86_64-w64-mingw32-g++
export AR_x86_64_pc_windows_gnu=$MINGW/x86_64-w64-mingw32-ar
export RUSTFLAGS="-C target-feature=+crt-static"
rustup target add x86_64-pc-windows-gnu
cargo build --release -p gridcraft --target x86_64-pc-windows-gnu -j2

rm -rf dist/windows-payload dist/kjsheet-$VERSION-windows-x64
for d in dist/windows-payload dist/kjsheet-$VERSION-windows-x64; do
  mkdir -p "$d/contoh"
  cp target/x86_64-pc-windows-gnu/release/gridcraft.exe "$d/kjsheet.exe"
  "$MINGW/x86_64-w64-mingw32-strip" "$d/kjsheet.exe"
  cp "$ICON_ICO" "$d/kjsheet.ico"
  cp "$ICON_PNG" "$d/kjsheet.png"
  cp contoh/template-remedial.xlsx contoh/remedial-contoh.xlsx contoh/remedial-contoh.csv "$d/contoh/"
  cp LICENSE-MIT LICENSE-APACHE NOTICE ATTRIBUTION.md assets/fonts/PlusJakartaSans-OFL.txt assets/fonts/IBMPlexMono-OFL.txt "$d/"
  cp tools/paket/README-CARA-COBA-windows.md "$d/README-CARA-COBA.md"
done
(cd dist && zip -qr "$OUT/kjsheet-$VERSION-windows-x64-portable.zip" kjsheet-$VERSION-windows-x64)

# --- Installer NSIS per-pengguna ---
NSISDIR=$PWD/.syslibs/nsis/usr/share/nsis "$PWD/.syslibs/nsis/usr/bin/makensis" -V2 \
  -DAPPVERSION="$VERSION" -DPAYLOAD="$PWD/dist/windows-payload" \
  -DOUTFILE="$OUT/kjsheet-$VERSION-windows-x64-setup.exe" \
  packaging/ilhamzarsheet/installer.nsi

(cd "$OUT" && sha256sum kjsheet-*.exe kjsheet-*.zip kjsheet-*.tar.gz | tee SHA256SUMS.txt)
ls -lh "$OUT"
