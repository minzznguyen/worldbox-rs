#!/usr/bin/env bash
set -euo pipefail

export PATH="$HOME/.local/bin:$PATH"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-/home/antigravity/boxworld-rs/target}"

echo "==> 1. Running worldbox-core unit tests..."
cargo test -p worldbox-core --release

echo "==> 2. Compiling Bevy 0.15 WorldBox God Simulator to WebAssembly..."
cargo build -p worldbox-game --target wasm32-unknown-unknown --profile wasm-release

echo "==> 3. Generating wasm-bindgen JS/WASM bundle & gzipping..."
mkdir -p web/pkg
wasm-bindgen \
  --out-dir web/pkg \
  --out-name worldbox_game \
  --target web \
  --no-typescript \
  "${CARGO_TARGET_DIR}/wasm32-unknown-unknown/wasm-release/worldbox-game.wasm"
gzip -9 -k -f web/pkg/worldbox_game_bg.wasm web/pkg/worldbox_game.js

echo "==> 4. Building gzip-enabled Rust static web server..."
cargo build -p worldbox-server --release

ls -lh web/pkg/
echo "==> Build complete!"
echo "    Serve locally: PORT=8080 ${CARGO_TARGET_DIR}/release/worldbox-server web"
