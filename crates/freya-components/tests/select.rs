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

#[test]
pub fn pointer_switches_between_selects_after_focus_lands() {
    let mut test = launch_test(two_selects_app);
    test.sync_and_update();

    let item_a = find::text("A Item 1");
    let item_b = find::text("B Item 1");
    test.click(&find::text("Select A"));
    test.wait_until(Duration::from_secs(1), |test| {
        test.query(&item_a).find().is_some()
    });

    let second_trigger = test.query(&find::text("Select B")).get().center();
    for name in [MouseEventName::MouseDown, MouseEventName::MouseUp] {
        test.send_event(PlatformEvent::Mouse {
            name,
            cursor: second_trigger,
            button: Some(MouseButton::Left),
        });
        test.process_events_and_layout();
    }
    assert!(
        test.query(&item_a).find().is_some(),
        "Select A stays open until it loses focus"
    );
    assert!(
        test.query(&item_b).find().is_none(),
        "Select B waits for its own focus to land"
    );

    test.process_focus_strategy();
    test.commit_accessibility();
    test.wait_until(Duration::from_secs(1), |test| {
        test.query(&item_a).find().is_none() && test.query(&item_b).find().is_some()
    });
}

#[test]
pub fn keyboard_toggles_select_and_dismisses_it_from_an_option() {
    let mut test = launch_test(|| {
        Select::new()
            .selected_item("Choose item")
            .child(MenuItem::new().child("Item 1"))
    });
    test.sync_and_update();
    test.press_key(Key::Named(NamedKey::Tab));
    let trigger = test.query(&find::role(AccessibilityRole::ListBox)).get();
    let trigger_id = trigger.element().accessibility().a11y_id.unwrap();
    assert_eq!(test.sync_and_update().focus, trigger_id);

    let option = find::text("Item 1");
    test.press_key(Key::Named(NamedKey::Enter));
    test.wait_until(Duration::from_secs(1), |test| {
        test.query(&option).find().is_some()
    });

    test.press_key(Key::Named(NamedKey::Enter));
    test.wait_until(Duration::from_secs(1), |test| {
        test.query(&option).find().is_none()
    });

    test.press_key(Key::Named(NamedKey::Enter));
    test.wait_until(Duration::from_secs(1), |test| {
        test.query(&option).find().is_some()
    });
    let menu_item = test.query(&find::role(AccessibilityRole::MenuItem)).get();
    let menu_item_id = menu_item.element().accessibility().a11y_id.unwrap();
    test.press_key(Key::Named(NamedKey::ArrowDown));
    assert_eq!(test.sync_and_update().focus, menu_item_id);

    test.press_key(Key::Named(NamedKey::Escape));
    test.wait_until(Duration::from_secs(1), |test| {
        test.query(&option).find().is_none()
    });
}
