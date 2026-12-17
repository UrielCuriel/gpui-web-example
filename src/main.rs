//! El ejemplo del post "Al migrar de lenguaje, la arquitectura también tiene que cambiar":
//! una vista de GPUI cuyo estado es un struct normal de Rust, compilada a WebAssembly.

#![cfg_attr(target_family = "wasm", no_main)]

use std::borrow::Cow;

use gpui::prelude::*;
use gpui::{App, Bounds, Context, Hsla, Window, WindowBounds, WindowOptions, div, px, rgb, size};

/// Todo el estado de la vista: un campo de un struct. Sin hooks ni DOM virtual.
struct Contador {
    clics: u32,
    colores: Colores,
    textos: Textos,
}

impl Render for Contador {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (c, t) = (self.colores, self.textos);
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_4()
            .bg(c.fondo)
            .text_color(c.texto)
            .font_family("Monaspace Neon")
            .child(div().text_size(px(56.)).child(self.clics.to_string()))
            .child(
                div()
                    .id("sumar")
                    .min_h(px(44.))
                    .px_4()
                    .flex()
                    .items_center()
                    .bg(c.primario)
                    .text_color(gpui::white())
                    .text_sm()
                    .cursor_pointer()
                    .child(t.sumar)
                    // Cambiar el struct y avisar: GPUI dibuja el siguiente cuadro.
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.clics += 1;
                        cx.notify();
                    })),
            )
            .child(div().text_xs().text_color(c.secundario).child(t.pie))
    }
}

/// Los colores del sitio (claro u oscuro): GPUI no lee el CSS de la página.
#[derive(Clone, Copy)]
struct Colores {
    fondo: Hsla,
    texto: Hsla,
    secundario: Hsla,
    primario: Hsla,
}

impl Colores {
    fn de(tema: &str) -> Self {
        let (fondo, texto, secundario) = match tema {
            "claro" => (0xf1f5f9, 0x0f172a, 0x64748b),
            _ => (0x1f1f1f, 0xf1f5f9, 0x94a3b8),
        };
        Colores {
            fondo: rgb(fondo).into(),
            texto: rgb(texto).into(),
            secundario: rgb(secundario).into(),
            primario: rgb(0xe8175d).into(),
        }
    }
}

/// Los textos en el idioma del post que incrusta el ejemplo.
#[derive(Clone, Copy)]
struct Textos {
    sumar: &'static str,
    pie: &'static str,
}

impl Textos {
    fn de(idioma: &str) -> Self {
        match idioma {
            "en" => Textos {
                sumar: "Add one",
                pie: "Rust compiled to WebAssembly, drawn with GPUI",
            },
            _ => Textos {
                sumar: "Sumar uno",
                pie: "Rust compilado a WebAssembly, dibujado con GPUI",
            },
        }
    }
}

fn run(app: gpui::Application, colores: Colores, textos: Textos) {
    app.run(move |cx: &mut App| {
        cx.text_system()
            .add_fonts(vec![Cow::Borrowed(include_bytes!(
                "../fonts/monaspace/MonaspaceNeon-Regular.otf"
            ))])
            .expect("no se pudo cargar la fuente");
        let bounds = Bounds::centered(None, size(px(480.), px(280.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            move |_, cx| {
                cx.new(|_| Contador {
                    clics: 0,
                    colores,
                    textos,
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}

#[cfg(not(target_family = "wasm"))]
fn main() {
    run(
        gpui_platform::application(),
        Colores::de("oscuro"),
        Textos::de("es"),
    );
}

#[cfg(target_family = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() {
    gpui_platform::web_init();
    let busqueda = web_sys::window()
        .and_then(|w| w.location().search().ok())
        .unwrap_or_default();
    let tema = if busqueda.contains("tema=claro") {
        "claro"
    } else {
        "oscuro"
    };
    let idioma = if busqueda.contains("idioma=en") {
        "en"
    } else {
        "es"
    };
    run(
        gpui_platform::single_threaded_web(),
        Colores::de(tema),
        Textos::de(idioma),
    );
}
