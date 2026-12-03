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
    let mut show_menu = use_state(|| false);
    let mut show_view_menu = use_state(|| false);
    let show_toolbar = use_state(|| true);
    let show_sidebar = use_state(|| false);
    let show_status_bar = use_state(|| true);

    let on_toggle_menu = move |_: Event<PressEventData>| {
        show_view_menu.set_if_modified(false);
        show_menu.toggle();
    };
    let on_toggle_view_menu = move |_: Event<PressEventData>| {
        show_menu.set_if_modified(false);
        show_view_menu.toggle();
    };
    let on_close_view_menu = move |()| show_view_menu.set(false);

    rect()
        .theme_background()
        .expanded()
        .padding(8.)
        .child(
            rect()
                .horizontal()
                .spacing(8.)
                .child(Button::new().on_press(on_toggle_menu).child("Open"))
                .child(
                    rect()
                        .child(Button::new().on_press(on_toggle_view_menu).child("View"))
                        .maybe_child(show_view_menu().then(|| {
                            let checkbox_menu_item = |text: &str, mut checked: State<bool>| {
                                let on_toggle = move |event: Event<PressEventData>| {
                                    event.prevent_default();
                                    checked.toggle();
                                };

                                MenuButton::new().on_press(on_toggle).child(
                                    rect()
                                        .horizontal()
                                        .cross_align(Alignment::Center)
                                        .spacing(8.)
                                        .child(Checkbox::new().selected(checked()))
                                        .child(text),
                                )
                            };

                            Menu::new()
                                .on_close(on_close_view_menu)
                                .child(checkbox_menu_item("Show toolbar", show_toolbar))
                                .child(checkbox_menu_item("Show sidebar", show_sidebar))
                                .child(checkbox_menu_item("Show status bar", show_status_bar))
                        })),
                ),
        )
        .maybe_child(show_menu().then(|| nested_menu(show_menu)))
}

fn nested_menu(mut show_menu: State<bool>) -> Menu {
    let on_close = move |()| show_menu.set(false);
    let on_close_item = move |_: Event<PressEventData>| show_menu.set(false);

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
        .child(MenuButton::new().child("Close").on_press(on_close_item))
}
