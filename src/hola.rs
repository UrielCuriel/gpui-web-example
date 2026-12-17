#![cfg_attr(target_family = "wasm", no_main)]

use std::borrow::Cow;
use gpui::prelude::*;
use gpui::{App, Bounds, Context, Window, WindowBounds, WindowOptions, div, px, rgb, size};

struct Hola;

impl Render for Hola {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .justify_center()
            .items_center()
            .gap_3()
            .font_family("N27")
            .bg(rgb(0x14_12_18))
            .text_color(rgb(0xf4_f0_f6))
            .child(div().text_3xl().font_weight(gpui::FontWeight::BOLD).child("Hola desde Rust"))
            .child(div().text_color(rgb(0xe8_17_5d)).child("Dibujado con GPUI en WebAssembly"))
    }
}

fn run(app: gpui::Application) {
    app.run(|cx: &mut App| {
        cx.text_system()
            .add_fonts(vec![
                Cow::Borrowed(include_bytes!("../fonts/n27-regular.ttf")),
                Cow::Borrowed(include_bytes!("../fonts/n27-bold.ttf")),
            ])
            .expect("fuentes");
        let bounds = Bounds::centered(None, size(px(640.), px(360.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| cx.new(|_| Hola),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}

#[cfg(not(target_family = "wasm"))]
fn main() {
    run(gpui_platform::application());
}

#[cfg(target_family = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() {
    gpui_platform::web_init();
    run(gpui_platform::single_threaded_web());
}
