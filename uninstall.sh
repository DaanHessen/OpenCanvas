#!/usr/bin/env bash
set -euo pipefail

DATA_HOME="${XDG_DATA_HOME:-$HOME/.local/share}"
RUNTIME="$DATA_HOME/opencanvas/runtime"
BIN="$HOME/.local/bin/opencanvas"

if [[ -x "$BIN" ]]; then
  "$BIN" uninstall || true
fi

rm -f "$BIN"
rm -rf "$RUNTIME"

echo "Removed the OpenCanvas executable and runtime."
echo "Configuration, catalog, and artwork files were preserved."
