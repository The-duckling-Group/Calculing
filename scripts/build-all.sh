#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO_ROOT"
VERSION="$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)"

echo "==> [1/6] Running Duckling Calc Core & Spreadsheet Tests..."
cargo test -p calculing-core

echo "==> [2/6] Building Native DucklingOS / Linux (x86_64) Release Binary..."
cargo build --release --bin duckling-calc -p calculing-app

echo "==> [3/6] Cross-Compiling Windows (.exe) with Embedded Icon, VersionInfo & asInvoker Manifest..."
rustup target add x86_64-pc-windows-gnu >/dev/null 2>&1 || true
cargo build --release --bin duckling-calc --target x86_64-pc-windows-gnu -p calculing-app

echo "==> [4/6] Building Full-Featured WebAssembly Web Version (wasm32)..."
rustup target add wasm32-unknown-unknown >/dev/null 2>&1 || true
CARGO_PROFILE_RELEASE_STRIP=none cargo build --release --lib --target wasm32-unknown-unknown -p calculing-app

rm -rf dist
mkdir -p dist/linux-pkg/assets dist/linux-pkg/arch dist/web

wasm-bindgen \
  --target web \
  --no-typescript \
  --out-dir dist/web \
  target/wasm32-unknown-unknown/release/calculing_app.wasm

cp web/index.html dist/web/index.html
cp web/manifest.json dist/web/manifest.json
cp assets/duckling-calc.png dist/web/duckling-calc.png
cp assets/duckling-calc-64.png dist/web/duckling-calc-64.png
touch dist/web/.nojekyll

echo "==> [5/6] Building Native Windows Setup Installer (NSIS)..."
cp target/release/duckling-calc dist/duckling-calc
cp target/x86_64-pc-windows-gnu/release/duckling-calc.exe dist/DucklingCalc.exe
cp installer/windows/install-windows.ps1 dist/install-windows.ps1

makensis \
  -DAPP_VERSION="$VERSION" \
  -DBIN_PATH="$REPO_ROOT/dist/DucklingCalc.exe" \
  -DICO_PATH="$REPO_ROOT/assets/duckling-calc.ico" \
  -DREADME_PATH="$REPO_ROOT/README.md" \
  -DOUT_SETUP="$REPO_ROOT/dist/DucklingCalc-Setup-${VERSION}-x86_64.exe" \
  installer/windows/duckling-calc.nsi

echo "==> [6/6] Packaging Release Archives & Checksums in dist/..."
cp target/release/duckling-calc dist/linux-pkg/duckling-calc
cp assets/duckling-calc.desktop dist/linux-pkg/assets/
cp assets/duckling-calc.png dist/linux-pkg/assets/
cp assets/duckling-calc-64.png dist/linux-pkg/assets/
cp arch/install-arch.sh dist/linux-pkg/arch/
cp arch/PKGBUILD dist/linux-pkg/arch/
cp README.md dist/linux-pkg/
chmod +x dist/duckling-calc dist/linux-pkg/duckling-calc dist/linux-pkg/arch/install-arch.sh

tar -czf dist/duckling-calc-linux-x86_64.tar.gz -C dist/linux-pkg .
rm -rf dist/linux-pkg

python3 - <<PY
import os, zipfile

with zipfile.ZipFile("dist/duckling-calc-windows-x86_64.zip", "w", zipfile.ZIP_DEFLATED) as zf:
    zf.write("dist/DucklingCalc-Setup-${VERSION}-x86_64.exe", "DucklingCalc-Setup-${VERSION}-x86_64.exe")
    zf.write("dist/DucklingCalc.exe", "DucklingCalc.exe")
    zf.write("dist/install-windows.ps1", "install-windows.ps1")
    zf.write("README.md", "README.md")

with zipfile.ZipFile("dist/duckling-calc-web-${VERSION}.zip", "w", zipfile.ZIP_DEFLATED) as wf:
    for root, _, files in os.walk("dist/web"):
        for f in sorted(files):
            full = os.path.join(root, f)
            rel = os.path.relpath(full, "dist/web")
            wf.write(full, rel)
PY

(cd dist && sha256sum \
  "DucklingCalc-Setup-${VERSION}-x86_64.exe" \
  "DucklingCalc.exe" \
  "duckling-calc" \
  "duckling-calc-windows-x86_64.zip" \
  "duckling-calc-linux-x86_64.tar.gz" \
  "duckling-calc-web-${VERSION}.zip" > SHA256SUMS.txt)

echo "============================================================"
echo "Build Complete! Artifacts in dist/:"
ls -lh dist/
echo "============================================================"
