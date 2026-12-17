# gpui-web-example

El ejemplo del post "Al migrar de lenguaje, la arquitectura también tiene que cambiar" de
[urielcuriel.dev](https://urielcuriel.dev): una vista de [GPUI](https://github.com/zed-industries/gpui) cuyo
estado es un struct normal de Rust, compilada a WebAssembly y dibujada en el navegador.

Todo el código está en [`src/main.rs`](src/main.rs).

## Compilar

Requiere Rust estable reciente (GPUI sigue la última versión estable), el target de WebAssembly y
`wasm-bindgen-cli` en la misma versión que `wasm-bindgen` en `Cargo.lock`. `wasm-opt` es opcional.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130
./build.sh
```

`dist/` queda lista para servirse como sitio estático. La página acepta `?tema=claro` u `?tema=oscuro`, y `?idioma=en` para los textos en inglés (español por omisión).

Usa el modo de un solo hilo de GPUI (`gpui_platform::single_threaded_web()`), que corre en Rust estable y no
necesita los encabezados `COOP`/`COEP` del modo con varios hilos.

## Fuente

Monaspace Neon de GitHub, en OTF tal como se publica, con su licencia SIL OFL 1.1 (`fonts/monaspace/`).
