use freya::prelude::Button;
use freya_testing::prelude::*;

#[test]
fn searches_the_app_and_node_descendants_in_tree_order() {
    let test = launch_test(|| {
        rect()
            .child(
                rect()
                    .a11y_role(AccessibilityRole::Row)
                    .a11y_alt("Draft invoice")
                    .child(Button::new().child("Delete")),
            )
            .child(
                rect()
                    .a11y_role(AccessibilityRole::Row)
                    .a11y_alt("Paid invoice")
                    .child(Button::new().child("Delete")),
            )
    });
    let delete = find::role_and_name(AccessibilityRole::Button, "Delete");
    let draft = find::role_and_name(AccessibilityRole::Row, "Draft invoice");
    let draft_row = test.query(&draft).get();

    assert_eq!(test.query(&delete).count(), 2);
    let matches = test.query(&delete).all();
    assert!(matches[0].center().y < matches[1].center().y);
    assert_eq!(
        test.query(&delete).first().unwrap().center(),
        matches[0].center()
    );
    assert_eq!(draft_row.query(&delete).get().center(), matches[0].center());
    assert!(draft_row.query(&draft).find().is_none());
}

#[test]
fn matches_exact_rendered_text_and_reuses_the_selector_after_events() {
    let mut test = launch_test(|| {
        let mut saved = use_state(|| false);
        let on_save = move |_: Event<PressEventData>| saved.set(true);
        rect()
            .child(paragraph().span("Draft ").span("invoice"))
            .child(Button::new().on_press(on_save).child(if *saved.read() {
                "Saved"
            } else {
                "Save"
            }))
    });
    let save = find::text("Save");
    let draft = test.query(&find::text("Draft invoice")).get();
    assert_eq!(draft.text().as_deref(), Some("Draft invoice"));
    assert_eq!(test.query(&find::text("Draft")).count(), 0);
    assert_eq!(test.query(&find::text_includes("invoice")).count(), 1);
    assert_eq!(test.query(&find::text_includes("Invoice")).count(), 0);
    let prefix = String::from("Draft");
    let starts_with_draft = find::text_matching(|text| text.starts_with(prefix.as_str()));
    assert_eq!(test.query(&starts_with_draft).count(), 1);
    assert_eq!(
        test.query(&find::text_matching(|text| text.starts_with("invoice")))
            .count(),
        0
    );
    assert!(test.query(&save).find().is_some());

    test.click(&save);

    assert!(test.query(&save).find().is_none());
    assert!(test.query(&save).all().is_empty());
    assert_eq!(test.query(&find::text("Saved")).count(), 1);
}

#[test]
#[should_panic(expected = "Expected one node matching text \"Missing\", found 0")]
fn click_rejects_no_matches() {
    launch_test(|| rect()).click(&find::text("Missing"));
}

#[test]
#[should_panic(expected = "Expected one node matching role Button and name \"Save\", found 2")]
fn click_rejects_multiple_matches() {
    launch_test(|| {
        rect()
            .child(Button::new().child("Save"))
            .child(Button::new().child("Save"))
    })
    .click(&find::role_and_name(AccessibilityRole::Button, "Save"));
}

#[test]
#[should_panic(expected = "Expected one node matching text \"Missing\", found 0")]
fn get_rejects_no_matches() {
    launch_test(|| rect()).query(&find::text("Missing")).get();
}

#[test]
#[should_panic(expected = "Expected one node matching text \"Duplicate\", found 2")]
fn get_rejects_multiple_matches() {
    launch_test(|| rect().child("Duplicate").child("Duplicate"))
        .query(&find::text("Duplicate"))
        .get();
}

#[test]
#[should_panic(expected = "Expected one node matching text \"Duplicate\", found 2")]
fn find_rejects_multiple_matches() {
    let test = launch_test(|| rect().child("Duplicate").child("Duplicate"));
    assert!(test.query(&find::text("Duplicate")).find().is_some());
}
