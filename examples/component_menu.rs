#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

use freya::prelude::*;

fn main() {
    launch(LaunchConfig::new().with_window(WindowConfig::new(app).with_size(500., 450.)))
}

fn app() -> impl IntoElement {
    use_init_theme(dark_theme);
    let mut open = use_state(|| false);

    let on_toggle = move |_: Event<PressEventData>| open.toggle();
    let on_close = move |()| open.set(false);
    let on_close_item = move |_: Event<PressEventData>| open.set(false);

    rect().theme_background().expanded().padding(12.).child(
        Attached::new(Button::new().on_press(on_toggle).child("Open"))
            .bottom_left()
            .maybe_child(open().then(|| {
                Menu::new()
                    .on_close(on_close)
                    .child(MenuButton::new().child("Open"))
                    .child(MenuButton::new().child("Save"))
                    .child(
                        SubMenu::new()
                            .child(MenuButton::new().child("Option 1"))
                            .child(
                                SubMenu::new()
                                    .child(MenuButton::new().child("Option 2"))
                                    .child(MenuButton::new().child("Option 3"))
                                    .label("More Options"),
                            )
                            .child(
                                SubMenu::new()
                                    .child(MenuButton::new().child("Option 4"))
                                    .child(MenuButton::new().child("Option 5"))
                                    .child(
                                        SubMenu::new()
                                            .child(MenuButton::new().child("Option 6"))
                                            .child(MenuButton::new().child("Option 7"))
                                            .child(MenuButton::new().child("Option 8"))
                                            .label("Even More Options"),
                                    )
                                    .label("Other Options"),
                            )
                            .label("Options"),
                    )
                    .child(MenuButton::new().on_press(on_close_item).child("Close"))
            })),
    )
}
