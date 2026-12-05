#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

use freya::prelude::*;

fn main() {
    launch(LaunchConfig::new().with_window(WindowConfig::new(app)))
}

fn app() -> impl IntoElement {
    let values = use_hook(|| {
        vec![
            "Rust".to_string(),
            "Turbofish".to_string(),
            "Crabs".to_string(),
        ]
    });
    let mut selected_select = use_state(|| 0);
    let mut selected_scroll_item = use_state(|| 1);

    rect()
        .horizontal()
        .padding(20.)
        .spacing(6.)
        .child(
            Select::new()
                .selected_item(values[selected_select()].to_string())
                .children(values.iter().enumerate().map(|(i, val)| {
                    MenuItem::new()
                        .selected(selected_select() == i)
                        .on_press(move |_| selected_select.set(i))
                        .child(val.to_string())
                })),
        )
        .child(
            Select::new()
                .selected_item(format!("Item {}", selected_scroll_item()))
                .child(
                    ScrollView::new()
                        .width(Size::px(160.))
                        .height(Size::px(300.))
                        .scroll_with_arrows(false)
                        .children((1..=20).map(|item| {
                            let on_press = move |_| selected_scroll_item.set(item);

                            MenuItem::new()
                                .selected(selected_scroll_item() == item)
                                .on_press(on_press)
                                .child(format!("Item {item}"))
                        })),
                ),
        )
}
