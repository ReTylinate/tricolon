#!/usr/bin/env bash
# Build the :3 .deb.
set -euo pipefail
ver="${1:?usage: build.sh VERSION}"
root="$(cd "$(dirname "$0")/../.." && pwd)"
arch="$(dpkg --print-architecture)"
out="${OUT:-$root/dist/debian}"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

cd "$root"
cargo build --release --locked -p tricolon
bin="${CARGO_TARGET_DIR:-$root/target}/release"

dir="$work/tricolon"
mkdir -p "$dir/DEBIAN" "$dir/usr/bin" "$dir/usr/share/man/man1" "$dir/usr/share/doc/tricolon"

cat >"$dir/DEBIAN/control" <<EOF
Package: tricolon
Version: $ver
Architecture: $arch
Maintainer: ReTylinate <ReTylinate@users.noreply.github.com>
Section: utils
Priority: optional
Depends: libc6, libgcc-s1
Recommends: curl, libarchive-tools
Description: the con-cat-enated code diagnostics suite (:3)
 Scans code health, prints tree badges, probes network latency,
 and renders signal-scaled cat faces.
EOF

install -m755 "$bin/tricolon" "$dir/usr/bin/:3"
gzip -9c docs/tricolon.1 >"$dir/usr/share/man/man1/:3.1.gz"
cp README.md "$dir/usr/share/doc/tricolon/README.md"

chmod 644 "$dir/usr/share/man/man1/"*.gz
find "$dir" -type d -exec chmod 755 {} +
find "$dir" -type f -exec chmod 644 {} +
chmod 755 "$dir/usr/bin/:3"

mkdir -p "$out"
dpkg-deb --root-owner-group -Zxz --build "$dir" "$out/tricolon_${ver}_${arch}.deb"
ls -l "$out"/*.deb
