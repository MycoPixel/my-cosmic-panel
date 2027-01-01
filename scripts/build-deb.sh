#!/usr/bin/env bash
# Build a Debian package from the release binary and desktop resources.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
APP="my-cosmic-panel"
APP_ID="com.mycopixel.MyCosmicPanel"
VERSION="$(sed -n 's/^version = "\([^"]*\)"/\1/p' "$ROOT/Cargo.toml" | head -n 1)"
BIN="${MY_COSMIC_PANEL_BIN:-$ROOT/target/release/$APP}"
OUT_DIR="${OUT_DIR:-$ROOT/dist/deb}"

if ! command -v dpkg-deb >/dev/null 2>&1; then
    echo "error: dpkg-deb is required (install the dpkg package)" >&2
    exit 1
fi

if [[ ! -x "$BIN" ]]; then
    echo "error: release binary not found at $BIN (run 'make release' first)" >&2
    exit 1
fi

if [[ -z "${ARCH:-}" ]]; then
    if command -v dpkg >/dev/null 2>&1; then
        ARCH="$(dpkg --print-architecture)"
    else
        case "$(uname -m)" in
            x86_64) ARCH=amd64 ;;
            aarch64) ARCH=arm64 ;;
            armv7l) ARCH=armhf ;;
            *) ARCH="$(uname -m)" ;;
        esac
    fi
fi

STAGE="$OUT_DIR/${APP}_${VERSION}_${ARCH}"
DEB_FILE="$OUT_DIR/${APP}_${VERSION}_${ARCH}.deb"

rm -rf "$STAGE"
mkdir -p "$STAGE/DEBIAN" \
    "$STAGE/usr/bin" \
    "$STAGE/usr/share/applications" \
    "$STAGE/usr/share/metainfo" \
    "$STAGE/usr/share/icons/hicolor/scalable/apps"

install -Dm0755 "$BIN" "$STAGE/usr/bin/$APP"
install -Dm0644 "$ROOT/resources/my-cosmic-panel.desktop" "$STAGE/usr/share/applications/my-cosmic-panel.desktop"
install -Dm0644 "$ROOT/resources/$APP_ID.metainfo.xml" "$STAGE/usr/share/metainfo/$APP_ID.metainfo.xml"
install -Dm0644 "$ROOT/resources/icon.svg" "$STAGE/usr/share/icons/hicolor/scalable/apps/$APP_ID.svg"

INSTALLED_SIZE="$(du -sk "$STAGE/usr" | cut -f1)"
sed \
    -e "s/@VERSION@/$VERSION/g" \
    -e "s/@ARCH@/$ARCH/g" \
    -e "s/@INSTALLED_SIZE@/$INSTALLED_SIZE/g" \
    "$ROOT/packaging/deb/control.in" > "$STAGE/DEBIAN/control"
chmod 0644 "$STAGE/DEBIAN/control"

(cd "$STAGE" && find usr -type f -print0 | sort -z | xargs -0 md5sum) > "$STAGE/DEBIAN/md5sums"
chmod 0644 "$STAGE/DEBIAN/md5sums"

mkdir -p "$OUT_DIR"
rm -f "$DEB_FILE"
dpkg-deb --root-owner-group --build "$STAGE" "$DEB_FILE"
rm -rf "$STAGE"

echo "Built $DEB_FILE"
