use freya_core::{
    events::platform::{
        PlatformEvent,
        TouchEventName,
    },
    prelude::*,
};
use freya_testing::prelude::*;
use torin::prelude::{
    Position,
    Size,
};

fn assert_outside_clicks(test: &TestingRunner, count: usize) {
    let expected = format!("Outside clicks: {count}");
    assert!(
        test.find(|_, element| {
            Label::try_downcast(element)
                .filter(|label| label.text.as_ref() == expected.as_str())
                .map(|_| ())
        })
        .is_some(),
        "expected {expected}"
    );
}

#[test]
fn pointer_press_outside_requires_both_pointer_events_outside() {
    fn app() -> impl IntoElement {
        let mut clicks = use_state(|| 0);
        let count_outside_click = move |_: Event<PointerEventData>| clicks.set(clicks() + 1);

        rect()
            .expanded()
            .child(
                rect()
                    .width(Size::px(100.))
                    .height(Size::px(100.))
                    .on_pointer_press_outside(count_outside_click),
            )
            .child(format!("Outside clicks: {}", clicks()))
    }

    let mut test = launch_test(app);
    test.sync_and_update();

    let inside = (50., 50.);
    let outside = (150., 50.);
    test.click_cursor(inside);
    for (start, end) in [(inside, outside), (outside, inside)] {
        test.press_cursor(start);
        test.move_cursor(end);
        test.release_cursor(end);
    }
    assert_outside_clicks(&test, 0);

    test.click_cursor(outside);
    assert_outside_clicks(&test, 1);

    test.press_touch(inside);
    test.move_touch(outside);
    test.release_touch(outside);
    assert_outside_clicks(&test, 1);

    test.press_touch(outside);
    test.send_event(PlatformEvent::Touch {
        name: TouchEventName::TouchEnd,
        location: outside.into(),
        finger_id: 1,
        phase: TouchPhase::Ended,
        force: None,
    });
    test.sync_and_update();
    assert_outside_clicks(&test, 1);
    test.release_touch(outside);
    assert_outside_clicks(&test, 2);

    test.press_cursor(outside);
    test.send_event(PlatformEvent::PointerCancel {
        cursor: outside.into(),
    });
    test.release_cursor(outside);
    assert_outside_clicks(&test, 2);

    test.press_touch(outside);
    test.send_event(PlatformEvent::Touch {
        name: TouchEventName::TouchCancel,
        location: outside.into(),
        finger_id: 0,
        phase: TouchPhase::Cancelled,
        force: None,
    });
    test.release_touch(outside);
    assert_outside_clicks(&test, 2);
}

#[test]
fn pointer_press_outside_uses_hit_ancestry_instead_of_element_bounds() {
    fn app() -> impl IntoElement {
        let mut clicks = use_state(|| 0);
        let count_outside_click = move |_: Event<PointerEventData>| clicks.set(clicks() + 1);

        rect()
            .expanded()
            .child(
                rect()
                    .width(Size::px(100.))
                    .height(Size::px(100.))
                    .on_pointer_press_outside(count_outside_click)
                    .child(
                        rect()
                            .width(Size::px(60.))
                            .height(Size::px(60.))
                            .layer(Layer::Overlay)
                            .position(Position::new_global().left(80.).top(20.)),
                    ),
            )
            .child(
                rect()
                    .width(Size::px(30.))
                    .height(Size::px(30.))
                    .layer(Layer::OverlayLevel(2))
                    .position(Position::new_global().left(20.).top(20.))
                    .background(Color::BLACK),
            )
            .child(format!("Outside clicks: {}", clicks()))
    }

    let mut test = launch_test(app);
    test.sync_and_update();

    let floating_descendant = (120., 40.);
    let unrelated_overlay = (30., 30.);
    test.click_cursor(floating_descendant);
    test.press_cursor(unrelated_overlay);
    test.release_cursor(floating_descendant);
    test.press_cursor(floating_descendant);
    test.release_cursor(unrelated_overlay);
    assert_outside_clicks(&test, 0);

    test.click_cursor(unrelated_overlay);
    assert_outside_clicks(&test, 1);
}
