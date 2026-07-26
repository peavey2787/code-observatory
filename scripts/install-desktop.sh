#!/usr/bin/env bash
set -Eeuo pipefail

ROOT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
BIN_DIR="$HOME/.local/bin"
APP_DIR="$HOME/.local/share/applications"
ICON_DIR="$HOME/.local/share/icons/hicolor/scalable/apps"

mkdir -p "$BIN_DIR" "$APP_DIR" "$ICON_DIR"
cd "$ROOT_DIR"
cargo build --release -p code-observatory-app
install -m 0755 target/release/code-observatory "$BIN_DIR/code-observatory"
install -m 0644 crates/observatory-app/assets/code-observatory.svg "$ICON_DIR/code-observatory.svg"

cat > "$APP_DIR/code-observatory.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=Code Observatory
Comment=Observe structure, impact, quality, and change across a codebase
Exec=$BIN_DIR/code-observatory
Icon=code-observatory
Terminal=false
Categories=Development;
StartupNotify=true
DESKTOP

command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$APP_DIR" || true
printf 'Installed Code Observatory for the current user.\n'
