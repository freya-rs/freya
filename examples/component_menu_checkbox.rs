#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

use std::collections::HashSet;

use freya::prelude::*;

fn main() {
    launch(LaunchConfig::new().with_window(WindowConfig::new(app).with_size(500., 450.)))
}

fn app() -> impl IntoElement {
    use_init_theme(dark_theme);
    let mut open = use_state(|| false);
    let mut checked = use_state(|| HashSet::from(["Show toolbar", "Show status bar"]));

    let on_toggle = move |_: Event<PressEventData>| open.toggle();
    let on_close = move |()| open.set(false);

    rect().theme_background().expanded().padding(12.).child(
        Attached::new(Button::new().on_press(on_toggle).child("View"))
            .bottom_left()
            .maybe_child(open().then(|| {
                Menu::new().on_close(on_close).children(
                    ["Show toolbar", "Show sidebar", "Show status bar"]
                        .into_iter()
                        .map(|text| {
                            let on_toggle_item = move |event: Event<PressEventData>| {
                                event.prevent_default();
                                let mut checked = checked.write();
                                if !checked.remove(text) {
                                    checked.insert(text);
                                }
                            };

                            MenuButton::new().key(text).on_press(on_toggle_item).child(
                                rect()
                                    .horizontal()
                                    .cross_align(Alignment::Center)
                                    .spacing(8.)
                                    .child(Checkbox::new().selected(checked.read().contains(text)))
                                    .child(text),
                            )
                        }),
                )
            })),
    )
}
