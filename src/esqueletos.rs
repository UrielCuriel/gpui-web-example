//! Figura 2: el proyecto que genera Laravel en PHP, Rust y Go, pieza por pieza.
//! Los datos salen de los esqueletos `laravel/laravel`, `laravel/rust` y `laravel/go`.
//!
//! Cada fila es una pieza y cruza los tres lenguajes: se ve de un vistazo que el árbol es el mismo.
//! Elegir una fila la resalta y explica por qué importa.

use gpui::prelude::*;
use gpui::{Context, FontWeight, Role, SharedString, Window, div, px};

use crate::tema::{N27, PROSA, Tema, es_angosto, lienzo, panel};

struct Pieza {
    nombre: &'static str,
    /// PHP, Rust y Go.
    rutas: [&'static str; 3],
    nota: &'static str,
}

const LENGUAJES: [&str; 3] = ["PHP", "Rust", "Go"];

const PIEZAS: [Pieza; 6] = [
    Pieza {
        nombre: "Arranque",
        rutas: ["bootstrap/app.php", "src/app.rs", "bootstrap/app.go"],
        nota: "Los tres configuran rutas y middleware con la misma forma que Laravel 11.",
    },
    Pieza {
        nombre: "Rutas",
        rutas: ["routes/web.php", "src/routes/web.rs", "routes/web.go"],
        nota: "Los mismos archivos de rutas; Rust y Go agregan api y channels desde el inicio.",
    },
    Pieza {
        nombre: "Primera migración",
        rutas: [
            "…create_users_table.php",
            "…create_users_table.rs",
            "…create_users_table.go",
        ],
        nota: "Hasta el nombre completo es el mismo: 0001_01_01_000000_create_users_table, con la fecha ficticia que usa Laravel.",
    },
    Pieza {
        nombre: "Sesiones, caché y colas",
        rutas: ["database", "database", "database"],
        nota: "En PHP cada petición empieza de cero y la base es el lugar obvio. Un servidor de Rust o Go vive todo el tiempo y podría guardarlas en memoria.",
    },
    Pieza {
        nombre: "Comando de ejemplo",
        rutas: ["inspire", "inspire", "inspire"],
        nota: "El comando que imprime una frase inspiradora sobrevivió al cambio de lenguaje.",
    },
    Pieza {
        nombre: "Interfaz",
        rutas: ["Blade o Inertia", "Inertia + React", "Inertia + React"],
        nota: "La interfaz queda en TypeScript: los tipos de Rust o Go llegan hasta el servidor y ahí se detienen.",
    },
];

#[derive(Default)]
pub struct Esqueletos {
    pieza: usize,
}

impl Render for Esqueletos {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = Tema::de(cx);
        let angosto = es_angosto(window);
        let ancho_pieza = px(170.);

        let encabezado = div()
            .flex()
            .gap_4()
            .pb_2()
            // Mismo sangrado que la marca de las filas.
            .pl(px(14.))
            .border_b_1()
            .border_color(tema.borde)
            // En el celular cada fila ya dice el lenguaje.
            .when(angosto, |el| el.hidden())
            .child(div().w(ancho_pieza).flex_none())
            .children(LENGUAJES.map(|lenguaje| {
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .text_xs()
                    .text_color(tema.sutil)
                    .child(lenguaje)
            }));

        let filas = PIEZAS.iter().enumerate().map(|(i, pieza)| {
            let elegida = i == self.pieza;
            let rutas = LENGUAJES.iter().zip(pieza.rutas).map(|(lenguaje, ruta)| {
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .flex()
                    .gap_2()
                    .when(angosto, |el| {
                        el.child(
                            div()
                                .w(px(40.))
                                .flex_none()
                                .text_color(tema.sutil)
                                .child(*lenguaje),
                        )
                    })
                    .child(div().min_w(px(0.)).child(ruta))
            });

            div()
                .id(SharedString::from(pieza.nombre))
                .focusable()
                .tab_stop(true)
                .role(Role::Button)
                .aria_label(pieza.nombre)
                .flex()
                .gap_3()
                .border_b_1()
                .border_color(tema.borde)
                .text_xs()
                .cursor_pointer()
                .when(elegida, |el| el.text_color(tema.texto))
                .when(!elegida, |el| {
                    el.text_color(tema.secundario)
                        .hover(|s| s.text_color(tema.texto))
                })
                // La marca de la fila elegida, como el borde izquierdo de las citas del sitio.
                .child(
                    div()
                        .w(px(2.))
                        .flex_none()
                        .when(elegida, |el| el.bg(tema.primario)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .flex()
                        .gap_4()
                        .when(angosto, |el| el.flex_col().gap_1())
                        .py_3()
                        .child(
                            div()
                                .w(ancho_pieza)
                                .flex_none()
                                .font_family(N27)
                                .font_weight(FontWeight::BOLD)
                                .text_sm()
                                .when(elegida, |el| el.text_color(tema.primario))
                                .child(pieza.nombre),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.))
                                .flex()
                                .gap_4()
                                .when(angosto, |el| el.flex_col().gap_1())
                                .children(rutas),
                        ),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.pieza = i;
                    cx.notify();
                }))
        });

        lienzo(tema).child(
            panel(tema, angosto)
                .flex()
                .flex_col()
                .child(encabezado)
                .children(filas)
                .child(
                    div()
                        .mt_4()
                        .font_family(PROSA)
                        .text_sm()
                        .text_color(tema.texto)
                        .child(PIEZAS[self.pieza].nota),
                ),
        )
    }
}
