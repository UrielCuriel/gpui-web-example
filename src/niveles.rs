//! Figura 1: los tres niveles de una migración y hasta dónde llegó cada caso.

use gpui::prelude::*;
use gpui::{Context, FontWeight, Role, SharedString, Window, div, px};

use crate::tema::{Tema, es_angosto};

#[derive(Clone, Copy, PartialEq, Default)]
enum Caso {
    #[default]
    Bun,
    Laravel,
    Gpui,
}

/// Qué pasó con un nivel. El texto lo dice; el relleno de la etiqueta lo refuerza.
#[derive(Clone, Copy)]
enum Estado {
    Cambio,
    EnProceso,
    Heredado,
}

struct Nivel {
    nombre: &'static str,
    pregunta: &'static str,
}

const NIVELES: [Nivel; 3] = [
    Nivel {
        nombre: "Sintaxis",
        pregunta: "Cómo se escribe cada cosa",
    },
    Nivel {
        nombre: "Modismos",
        pregunta: "Cómo se escribe bien en ese lenguaje",
    },
    Nivel {
        nombre: "Arquitectura",
        pregunta: "Cómo se organiza el sistema",
    },
];

impl Caso {
    const TODOS: [Caso; 3] = [Caso::Bun, Caso::Laravel, Caso::Gpui];

    fn nombre(self) -> &'static str {
        match self {
            Caso::Bun => "Bun",
            Caso::Laravel => "Laravel en Rust y Go",
            Caso::Gpui => "GPUI",
        }
    }

    fn resumen(self) -> &'static str {
        match self {
            Caso::Bun => {
                "Pasó de Zig a Rust traduciendo primero; desde julio lleva su código a la forma de Rust."
            }
            Caso::Laravel => {
                "Código idiomático en cada lenguaje, con el esqueleto y los supuestos de PHP."
            }
            Caso::Gpui => {
                "No es una migración: nació en Rust y su diseño parte de lo que Rust hace bien."
            }
        }
    }

    /// Estado y nota de cada nivel, en el orden de `NIVELES`.
    fn estados(self) -> [(Estado, &'static str); 3] {
        match self {
            Caso::Bun => [
                (Estado::Cambio, "Ya es Rust"),
                (Estado::EnProceso, "48 % menos unsafe desde julio"),
                (Estado::Heredado, "Se conservó la de Zig"),
            ],
            Caso::Laravel => [
                (Estado::Cambio, "Rust y Go"),
                (Estado::Cambio, "Tipos, Result, context"),
                (Estado::Heredado, "La de PHP"),
            ],
            Caso::Gpui => [
                (Estado::Cambio, "Rust"),
                (Estado::Cambio, "Rust"),
                (Estado::Cambio, "Pensada desde Rust"),
            ],
        }
    }
}

#[derive(Default)]
pub struct Niveles {
    caso: Caso,
}

impl Render for Niveles {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::de(cx);
        let angosto = es_angosto(window);

        let botones = div()
            .flex()
            .flex_wrap()
            .gap_2()
            .children(Caso::TODOS.map(|caso| {
                let activo = caso == self.caso;
                div()
                    .id(SharedString::from(caso.nombre()))
                    .focusable()
                    .tab_stop(true)
                    .role(Role::Button)
                    .aria_label(caso.nombre())
                    .px_3()
                    .py_1p5()
                    .rounded_full()
                    .border_1()
                    .cursor_pointer()
                    .border_color(if activo { tema.primario } else { tema.borde })
                    .when(activo, |el| el.bg(tema.primario).text_color(gpui::white()))
                    .when(!activo, |el| {
                        el.text_color(tema.secundario)
                            .hover(|s| s.text_color(tema.texto))
                    })
                    .child(caso.nombre())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.caso = caso;
                        cx.notify();
                    }))
            }));

        let filas = NIVELES
            .iter()
            .zip(self.caso.estados())
            .map(|(nivel, (estado, nota))| {
                let etiqueta = div()
                    .px_3()
                    .py_1()
                    .rounded_md()
                    .border_1()
                    .text_sm()
                    .border_color(tema.primario)
                    .map(|el| match estado {
                        Estado::Cambio => el.bg(tema.primario).text_color(gpui::white()),
                        Estado::EnProceso => {
                            el.bg(tema.primario.opacity(0.15)).text_color(tema.texto)
                        }
                        Estado::Heredado => {
                            el.border_color(tema.secundario).text_color(tema.secundario)
                        }
                    })
                    .child(match estado {
                        Estado::Cambio => "Cambió",
                        Estado::EnProceso => "En proceso",
                        Estado::Heredado => "Heredada",
                    });

                div()
                    .flex()
                    .when(angosto, |el| el.flex_col().items_start().gap_2())
                    .when(!angosto, |el| el.items_center().justify_between().gap_4())
                    .p_4()
                    .rounded_lg()
                    .border_1()
                    .border_color(tema.borde)
                    .bg(tema.superficie)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_lg()
                                    .font_weight(FontWeight::BOLD)
                                    .child(nivel.nombre),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(tema.secundario)
                                    .child(nivel.pregunta),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(div().text_sm().child(nota))
                            .child(etiqueta),
                    )
            });

        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_4()
            .p(px(if angosto { 16. } else { 24. }))
            .font_family("N27")
            .bg(tema.fondo)
            .text_color(tema.texto)
            .child(botones)
            .child(div().text_color(tema.secundario).child(self.caso.resumen()))
            .child(div().flex().flex_col().gap_2().children(filas))
    }
}
