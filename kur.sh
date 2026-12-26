#!/usr/bin/env bash
# Bench'i yalnız bu kullanıcıya kurar. Yönetici yetkisi istemez.
#   ./kur.sh
set -euo pipefail
cd "$(dirname "$(realpath "$0")")"
KIMLIK=io.github.oktayyavuz.bench
VERI="${XDG_DATA_HOME:-$HOME/.local/share}"; KOMUT="$HOME/.local/bin"
for a in "$@"; do
  case "$a" in
    -h|--yardim|--help) sed -n '2,3p' "$0" | cut -c3-; exit 0 ;;
    *) echo "Bilinmeyen seçenek: $a" >&2; exit 2 ;;
  esac
done
eksik=()
[ -x hazir/bench ] || command -v cargo >/dev/null || eksik+=("cargo (Rust)")
QML="$(qtpaths6 --query QT_INSTALL_QML 2>/dev/null || echo /usr/lib/qt6/qml)"
for m in org/kde/kirigami; do [ -d "$QML/$m" ] || eksik+=("$m"); done
if [ ${#eksik[@]} -gt 0 ]; then
  echo "Kurulamadı, şunlar eksik:" >&2; printf '  - %s\n' "${eksik[@]}" >&2
  echo "Bench, KDE Plasma 6 (Wayland) için yazıldı: kirigami." >&2; exit 1
fi
for k in ss systemd-run; do command -v $k >/dev/null || { echo "Kurulamadı: $k yok (iproute2, systemd)." >&2; exit 1; }; done

if [ -x hazir/bench ]; then IKILI=hazir/bench; else
  # Derleme proje klasörünün dışında yapılır.
  D="${BENCH_DERLEME:-}"
  if [ -z "$D" ]; then mkdir -p "${XDG_CACHE_HOME:-$HOME/.cache}"; D="$(mktemp -d "${XDG_CACHE_HOME:-$HOME/.cache}/bench-derleme.XXXXXX")"; trap 'rm -rf "$D"' EXIT; fi
  echo "Derleniyor, bir iki dakika sürebilir..."
  CARGO_TARGET_DIR="$D" cargo build --release --locked --quiet
  IKILI="$D/release/bench"
fi

[ ! -S "${XDG_RUNTIME_DIR:-/yok}/bench.sock" ] || [ ! -x "$KOMUT/bench" ] || { "$KOMUT/bench" kapat || true; sleep .3; }
mkdir -p "$KOMUT" "$VERI/applications" "$VERI/icons/hicolor/512x512/apps"
install -m755 "$IKILI" "$KOMUT/bench"
install -m644 simge/bench.png "$VERI/icons/hicolor/512x512/apps/bench.png"
cat > "$VERI/applications/$KIMLIK.desktop" <<D
[Desktop Entry]
Type=Application
Name=Bench
GenericName=Proje masası
Comment=Projeni editörü, terminali, sunucusu ve tarayıcısıyla tek tıkta aç
Exec=$KOMUT/bench
Icon=bench
Terminal=false
Categories=Development;Qt;KDE;
Keywords=proje;kod;geliştirme;sunucu;project;dev;workspace;
StartupNotify=false
D
kbuildsycoca6 >/dev/null 2>&1 || true
dbus-send --session --type=signal /KIconLoader org.kde.KIconLoader.iconChanged int32:0 2>/dev/null || true
echo "Bench kuruldu."
echo "Uygulamalar menüsünden ya da 'bench' ile açılır."
