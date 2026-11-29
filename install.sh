#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"

if ! command -v cargo >/dev/null 2>&1; then
  echo "Rust/Cargo is required. Install the stable toolchain from https://rustup.rs/." >&2
  exit 1
fi

echo "[1/2] Building Taria..."
cargo build --release --manifest-path "$ROOT/Cargo.toml"

if [[ -f "$ROOT/install-system.sh" ]]; then
  echo "[2/2] Installing Taria into /usr/local/bin..."
  if [[ $EUID -eq 0 ]]; then
    bash "$ROOT/install-system.sh"
  elif command -v sudo >/dev/null 2>&1; then
    sudo bash "$ROOT/install-system.sh"
  elif command -v doas >/dev/null 2>&1; then
    doas bash "$ROOT/install-system.sh"
  else
    echo "Install sudo or doas to complete system installation." >&2
    exit 1
  fi
else
  echo "Missing install-system.sh" >&2
  exit 1
fi

echo "Done. Try: taria --help"
