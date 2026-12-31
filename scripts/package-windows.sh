#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
release=src-tauri/target/x86_64-pc-windows-msvc/release
exe="$release/riftzero.exe"
version=$(node -p 'require("./package.json").version')
installer="RiftZero_${version}_x64-setup.exe"
portable="RiftZero-v${version}-Windows-x64.zip"
setup="$release/bundle/nsis/$installer"
out=dist-windows
mkdir -p "$out"
test -s "$exe"
test -s "$setup"
file "$exe" | grep -E 'PE32\+.*x86-64'
file "$setup" | grep -E 'PE32.*Nullsoft'
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
cp "$exe" "$stage/riftzero.exe"
awk '{sub(/\r$/, "");printf "%s\r\n",$0}' README_WINDOWS.txt > "$stage/README_WINDOWS.txt"
(cd "$stage" && zip -X -q portable.zip riftzero.exe README_WINDOWS.txt)
unzip -t "$stage/portable.zip"
unzip -p "$stage/portable.zip" riftzero.exe | cmp "$exe" -
cp "$setup" "$out/"
cp "$stage/portable.zip" "$out/$portable"
cp "$exe" "$out/riftzero.exe"
(cd "$out" && shasum -a 256 "$installer" "$portable" riftzero.exe > SHA256SUMS.txt && shasum -a 256 -c SHA256SUMS.txt && ls -lh)
