#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
BIN="$ROOT/target/release/taria"

if [[ $EUID -ne 0 ]]; then
  echo "Run through install.sh, or use: sudo $0" >&2
  exit 1
fi
if [[ ! -x "$BIN" ]]; then
  echo "Missing release binary: $BIN" >&2
  echo "Build it first with: cargo build --release" >&2
  exit 1
fi
if [[ ! -f "$ROOT/man/taria.1" ]]; then
  echo "Missing manual page: $ROOT/man/taria.1" >&2
  exit 1
fi

install -Dm755 "$BIN" /usr/local/bin/taria
install -Dm644 "$ROOT/man/taria.1" /usr/local/share/man/man1/taria.1
gzip -f -k /usr/local/share/man/man1/taria.1

if [[ -d /usr/share/bash-completion/completions ]]; then
  install -Dm644 "$ROOT/completions/taria.bash" /usr/share/bash-completion/completions/taria
fi

if command -v mandb >/dev/null 2>&1; then
  mandb -q 2>/dev/null || true
fi

echo "Taria installed at /usr/local/bin/taria"
echo "Try: taria --help"
