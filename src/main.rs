//! Figuras del post "Al migrar de lenguaje, la arquitectura también tiene que cambiar".
//!
//! Un solo binario dibuja las tres figuras. La página elige cuál con `?figura=` y el tema con
//! `?tema=claro|oscuro`, igual que los embeds de Codexivo en el sitio.

#![cfg_attr(target_family = "wasm", no_main)]

mod esqueletos;
mod niveles;
mod tema;
mod unsafe_bun;

use std::borrow::Cow;

use gpui::prelude::*;
use gpui::{AnyView, App, Bounds, WindowBounds, WindowOptions, px, size};

use tema::Tema;

#[derive(Clone, Copy)]
enum Figura {
    Niveles,
    Esqueletos,
    Unsafe,
}

impl Figura {
    fn desde(nombre: &str) -> Self {
        match nombre {
            "esqueletos" => Figura::Esqueletos,
            "unsafe" => Figura::Unsafe,
            _ => Figura::Niveles,
        }
    }
}

/// La ventana muestra una sola figura, elegida al arrancar.
struct Raiz {
    figura: AnyView,
}

impl Render for Raiz {
    fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
        self.figura.clone()
    }
}

fn run(app: gpui::Application, figura: Figura, tema: Tema) {
    app.run(move |cx: &mut App| {
        cx.text_system()
            .add_fonts(vec![
                Cow::Borrowed(include_bytes!("../fonts/n27-regular.ttf")),
                Cow::Borrowed(include_bytes!("../fonts/n27-bold.ttf")),
                Cow::Borrowed(include_bytes!("../fonts/swiza-regular.ttf")),
                Cow::Borrowed(include_bytes!(
                    "../fonts/monaspace/MonaspaceNeon-Regular.otf"
                )),
                Cow::Borrowed(include_bytes!("../fonts/monaspace/MonaspaceNeon-Bold.otf")),
            ])
            .expect("no se pudieron cargar las fuentes");
        cx.set_global(tema);

        let bounds = Bounds::centered(None, size(px(720.), px(480.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            move |_, cx| {
                cx.new(|cx| Raiz {
                    figura: match figura {
                        Figura::Niveles => cx.new(|_| niveles::Niveles::default()).into(),
                        Figura::Esqueletos => cx.new(|_| esqueletos::Esqueletos::default()).into(),
                        Figura::Unsafe => cx.new(|_| unsafe_bun::UnsafeBun::default()).into(),
                    },
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}

#[cfg(not(target_family = "wasm"))]
fn main() {
    let figura = std::env::args().nth(1).unwrap_or_default();
    run(
        gpui_platform::application(),
        Figura::desde(&figura),
        Tema::oscuro(),
    );
}

#[cfg(target_family = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() {
    gpui_platform::web_init();
    let query = web_sys::window()
        .and_then(|w| w.location().search().ok())
        .unwrap_or_default();
    let param = |clave: &str| {
        query
            .trim_start_matches('?')
            .split('&')
            .find_map(|par| par.strip_prefix(clave)?.strip_prefix('='))
            .unwrap_or_default()
            .to_string()
    };
    let tema = if param("tema") == "claro" {
        Tema::claro()
    } else {
        Tema::oscuro()
    };
    run(
        gpui_platform::single_threaded_web(),
        Figura::desde(&param("figura")),
        tema,
    );
}
