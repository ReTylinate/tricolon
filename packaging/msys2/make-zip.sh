#!/usr/bin/env bash
# Build the Windows zip for :3. OUT must be a directory.
set -euo pipefail
ver="${1:?usage: make-zip.sh VERSION}"
root="$(cd "$(dirname "$0")/../.." && pwd)"
out="${OUT:-$root/dist/win}"
cd "$root"
cargo build --release --locked -p tricolon
bin="${CARGO_TARGET_DIR:-$root/target}/release"
stage="$(mktemp -d)"
install -m755 "$bin/tricolon.exe" "$stage/tricolon.exe"
cp docs/tricolon.1 "$stage/:3.1"
cp packaging/msys2/install-tricolon.sh "$stage/install.sh"
chmod +x "$stage/install.sh"
mkdir -p "$out"
(cd "$stage" && zip -9qr "$out/tricolon-$ver-win64.zip" .)
rm -rf "$stage"
ls -l "$out/tricolon-$ver-win64.zip"
