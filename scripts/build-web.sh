#!/usr/bin/env bash
# Build the WebAssembly version and assemble the static site in docs/
set -euo pipefail
export PATH="$HOME/.cargo/bin:$PATH"
cargo build --release --target wasm32-unknown-unknown
mkdir -p docs
cp target/wasm32-unknown-unknown/release/gentle-force.wasm docs/game.wasm
cp web/index.html docs/index.html
# cache-busting: stamp the wasm URL with the build hash so returning visitors get the new build
HASH=$(md5sum docs/game.wasm | cut -c1-10)
sed -i "s/load(\"game.wasm\")/load(\"game.wasm?v=${HASH}\")/" docs/index.html
cp web/mq_js_bundle.js docs/mq_js_bundle.js
echo "Web build ready in docs/ ($(du -h docs/game.wasm | cut -f1))"
