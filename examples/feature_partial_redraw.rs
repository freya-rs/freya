#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

//! A window full of things that stay as they are and one small square that never stops changing.
//! Only the square has to be drawn again for each frame.

use freya::{
    animation::*,
    prelude::*,
};

const ROWS: usize = 22;
const COLUMNS: usize = 12;

fn main() {
    launch(LaunchConfig::new().with_window(WindowConfig::new(app).with_size(1200., 800.)))
}

fn app() -> impl IntoElement {
    rect()
        .width(Size::fill())
        .height(Size::fill())
        .background((245, 245, 245))
        .padding(8.)
        .spacing(4.)
        .child(Blinker)
        .children((0..ROWS).map(|row| {
            rect()
                .horizontal()
                .spacing(4.)
                .children((0..COLUMNS).map(move |column| {
                    rect()
                        .width(Size::px(92.))
                        .height(Size::px(28.))
                        .center()
                        .corner_radius(6.)
                        .background((255, 255, 255))
                        .shadow((0., 1., 3., 0., (0, 0, 0, 40)))
                        .child(format!("{row}:{column}"))
                        .into_element()
                }))
                .into_element()
        }))
}

#[derive(PartialEq)]
struct Blinker;

impl Component for Blinker {
    fn render(&self) -> impl IntoElement {
        let animation = use_animation(|conf| {
            conf.on_creation(OnCreation::Run);
            conf.on_finish(OnFinish::reverse());
            AnimColor::new((246, 240, 240), (205, 86, 86)).time(400)
        });

        rect()
            .width(Size::px(28.))
            .height(Size::px(28.))
            .corner_radius(6.)
            .background(&*animation.read())
    }
}
