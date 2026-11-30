use std::time::Duration;

use freya::prelude::Size;
use freya_testing::prelude::*;

#[test]
fn wait_until_processes_queued_events() {
    let mut test = launch_test(|| {
        let mut pressed = use_state(|| false);
        let on_mouse_down = move |_: Event<MouseEventData>| pressed.set(true);
        rect()
            .width(Size::fill())
            .height(Size::fill())
            .on_mouse_down(on_mouse_down)
            .child(if pressed() { "Pressed" } else { "Ready" })
    });
    let pressed = find::text("Pressed");
    test.send_event(PlatformEvent::Mouse {
        name: MouseEventName::MouseDown,
        cursor: (15., 15.).into(),
        button: Some(MouseButton::Left),
    });
    assert!(test.query(&pressed).find().is_none());
    test.wait_until(Duration::from_secs(1), |test| {
        test.query(&pressed).find().is_some()
    });
    assert_eq!(test.query(&pressed).count(), 1);
}

#[test]
fn wait_until_accepts_current_state_even_with_zero_timeout() {
    let mut test = launch_test(|| rect().child("Ready"));
    test.wait_until(Duration::ZERO, |test| {
        test.query(&find::text("Ready")).count() == 1
    });
}

#[test]
#[should_panic(expected = "wait_until timed out after 0ns")]
fn wait_until_panics_on_timeout() {
    let mut test = launch_test(|| rect().child("Ready"));
    test.wait_until(Duration::ZERO, |test| {
        test.query(&find::text("Missing")).find().is_some()
    });
}
