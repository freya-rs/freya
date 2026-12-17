#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]
use freya::prelude::*;

fn main() {
    launch(LaunchConfig::new().with_window(WindowConfig::new(app)))
}

fn app() -> impl IntoElement {
    let mut color = use_state(|| Color::from_rgb(205, 86, 86));
    let mut open = use_state(|| false);

    let toggle_picker = move |_: Event<PressEventData>| open.toggle();
    let close_picker = move |_: Event<PointerEventData>| open.set(false);
    let on_color_change = move |selected| color.set(selected);

    rect().padding(24.).child(
        Attached::new(
            Button::new().compact().on_press(toggle_picker).child(
                rect()
                    .width(Size::px(20.))
                    .height(Size::px(20.))
                    .corner_radius(10.)
                    .background(color())
                    .a11y_alt(format!("Choose a color: {}", color().to_hex_string())),
            ),
        )
        .right()
        .maybe_child(open().then(|| {
            rect()
                .on_pointer_press_outside(close_picker)
                .child(Card::new().child(ColorPicker::new(on_color_change).value(color())))
        })),
    )
}
