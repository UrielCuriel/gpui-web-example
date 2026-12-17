//! Figura 3: cuánto `unsafe` le queda a Bun desde julio.
//! Cifras de Jarred Sumner (x.com/jarredsumner/status/2133359859802538468): -48 % en conteo absoluto,
//! -79 % en proporción al tamaño del código, que creció 2.4 veces. Julio es la base (100).

use gpui::prelude::*;
use gpui::{Context, FontWeight, Role, SharedString, Window, div, px, relative};

use crate::tema::{Tema, es_angosto};

#[derive(Clone, Copy, PartialEq, Default)]
enum Medida {
    #[default]
    Absoluto,
    PorLinea,
}

impl Medida {
    const TODAS: [Medida; 2] = [Medida::Absoluto, Medida::PorLinea];

    fn nombre(self) -> &'static str {
        match self {
            Medida::Absoluto => "Bloques unsafe",
            Medida::PorLinea => "Por tamaño del código",
        }
    }

    /// Valor de diciembre con julio = 100.
    fn diciembre(self) -> f32 {
        match self {
            Medida::Absoluto => 52.,
            Medida::PorLinea => 21.,
        }
    }

    fn explicacion(self) -> &'static str {
        match self {
            Medida::Absoluto => "Quedan 52 de cada 100 usos de unsafe que había en julio.",
            Medida::PorLinea => {
                "El código creció 2.4 veces, así que por cada línea queda una quinta parte del unsafe de julio."
            }
        }
    }
}

#[derive(Default)]
pub struct UnsafeBun {
    medida: Medida,
}

impl Render for UnsafeBun {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::de(cx);
        let angosto = es_angosto(window);

        let botones = div()
            .flex()
            .flex_wrap()
            .gap_2()
            .children(Medida::TODAS.map(|medida| {
                let activo = medida == self.medida;
                div()
                    .id(SharedString::from(medida.nombre()))
                    .focusable()
                    .tab_stop(true)
                    .role(Role::Button)
                    .aria_label(medida.nombre())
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
                    .child(medida.nombre())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.medida = medida;
                        cx.notify();
                    }))
            }));

        let barra = |mes: &'static str, valor: f32, destacada: bool| {
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .flex()
                        .justify_between()
                        .child(div().text_color(tema.secundario).child(mes))
                        .child(
                            div()
                                .font_weight(FontWeight::BOLD)
                                .child(format!("{valor:.0}")),
                        ),
                )
                .child(
                    div()
                        .w_full()
                        .h(px(28.))
                        .rounded_md()
                        .bg(tema.superficie)
                        .border_1()
                        .border_color(tema.borde)
                        .child(div().h_full().w(relative(valor / 100.)).rounded_md().bg(
                            if destacada {
                                tema.primario
                            } else {
                                tema.secundario.opacity(0.5)
                            },
                        )),
                )
        };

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
            .child(barra("Julio", 100., false))
            .child(barra("Diciembre", self.medida.diciembre(), true))
            .child(
                div()
                    .text_color(tema.secundario)
                    .child(self.medida.explicacion()),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(tema.secundario)
                    .child("Índice: julio = 100. Fuente: Jarred Sumner, diciembre de 2026."),
            )
    }
}
