#!/bin/sh
# Builds the Windows program and its installer on Linux.
# Needs: rustup target x86_64-pc-windows-gnu, mingw-w64, nsis.
set -e
cd "$(dirname "$0")/.."
target=x86_64-pc-windows-gnu
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc
cargo build --release --target $target
rm -rf dist
mkdir -p dist/Rustube-Music
cp target/$target/release/rustube-music.exe README.md LICENSE THIRD-PARTY.txt dist/Rustube-Music/
cp "$(ls -t target/$target/release/build/webview2-com-sys-*/out/x64/WebView2Loader.dll | head -1)" dist/Rustube-Music/
makensis -V2 -DVERSION="$version" -DFILES="$PWD/dist/Rustube-Music" installer/rustube-music.nsi
mv "installer/Rustube-Music-Setup-$version.exe" dist/
ls -l dist
