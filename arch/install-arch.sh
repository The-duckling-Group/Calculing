#!/usr/bin/env bash
set -euo pipefail

echo "============================================================"
echo "   Duckling Calc — Installer für DucklingOS / Arch Linux"
echo "============================================================"

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO_ROOT"

BIN_PATH=""
if [[ -x "$REPO_ROOT/dist/duckling-calc" ]]; then
    echo "-> Verwende vorkompiliertes Release-Binary (dist/duckling-calc)..."
    BIN_PATH="$REPO_ROOT/dist/duckling-calc"
elif [[ -x "$REPO_ROOT/duckling-calc" ]]; then
    BIN_PATH="$REPO_ROOT/duckling-calc"
else
    echo "-> Kompiliere Duckling Calc nativ mit Cargo (--release)..."
    if ! command -v cargo >/dev/null 2>&1; then
        sudo pacman -S --needed --noconfirm rust cargo libxkbcommon mesa
    fi
    cargo build --release -p calculing-app
    BIN_PATH="$REPO_ROOT/target/release/duckling-calc"
fi

echo "-> Installiere Binary, KDE Plasma Starter & Icons..."
sudo install -Dm755 "$BIN_PATH" /usr/local/bin/duckling-calc
sudo install -Dm644 "$REPO_ROOT/assets/duckling-calc.desktop" /usr/share/applications/duckling-calc.desktop
sudo install -Dm644 "$REPO_ROOT/assets/duckling-calc.png" /usr/share/icons/hicolor/256x256/apps/duckling-calc.png
if [[ -f "$REPO_ROOT/assets/duckling-calc-64.png" ]]; then
    sudo install -Dm644 "$REPO_ROOT/assets/duckling-calc-64.png" /usr/share/icons/hicolor/64x64/apps/duckling-calc.png
fi

if command -v update-desktop-database >/dev/null 2>&1; then
    sudo update-desktop-database /usr/share/applications || true
fi

echo "============================================================"
echo " Duckling Calc wurde erfolgreich auf DucklingOS installiert."
echo " Start über das Anwendungsmenü oder per Befehl: duckling-calc"
echo "============================================================"
