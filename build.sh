#!/usr/bin/env sh
# Compila el ejemplo a WebAssembly y deja la página lista en dist/.
set -e
cargo build --release --target wasm32-unknown-unknown --bin ejemplo
rm -rf dist
wasm-bindgen --target web --out-dir dist --no-typescript target/wasm32-unknown-unknown/release/ejemplo.wasm
# wasm-opt (binaryen) es opcional: baja el peso cerca de 10 %.
if command -v wasm-opt >/dev/null; then
  wasm-opt -Oz --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext \
    --enable-mutable-globals --enable-reference-types --enable-multivalue \
    dist/ejemplo_bg.wasm -o dist/ejemplo_bg.wasm
fi
cp web/index.html web/_headers dist/
