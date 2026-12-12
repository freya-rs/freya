use freya_code_editor::prelude::*;
use freya_core::{
    elements::paragraph::ParagraphElement,
    prelude::*,
};
use freya_testing::{
    TestingNode,
    find,
    prelude::*,
};

fn editor_app() -> impl IntoElement {
    let a11y_id = use_a11y();
    let editor = use_state(move || {
        let rope = Rope::from_str(
            &(0..200)
                .map(|line| format!("line {line}"))
                .collect::<Vec<_>>()
                .join("\n"),
        );
        let mut editor = CodeEditorData::new(rope, None);
        editor.parse();
        editor.measure(14., &Platform::monospace_fonts()[0]);
        editor
    });

    CodeEditor::new(editor, a11y_id).a11y_auto_focus(true)
}

fn line_text(line: &TestingNode) -> String {
    let paragraph = line.query(&find::element_type::<ParagraphElement>()).get();
    let paragraph = paragraph.downcast::<ParagraphElement>().unwrap();
    paragraph
        .spans
        .iter()
        .map(|span| span.text.trim().to_string())
        .collect()
}

#[test]
fn code_editor_preserves_horizontal_scroll() {
    let mut test = launch_test(|| {
        let a11y_id = use_a11y();
        let editor = use_state(|| {
            let source = (0..200)
                .map(|line| format!("line {line} {}", "long content ".repeat(30)))
                .collect::<Vec<_>>()
                .join("\n");
            let mut editor = CodeEditorData::new(Rope::from_str(&source), None);
            editor.parse();
            editor.measure(14., &Platform::monospace_fonts()[0]);
            editor
        });
        CodeEditor::new(editor, a11y_id).a11y_auto_focus(true)
    });
    test.sync_and_update();

    let paragraph_x = |test: &TestingRunner| {
        test.query(&find::element_type::<ParagraphElement>())
            .first()
            .unwrap()
            .layout()
            .area
            .min_x()
    };
    let initial_x = paragraph_x(&test);
    test.scroll_at((150., 150.), (-200., 0.));
    let horizontal_x = paragraph_x(&test);
    assert!(horizontal_x < initial_x);

    test.press_key(Key::Named(NamedKey::Shift));
    assert_eq!(paragraph_x(&test), horizontal_x);
    test.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyUp,
        key: Key::Named(NamedKey::Shift),
        code: Code::Unidentified,
        modifiers: Modifiers::default(),
    });
    test.sync_and_update();

    test.scroll_at((150., 150.), (0., -300.));
    assert_eq!(paragraph_x(&test), horizontal_x);

    test.scroll_at((20., 150.), (0., -300.));
    assert_eq!(paragraph_x(&test), horizontal_x);

    test.write_text("x");
    assert!(paragraph_x(&test) > horizontal_x);
}

#[test]
pub fn code_editor_scrolls_to_cursor() {
    let mut test = launch_test(editor_app);
    test.sync_and_update();

    let scrollview = test
        .query(&find::role(AccessibilityRole::ScrollView))
        .all()
        .into_iter()
        .find(|node| {
            node.query(&find::element_type::<ParagraphElement>())
                .first()
                .is_some()
        })
        .unwrap();
    let lines = || scrollview.children()[0].children()[0].children();

    assert_eq!(line_text(&lines()[0]), "line 0");

    for _ in 0..60 {
        test.press_key(Key::Named(NamedKey::ArrowDown));
    }

    assert_eq!(line_text(&lines()[0]), "line 34");

    for _ in 0..40 {
        test.press_key(Key::Named(NamedKey::ArrowUp));
    }

    assert_eq!(line_text(&lines()[0]), "line 20");
}
