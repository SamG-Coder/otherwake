#!/bin/sh
# Builds the browser version into dist/. Usage: ./build.sh [profile], default "wasm".
set -e
cd "$(dirname "$0")"
P=${1:-wasm}
# Rust writes the folders of its libraries into the file. Nobody who gets the game needs to know them.
CARGO=${CARGO_HOME:-$HOME/.cargo}
if command -v cygpath >/dev/null 2>&1; then CARGO=$(cygpath -m "$CARGO"); fi
cargo build --profile "$P" --target wasm32-unknown-unknown -p otherwake-web \
  --config "target.wasm32-unknown-unknown.rustflags=[\"--remap-path-prefix=$CARGO=cargo\"]"
mkdir -p dist
wasm-bindgen --target web --no-typescript --out-name otherwake --out-dir dist "target/wasm32-unknown-unknown/$P/otherwake_web.wasm"
cp -r web/. dist/
ls -l dist
