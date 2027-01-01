#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
for cmd in cargo rustc x86_64-w64-mingw32-gcc x86_64-w64-mingw32-ar x86_64-w64-mingw32-windres; do
    command -v "$cmd" >/dev/null || { echo "Missing build tool: $cmd (see BUILD.md)" >&2; exit 1; }
done

# Keep both static-runtime/linker flags used by the release while preventing
# local repository paths from being embedded in dependency panic messages.
repo="$(pwd -P)"
if command -v cygpath >/dev/null; then repo="$(cygpath -m "$repo")"; fi
flags=(-C "target-feature=+crt-static" -C "link-args=-static-libgcc -Wl,--no-insert-timestamp" "--remap-path-prefix=$repo=/broodan-viewer-src")
sep=$'\x1f'
encoded=""
for flag in "${flags[@]}"; do encoded="${encoded:+$encoded$sep}$flag"; done
export CARGO_ENCODED_RUSTFLAGS="$encoded"

cargo build --locked --release --target x86_64-pc-windows-gnu
if command -v python3 >/dev/null; then python3 scripts/package.py
else python scripts/package.py
fi
