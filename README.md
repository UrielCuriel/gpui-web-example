# gpui-web-example

Figuras del post "Al migrar de lenguaje, la arquitectura también tiene que cambiar" de
[urielcuriel.dev](https://urielcuriel.dev), dibujadas con Rust y [GPUI](https://github.com/zed-industries/gpui)
y compiladas a WebAssembly.

## Compilar

Requiere Rust estable reciente (GPUI sigue la última versión estable) y `wasm-bindgen-cli` en la misma
versión que `wasm-bindgen` en `Cargo.lock`.

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown --bin figuras
wasm-bindgen --target web --out-dir dist --no-typescript target/wasm32-unknown-unknown/release/figuras.wasm
cp web.html dist/index.html
```

Se usa el modo de un solo hilo de GPUI (`gpui_platform::single_threaded_web()`), que corre en Rust estable y no
necesita los encabezados `COOP`/`COEP` del modo con varios hilos.

## Figuras

Un solo binario; la página elige la figura con `?figura=niveles|esqueletos|unsafe` y el tema con
`?tema=claro|oscuro`.

- `niveles`: los tres niveles de una migración y hasta dónde llegó cada caso (Bun, Laravel, GPUI).
- `esqueletos`: el proyecto que genera Laravel en PHP, Rust y Go, pieza por pieza.
- `unsafe`: el `unsafe` de Bun desde julio, en conteo absoluto y por tamaño del código.
