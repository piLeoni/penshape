#!/bin/sh
# Builds the WebAssembly and puts it into pkg/wasm.js as text, so that the
# package is plain JavaScript: nothing to fetch, nothing for a bundler to set up.
set -eu
cd "$(dirname "$0")"
PATH="$PATH:$HOME/.cargo/bin"
command -v wasm-pack >/dev/null || { echo "wasm-pack is missing. Install it with: cargo install wasm-pack" >&2; exit 1; }
name="$(basename "$(dirname "$(dirname "$PWD")")")_js"
wasm-pack build . --release --target web --no-pack --no-typescript --out-dir pkg --out-name "$name"
node -e "
  const fs = require('fs')
  const text = fs.readFileSync('pkg/${name}_bg.wasm').toString('base64')
  fs.writeFileSync('pkg/wasm.js', 'export default \"' + text + '\"\n')
"
rm -f "pkg/${name}_bg.wasm" pkg/.gitignore
cp ../../LICENSE .
