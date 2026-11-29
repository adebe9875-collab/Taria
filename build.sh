#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
cargo build --release --manifest-path "$ROOT/Cargo.toml"
echo "Binary: $ROOT/target/release/taria"
