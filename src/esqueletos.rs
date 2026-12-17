//! Figura 2: el proyecto que genera Laravel en PHP, Rust y Go, pieza por pieza.
//! Los datos salen de los esqueletos `laravel/laravel`, `laravel/rust` y `laravel/go`.

use gpui::prelude::*;
use gpui::{Context, FontWeight, Role, SharedString, Window, div, px};

use crate::tema::{Tema, es_angosto};

struct Pieza {
    nombre: &'static str,
    php: &'static str,
    rust: &'static str,
    go: &'static str,
    nota: &'static str,
}

const LENGUAJES: [&str; 3] = ["PHP", "Rust", "Go"];

const PIEZAS: [Pieza; 6] = [
    Pieza {
        nombre: "Arranque",
        php: "bootstrap/app.php",
        rust: "src/app.rs",
        go: "bootstrap/app.go",
        nota: "Los tres configuran rutas y middleware con la misma forma que Laravel 11.",
    },
    Pieza {
        nombre: "Rutas",
        php: "routes/web.php",
        rust: "src/routes/web.rs",
        go: "routes/web.go",
        nota: "Mismos archivos de rutas; Rust y Go agregan api y channels desde el inicio.",
    },
    Pieza {
        nombre: "Primera migración",
        php: "0001_01_01_000000_create_users_table.php",
        rust: "0001_01_01_000000_create_users_table.rs",
        go: "0001_01_01_000000_create_users_table.go",
        nota: "Hasta el nombre con fecha 0001_01_01 es el mismo.",
    },
    Pieza {
        nombre: "Sesiones, caché y colas",
        php: "en la base",
        rust: "en la base",
        go: "en la base",
        nota: "En PHP cada petición empieza de cero y la base es el lugar obvio. Un servidor de Rust o Go vive todo el tiempo y podría guardarlas en memoria.",
    },
    Pieza {
        nombre: "Comando de ejemplo",
        php: "inspire",
        rust: "inspire",
        go: "inspire",
        nota: "El comando que imprime una frase inspiradora sobrevivió al cambio de lenguaje.",
    },
    Pieza {
        nombre: "Interfaz",
        php: "Blade, o React con Inertia",
        rust: "React con Inertia",
        go: "React con Inertia",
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
        let actual = &PIEZAS[self.pieza];

        let botones = div()
            .flex()
            .flex_wrap()
            .gap_2()
            .children(PIEZAS.iter().enumerate().map(|(i, pieza)| {
                let activo = i == self.pieza;
                div()
                    .id(SharedString::from(pieza.nombre))
                    .focusable()
                    .tab_stop(true)
                    .role(Role::Button)
                    .aria_label(pieza.nombre)
                    .px_3()
                    .py_1p5()
                    .rounded_full()
                    .border_1()
                    .cursor_pointer()
                    .text_sm()
                    .border_color(if activo { tema.primario } else { tema.borde })
                    .when(activo, |el| el.bg(tema.primario).text_color(gpui::white()))
                    .when(!activo, |el| {
                        el.text_color(tema.secundario)
                            .hover(|s| s.text_color(tema.texto))
                    })
                    .child(pieza.nombre)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.pieza = i;
                        cx.notify();
                    }))
            }));

        let columnas = [actual.php, actual.rust, actual.go];
        let tarjetas = LENGUAJES.iter().zip(columnas).map(|(lenguaje, valor)| {
            div()
                .flex()
                .flex_col()
                .gap_2()
                .when(!angosto, |el| el.flex_1())
                .min_w(px(0.))
                .p_4()
                .rounded_lg()
                .border_1()
                .border_color(tema.borde)
                .bg(tema.superficie)
                .child(div().text_sm().text_color(tema.secundario).child(*lenguaje))
                .child(div().font_weight(FontWeight::BOLD).child(valor))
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
            .child(
                div()
                    .flex()
                    .gap_2()
                    .when(angosto, |el| el.flex_col())
                    .children(tarjetas),
            )
            .child(
                div()
                    .pl_3()
                    .border_l_2()
                    .border_color(tema.primario)
                    .text_color(tema.secundario)
                    .child(actual.nota),
            )
    }
}
