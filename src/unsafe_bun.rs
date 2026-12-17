//! Figura 3: cuánto `unsafe` le queda a Bun desde julio.
//! Cifras de Jarred Sumner (x.com/jarredsumner/status/2133359859802538468): -48 % en conteo absoluto
//! y -79 % en proporción al tamaño del código, que creció 2.4 veces. Julio es la base (100).

use gpui::prelude::*;
use gpui::{Context, FontWeight, Window, div, px, relative};

use crate::tema::{N27, PROSA, Tema, boton, botones, es_angosto, lienzo, panel};

struct Medida {
    nombre: &'static str,
    /// Diciembre, con julio = 100.
    diciembre: f32,
    lectura: &'static str,
}

const MEDIDAS: [Medida; 2] = [
    Medida {
        nombre: "Conteo absoluto",
        diciembre: 52.,
        lectura: "de cada 100 usos de unsafe que había en julio siguen ahí.",
    },
    Medida {
        nombre: "Por tamaño del código",
        diciembre: 21.,
        lectura: "por cada 100 de julio, contando por línea: el código creció 2.4 veces y el unsafe bajó.",
    },
];

#[derive(Default)]
pub struct UnsafeBun {
    medida: usize,
}

impl Render for UnsafeBun {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::de(cx);
        let angosto = es_angosto(window);
        let medida = &MEDIDAS[self.medida];

        let modos = botones(MEDIDAS.iter().enumerate().map(|(i, m)| {
            boton(tema, m.nombre, i == self.medida).on_click(cx.listener(move |this, _, _, cx| {
                this.medida = i;
                cx.notify();
            }))
        }));

        let barra = |mes: &'static str, valor: f32, destacada: bool| {
            div()
                .flex()
                .items_center()
                .gap_3()
                .child(
                    div()
                        .w(px(80.))
                        .flex_none()
                        .text_xs()
                        .text_color(tema.sutil)
                        .child(mes.to_uppercase()),
                )
                .child(
                    div()
                        .flex_1()
                        .h(px(32.))
                        .border_1()
                        .border_color(tema.borde)
                        .child(
                            div()
                                .h_full()
                                .w(relative(valor / 100.))
                                .when(destacada, |el| el.bg(tema.primario))
                                .when(!destacada, |el| el.bg(tema.sutil.opacity(0.4))),
                        ),
                )
                .child(
                    div()
                        .w(px(36.))
                        .flex_none()
                        .text_sm()
                        .child(format!("{valor:.0}")),
                )
        };

        let cifra = div()
            .flex()
            .flex_col()
            .gap_1()
            .when(!angosto, |el| el.w(px(220.)).flex_none())
            .child(
                div()
                    .font_family(N27)
                    .font_weight(FontWeight::BOLD)
                    .text_size(px(72.))
                    .line_height(px(72.))
                    .text_color(tema.primario)
                    .child(format!("{:.0}", medida.diciembre)),
            )
            .child(
                div()
                    .font_family(PROSA)
                    .text_sm()
                    .text_color(tema.texto)
                    .child(medida.lectura),
            );

        let barras = div()
            .flex_1()
            .flex()
            .flex_col()
            .justify_center()
            .gap_3()
            .child(barra("Julio", 100., false))
            .child(barra("Diciembre", medida.diciembre, true))
            .child(
                div()
                    .text_xs()
                    .text_color(tema.sutil)
                    .child("Índice, julio = 100. Fuente: Jarred Sumner."),
            );

        lienzo(tema).child(modos).child(
            panel(tema, angosto)
                .flex()
                .gap_8()
                .when(angosto, |el| el.flex_col().gap_6())
                .child(cifra)
                .child(barras),
        )
    }
}
