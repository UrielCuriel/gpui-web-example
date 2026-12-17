//! Figura 1: los tres niveles de una migración y hasta dónde llegó cada caso.
//!
//! Es una matriz: los niveles son estratos (la arquitectura abajo, como cimiento) y cada caso es una
//! columna. Se ven los tres casos a la vez; elegir uno lo resalta y muestra qué pasó en cada nivel.

use gpui::prelude::*;
use gpui::{Context, FontWeight, Window, div, px, relative};

use crate::tema::{N27, PROSA, Tema, boton, botones, es_angosto, lienzo, panel};

#[derive(Clone, Copy, PartialEq)]
enum Estado {
    Cambio,
    /// Con la fracción que ya se recorrió.
    EnProceso(f32),
    Heredado,
}

impl Estado {
    fn nombre(self) -> &'static str {
        match self {
            Estado::Cambio => "Cambió",
            Estado::EnProceso(_) => "En curso",
            Estado::Heredado => "Heredada",
        }
    }
}

struct Caso {
    nombre: &'static str,
    corto: &'static str,
    /// Sintaxis, modismos y arquitectura, con una nota para cada uno.
    niveles: [(Estado, &'static str); 3],
}

const NIVELES: [&str; 3] = ["Sintaxis", "Modismos", "Arquitectura"];

const CASOS: [Caso; 3] = [
    Caso {
        nombre: "Bun",
        corto: "Bun",
        niveles: [
            (Estado::Cambio, "El código ya es Rust."),
            (
                Estado::EnProceso(0.48),
                "Desde julio, 48 % menos unsafe: lleva el código a la forma de Rust.",
            ),
            (
                Estado::Heredado,
                "El diseño del runtime se conservó; no era el objetivo de la migración.",
            ),
        ],
    },
    Caso {
        nombre: "Laravel en Rust y Go",
        corto: "Laravel",
        niveles: [
            (Estado::Cambio, "Rust y Go."),
            (
                Estado::Cambio,
                "Validación con tipos, Result y context.Context.",
            ),
            (
                Estado::Heredado,
                "El esqueleto, el estado en la base y la interfaz de PHP.",
            ),
        ],
    },
    Caso {
        nombre: "GPUI",
        corto: "GPUI",
        niveles: [
            (Estado::Cambio, "Nació en Rust."),
            (
                Estado::Cambio,
                "Estado en structs de Rust, sin hooks ni DOM virtual.",
            ),
            (
                Estado::Cambio,
                "Pensada desde Rust: el mismo código dibuja en escritorio y en la web.",
            ),
        ],
    },
];

#[derive(Default)]
pub struct Niveles {
    caso: usize,
}

impl Render for Niveles {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::de(cx);
        let angosto = es_angosto(window);
        let ancho_nivel = px(if angosto { 92. } else { 140. });

        let modos = botones(CASOS.iter().enumerate().map(|(i, caso)| {
            boton(tema, caso.nombre, i == self.caso).on_click(cx.listener(move |this, _, _, cx| {
                this.caso = i;
                cx.notify();
            }))
        }));

        // Una celda: el estado se lee en el texto y también en la forma (lleno, a medias, punteado).
        let celda = |estado: Estado, elegida: bool| {
            let base = div()
                .flex_1()
                .min_w(px(0.))
                .h(px(44.))
                .border_1()
                .relative()
                .flex()
                .items_center()
                .px_2();
            let base = match estado {
                Estado::Cambio => base
                    .border_color(tema.primario)
                    .bg(tema.primario)
                    .text_color(gpui::white()),
                Estado::EnProceso(_) => base.border_color(tema.primario).text_color(tema.texto),
                Estado::Heredado => base
                    .border_dashed()
                    .border_color(tema.sutil)
                    .text_color(tema.secundario),
            };
            let avance = match estado {
                Estado::EnProceso(avance) => Some(avance),
                _ => None,
            };
            base.when(!elegida, |el| el.opacity(0.45))
                .when_some(avance, |el, avance| {
                    el.child(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .h_full()
                            .w(relative(avance))
                            .bg(tema.primario.opacity(0.35)),
                    )
                })
                .child(div().relative().text_xs().child(estado.nombre()))
        };

        let encabezado = div()
            .flex()
            .gap_2()
            .child(div().w(ancho_nivel).flex_none())
            .children(CASOS.iter().enumerate().map(|(i, caso)| {
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .text_xs()
                    .text_color(if i == self.caso {
                        tema.primario
                    } else {
                        tema.sutil
                    })
                    .child(if angosto { caso.corto } else { caso.nombre })
            }));

        let estratos = NIVELES.iter().enumerate().map(|(n, nivel)| {
            div()
                .flex()
                .gap_2()
                .items_center()
                .child(
                    div()
                        .w(ancho_nivel)
                        .flex_none()
                        .font_family(N27)
                        .font_weight(FontWeight::BOLD)
                        .when(!angosto, |el| el.text_lg())
                        .child(*nivel),
                )
                .children(
                    CASOS
                        .iter()
                        .enumerate()
                        .map(|(i, caso)| celda(caso.niveles[n].0, i == self.caso)),
                )
        });

        let actual = &CASOS[self.caso];
        let notas = NIVELES
            .iter()
            .zip(actual.niveles)
            .map(|(nivel, (_, nota))| {
                div()
                    .flex()
                    .gap_3()
                    .when(angosto, |el| el.flex_col().gap_1())
                    .child(
                        div()
                            .w(px(110.))
                            .flex_none()
                            .text_xs()
                            .text_color(tema.sutil)
                            .child(nivel.to_uppercase()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .font_family(PROSA)
                            .text_sm()
                            .text_color(tema.texto)
                            .child(nota),
                    )
            });

        lienzo(tema).child(modos).child(
            panel(tema, angosto)
                .flex()
                .flex_col()
                .gap_2()
                .child(encabezado)
                .children(estratos)
                .child(
                    div()
                        .mt_4()
                        .pt_4()
                        .border_t_1()
                        .border_color(tema.borde)
                        .flex()
                        .flex_col()
                        .gap_2()
                        .children(notas),
                ),
        )
    }
}
