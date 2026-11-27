#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO_ROOT"

echo "==> [1/4] Running Duckling Calc Core Tests..."
cargo test -p calculing-core

echo "==> [2/4] Building Native DucklingOS / Linux (x86_64) Release Binary..."
cargo build --release -p calculing-app

echo "==> [3/4] Cross-Compiling Standalone Windows (.exe) Release Binary..."
rustup target add x86_64-pc-windows-gnu >/dev/null 2>&1 || true
cargo build --release --target x86_64-pc-windows-gnu -p calculing-app

echo "==> [4/4] Packaging Release Archives in dist/..."
rm -rf dist
mkdir -p dist/linux-pkg/assets dist/linux-pkg/arch

cp target/release/duckling-calc dist/duckling-calc
cp target/x86_64-pc-windows-gnu/release/duckling-calc.exe dist/DucklingCalc.exe
cp target/x86_64-pc-windows-gnu/release/duckling-calc.exe dist/duckling-calc.exe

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

python3 - <<'PY'
import zipfile
with zipfile.ZipFile("dist/duckling-calc-windows-x86_64.zip", "w", zipfile.ZIP_DEFLATED) as zf:
    zf.write("dist/DucklingCalc.exe", "DucklingCalc.exe")
    zf.write("README.md", "README.md")
PY

echo "============================================================"
echo "Build Complete! Artifacts in dist/:"
ls -lh dist/
echo "============================================================"
