use std::time::Duration;

use freya::prelude::*;
use freya_testing::prelude::*;

fn two_selects_app() -> impl IntoElement {
    rect()
        .horizontal()
        .spacing(6.)
        .child(
            Select::new()
                .selected_item("Select A")
                .child(MenuItem::new().child("A Item 1"))
                .child(MenuItem::new().child("A Item 2")),
        )
        .child(
            Select::new()
                .selected_item("Select B")
                .child(MenuItem::new().child("B Item 1"))
                .child(MenuItem::new().child("B Item 2")),
        )
}

fn click_without_settling(test: &mut TestingRunner, point: CursorPoint) {
    test.send_event(PlatformEvent::Mouse {
        name: MouseEventName::MouseDown,
        cursor: point,
        button: Some(MouseButton::Left),
    });
    test.process_events_and_layout();
    test.send_event(PlatformEvent::Mouse {
        name: MouseEventName::MouseUp,
        cursor: point,
        button: Some(MouseButton::Left),
    });
    test.process_events_and_layout();
}

#[test]
pub fn clicking_another_select_keeps_it_open() {
    let mut test = launch_test(two_selects_app);
    test.sync_and_update();

    let item_a = find::text("A Item 1");
    let item_b = find::text("B Item 1");
    test.click(&find::text("Select A"));
    test.wait_until(Duration::from_secs(1), |test| {
        test.query(&item_a).find().is_some()
    });

    let outside = (350., 350.);
    test.press_at(test.query(&find::text("Select A")).get().center());
    test.move_cursor_to(outside);
    test.release_at(outside);
    test.poll_n(Duration::from_millis(5), 100);
    assert!(test.query(&item_a).find().is_some());

    test.click(&find::text("Select B"));
    test.wait_until(Duration::from_secs(1), |test| {
        test.query(&item_a).find().is_none() && test.query(&item_b).find().is_some()
    });

    test.click(&item_b);
    test.wait_until(Duration::from_secs(1), |test| {
        test.query(&item_b).find().is_none()
    });
}

#[test]
pub fn arrow_navigation_keeps_select_items_fully_in_view() {
    let mut test = launch_test(|| {
        Select::new().selected_item("Choose item").child(
            ScrollView::new()
                .width(Size::px(160.))
                .height(Size::px(90.))
                .scroll_with_arrows(false)
                .children((0..8).map(|item| MenuItem::new().child(format!("Item {item}")))),
        )
    });
    test.sync_and_update();
    test.click(&find::text("Choose item"));
    test.wait_until(Duration::from_secs(1), |test| {
        test.query(&find::text("Item 0")).find().is_some()
    });

    let viewport = test.query(&find::role(AccessibilityRole::ScrollView)).get();
    let items = test.query(&find::role(AccessibilityRole::MenuItem)).all();
    for (key, indices) in [
        (NamedKey::ArrowDown, (0..8).collect::<Vec<_>>()),
        (NamedKey::ArrowUp, (0..7).rev().collect()),
    ] {
        for index in indices {
            test.press_key(Key::Named(key));
            let item = &items[index];
            let item_id = item.element().accessibility().a11y_id.unwrap();
            assert_eq!(test.sync_and_update().focus, item_id);
            test.sync_and_update();
            let item_area = item.layout().area;
            let viewport_area = viewport.layout().area;
            assert!(
                item_area.min_y() >= viewport_area.min_y() - 0.01
                    && item_area.max_y() <= viewport_area.max_y() + 0.01,
                "{key:?} left item {index} clipped: {item_area:?}"
            );
        }
    }
}

#[test]
pub fn opening_second_select_does_not_close_itself_while_its_focus_is_still_landing() {
    let mut test = launch_test(two_selects_app);
    test.sync_and_update();

    let a_point = test.query(&find::text("Select A")).get().center();
    click_without_settling(&mut test, a_point);
    test.process_focus_strategy();
    test.commit_accessibility();
    test.process_events_and_layout();
    test.process_events_and_layout();
    assert!(
        test.query(&find::text("A Item 1")).find().is_some(),
        "Select A should open"
    );

    let b_point = test.query(&find::text("Select B")).get().center();
    click_without_settling(&mut test, b_point);

    assert!(
        test.query(&find::text("B Item 1")).find().is_none(),
        "Select B waits for its own focus to land"
    );

    test.process_focus_strategy();
    test.commit_accessibility();
    test.process_events_and_layout();
    test.poll_n(Duration::from_millis(5), 100);
    test.sync_and_update();

    assert!(
        test.query(&find::text("A Item 1")).find().is_none(),
        "Select A should close after the outside click"
    );
    assert!(
        test.query(&find::text("B Item 1")).find().is_some(),
        "Select B should open once its own focus request lands"
    );
}
