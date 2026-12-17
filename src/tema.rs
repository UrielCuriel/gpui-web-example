//! Los colores y las piezas comunes de las figuras. GPUI no lee el CSS de la página, así que aquí se
//! copian los tokens de `app/assets/css/main.css` del sitio (`--color-surface`, `--color-content`…).

use gpui::prelude::*;
use gpui::{App, Div, Global, Hsla, Role, SharedString, Stateful, Window, div, px, rgb, rgba};

/// Monaspace Neon, la `font-mono` del sitio: botones, etiquetas y datos.
pub const MONO: &str = "Monaspace Neon";
/// N27, la `font-n27` del sitio: nombres y cifras destacadas.
pub const N27: &str = "N27";
/// Swiza, la `font-swiza` del sitio: la prosa de las notas.
pub const PROSA: &str = "Swiza";

#[derive(Clone, Copy)]
pub struct Tema {
    /// `--color-surface`: el fondo de la figura en el artículo.
    pub superficie: Hsla,
    /// `--color-surface-card`: el panel donde vive el dibujo.
    pub tarjeta: Hsla,
    pub texto: Hsla,
    pub secundario: Hsla,
    pub sutil: Hsla,
    pub borde: Hsla,
    pub borde_hover: Hsla,
    pub primario: Hsla,
}

impl Global for Tema {}

impl Tema {
    pub fn claro() -> Self {
        Tema {
            superficie: rgb(0xffffff).into(),
            tarjeta: rgb(0xf1f5f9).into(),
            texto: rgb(0x0f172a).into(),
            secundario: rgb(0x64748b).into(),
            sutil: rgb(0x94a3b8).into(),
            borde: rgb(0xe2e8f0).into(),
            borde_hover: rgb(0xcbd5e1).into(),
            primario: rgb(0xe8175d).into(),
        }
    }

    pub fn oscuro() -> Self {
        Tema {
            superficie: rgb(0x141414).into(),
            // rgba(255, 255, 255, 0.05) sobre #141414.
            tarjeta: rgb(0x1f1f1f).into(),
            texto: rgb(0xf1f5f9).into(),
            secundario: rgb(0x94a3b8).into(),
            sutil: rgb(0x64748b).into(),
            borde: rgba(0xffffff1a).into(),
            borde_hover: rgba(0xffffff33).into(),
            primario: rgb(0xe8175d).into(),
        }
    }

    pub fn de(cx: &App) -> Tema {
        *cx.global::<Tema>()
    }
}

/// Por debajo de este ancho las figuras se acomodan para el celular.
pub fn es_angosto(window: &Window) -> bool {
    window.viewport_size().width < px(560.)
}

/// La raíz de cada figura: el fondo de la figura del artículo, sin marco propio (el marco, el título y
/// el pie los pone la página).
pub fn lienzo(tema: Tema) -> Div {
    div()
        .size_full()
        .flex()
        .flex_col()
        .gap_4()
        .bg(tema.superficie)
        .text_color(tema.texto)
        .font_family(MONO)
}

/// Un botón de modo como los del sitio: cuadrado, con borde y texto en monoespaciada.
pub fn boton(tema: Tema, etiqueta: &'static str, activo: bool) -> Stateful<Div> {
    div()
        .id(SharedString::from(etiqueta))
        .focusable()
        .tab_stop(true)
        .role(Role::Button)
        .aria_label(etiqueta)
        .min_h(px(44.))
        .px_4()
        .flex()
        .items_center()
        .border_1()
        .text_xs()
        .cursor_pointer()
        .when(activo, |el| {
            el.border_color(tema.primario)
                .bg(tema.primario)
                .text_color(gpui::white())
        })
        .when(!activo, |el| {
            el.border_color(tema.borde)
                .text_color(tema.secundario)
                .hover(|s| s.border_color(tema.borde_hover).text_color(tema.texto))
        })
        .child(etiqueta)
}

/// Fila de botones de modo.
pub fn botones(children: impl IntoIterator<Item = impl IntoElement>) -> Div {
    div().flex().flex_wrap().gap_2().children(children)
}

/// El panel donde vive el dibujo (`border border-border bg-surface-card`).
pub fn panel(tema: Tema, angosto: bool) -> Div {
    div()
        .border_1()
        .border_color(tema.borde)
        .bg(tema.tarjeta)
        .p(px(if angosto { 16. } else { 24. }))
}
