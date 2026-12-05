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
    let active_menu = use_state(|| None);

    rect()
        .theme_background()
        .expanded()
        .padding(12.)
        .spacing(12.)
        .child(OpenMenuButton {
            active_menu,
            key: DiffKey::None,
        })
        .child(ViewMenuButton {
            active_menu,
            key: DiffKey::None,
        })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ActiveMenu {
    Open,
    View,
}

#[derive(PartialEq)]
struct OpenMenuButton {
    active_menu: State<Option<ActiveMenu>>,
    key: DiffKey,
}

impl KeyExt for OpenMenuButton {
    fn key_mut(&mut self) -> &mut DiffKey {
        &mut self.key
    }
}

impl Component for OpenMenuButton {
    fn render(&self) -> impl IntoElement {
        let mut active_menu = self.active_menu;
        let on_toggle = move |_: Event<PressEventData>| {
            let next = (*active_menu.peek() != Some(ActiveMenu::Open)).then_some(ActiveMenu::Open);
            active_menu.set(next);
        };
        let on_close = move |()| {
            if *active_menu.peek() == Some(ActiveMenu::Open) {
                active_menu.set(None);
            }
        };
        let mut close_menu = on_close;
        let on_close_item = move |_: Event<PressEventData>| close_menu(());

        Attached::new(Button::new().on_press(on_toggle).child("Open"))
            .bottom_left()
            .maybe_child((active_menu() == Some(ActiveMenu::Open)).then(|| {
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
            }))
    }

    fn render_key(&self) -> DiffKey {
        self.key.clone().or(self.default_key())
    }
}

#[derive(PartialEq)]
struct ViewMenuButton {
    active_menu: State<Option<ActiveMenu>>,
    key: DiffKey,
}

impl KeyExt for ViewMenuButton {
    fn key_mut(&mut self) -> &mut DiffKey {
        &mut self.key
    }
}

impl Component for ViewMenuButton {
    fn render(&self) -> impl IntoElement {
        let mut checked = use_state(|| HashSet::from(["Show toolbar", "Show status bar"]));
        let mut active_menu = self.active_menu;

        let on_toggle = move |_: Event<PressEventData>| {
            let next = (*active_menu.peek() != Some(ActiveMenu::View)).then_some(ActiveMenu::View);
            active_menu.set(next);
        };
        let on_close = move |()| {
            if *active_menu.peek() == Some(ActiveMenu::View) {
                active_menu.set(None);
            }
        };

        Attached::new(Button::new().on_press(on_toggle).child("View"))
            .bottom_left()
            .maybe_child((active_menu() == Some(ActiveMenu::View)).then(|| {
                Menu::new().on_close(on_close).children(
                    ["Show toolbar", "Show sidebar", "Show status bar"]
                        .into_iter()
                        .map(|text| {
                            let on_toggle = move |event: Event<PressEventData>| {
                                event.prevent_default();
                                let mut checked = checked.write();
                                if !checked.remove(text) {
                                    checked.insert(text);
                                }
                            };

                            MenuButton::new().key(text).on_press(on_toggle).child(
                                rect()
                                    .horizontal()
                                    .cross_align(Alignment::Center)
                                    .spacing(8.)
                                    .child(Checkbox::new().selected(checked.read().contains(text)))
                                    .child(text),
                            )
                        }),
                )
            }))
    }

    fn render_key(&self) -> DiffKey {
        self.key.clone().or(self.default_key())
    }
}
