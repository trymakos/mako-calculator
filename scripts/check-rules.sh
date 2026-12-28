#!/usr/bin/env sh
set -eu

MAX_LINES=500
ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
FORBIDDEN_DEPS="windows windows-sys winapi wayland-client x11rb wgpu tiny-skia softbuffer winit"
FAILED=0
RS_COUNT=0
TOML_COUNT=0

for file in $(find "$ROOT" -name '*.rs' -not -path '*/target/*' 2>/dev/null); do
    RS_COUNT=$((RS_COUNT + 1))
    LINES=$(wc -l < "$file" | tr -d ' ')
    if [ "$LINES" -gt "$MAX_LINES" ]; then
        echo "[FAIL] Max line limit ($MAX_LINES): $file has $LINES lines" >&2
        FAILED=1
    fi
done

for entry in $(find "$ROOT/crates" \( -name 'lib.rs' -o -name 'main.rs' \) -not -path '*/target/*' 2>/dev/null); do
    if ! grep -q '#!\[forbid(unsafe_code)\]' "$entry"; then
        echo "[FAIL] Missing #![forbid(unsafe_code)] in $entry" >&2
        FAILED=1
    fi
done

for manifest in $(find "$ROOT" -name 'Cargo.toml' -not -path '*/target/*' 2>/dev/null); do
    TOML_COUNT=$((TOML_COUNT + 1))
    for dep in $FORBIDDEN_DEPS; do
        if grep -Eq "^[[:space:]]*${dep}[[:space:]]*=" "$manifest"; then
            echo "[FAIL] Forbidden direct dependency '$dep' in $manifest" >&2
            FAILED=1
        fi
    done
done

if [ "$FAILED" -ne 0 ]; then
    exit 1
fi

echo "[OK] Structural rules passed ($RS_COUNT Rust files, $TOML_COUNT Cargo manifests checked)."
