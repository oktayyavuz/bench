#!/usr/bin/env bash
# Bench'i kaldırır. Projelerine ve ayarına dokunmaz.
set -euo pipefail
KIMLIK=io.github.oktayyavuz.bench
VERI="${XDG_DATA_HOME:-$HOME/.local/share}"; KOMUT="$HOME/.local/bin"
if [ -x "$KOMUT/bench" ]; then "$KOMUT/bench" kapat || true; fi
rm -f "$KOMUT/bench" "$VERI/applications/$KIMLIK.desktop" "$VERI/icons/hicolor/512x512/apps/bench.png"
kbuildsycoca6 >/dev/null 2>&1 || true
echo "Bench kaldırıldı."
