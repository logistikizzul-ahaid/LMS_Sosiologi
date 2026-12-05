#!/usr/bin/env bash
set -euo pipefail

echo "=== Menyiapkan Rust & Trunk untuk Netlify ==="

if ! command -v rustup >/dev/null 2>&1; then
  echo "Menginstal rustup..."
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable --profile minimal
  export PATH="$HOME/.cargo/bin:$PATH"
else
  export PATH="$HOME/.cargo/bin:$PATH"
fi

rustup target add wasm32-unknown-unknown

mkdir -p .netlify-bin
if [ ! -x ".netlify-bin/trunk" ]; then
  echo "Mengunduh binary Trunk untuk Linux..."
  curl -sSL https://github.com/trunk-rs/trunk/releases/latest/download/trunk-x86_64-unknown-linux-gnu.tar.gz | tar -xz -C .netlify-bin
  chmod +x .netlify-bin/trunk
fi

echo "Menjalankan Trunk build..."
./.netlify-bin/trunk build --release
echo "Build selesai! Output berada di folder dist/"
