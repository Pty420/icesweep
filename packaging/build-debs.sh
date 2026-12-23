#!/usr/bin/env bash
# Builds .deb packages for x86_64 (amd64), aarch64 (arm64) and
# loongarch64 ABI 2.0 (loong64) from release binaries.
#
# Expects binaries at:
#   target/x86_64-unknown-linux-gnu/release/icesweep
#   target/aarch64-unknown-linux-gnu/release/icesweep
#   target/loongarch64-unknown-linux-gnu/release/icesweep
#
# Optional environment variables:
#   STRIP_AMD64, STRIP_ARM64, STRIP_LOONG64  strip tools per architecture
#   DPKG_DEB                                 dpkg-deb executable
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
PKG=icesweep
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' "$ROOT/Cargo.toml" | head -1)"
STAGE="$ROOT/target/deb-stage"
DIST="$ROOT/dist"

STRIP_AMD64="${STRIP_AMD64:-strip}"
STRIP_ARM64="${STRIP_ARM64:-aarch64-linux-gnu-strip}"
STRIP_LOONG64="${STRIP_LOONG64:-loongarch64-unknown-linux-gnu-strip}"
DPKG_DEB="${DPKG_DEB:-dpkg-deb}"

mkdir -p "$DIST"

package_one() {
    local arch="$1" triple="$2" deb_arch="$3" libc_req="$4" strip_tool="$5"

    local src="$ROOT/target/$triple/release/$PKG"
    if [ ! -f "$src" ]; then
        echo "missing binary: $src" >&2
        exit 1
    fi

    local dir="$STAGE/$deb_arch"
    rm -rf "$dir"
    mkdir -p "$dir/DEBIAN" "$dir/usr/bin" "$dir/usr/share/applications" \
        "$dir/usr/share/doc/$PKG"

    cp "$src" "$dir/usr/bin/$PKG"
    chmod 0755 "$dir/usr/bin/$PKG"
    "$strip_tool" --strip-unneeded "$dir/usr/bin/$PKG" 2>/dev/null || true

    for size in 16 32 48 64 128 256; do
        install -Dm644 "$ROOT/packaging/$PKG-$size.png" \
            "$dir/usr/share/icons/hicolor/${size}x${size}/apps/$PKG.png"
    done
    install -Dm644 "$ROOT/packaging/$PKG.desktop" \
        "$dir/usr/share/applications/$PKG.desktop"
    install -Dm644 "$ROOT/README.md" "$dir/usr/share/doc/$PKG/README.md"

    local installed_size
    installed_size="$(du -sk "$dir" | cut -f1)"

    cat > "$dir/DEBIAN/control" <<EOF
Package: $PKG
Version: $VERSION
Architecture: $deb_arch
Maintainer: icesweep contributors <icesweep@localhost>
Installed-Size: $installed_size
Section: games
Priority: optional
Depends: libc6 (>= $libc_req), libwayland-client0, libwayland-cursor0, libwayland-egl1, libxkbcommon0, libxkbcommon-x11-0, libx11-6, libx11-xcb1, libxcursor1, libxi6, libxrandr2, libxinerama1, libxcb1
Recommends: libvulkan1, libegl1, libgl1, fonts-noto-cjk | fonts-wqy-zenhei
Description: Windows 7 style Minesweeper built with Rust and iced
 icesweep is a desktop Minesweeper with beginner, intermediate, expert and
 custom difficulties, flags and question marks, chording, a timer, reveal
 animations, statistics, options and persistent scores. It is rendered with
 iced and supports both Wayland and X11 desktops.
EOF
    chmod 0644 "$dir/DEBIAN/control"
    find "$dir" -type d -exec chmod 0755 {} +

    local out="$DIST/${PKG}_${VERSION}_${deb_arch}.deb"
    "$DPKG_DEB" --root-owner-group --build "$dir" "$out" >/dev/null
    echo "built $out"
}

package_one amd64 x86_64-unknown-linux-gnu amd64 2.28 "$STRIP_AMD64"
package_one arm64 aarch64-unknown-linux-gnu arm64 2.28 "$STRIP_ARM64"
package_one loong64 loongarch64-unknown-linux-gnu loong64 2.36 "$STRIP_LOONG64"

ls -lh "$DIST"/*.deb
