#!/usr/bin/env bash
# Build the WebAssembly version and assemble the static site in docs/
set -euo pipefail
export PATH="$HOME/.cargo/bin:$PATH"
cargo build --release --target wasm32-unknown-unknown
mkdir -p docs
cp target/wasm32-unknown-unknown/release/gentle-force.wasm docs/game.wasm
cp web/index.html docs/index.html
cp web/mq_js_bundle.js docs/mq_js_bundle.js
echo "Web build ready in docs/ ($(du -h docs/game.wasm | cut -f1))"
