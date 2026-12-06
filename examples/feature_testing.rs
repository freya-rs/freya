#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

use freya_testing::prelude::*;

fn app() -> impl IntoElement {
    let mut state = use_consume::<State<i32>>();

    rect()
        .expanded()
        .center()
        .background((240, 240, 240))
        .on_press(move |_| *state.write() += 1)
        .child(format!("Clicked: {}", state.read()))
}

fn main() {
    // Create a headless testing runner and a shared state
    let (mut test, state) = TestingRunner::new(
        app,
        (300., 300.).into(),
        |runner| runner.provide_root_context(|| State::create(0)),
        1.,
    );

    test.sync_and_update();
    assert_eq!(*state.peek(), 0);

    test.click(&find::text("Clicked: 0"));
    assert_eq!(test.query(&find::text("Clicked: 1")).count(), 1);

    // Render the current ui state to a file
    test.render_to_file("./demo-1.png");
}
