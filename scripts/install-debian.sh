#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ "$(id -u)" == 0 ]]; then echo "Ejecuta como usuario normal, no como root."; exit 1; fi
echo "Se instalarán herramientas de compilación Rust y GTK4 mediante APT."
sudo apt update
sudo apt install cargo rustc build-essential pkg-config libgtk-4-dev iproute2
bash scripts/build-deb.sh
version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
sudo apt install "./dist/chromeos-system-manager_${version}_$(dpkg --print-architecture).deb"
