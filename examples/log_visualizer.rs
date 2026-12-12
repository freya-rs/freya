#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

use std::time::Duration;

use async_io::Timer;
use freya::prelude::*;
use futures_lite::StreamExt;
use rand::RngExt;

const MESSAGES: [&str; 5] = [
    "INFO   Refresh complete",
    "DEBUG  Cache hit",
    "INFO   Background job finished",
    "WARN   Request took longer than expected",
    "ERROR  Request timed out",
];

fn main() {
    launch(LaunchConfig::new().with_window(WindowConfig::new(app).with_title("Log visualizer")));
}

fn app() -> impl IntoElement {
    let theme = use_init_theme(dark_theme);
    let mut lines = use_state(Vec::<&'static str>::new);
    let mut scroll_controller = use_scroll_controller(ScrollConfig::default);

    use_future(move || async move {
        let mut ticks = Timer::interval(Duration::from_millis(150));
        while ticks.next().await.is_some() {
            let message = MESSAGES[rand::rng().random_range(0..MESSAGES.len())];
            lines.write().push(message);
            scroll_controller.stop();
            scroll_controller.scroll_to(ScrollPosition::End, Direction::Vertical);
        }
    });

    let row_height = *theme.read().get_var::<f32>(TextRole::Content.key()) * 1.5;

    rect()
        .expanded()
        .theme_background()
        .padding(16.)
        .spacing(8.)
        .content(Content::Flex)
        .child(label().theme_color().title().text("Live logs"))
        .child(
            VirtualScrollView::new_controlled(
                move |item, _| {
                    let number = item.index + 1;
                    let message = lines.read()[item.index];
                    label()
                        .key(number)
                        .width(Size::fill())
                        .height(Size::px(item.size))
                        .theme_color()
                        .body()
                        .max_lines(1)
                        .text(format!("{number:06}  {message}"))
                        .into()
                },
                scroll_controller,
            )
            .length(lines.read().len())
            .item_size(row_height)
            .height(Size::flex(1.)),
        )
}
