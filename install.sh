#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
DATA_HOME="${XDG_DATA_HOME:-$HOME/.local/share}"
BIN_HOME="$HOME/.local/bin"
RUNTIME="$DATA_HOME/opencanvas/runtime"
PYTHON_BIN="$(command -v python3)"

"$PYTHON_BIN" - <<'PY_CHECK'
import sys
if sys.version_info < (3, 11):
    raise SystemExit("OpenCanvas requires Python 3.11 or newer")
try:
    import PIL  # noqa: F401
except ImportError:
    raise SystemExit(
        "Pillow is missing. On Arch Linux run: "
        "sudo pacman -S --needed python-pillow"
    )
PY_CHECK

rm -rf "$RUNTIME"
mkdir -p "$RUNTIME" "$BIN_HOME"
cp -a "$ROOT_DIR/src/opencanvas" "$RUNTIME/opencanvas"

cat > "$BIN_HOME/opencanvas" <<EOF_WRAPPER
#!/usr/bin/env bash
export PYTHONPATH="$RUNTIME\${PYTHONPATH:+:\$PYTHONPATH}"
exec "$PYTHON_BIN" -m opencanvas "\$@"
EOF_WRAPPER
chmod +x "$BIN_HOME/opencanvas"

echo "Installed OpenCanvas runtime to: $RUNTIME"
echo "Executable: $BIN_HOME/opencanvas"
echo "Run: opencanvas doctor"
