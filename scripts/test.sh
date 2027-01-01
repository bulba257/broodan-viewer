#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cargo test --locked --release
cargo test --locked --release --manifest-path importer/Cargo.toml
cargo test --locked --release --manifest-path exporter/Cargo.toml
