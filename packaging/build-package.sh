#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"
FORMAT="${1:-}"
LIBDIR="${LIBDIR:-/usr/lib}"
LIB_SUBDIR="${LIBDIR#/usr/}"
BUILD_ROOT="$ROOT_DIR/target/package-build"
STAGE="$ROOT_DIR/target/package-stage"

case "$FORMAT" in
    deb|rpm|archlinux) ;;
    *) echo "Usage: $0 {deb|rpm|archlinux}" >&2; exit 2 ;;
esac
case "$LIBDIR" in
    /usr/lib|/usr/lib64) ;;
    *) echo "LIBDIR must be /usr/lib or /usr/lib64" >&2; exit 2 ;;
esac

command -v meson >/dev/null
command -v cargo >/dev/null
command -v nfpm >/dev/null

APP_VERSION="$(sed -n 's/^version = "\([^"]*\)"/\1/p' "$ROOT_DIR/gui/Cargo.toml" | head -n 1)"
VERSION="${VERSION:-$APP_VERSION}"
DKMS_NAME="$(sed -n 's/^PACKAGE_NAME=//p' "$ROOT_DIR/driver/dkms.conf" | head -n 1)"
DKMS_VERSION="$(sed -n 's/^PACKAGE_VERSION=//p' "$ROOT_DIR/driver/dkms.conf" | head -n 1)"
if [[ -z "$DKMS_NAME" || -z "$DKMS_VERSION" ]]; then
    echo "Could not read the DKMS package name/version from driver/dkms.conf" >&2
    exit 1
fi

rm -rf "$STAGE" "$BUILD_ROOT/meson"
mkdir -p "$STAGE" "$BUILD_ROOT" "$ROOT_DIR/dist"

meson setup "$BUILD_ROOT/meson" "$ROOT_DIR/lib" --prefix=/usr --libdir="$LIB_SUBDIR" --buildtype=release
meson compile -C "$BUILD_ROOT/meson"
DESTDIR="$STAGE" meson install -C "$BUILD_ROOT/meson"

ACERCONTROL_LIB_DIR="$STAGE$LIBDIR" \
ACERCONTROL_RUNTIME_LIB_DIR="$LIBDIR" \
CARGO_TARGET_DIR="$BUILD_ROOT/cargo" \
cargo build --release --manifest-path "$ROOT_DIR/daemon/Cargo.toml"

ACERCONTROL_LIB_DIR="$STAGE$LIBDIR" \
ACERCONTROL_RUNTIME_LIB_DIR="$LIBDIR" \
CARGO_TARGET_DIR="$BUILD_ROOT/cargo" \
cargo build --release --manifest-path "$ROOT_DIR/gui/Cargo.toml"

install -Dm755 "$BUILD_ROOT/cargo/release/acer-control-daemon" "$STAGE/usr/bin/acer-control-daemon"
install -Dm755 "$BUILD_ROOT/cargo/release/acerctl" "$STAGE/usr/bin/acerctl"
cat > "$STAGE/usr/bin/acer-control-center" <<'EOF'
#!/bin/sh
exec /usr/bin/acerctl "$@"
EOF
chmod 0755 "$STAGE/usr/bin/acer-control-center"
install -d "$STAGE/usr/share/acerctl"
cp -a "$ROOT_DIR/gui/resources/." "$STAGE/usr/share/acerctl/"
install -d "$STAGE/usr/src/$DKMS_NAME-$DKMS_VERSION"
cp -a "$ROOT_DIR/driver/Makefile" "$ROOT_DIR/driver/dkms.conf" "$ROOT_DIR/driver/src" "$ROOT_DIR/driver/include" "$STAGE/usr/src/$DKMS_NAME-$DKMS_VERSION/"

NFPM_CONFIG="$BUILD_ROOT/nfpm.yaml"
sed \
    -e "s|\${DKMS_NAME}|$DKMS_NAME|g" \
    -e "s|\${DKMS_VERSION}|$DKMS_VERSION|g" \
    "$ROOT_DIR/packaging/nfpm.yaml" > "$NFPM_CONFIG"

VERSION="$VERSION" \
LIB_SUBDIR="$LIB_SUBDIR" \
nfpm package --config "$NFPM_CONFIG" --packager "$FORMAT" --target "$ROOT_DIR/dist"

echo "Built $FORMAT package(s) in $ROOT_DIR/dist"
