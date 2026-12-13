#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

use freya::prelude::*;

fn main() {
    launch(LaunchConfig::new().with_window(WindowConfig::new(app)))
}

fn app() -> impl IntoElement {
    let value = use_state(String::new);

    rect()
        .padding(20.)
        .spacing(12.)
        .child(
            ComboBox::new(
                value,
                |query| {
                    let query = query.to_lowercase();
                    ["Rust", "Ruby", "Python", "TypeScript"]
                        .into_iter()
                        .filter(|option| option.to_lowercase().contains(&query))
                        .map(String::from)
                        .collect()
                },
                |option, highlighted, on_press| {
                    MenuItem::new()
                        .key(&option)
                        .selected(highlighted)
                        .on_press(on_press)
                        .child(option)
                },
            )
            .placeholder("Choose or type a language"),
        )
        .child(format!("Value: {}", value.read()))
}
