#!/usr/bin/env bash
set -euo pipefail
dest="${PREFIX:-/usr/local/bin}"
mkdir -p "$dest"
install -m755 tricolon.exe "$dest/tricolon.exe"
ln -sf "$dest/tricolon.exe" "$dest/:3.exe"
echo "installed. run :3"
