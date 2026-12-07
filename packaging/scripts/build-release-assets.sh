#!/usr/bin/env bash
# Local helper: build ONE host tarball for smoke-testing binstall layout.
# Canonical multi-target release matrix is `.github/workflows/release.yml`
# (Linux/macOS × x86_64/aarch64 + x86_64-pc-windows-msvc) — prefer that for
# shipping assets. This script is not the release SoT and does not cross-compile.
#
# Usage: ./packaging/scripts/build-release-assets.sh 0.10.0
set -euo pipefail
VER="${1:-0.10.0}"
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
OUT="$ROOT/dist/release"
mkdir -p "$OUT"
cd "$ROOT"

# Host-only (GHA expands the real matrix).
cargo build --release
BIN="$ROOT/target/release/cuni"
test -x "$BIN"
STAGE="$OUT/stage"
rm -rf "$STAGE" && mkdir -p "$STAGE"
cp "$BIN" "$STAGE/cuni"
HOST=$(rustc -vV | sed -n 's/^host: //p')
TAR="cuni-${VER}-${HOST}.tar.gz"
tar -C "$STAGE" -czf "$OUT/$TAR" cuni
( cd "$OUT" && sha256sum "$TAR" > "${TAR}.sha256" )
echo "Wrote $OUT/$TAR"
cat "$OUT/${TAR}.sha256"
echo "Next: prefer GHA release.yml for real assets; if uploading manually, also update homebrew/Formula/cuni.rb sha256"
