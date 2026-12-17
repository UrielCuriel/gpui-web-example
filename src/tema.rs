//! Los colores del sitio en sus dos temas. GPUI no lee el CSS de la página, así que se copian aquí
//! los tokens de `app/assets/css/main.css` (`--color-background`, `--color-content`…).

use gpui::{App, Global, Hsla, Pixels, Window, px, rgb, rgba};

#[derive(Clone, Copy)]
pub struct Tema {
    pub fondo: Hsla,
    pub superficie: Hsla,
    pub texto: Hsla,
    pub secundario: Hsla,
    pub borde: Hsla,
    pub primario: Hsla,
}

impl Global for Tema {}

impl Tema {
    pub fn claro() -> Self {
        Tema {
            fondo: rgb(0xf8f6f6).into(),
            superficie: rgb(0xffffff).into(),
            texto: rgb(0x0f172a).into(),
            secundario: rgb(0x64748b).into(),
            borde: rgb(0xe2e8f0).into(),
            primario: rgb(0xe8175d).into(),
        }
    }

    pub fn oscuro() -> Self {
        Tema {
            fondo: rgb(0x0a0a0a).into(),
            superficie: rgb(0x141414).into(),
            texto: rgb(0xf1f5f9).into(),
            secundario: rgb(0x94a3b8).into(),
            borde: rgba(0xffffff1a).into(),
            primario: rgb(0xe8175d).into(),
        }
    }

    pub fn de(cx: &App) -> Tema {
        *cx.global::<Tema>()
    }
}

/// Por debajo de este ancho las figuras se acomodan en una sola columna.
pub const ANCHO_ANGOSTO: Pixels = px(560.);

pub fn es_angosto(window: &Window) -> bool {
    window.viewport_size().width < ANCHO_ANGOSTO
}
