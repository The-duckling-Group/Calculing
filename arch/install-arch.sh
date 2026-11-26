#!/usr/bin/env bash
set -euo pipefail

echo "============================================================"
echo "   🦆 Calculing Installer for DucklingOS / Arch Linux 🦆"
echo "============================================================"

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO_ROOT"

BIN_PATH=""
if [[ -x "$REPO_ROOT/dist/calculing" ]]; then
    echo "-> Verwende vorkompiliertes Release-Binary (dist/calculing)..."
    BIN_PATH="$REPO_ROOT/dist/calculing"
elif [[ -x "$REPO_ROOT/calculing" ]]; then
    BIN_PATH="$REPO_ROOT/calculing"
else
    echo "-> Kompiliere Calculing nativ mit Cargo (--release)..."
    if ! command -v cargo >/dev/null 2>&1; then
        echo "Installiere Rust/Cargo über pacman..."
        sudo pacman -S --needed --noconfirm rust cargo libxkbcommon mesa
    fi
    cargo build --release -p calculing-app
    BIN_PATH="$REPO_ROOT/target/release/calculing"
fi

echo "-> Installiere Binary, KDE Plasma Starter & Icons..."
sudo install -Dm755 "$BIN_PATH" /usr/local/bin/calculing
sudo install -Dm644 "$REPO_ROOT/assets/calculing.desktop" /usr/share/applications/calculing.desktop
sudo install -Dm644 "$REPO_ROOT/assets/calculing.png" /usr/share/icons/hicolor/256x256/apps/calculing.png
if [[ -f "$REPO_ROOT/assets/calculing-64.png" ]]; then
    sudo install -Dm644 "$REPO_ROOT/assets/calculing-64.png" /usr/share/icons/hicolor/64x64/apps/calculing.png
fi

if command -v update-desktop-database >/dev/null 2>&1; then
    sudo update-desktop-database /usr/share/applications || true
fi

echo "============================================================"
echo " ✅ Calculing erfolgreich auf DucklingOS installiert!"
echo "    Starten über das Anwendungsmenü oder per Befehl: calculing"
echo "============================================================"
