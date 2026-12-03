#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

use freya::prelude::*;

fn main() {
    launch(LaunchConfig::new().with_window(WindowConfig::new(app)))
}

fn app() -> impl IntoElement {
    let mut outside_presses = use_state(|| 0);

    let on_press_outside = move |_: Event<PointerEventData>| {
        outside_presses.set(outside_presses() + 1);
    };

    rect().expanded().center().child(
        rect().on_pointer_press_outside(on_press_outside).child(
            Card::new()
                .child("Click or tap outside this card")
                .child(format!("Outside presses: {}", outside_presses())),
        ),
    )
}
