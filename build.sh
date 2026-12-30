#!/usr/bin/env sh
set -eu
cd "$(dirname "$0")"

if ! rustup target list --installed | grep -qx wasm32-unknown-unknown; then
  rustup target add wasm32-unknown-unknown
fi
if ! [ -x target/minify/node_modules/.bin/esbuild ]; then
  npm install --prefix target/minify --no-audit --no-fund esbuild@0.25.12
fi

# Canvas UI (Rune + local formatter) for WebGPU browsers.
cargo build --release --target wasm32-unknown-unknown
mkdir -p target/browser public/rune
wasm-bindgen --target web --remove-name-section --remove-producers-section \
  --out-dir target/browser --out-name app \
  target/wasm32-unknown-unknown/release/voice_local_rune.wasm
target/minify/node_modules/.bin/esbuild target/browser/app.js --bundle --format=esm \
  --target=es2022 --minify --log-override:duplicate-object-key=silent --outfile=public/rune/app.js
cp target/browser/app*.d.ts public/rune/
cp target/browser/app_bg.wasm public/rune/app_bg.wasm

# Formatter-only module for the lightweight HTML fallback (no Rune runtime).
cargo build --release --target wasm32-unknown-unknown --no-default-features --target-dir target/formatter
mkdir -p target/browser-formatter public/formatter
wasm-bindgen --target web --remove-name-section --remove-producers-section \
  --out-dir target/browser-formatter --out-name formatter \
  target/formatter/wasm32-unknown-unknown/release/voice_local_rune.wasm
target/minify/node_modules/.bin/esbuild target/browser-formatter/formatter.js --bundle --format=esm \
  --target=es2022 --minify --log-override:duplicate-object-key=silent --outfile=public/formatter/formatter.js
cp target/browser-formatter/formatter_bg.wasm public/formatter/formatter_bg.wasm

node compress.mjs
