#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
arch="$(dpkg --print-architecture)"
if [[ "$arch" != amd64 && "$arch" != arm64 ]]; then
  echo "Arquitectura aún no soportada por el empaquetador: $arch" >&2; exit 1
fi
for c in cargo dpkg-deb pkg-config; do command -v "$c" >/dev/null || { echo "Falta $c"; exit 1; }; done
pkg-config --exists gtk4 || { echo "Instala libgtk-4-dev"; exit 1; }
cargo build --release --locked
cargo test --locked --no-default-features
root="$(mktemp -d)"
trap 'rm -rf -- "$root"' EXIT
chmod 755 "$root"
install -Dm755 target/release/chromeos-system-manager "$root/usr/bin/chromeos-system-manager"
install -Dm644 packaging/chromeos-system-manager.desktop "$root/usr/share/applications/chromeos-system-manager.desktop"
install -Dm644 LICENSE "$root/usr/share/doc/chromeos-system-manager/copyright"
mkdir -p "$root/DEBIAN" dist
cat > "$root/DEBIAN/control" <<CONTROL
Package: chromeos-system-manager
Version: $version
Architecture: $arch
Maintainer: Vladimir Acuña <vladimiracunadev-create@users.noreply.github.com>
Homepage: https://github.com/vladimiracunadev-create/chromeos-system-manager
Depends: libgtk-4-1, libc6, libgcc-s1, coreutils, dpkg, apt, iproute2
Recommends: python3-pip
Section: utils
Priority: optional
Description: Linux guest system manager for ChromeOS
 Desktop utility for diagnostics, storage and confirmed cache maintenance.
CONTROL
dpkg-deb --root-owner-group --build "$root" "dist/chromeos-system-manager_${version}_${arch}.deb"
echo "Instala con: sudo apt install ./dist/chromeos-system-manager_${version}_${arch}.deb"
