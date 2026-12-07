use std::{
    collections::HashMap,
    time::Duration,
};

use freya::{
    helpers::*,
    prelude::*,
};
use freya_core::{
    elements::{
        label::LabelElement,
        paragraph::ParagraphElement,
    },
    events::modifiers::ModifiersExt,
};
use freya_edit::*;
use freya_testing::prelude::*;

#[test]
fn multiple_lines_single_editor() {
    fn app() -> impl IntoElement {
        let mut editable = use_editable(
            || "Hello Rustaceans\nHello Rustaceans".to_string(),
            EditableConfig::new,
        );
        let holder = use_state(ParagraphHolder::default);
        let editor = editable.editor().read();
        let cursor_pos = editor.cursor_pos();

        let on_mouse_down = move |e: Event<MouseEventData>| {
            editable.process_event(EditableEvent::Down {
                location: e.element_location,
                editor_line: EditorLine::SingleParagraph,
                holder: &holder.read(),
            });
        };
        let on_global_key_down = move |e: Event<KeyboardEventData>| {
            editable.process_event(EditableEvent::KeyDown {
                key: &e.key,
                modifiers: e.modifiers,
                editor_line: None,
                holder: None,
            });
        };

        rect()
            .font_family("NotoSans")
            .width(Size::fill())
            .height(Size::fill())
            .background((255, 255, 255))
            .on_mouse_down(on_mouse_down)
            .child(
                paragraph()
                    .holder(holder.read().clone())
                    .height(Size::percent(50.0))
                    .width(Size::fill())
                    .cursor_index(0)
                    .cursor_index(cursor_pos)
                    .cursor_color((0, 0, 0))
                    // .cursor_mode(CursorMode::Editable)
                    .on_global_key_down(on_global_key_down)
                    .span(Span::new(editor.to_string())),
            )
            .child(
                label()
                    .color((0, 0, 0))
                    .height(Size::percent(50.0))
                    .text(format!("{}:{}", editor.cursor_row(), editor.cursor_col())),
            )
    }
    let mut test = launch_test(app);
    test.set_fonts(HashMap::from_iter([(
        "NotoSans",
        include_bytes!("./NotoSans-Regular.ttf").as_slice(),
    )]));
    test.set_default_fonts(&["NotoSans".into()]);

    let cursor = test
        .query(&find::element_type::<LabelElement>())
        .first()
        .and_then(|node| node.text());
    let content = test
        .query(&find::element_type::<ParagraphElement>())
        .first()
        .and_then(|node| node.downcast::<ParagraphElement>())
        .map(|paragraph| paragraph.to_string());
    assert_eq!(cursor.as_deref(), Some("0:0"));
    assert_eq!(
        content.as_deref(),
        Some("Hello Rustaceans\nHello Rustaceans")
    );

    test.click_at((35.0, 3.0));

    let cursor = test
        .query(&find::element_type::<LabelElement>())
        .first()
        .and_then(|node| node.text());
    assert_eq!(cursor.as_deref(), Some("0:5"));

    test.write_text("!");

    let cursor = test
        .query(&find::element_type::<LabelElement>())
        .first()
        .and_then(|node| node.text());
    let content = test
        .query(&find::element_type::<ParagraphElement>())
        .first()
        .and_then(|node| node.downcast::<ParagraphElement>())
        .map(|paragraph| paragraph.to_string());
    assert_eq!(
        content.as_deref(),
        Some("Hello! Rustaceans\nHello Rustaceans")
    );
    assert_eq!(cursor.as_deref(), Some("0:6"));

    test.click_at((3.0, 3.0));

    let cursor = test
        .query(&find::element_type::<LabelElement>())
        .first()
        .and_then(|node| node.text());
    assert_eq!(cursor.as_deref(), Some("0:0"));

    test.press_key(Key::Named(NamedKey::ArrowDown));

    let cursor = test
        .query(&find::element_type::<LabelElement>())
        .first()
        .and_then(|node| node.text());
    assert_eq!(cursor.as_deref(), Some("1:0"));

    test.press_key(Key::Named(NamedKey::ArrowRight));

    let cursor = test
        .query(&find::element_type::<LabelElement>())
        .first()
        .and_then(|node| node.text());
    assert_eq!(cursor.as_deref(), Some("1:1"));

    test.press_key(Key::Named(NamedKey::ArrowUp));

    let cursor = test
        .query(&find::element_type::<LabelElement>())
        .first()
        .and_then(|node| node.text());
    assert_eq!(cursor.as_deref(), Some("0:1"));

    test.press_key(Key::Named(NamedKey::ArrowUp));

    let cursor = test
        .query(&find::element_type::<LabelElement>())
        .first()
        .and_then(|node| node.text());
    assert_eq!(cursor.as_deref(), Some("0:0"));

    test.press_key(Key::Named(NamedKey::ArrowDown));
    test.press_key(Key::Named(NamedKey::ArrowDown));

    let cursor = test
        .query(&find::element_type::<LabelElement>())
        .first()
        .and_then(|node| node.text());
    assert_eq!(cursor.as_deref(), Some("1:16"));

    test.press_key(Key::Named(NamedKey::ArrowUp));
    test.press_key(Key::Named(NamedKey::ArrowUp));

    let cursor = test
        .query(&find::element_type::<LabelElement>())
        .first()
        .and_then(|node| node.text());
    assert_eq!(cursor.as_deref(), Some("0:0"));
}

#[test]
fn single_line_multiple_editors() {
    fn app() -> impl IntoElement {
        let mut editable = use_editable(
            || "Hello Rustaceans\nHello World".to_string(),
            EditableConfig::new,
        );

        let editor = editable.editor().read();

        let on_global_key_down = move |e: Event<KeyboardEventData>| {
            editable.process_event(EditableEvent::KeyDown {
                key: &e.key,
                modifiers: e.modifiers,
                editor_line: None,
                holder: None,
            });
        };

        rect()
            .width(Size::fill())
            .height(Size::fill())
            .background((255, 255, 255))
            .on_global_key_down(on_global_key_down)
            .children(editor.lines().enumerate().map(|(i, line)| {
                let cursor_col = editor.cursor_col();
                let line = line.text.to_string();
                from_fn(i, line, move |line| {
                    let holder = use_state(ParagraphHolder::default);
                    let on_mouse_down = move |e: Event<MouseEventData>| {
                        editable.process_event(EditableEvent::Down {
                            location: e.element_location,
                            editor_line: EditorLine::SingleParagraph,
                            holder: &holder.read(),
                        });
                    };
                    paragraph()
                        .holder(holder.read().clone())
                        .width(Size::fill())
                        .height(Size::px(30.0))
                        .max_lines(1)
                        .cursor_index(cursor_col)
                        .cursor_color((0, 0, 0))
                        .on_mouse_down(on_mouse_down)
                        .span(Span::new(line.to_string()))
                        .into()
                })
            }))
            .child(
                label()
                    .color((0, 0, 0))
                    .height(Size::percent(50.0))
                    .text(format!("{}:{}", editor.cursor_row(), editor.cursor_col())),
            )
    }

    let mut test = launch_test(app);
    test.set_fonts(HashMap::from_iter([(
        "NotoSans",
        include_bytes!("./NotoSans-Regular.ttf").as_slice(),
    )]));
    test.set_default_fonts(&["NotoSans".into()]);

    let cursor = test
        .query(&find::element_type::<LabelElement>())
        .first()
        .and_then(|node| node.text());
    let content = test
        .query(&find::element_type::<ParagraphElement>())
        .first()
        .and_then(|node| node.downcast::<ParagraphElement>())
        .map(|paragraph| paragraph.to_string());

    assert_eq!(cursor.as_deref(), Some("0:0"));
    assert_eq!(content.as_deref(), Some("Hello Rustaceans\n"));

    test.click_at((35.0, 3.0));

    let cursor = test
        .query(&find::element_type::<LabelElement>())
        .first()
        .and_then(|node| node.text());
    assert_eq!(cursor.as_deref(), Some("0:5"));

    test.write_text("!");
    test.sync_and_update();

    let cursor = test
        .query(&find::element_type::<LabelElement>())
        .first()
        .and_then(|node| node.text());
    let content = test
        .query(&find::element_type::<ParagraphElement>())
        .first()
        .and_then(|node| node.downcast::<ParagraphElement>())
        .map(|paragraph| paragraph.to_string());
    assert_eq!(content.as_deref(), Some("Hello! Rustaceans\n"));
    assert_eq!(cursor.as_deref(), Some("0:6"));
}

#[test]
fn highlight_multiple_lines_single_editor() {
    let mut test = launch_test(|| {
        let mut editable = use_editable(
            || "Hello Rustaceans\nHello Rustaceans".to_string(),
            EditableConfig::new,
        );
        let holder = use_state(ParagraphHolder::default);
        let editor = editable.editor().read();
        let cursor_pos = editor.cursor_pos();

        let on_mouse_down = move |e: Event<MouseEventData>| {
            editable.process_event(EditableEvent::Down {
                location: e.element_location,
                editor_line: EditorLine::SingleParagraph,
                holder: &holder.read(),
            });
        };
        let on_mouse_move = move |e: Event<MouseEventData>| {
            editable.process_event(EditableEvent::Move {
                location: e.element_location,
                editor_line: EditorLine::SingleParagraph,
                holder: &holder.read(),
            });
        };
        let on_global_key_down = move |e: Event<KeyboardEventData>| {
            editable.process_event(EditableEvent::KeyDown {
                key: &e.key,
                modifiers: e.modifiers,
                editor_line: None,
                holder: None,
            });
        };

        rect()
            .width(Size::fill())
            .height(Size::fill())
            .background((255, 255, 255))
            .child(
                paragraph()
                    .holder(holder.read().clone())
                    .highlights(
                        editor
                            .get_visible_selection(EditorLine::SingleParagraph)
                            .map(|h| vec![h]),
                    )
                    .width(Size::fill())
                    .height(Size::percent(50.0))
                    .cursor_index(cursor_pos)
                    .cursor_color((0, 0, 0))
                    .on_mouse_down(on_mouse_down)
                    .on_mouse_move(on_mouse_move)
                    .on_global_key_down(on_global_key_down)
                    .span(Span::new(editor.to_string())),
            )
    });
    test.set_fonts(HashMap::from_iter([(
        "NotoSans",
        include_bytes!("./NotoSans-Regular.ttf").as_slice(),
    )]));
    test.set_default_fonts(&["NotoSans".into()]);
    test.send_event(PlatformEvent::Mouse {
        name: MouseEventName::MouseDown,
        cursor: (35.0, 3.0).into(),
        button: Some(MouseButton::Left),
    });
    test.sync_and_update();
    test.move_cursor_to((80.0, 25.0));
    test.send_event(PlatformEvent::Mouse {
        name: MouseEventName::MouseUp,
        cursor: (80.0, 25.0).into(),
        button: Some(MouseButton::Left),
    });
    test.sync_and_update();

    let highlights = test
        .query(&find::element_type::<ParagraphElement>())
        .first()
        .and_then(|node| node.downcast::<ParagraphElement>())
        .map(|element| element.highlights.clone());
    assert_eq!(highlights, Some(vec![(5, 27)]));
}

#[test]
fn drag_after_drag_is_not_a_multi_press() {
    let mut test = launch_test(|| {
        let mut editable = use_editable(|| "Hello Rustaceans".to_string(), EditableConfig::new);
        let holder = use_state(ParagraphHolder::default);
        let editor = editable.editor().read();

        paragraph()
            .holder(holder.read().clone())
            .width(Size::fill())
            .height(Size::fill())
            .highlights(
                editor
                    .get_visible_selection(EditorLine::SingleParagraph)
                    .map(|h| vec![h]),
            )
            .on_mouse_down(move |e: Event<MouseEventData>| {
                editable.process_event(EditableEvent::Down {
                    location: e.element_location,
                    editor_line: EditorLine::SingleParagraph,
                    holder: &holder.read(),
                });
            })
            .on_mouse_move(move |e: Event<MouseEventData>| {
                editable.process_event(EditableEvent::Move {
                    location: e.element_location,
                    editor_line: EditorLine::SingleParagraph,
                    holder: &holder.read(),
                });
            })
            .on_mouse_up(move |_: Event<MouseEventData>| {
                editable.process_event(EditableEvent::Release);
            })
            .span(Span::new(editor.to_string()))
    });
    test.set_fonts(HashMap::from_iter([(
        "NotoSans",
        include_bytes!("./NotoSans-Regular.ttf").as_slice(),
    )]));
    test.set_default_fonts(&["NotoSans".into()]);

    test.send_event(PlatformEvent::Mouse {
        name: MouseEventName::MouseDown,
        cursor: (35.0, 3.0).into(),
        button: Some(MouseButton::Left),
    });
    test.sync_and_update();
    test.move_cursor_to((80.0, 3.0));
    test.send_event(PlatformEvent::Mouse {
        name: MouseEventName::MouseUp,
        cursor: (80.0, 3.0).into(),
        button: Some(MouseButton::Left),
    });
    test.sync_and_update();

    let highlights = test
        .query(&find::element_type::<ParagraphElement>())
        .first()
        .and_then(|node| node.downcast::<ParagraphElement>())
        .map(|element| element.highlights.clone());
    assert_eq!(highlights, Some(vec![(5, 10)]));

    test.move_cursor_to((35.0, 3.0));
    test.send_event(PlatformEvent::Mouse {
        name: MouseEventName::MouseDown,
        cursor: (35.0, 3.0).into(),
        button: Some(MouseButton::Left),
    });
    test.sync_and_update();

    let highlights = test
        .query(&find::element_type::<ParagraphElement>())
        .first()
        .and_then(|node| node.downcast::<ParagraphElement>())
        .map(|element| element.highlights.clone());
    assert_eq!(highlights, Some(vec![]));
}

#[test]
fn highlights_single_line_multiple_editors() {
    let mut test = launch_test(|| {
        let mut editable = use_editable(
            || "Hello Rustaceans\nHello Rustaceans".to_string(),
            EditableConfig::new,
        );

        let editor = editable.editor().read();

        let on_global_key_down = move |e: Event<KeyboardEventData>| {
            editable.process_event(EditableEvent::KeyDown {
                key: &e.key,
                modifiers: e.modifiers,
                editor_line: None,
                holder: None,
            });
        };

        rect()
            .width(Size::fill())
            .height(Size::fill())
            .background((255, 255, 255))
            .on_global_key_down(on_global_key_down)
            .children(editor.lines().enumerate().map(move |(i, line)| {
                let line = line.to_string();
                from_fn(i, line, move |line| {
                    let holder = use_state(ParagraphHolder::default);

                    let editor = editable.editor().read();
                    let is_selected = editable.editor().read().cursor_row() == i;
                    let cursor_index = if is_selected {
                        Some(editable.editor().read().cursor_col())
                    } else {
                        None
                    };

                    let on_mouse_move = move |e: Event<MouseEventData>| {
                        editable.process_event(EditableEvent::Move {
                            location: e.element_location,
                            editor_line: EditorLine::Paragraph(i),
                            holder: &holder.read(),
                        });
                    };
                    let on_mouse_down = move |e: Event<MouseEventData>| {
                        editable.process_event(EditableEvent::Down {
                            location: e.element_location,
                            editor_line: EditorLine::Paragraph(i),
                            holder: &holder.read(),
                        });
                    };

                    paragraph()
                        .holder(holder.read().clone())
                        .width(Size::fill())
                        .height(Size::px(30.0))
                        .max_lines(1)
                        .cursor_index(cursor_index)
                        .cursor_color((0, 0, 0))
                        .on_mouse_down(on_mouse_down)
                        .on_mouse_move(on_mouse_move)
                        .highlights(
                            editor
                                .get_visible_selection(EditorLine::Paragraph(i))
                                .map(|h| vec![h]),
                        )
                        .span(Span::new(line.clone()))
                        .into()
                })
            }))
            .child(
                label()
                    .color((0, 0, 0))
                    .height(Size::percent(50.0))
                    .text(format!("{}:{}", editor.cursor_row(), editor.cursor_col())),
            )
    });
    test.set_fonts(HashMap::from_iter([(
        "NotoSans",
        include_bytes!("./NotoSans-Regular.ttf").as_slice(),
    )]));
    test.set_default_fonts(&["NotoSans".into()]);

    test.press_at((35.0, 3.0));
    test.sync_and_update();
    test.move_cursor_to((35.0, 3.0));
    test.move_cursor_to((80.0, 35.0));
    test.release_at((80.0, 35.0));
    test.sync_and_update();

    let highlights = test
        .query(&find::element_type::<ParagraphElement>())
        .all()
        .into_iter()
        .filter_map(|node| node.downcast::<ParagraphElement>())
        .map(|element| element.highlights.clone())
        .collect::<Vec<_>>();

    assert_eq!(highlights[0], vec![(5, 17)]);

    assert_eq!(highlights[1], vec![(0, 10)]);
}

#[test]
fn special_text_editing() {
    let mut test = launch_test(|| {
        let mut editable = use_editable(|| "你好世界\n👋".to_string(), EditableConfig::new);
        let holder = use_state(ParagraphHolder::default);
        let editor = editable.editor().read();
        let cursor_pos = editor.cursor_pos();

        let on_mouse_down = move |e: Event<MouseEventData>| {
            editable.process_event(EditableEvent::Down {
                location: e.element_location,
                editor_line: EditorLine::SingleParagraph,
                holder: &holder.read(),
            });
        };
        let on_global_key_down = move |e: Event<KeyboardEventData>| {
            editable.process_event(EditableEvent::KeyDown {
                key: &e.key,
                modifiers: e.modifiers,
                editor_line: None,
                holder: None,
            });
        };

        rect()
            .width(Size::fill())
            .height(Size::fill())
            .background((255, 255, 255))
            .on_mouse_down(on_mouse_down)
            .child(
                paragraph()
                    .holder(holder.read().clone())
                    .width(Size::fill())
                    .height(Size::percent(50.0))
                    .cursor_index(cursor_pos)
                    .cursor_color((0, 0, 0))
                    .on_global_key_down(on_global_key_down)
                    .span(Span::new(editor.to_string())),
            )
            .child(label().color((0, 0, 0)).text(format!(
                "{}:{}",
                editor.cursor_row(),
                editor.cursor_col()
            )))
    });
    test.set_fonts(HashMap::from_iter([(
        "NotoSans",
        include_bytes!("./NotoSans-Regular.ttf").as_slice(),
    )]));
    test.set_default_fonts(&["NotoSans".into()]);

    test.click_at((35.0, 3.0));
    test.write_text("🦀");

    let content = test
        .query(&find::element_type::<ParagraphElement>())
        .first()
        .and_then(|node| node.downcast::<ParagraphElement>())
        .map(|paragraph| paragraph.to_string());
    assert!(content.unwrap().contains("🦀"));
}

#[test]
fn backspace_remove() {
    let mut test = launch_test(|| {
        let mut editable = use_editable(
            || "Hello Rustaceans\nHello Rustaceans".to_string(),
            EditableConfig::new,
        );
        let holder = use_state(ParagraphHolder::default);
        let editor = editable.editor().read();
        let cursor_pos = editor.cursor_pos();

        let on_mouse_down = move |e: Event<MouseEventData>| {
            editable.process_event(EditableEvent::Down {
                location: e.element_location,
                editor_line: EditorLine::SingleParagraph,
                holder: &holder.read(),
            });
        };
        let on_global_key_down = move |e: Event<KeyboardEventData>| {
            editable.process_event(EditableEvent::KeyDown {
                key: &e.key,
                modifiers: e.modifiers,
                editor_line: None,
                holder: None,
            });
        };

        rect()
            .width(Size::fill())
            .height(Size::fill())
            .on_mouse_down(on_mouse_down)
            .background((255, 255, 255))
            .child(
                paragraph()
                    .holder(holder.read().clone())
                    .width(Size::fill())
                    .height(Size::percent(50.0))
                    .cursor_index(cursor_pos)
                    .cursor_color((0, 0, 0))
                    .on_global_key_down(on_global_key_down)
                    .span(Span::new(editor.to_string())),
            )
    });
    test.set_fonts(HashMap::from_iter([(
        "NotoSans",
        include_bytes!("./NotoSans-Regular.ttf").as_slice(),
    )]));
    test.set_default_fonts(&["NotoSans".into()]);

    test.click_at((35.0, 3.0));
    test.write_text("🦀");

    let content = test
        .query(&find::element_type::<ParagraphElement>())
        .first()
        .and_then(|node| node.downcast::<ParagraphElement>())
        .map(|paragraph| paragraph.to_string());
    assert!(content.unwrap().contains("🦀"));

    test.press_key(Key::Named(NamedKey::Backspace));

    let content = test
        .query(&find::element_type::<ParagraphElement>())
        .first()
        .and_then(|node| node.downcast::<ParagraphElement>())
        .map(|paragraph| paragraph.to_string());
    assert_eq!(
        content.as_deref(),
        Some("Hello Rustaceans\nHello Rustaceans")
    );
}

#[test]
fn highlight_shift_click_multiple_lines_single_editor() {
    let mut test = launch_test(|| {
        let mut editable = use_editable(
            || "Hello Rustaceans\nHello Rustaceans".to_string(),
            EditableConfig::new,
        );

        let holder = use_state(ParagraphHolder::default);
        let editor = editable.editor().read();
        let cursor_pos = editor.cursor_pos();

        let on_mouse_down = move |e: Event<MouseEventData>| {
            editable.process_event(EditableEvent::Down {
                location: e.element_location,
                editor_line: EditorLine::SingleParagraph,
                holder: &holder.read(),
            });
        };

        let on_mouse_move = move |e: Event<MouseEventData>| {
            editable.process_event(EditableEvent::Move {
                location: e.element_location,
                editor_line: EditorLine::SingleParagraph,
                holder: &holder.read(),
            });
        };

        let on_mouse_up = move |_e: Event<MouseEventData>| {
            editable.process_event(EditableEvent::Release);
        };

        let on_global_key_down = move |e: Event<KeyboardEventData>| {
            editable.process_event(EditableEvent::KeyDown {
                key: &e.key,
                modifiers: e.modifiers,
                editor_line: None,
                holder: None,
            });
        };

        rect()
            .width(Size::fill())
            .height(Size::fill())
            .background((255, 255, 255))
            .child(
                paragraph()
                    .holder(holder.read().clone())
                    .width(Size::fill())
                    .height(Size::percent(50.0))
                    .cursor_index(cursor_pos)
                    .cursor_color((0, 0, 0))
                    .highlights(
                        editor
                            .get_visible_selection(EditorLine::SingleParagraph)
                            .map(|h| vec![h]),
                    )
                    .on_mouse_down(on_mouse_down)
                    .on_mouse_move(on_mouse_move)
                    .on_global_key_down(on_global_key_down)
                    .on_mouse_up(on_mouse_up)
                    .span(Span::new(editor.to_string())),
            )
            .child(
                label()
                    .color((0, 0, 0))
                    .height(Size::percent(50.0))
                    .text(format!("{}:{}", editor.cursor_row(), editor.cursor_col())),
            )
    });
    test.set_fonts(HashMap::from_iter([(
        "NotoSans",
        include_bytes!("./NotoSans-Regular.ttf").as_slice(),
    )]));
    test.set_default_fonts(&["NotoSans".into()]);

    test.press_at((35.0, 3.0));
    test.move_cursor_to((35.0, 3.0));

    test.press_key(Key::Named(NamedKey::Shift));

    test.move_cursor_to((80.0, 40.0));
    test.release_at((80.0, 40.0));

    let highlights = test
        .query(&find::element_type::<ParagraphElement>())
        .first()
        .and_then(|node| node.downcast::<ParagraphElement>())
        .map(|element| element.highlights.clone());

    assert_eq!(highlights, Some(vec![(5, 27)]));
}

#[test]
fn highlights_shift_click_single_line_multiple_editors() {
    let mut test = launch_test(|| {
        let mut editable = use_editable(
            || "Hello Rustaceans\nHello Rustaceans".to_string(),
            EditableConfig::new,
        );
        let editor = editable.editor().read();

        let on_global_key_down = move |e: Event<KeyboardEventData>| {
            editable.process_event(EditableEvent::KeyDown {
                key: &e.key,
                modifiers: e.modifiers,
                editor_line: None,
                holder: None,
            });
        };

        rect()
            .width(Size::fill())
            .height(Size::fill())
            .background((255, 255, 255))
            .on_global_key_down(on_global_key_down)
            .children(
                editor
                    .lines()
                    .enumerate()
                    .map(|(i, line)| {
                        let line = line.text.to_string();
                        from_fn(i, line, move |line| {
                            let holder = use_state(ParagraphHolder::default);
                            let highlights = editable
                                .editor()
                                .read()
                                .get_visible_selection(EditorLine::Paragraph(i));

                            let is_line_selected = editable.editor().read().cursor_row() == i;
                            let character_index = if is_line_selected {
                                Some(editable.editor().read().cursor_col())
                            } else {
                                None
                            };

                            let on_mouse_down = move |e: Event<MouseEventData>| {
                                editable.process_event(EditableEvent::Down {
                                    location: e.element_location,
                                    editor_line: EditorLine::Paragraph(i),
                                    holder: &holder.read(),
                                });
                            };

                            let on_mouse_move = move |e: Event<MouseEventData>| {
                                editable.process_event(EditableEvent::Move {
                                    location: e.element_location,
                                    editor_line: EditorLine::Paragraph(i),
                                    holder: &holder.read(),
                                });
                            };

                            let on_mouse_up = move |_e: Event<MouseEventData>| {
                                editable.process_event(EditableEvent::Release);
                            };

                            paragraph()
                                .holder(holder.read().clone())
                                .width(Size::fill())
                                .height(Size::px(30.))
                                .max_lines(1)
                                .cursor_index(character_index)
                                .cursor_color((0, 0, 0))
                                .highlights(highlights.map(|h| vec![h]))
                                .on_mouse_down(on_mouse_down)
                                .on_mouse_move(on_mouse_move)
                                .on_mouse_up(on_mouse_up)
                                .span(Span::new(line.to_string()))
                                .into()
                        })
                    })
                    .collect::<Vec<_>>(),
            )
            .child(
                label()
                    .color((0, 0, 0))
                    .height(Size::percent(50.0))
                    .text(format!("{}:{}", editor.cursor_row(), editor.cursor_col())),
            )
    });
    test.set_fonts(HashMap::from_iter([(
        "NotoSans",
        include_bytes!("./NotoSans-Regular.ttf").as_slice(),
    )]));
    test.set_default_fonts(&["NotoSans".into()]);

    test.press_at((35.0, 3.0));
    test.move_cursor_to((35.0, 3.0));

    test.press_key(Key::Named(NamedKey::Shift));

    test.move_cursor_to((80.0, 35.0));
    test.release_at((80.0, 35.0));

    let highlights = test
        .query(&find::element_type::<ParagraphElement>())
        .all()
        .into_iter()
        .filter_map(|node| node.downcast::<ParagraphElement>())
        .map(|element| element.highlights.clone())
        .collect::<Vec<_>>();

    assert_eq!(highlights[0], vec![(5, 17)]);

    assert_eq!(highlights[1], vec![(0, 10)]);
}

#[test]
fn double_click_select_word() {
    let mut test = launch_test(|| {
        let mut editable = use_editable(
            || "Hello Rustaceans\nHello World".to_string(),
            EditableConfig::new,
        );
        let holder = use_state(ParagraphHolder::default);
        let editor = editable.editor().read();
        let cursor_pos = editor.cursor_pos();

        let on_mouse_down = move |e: Event<MouseEventData>| {
            editable.process_event(EditableEvent::Down {
                location: e.element_location,
                editor_line: EditorLine::SingleParagraph,
                holder: &holder.read(),
            });
        };

        let on_global_key_down = move |e: Event<KeyboardEventData>| {
            editable.process_event(EditableEvent::KeyDown {
                key: &e.key,
                modifiers: e.modifiers,
                editor_line: None,
                holder: None,
            });
        };

        rect()
            .font_family("NotoSans")
            .width(Size::fill())
            .height(Size::fill())
            .background((255, 255, 255))
            .on_mouse_down(on_mouse_down)
            .child(
                paragraph()
                    .holder(holder.read().clone())
                    .height(Size::percent(50.0))
                    .width(Size::fill())
                    .cursor_index(cursor_pos)
                    .cursor_color((0, 0, 0))
                    .on_global_key_down(on_global_key_down)
                    .highlights(
                        editor
                            .get_visible_selection(EditorLine::SingleParagraph)
                            .map(|h| vec![h]),
                    )
                    .span(Span::new(editor.to_string())),
            )
            .child(
                label()
                    .color((0, 0, 0))
                    .height(Size::percent(50.0))
                    .text(format!("{}:{}", editor.cursor_row(), editor.cursor_col())),
            )
    });
    test.set_fonts(HashMap::from_iter([(
        "NotoSans",
        include_bytes!("./NotoSans-Regular.ttf").as_slice(),
    )]));
    test.set_default_fonts(&["NotoSans".into()]);

    // Double click on "Rustaceans" (around position 50, 3)
    test.click_at((50.0, 3.0));
    test.click_at((50.0, 3.0));

    let highlights = test
        .query(&find::element_type::<ParagraphElement>())
        .first()
        .and_then(|node| node.downcast::<ParagraphElement>())
        .map(|element| element.highlights.clone());

    // Should select "Rustaceans" (positions 6-16)
    assert_eq!(highlights, Some(vec![(6, 16)]));
}

#[test]
fn triple_click_select_line() {
    let mut test = launch_test(|| {
        let mut editable = use_editable(
            || "Hello Rustaceans\nHello World".to_string(),
            EditableConfig::new,
        );
        let holder = use_state(ParagraphHolder::default);
        let editor = editable.editor().read();
        let cursor_pos = editor.cursor_pos();

        let on_mouse_down = move |e: Event<MouseEventData>| {
            editable.process_event(EditableEvent::Down {
                location: e.element_location,
                editor_line: EditorLine::SingleParagraph,
                holder: &holder.read(),
            });
        };

        let on_global_key_down = move |e: Event<KeyboardEventData>| {
            editable.process_event(EditableEvent::KeyDown {
                key: &e.key,
                modifiers: e.modifiers,
                editor_line: None,
                holder: None,
            });
        };

        rect()
            .font_family("NotoSans")
            .width(Size::fill())
            .height(Size::fill())
            .background((255, 255, 255))
            .on_mouse_down(on_mouse_down)
            .child(
                paragraph()
                    .holder(holder.read().clone())
                    .height(Size::percent(50.0))
                    .width(Size::fill())
                    .cursor_index(cursor_pos)
                    .cursor_color((0, 0, 0))
                    .on_global_key_down(on_global_key_down)
                    .highlights(
                        editor
                            .get_visible_selection(EditorLine::SingleParagraph)
                            .map(|h| vec![h]),
                    )
                    .span(Span::new(editor.to_string())),
            )
            .child(
                label()
                    .color((0, 0, 0))
                    .height(Size::percent(50.0))
                    .text(format!("{}:{}", editor.cursor_row(), editor.cursor_col())),
            )
    });
    test.set_fonts(HashMap::from_iter([(
        "NotoSans",
        include_bytes!("./NotoSans-Regular.ttf").as_slice(),
    )]));
    test.set_default_fonts(&["NotoSans".into()]);

    // Triple click on first line
    test.click_at((50.0, 3.0));
    test.click_at((50.0, 3.0));
    test.click_at((50.0, 3.0));

    let highlights = test
        .query(&find::element_type::<ParagraphElement>())
        .first()
        .and_then(|node| node.downcast::<ParagraphElement>())
        .map(|element| element.highlights.clone());

    // Should select entire first line "Hello Rustaceans\n" (positions 0-17)
    assert_eq!(highlights, Some(vec![(0, 17)]));
}

#[test]
fn quadruple_click_select_all() {
    let mut test = launch_test(|| {
        let mut editable = use_editable(
            || "Hello Rustaceans\nHello World".to_string(),
            EditableConfig::new,
        );
        let holder = use_state(ParagraphHolder::default);
        let editor = editable.editor().read();
        let cursor_pos = editor.cursor_pos();

        let on_mouse_down = move |e: Event<MouseEventData>| {
            editable.process_event(EditableEvent::Down {
                location: e.element_location,
                editor_line: EditorLine::SingleParagraph,
                holder: &holder.read(),
            });
        };

        let on_global_key_down = move |e: Event<KeyboardEventData>| {
            editable.process_event(EditableEvent::KeyDown {
                key: &e.key,
                modifiers: e.modifiers,
                editor_line: None,
                holder: None,
            });
        };

        rect()
            .font_family("NotoSans")
            .width(Size::fill())
            .height(Size::fill())
            .background((255, 255, 255))
            .on_mouse_down(on_mouse_down)
            .child(
                paragraph()
                    .holder(holder.read().clone())
                    .height(Size::percent(50.0))
                    .width(Size::fill())
                    .cursor_index(cursor_pos)
                    .cursor_color((0, 0, 0))
                    .on_global_key_down(on_global_key_down)
                    .highlights(
                        editor
                            .get_visible_selection(EditorLine::SingleParagraph)
                            .map(|h| vec![h]),
                    )
                    .span(Span::new(editor.to_string())),
            )
            .child(
                label()
                    .color((0, 0, 0))
                    .height(Size::percent(50.0))
                    .text(format!("{}:{}", editor.cursor_row(), editor.cursor_col())),
            )
    });
    test.set_fonts(HashMap::from_iter([(
        "NotoSans",
        include_bytes!("./NotoSans-Regular.ttf").as_slice(),
    )]));
    test.set_default_fonts(&["NotoSans".into()]);

    // Quadruple click on first line
    test.click_at((50.0, 3.0));
    test.click_at((50.0, 3.0));
    test.click_at((50.0, 3.0));
    test.click_at((50.0, 3.0));

    let highlights = test
        .query(&find::element_type::<ParagraphElement>())
        .first()
        .and_then(|node| node.downcast::<ParagraphElement>())
        .map(|element| element.highlights.clone());

    // Should select the entire content "Hello Rustaceans\nHello World" (positions 0-28)
    assert_eq!(highlights, Some(vec![(0, 28)]));
}

#[test]
fn double_click_select_word_single_line_multiple_editors() {
    let mut test = launch_test(|| {
        let mut editable = use_editable(
            || "Hello Rustaceans\nHello World".to_string(),
            EditableConfig::new,
        );

        let editor = editable.editor().read();

        let on_global_key_down = move |e: Event<KeyboardEventData>| {
            editable.process_event(EditableEvent::KeyDown {
                key: &e.key,
                modifiers: e.modifiers,
                editor_line: None,
                holder: None,
            });
        };

        rect()
            .font_family("NotoSans")
            .width(Size::fill())
            .height(Size::fill())
            .background((255, 255, 255))
            .on_global_key_down(on_global_key_down)
            .children(editor.lines().enumerate().map(move |(i, line)| {
                let line = line.text.to_string();
                from_fn(i, line, move |line| {
                    let holder = use_state(ParagraphHolder::default);
                    let editor = editable.editor().read();

                    let is_selected = editor.cursor_row() == i;
                    let cursor_index = if is_selected {
                        Some(editor.cursor_col())
                    } else {
                        None
                    };

                    let on_mouse_down = move |e: Event<MouseEventData>| {
                        editable.process_event(EditableEvent::Down {
                            location: e.element_location,
                            editor_line: EditorLine::Paragraph(i),
                            holder: &holder.read(),
                        });
                    };

                    paragraph()
                        .holder(holder.read().clone())
                        .width(Size::fill())
                        .height(Size::px(30.0))
                        .max_lines(1)
                        .cursor_index(cursor_index)
                        .cursor_color((0, 0, 0))
                        .on_mouse_down(on_mouse_down)
                        .highlights(
                            editor
                                .get_visible_selection(EditorLine::Paragraph(i))
                                .map(|h| vec![h]),
                        )
                        .span(Span::new(line.clone()))
                        .into()
                })
            }))
            .child(
                label()
                    .color((0, 0, 0))
                    .height(Size::percent(50.0))
                    .text(format!("{}:{}", editor.cursor_row(), editor.cursor_col())),
            )
    });
    test.set_fonts(HashMap::from_iter([(
        "NotoSans",
        include_bytes!("./NotoSans-Regular.ttf").as_slice(),
    )]));
    test.set_default_fonts(&["NotoSans".into()]);

    // Double click on "World" in second line
    test.click_at((50.0, 35.0));
    test.click_at((50.0, 35.0));

    let highlights = test
        .query(&find::element_type::<ParagraphElement>())
        .all()
        .into_iter()
        .filter_map(|node| node.downcast::<ParagraphElement>())
        .map(|element| element.highlights.clone())
        .collect::<Vec<_>>();

    // Second line should have "World" selected (positions 6-11)
    assert_eq!(highlights[1], vec![(6, 11)]);
}

#[test]
fn triple_click_select_line_single_line_multiple_editors() {
    let mut test = launch_test(|| {
        let mut editable = use_editable(
            || "Hello Rustaceans\nHello World".to_string(),
            EditableConfig::new,
        );

        let editor = editable.editor().read();

        let on_global_key_down = move |e: Event<KeyboardEventData>| {
            editable.process_event(EditableEvent::KeyDown {
                key: &e.key,
                modifiers: e.modifiers,
                editor_line: None,
                holder: None,
            });
        };

        rect()
            .font_family("NotoSans")
            .width(Size::fill())
            .height(Size::fill())
            .background((255, 255, 255))
            .on_global_key_down(on_global_key_down)
            .children(editor.lines().enumerate().map(move |(i, line)| {
                let line = line.text.to_string();
                from_fn(i, line, move |line| {
                    let holder = use_state(ParagraphHolder::default);
                    let editor = editable.editor().read();

                    let is_selected = editor.cursor_row() == i;
                    let cursor_index = if is_selected {
                        Some(editor.cursor_col())
                    } else {
                        None
                    };

                    let on_mouse_down = move |e: Event<MouseEventData>| {
                        editable.process_event(EditableEvent::Down {
                            location: e.element_location,
                            editor_line: EditorLine::Paragraph(i),
                            holder: &holder.read(),
                        });
                    };

                    paragraph()
                        .holder(holder.read().clone())
                        .width(Size::fill())
                        .height(Size::px(30.0))
                        .max_lines(1)
                        .cursor_index(cursor_index)
                        .cursor_color((0, 0, 0))
                        .on_mouse_down(on_mouse_down)
                        .highlights(
                            editor
                                .get_visible_selection(EditorLine::Paragraph(i))
                                .map(|h| vec![h]),
                        )
                        .span(Span::new(line.clone()))
                        .into()
                })
            }))
            .child(
                label()
                    .color((0, 0, 0))
                    .height(Size::percent(50.0))
                    .text(format!("{}:{}", editor.cursor_row(), editor.cursor_col())),
            )
    });
    test.set_fonts(HashMap::from_iter([(
        "NotoSans",
        include_bytes!("./NotoSans-Regular.ttf").as_slice(),
    )]));
    test.set_default_fonts(&["NotoSans".into()]);

    // Triple click on second line
    test.click_at((50.0, 35.0));
    test.click_at((50.0, 35.0));
    test.click_at((50.0, 35.0));

    let highlights = test
        .query(&find::element_type::<ParagraphElement>())
        .all()
        .into_iter()
        .filter_map(|node| node.downcast::<ParagraphElement>())
        .map(|element| element.highlights.clone())
        .collect::<Vec<_>>();

    // Second line should be fully selected "Hello World" (positions 0-11)
    assert_eq!(highlights[1], vec![(0, 11)]);
}

#[test]
fn highlight_all_text() {
    let mut test = launch_test(|| {
        let mut editable = use_editable(
            || "Hello Rustaceans\nHello Rustaceans".to_string(),
            EditableConfig::new,
        );

        let holder = use_state(ParagraphHolder::default);
        let editor = editable.editor().read();
        let cursor_pos = editor.cursor_pos();

        let on_mouse_down = move |e: Event<MouseEventData>| {
            editable.process_event(EditableEvent::Down {
                location: e.element_location,
                editor_line: EditorLine::SingleParagraph,
                holder: &holder.read(),
            });
        };

        let on_mouse_move = move |e: Event<MouseEventData>| {
            editable.process_event(EditableEvent::Move {
                location: e.element_location,
                editor_line: EditorLine::SingleParagraph,
                holder: &holder.read(),
            });
        };

        let on_mouse_up = move |_e: Event<MouseEventData>| {
            editable.process_event(EditableEvent::Release);
        };

        let on_global_key_down = move |e: Event<KeyboardEventData>| {
            editable.process_event(EditableEvent::KeyDown {
                key: &e.key,
                modifiers: e.modifiers,
                editor_line: None,
                holder: None,
            });
        };

        rect()
            .width(Size::fill())
            .height(Size::fill())
            .background((255, 255, 255))
            .child(
                paragraph()
                    .holder(holder.read().clone())
                    .width(Size::fill())
                    .height(Size::percent(50.0))
                    .cursor_index(cursor_pos)
                    .cursor_color((0, 0, 0))
                    .highlights(
                        editor
                            .get_visible_selection(EditorLine::SingleParagraph)
                            .map(|h| vec![h]),
                    )
                    .on_mouse_down(on_mouse_down)
                    .on_mouse_move(on_mouse_move)
                    .on_global_key_down(on_global_key_down)
                    .on_mouse_up(on_mouse_up)
                    .span(Span::new(editor.to_string())),
            )
            .child(
                label()
                    .color((0, 0, 0))
                    .height(Size::percent(50.0))
                    .text(format!("{}:{}", editor.cursor_row(), editor.cursor_col())),
            )
    });
    test.set_fonts(HashMap::from_iter([(
        "NotoSans",
        include_bytes!("./NotoSans-Regular.ttf").as_slice(),
    )]));
    test.set_default_fonts(&["NotoSans".into()]);

    test.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Character("a".to_string()),
        code: Code::KeyA,
        modifiers: Modifiers::ctrl_or_meta(),
    });

    test.sync_and_update();

    let highlights = test
        .query(&find::element_type::<ParagraphElement>())
        .first()
        .and_then(|node| node.downcast::<ParagraphElement>())
        .map(|element| element.highlights.clone());

    let expected = Some(vec![(0, 33)]);
    assert_eq!(highlights, expected);
}

#[test]
fn replace_text() {
    let mut test = launch_test(|| {
        let mut editable = use_editable(
            || "Hello Rustaceans\nHello Rustaceans".to_string(),
            EditableConfig::new,
        );

        let holder = use_state(ParagraphHolder::default);
        let editor = editable.editor().read();
        let cursor_pos = editor.cursor_pos();

        let on_mouse_down = move |e: Event<MouseEventData>| {
            editable.process_event(EditableEvent::Down {
                location: e.element_location,
                editor_line: EditorLine::SingleParagraph,
                holder: &holder.read(),
            });
        };

        let on_mouse_move = move |e: Event<MouseEventData>| {
            editable.process_event(EditableEvent::Move {
                location: e.element_location,
                editor_line: EditorLine::SingleParagraph,
                holder: &holder.read(),
            });
        };

        let on_mouse_up = move |_e: Event<MouseEventData>| {
            editable.process_event(EditableEvent::Release);
        };

        let on_global_key_down = move |e: Event<KeyboardEventData>| {
            editable.process_event(EditableEvent::KeyDown {
                key: &e.key,
                modifiers: e.modifiers,
                editor_line: None,
                holder: None,
            });
        };

        rect()
            .width(Size::fill())
            .height(Size::fill())
            .background((255, 255, 255))
            .on_mouse_move(on_mouse_move)
            .on_mouse_down(on_mouse_down)
            .on_mouse_up(on_mouse_up)
            .child(
                paragraph()
                    .holder(holder.read().clone())
                    .width(Size::fill())
                    .height(Size::percent(50.0))
                    .cursor_index(cursor_pos)
                    .cursor_color((0, 0, 0))
                    .on_global_key_down(on_global_key_down)
                    .highlights(
                        editor
                            .get_visible_selection(EditorLine::SingleParagraph)
                            .map(|h| vec![h]),
                    )
                    .span(Span::new(editor.to_string())),
            )
            .child(
                label()
                    .color((0, 0, 0))
                    .height(Size::percent(50.0))
                    .text(format!("{}:{}", editor.cursor_row(), editor.cursor_col())),
            )
    });
    test.set_fonts(HashMap::from_iter([(
        "NotoSans",
        include_bytes!("./NotoSans-Regular.ttf").as_slice(),
    )]));
    test.set_default_fonts(&["NotoSans".into()]);

    let cursor = test
        .query(&find::element_type::<LabelElement>())
        .first()
        .and_then(|node| node.text());
    let content = test
        .query(&find::element_type::<ParagraphElement>())
        .first()
        .and_then(|node| node.downcast::<ParagraphElement>())
        .map(|paragraph| paragraph.to_string());
    assert_eq!(cursor.as_deref(), Some("0:0"));
    assert_eq!(
        content.as_deref(),
        Some("Hello Rustaceans\nHello Rustaceans")
    );

    test.press_at((35.0, 3.0));
    test.move_cursor_to((35.0, 3.0));

    let cursor = test
        .query(&find::element_type::<LabelElement>())
        .first()
        .and_then(|node| node.text());
    assert_eq!(cursor.as_deref(), Some("0:5"));

    test.press_key(Key::Named(NamedKey::Shift));
    test.move_cursor_to((80.0, 3.0));
    test.release_at((80.0, 3.0));

    test.write_text("🦀");

    let cursor = test
        .query(&find::element_type::<LabelElement>())
        .first()
        .and_then(|node| node.text());
    let content = test
        .query(&find::element_type::<ParagraphElement>())
        .first()
        .and_then(|node| node.downcast::<ParagraphElement>())
        .map(|paragraph| paragraph.to_string());
    assert_eq!(content.as_deref(), Some("Hello🦀aceans\nHello Rustaceans"));
    assert_eq!(cursor.as_deref(), Some("0:7"));
}

#[test]
fn navigate_empty_lines() {
    let mut test = launch_test(|| {
        let mut editable = use_editable(|| "".to_string(), EditableConfig::new);
        let holder = use_state(ParagraphHolder::default);
        let editor = editable.editor().read();
        let cursor_pos = editor.cursor_pos();

        let on_global_key_down = move |e: Event<KeyboardEventData>| {
            editable.process_event(EditableEvent::KeyDown {
                key: &e.key,
                modifiers: e.modifiers,
                editor_line: None,
                holder: None,
            });
        };

        rect()
            .width(Size::fill())
            .height(Size::fill())
            .background((255, 255, 255))
            .child(
                paragraph()
                    .holder(holder.read().clone())
                    .width(Size::fill())
                    .height(Size::percent(50.0))
                    .cursor_index(cursor_pos)
                    .cursor_color((0, 0, 0))
                    .on_global_key_down(on_global_key_down)
                    .span(Span::new(editor.to_string())),
            )
            .child(label().color((0, 0, 0)).text(format!(
                "{}:{}",
                editor.cursor_row(),
                editor.cursor_col()
            )))
    });
    test.set_fonts(HashMap::from_iter([(
        "NotoSans",
        include_bytes!("./NotoSans-Regular.ttf").as_slice(),
    )]));
    test.set_default_fonts(&["NotoSans".into()]);

    test.write_text("\n");

    let content = test
        .query(&find::element_type::<ParagraphElement>())
        .first()
        .and_then(|node| node.downcast::<ParagraphElement>())
        .map(|paragraph| paragraph.to_string());
    assert_eq!(content.as_deref(), Some("\n"));

    test.press_key(Key::Named(NamedKey::ArrowUp));
    test.press_key(Key::Named(NamedKey::ArrowDown));

    let cursor = test
        .query(&find::element_type::<LabelElement>())
        .first()
        .and_then(|node| node.text());
    assert!(cursor.is_some());
}

#[test]
fn cursor_word_navigation() {
    fn app() -> impl IntoElement {
        let mut editable = use_editable(
            || "Hello Rustaceans\nFoo bar".to_string(),
            EditableConfig::new,
        );
        let holder = use_state(ParagraphHolder::default);
        let editor = editable.editor().read();
        let cursor_pos = editor.cursor_pos();

        let on_global_key_down = move |e: Event<KeyboardEventData>| {
            editable.process_event(EditableEvent::KeyDown {
                key: &e.key,
                modifiers: e.modifiers,
                editor_line: None,
                holder: None,
            });
        };

        rect()
            .font_family("NotoSans")
            .width(Size::fill())
            .height(Size::fill())
            .background((255, 255, 255))
            .child(
                paragraph()
                    .holder(holder.read().clone())
                    .height(Size::percent(50.0))
                    .width(Size::fill())
                    .cursor_index(cursor_pos)
                    .cursor_color((0, 0, 0))
                    .on_global_key_down(on_global_key_down)
                    .span(Span::new(editor.to_string())),
            )
            .child(
                label()
                    .color((0, 0, 0))
                    .height(Size::percent(50.0))
                    .text(format!("{}:{}", editor.cursor_row(), editor.cursor_col())),
            )
    }

    let mut test = launch_test(app);
    test.set_fonts(HashMap::from_iter([(
        "NotoSans",
        include_bytes!("./NotoSans-Regular.ttf").as_slice(),
    )]));
    test.set_default_fonts(&["NotoSans".into()]);

    let word_modifier = Modifiers::ctrl_or_alt();

    test.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Named(NamedKey::ArrowRight),
        code: Code::Unidentified,
        modifiers: word_modifier,
    });
    test.sync_and_update();
    let cursor = test
        .query(&find::element_type::<LabelElement>())
        .first()
        .and_then(|node| node.text());
    assert_eq!(cursor.as_deref(), Some("0:5"));

    test.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Named(NamedKey::ArrowRight),
        code: Code::Unidentified,
        modifiers: word_modifier,
    });
    test.sync_and_update();
    let cursor = test
        .query(&find::element_type::<LabelElement>())
        .first()
        .and_then(|node| node.text());
    assert_eq!(cursor.as_deref(), Some("0:16"));

    test.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Named(NamedKey::ArrowRight),
        code: Code::Unidentified,
        modifiers: word_modifier,
    });
    test.sync_and_update();
    let cursor = test
        .query(&find::element_type::<LabelElement>())
        .first()
        .and_then(|node| node.text());
    assert_eq!(cursor.as_deref(), Some("1:3"));

    test.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Named(NamedKey::ArrowRight),
        code: Code::Unidentified,
        modifiers: word_modifier,
    });
    test.sync_and_update();
    let cursor = test
        .query(&find::element_type::<LabelElement>())
        .first()
        .and_then(|node| node.text());
    assert_eq!(cursor.as_deref(), Some("1:7"));

    test.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Named(NamedKey::ArrowRight),
        code: Code::Unidentified,
        modifiers: word_modifier,
    });
    test.sync_and_update();
    let cursor = test
        .query(&find::element_type::<LabelElement>())
        .first()
        .and_then(|node| node.text());
    assert_eq!(cursor.as_deref(), Some("1:7"));

    test.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Named(NamedKey::ArrowLeft),
        code: Code::Unidentified,
        modifiers: word_modifier,
    });
    test.sync_and_update();
    let cursor = test
        .query(&find::element_type::<LabelElement>())
        .first()
        .and_then(|node| node.text());
    assert_eq!(cursor.as_deref(), Some("1:4"));

    test.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Named(NamedKey::ArrowLeft),
        code: Code::Unidentified,
        modifiers: word_modifier,
    });
    test.sync_and_update();
    let cursor = test
        .query(&find::element_type::<LabelElement>())
        .first()
        .and_then(|node| node.text());
    assert_eq!(cursor.as_deref(), Some("1:0"));

    test.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Named(NamedKey::ArrowLeft),
        code: Code::Unidentified,
        modifiers: word_modifier,
    });
    test.sync_and_update();
    let cursor = test
        .query(&find::element_type::<LabelElement>())
        .first()
        .and_then(|node| node.text());
    assert_eq!(cursor.as_deref(), Some("0:6"));

    test.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Named(NamedKey::ArrowLeft),
        code: Code::Unidentified,
        modifiers: word_modifier,
    });
    test.sync_and_update();
    let cursor = test
        .query(&find::element_type::<LabelElement>())
        .first()
        .and_then(|node| node.text());
    assert_eq!(cursor.as_deref(), Some("0:0"));

    test.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Named(NamedKey::ArrowLeft),
        code: Code::Unidentified,
        modifiers: word_modifier,
    });
    test.sync_and_update();
    let cursor = test
        .query(&find::element_type::<LabelElement>())
        .first()
        .and_then(|node| node.text());
    assert_eq!(cursor.as_deref(), Some("0:0"));
}

#[test]
fn cursor_word_navigation_with_selection() {
    fn app() -> impl IntoElement {
        let mut editable = use_editable(|| "Hello Rustaceans".to_string(), EditableConfig::new);
        let holder = use_state(ParagraphHolder::default);
        let editor = editable.editor().read();
        let cursor_pos = editor.cursor_pos();

        let on_global_key_down = move |e: Event<KeyboardEventData>| {
            editable.process_event(EditableEvent::KeyDown {
                key: &e.key,
                modifiers: e.modifiers,
                editor_line: None,
                holder: None,
            });
        };

        rect()
            .font_family("NotoSans")
            .width(Size::fill())
            .height(Size::fill())
            .background((255, 255, 255))
            .child(
                paragraph()
                    .holder(holder.read().clone())
                    .highlights(
                        editor
                            .get_visible_selection(EditorLine::SingleParagraph)
                            .map(|h| vec![h]),
                    )
                    .height(Size::percent(50.0))
                    .width(Size::fill())
                    .cursor_index(cursor_pos)
                    .cursor_color((0, 0, 0))
                    .on_global_key_down(on_global_key_down)
                    .span(Span::new(editor.to_string())),
            )
    }

    let mut test = launch_test(app);
    test.set_fonts(HashMap::from_iter([(
        "NotoSans",
        include_bytes!("./NotoSans-Regular.ttf").as_slice(),
    )]));
    test.set_default_fonts(&["NotoSans".into()]);

    let shift_word_modifier = Modifiers::ctrl_or_alt() | Modifiers::SHIFT;

    test.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Named(NamedKey::ArrowRight),
        code: Code::Unidentified,
        modifiers: shift_word_modifier,
    });
    test.sync_and_update();
    let highlights = test
        .query(&find::element_type::<ParagraphElement>())
        .first()
        .and_then(|node| node.downcast::<ParagraphElement>())
        .map(|element| element.highlights.clone());
    assert_eq!(highlights, Some(vec![(0, 5)]));

    test.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Named(NamedKey::ArrowRight),
        code: Code::Unidentified,
        modifiers: shift_word_modifier,
    });
    test.sync_and_update();
    let highlights = test
        .query(&find::element_type::<ParagraphElement>())
        .first()
        .and_then(|node| node.downcast::<ParagraphElement>())
        .map(|element| element.highlights.clone());
    assert_eq!(highlights, Some(vec![(0, 16)]));

    test.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Named(NamedKey::ArrowLeft),
        code: Code::Unidentified,
        modifiers: shift_word_modifier,
    });
    test.sync_and_update();
    let highlights = test
        .query(&find::element_type::<ParagraphElement>())
        .first()
        .and_then(|node| node.downcast::<ParagraphElement>())
        .map(|element| element.highlights.clone());
    assert_eq!(highlights, Some(vec![(0, 6)]));
}

#[test]
fn word_deletion() {
    fn app() -> impl IntoElement {
        let mut editable = use_editable(|| "Hello\nFoo bar\nbaz".to_string(), EditableConfig::new);
        let holder = use_state(ParagraphHolder::default);
        let editor = editable.editor().read();
        let cursor_pos = editor.cursor_pos();

        let on_global_key_down = move |e: Event<KeyboardEventData>| {
            editable.process_event(EditableEvent::KeyDown {
                key: &e.key,
                modifiers: e.modifiers,
                editor_line: None,
                holder: None,
            });
        };

        rect()
            .font_family("NotoSans")
            .width(Size::fill())
            .height(Size::fill())
            .background((255, 255, 255))
            .child(
                paragraph()
                    .holder(holder.read().clone())
                    .height(Size::percent(50.0))
                    .width(Size::fill())
                    .cursor_index(cursor_pos)
                    .cursor_color((0, 0, 0))
                    .on_global_key_down(on_global_key_down)
                    .span(Span::new(editor.to_string())),
            )
            .child(
                label()
                    .color((0, 0, 0))
                    .height(Size::percent(50.0))
                    .text(format!("{}:{}", editor.cursor_row(), editor.cursor_col())),
            )
    }

    let mut test = launch_test(app);
    test.set_fonts(HashMap::from_iter([(
        "NotoSans",
        include_bytes!("./NotoSans-Regular.ttf").as_slice(),
    )]));
    test.set_default_fonts(&["NotoSans".into()]);

    let word_modifier = Modifiers::ctrl_or_alt();

    test.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Named(NamedKey::ArrowRight),
        code: Code::Unidentified,
        modifiers: word_modifier,
    });
    test.sync_and_update();
    let cursor = test
        .query(&find::element_type::<LabelElement>())
        .first()
        .and_then(|node| node.text());
    assert_eq!(cursor.as_deref(), Some("0:5"));

    test.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Named(NamedKey::Delete),
        code: Code::Unidentified,
        modifiers: word_modifier,
    });
    test.sync_and_update();
    let content = test
        .query(&find::element_type::<ParagraphElement>())
        .first()
        .and_then(|node| node.downcast::<ParagraphElement>())
        .map(|paragraph| paragraph.to_string());
    let cursor = test
        .query(&find::element_type::<LabelElement>())
        .first()
        .and_then(|node| node.text());
    assert_eq!(content.as_deref(), Some("Hello bar\nbaz"));
    assert_eq!(cursor.as_deref(), Some("0:5"));

    test.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Named(NamedKey::Delete),
        code: Code::Unidentified,
        modifiers: word_modifier,
    });
    test.sync_and_update();
    let content = test
        .query(&find::element_type::<ParagraphElement>())
        .first()
        .and_then(|node| node.downcast::<ParagraphElement>())
        .map(|paragraph| paragraph.to_string());
    let cursor = test
        .query(&find::element_type::<LabelElement>())
        .first()
        .and_then(|node| node.text());
    assert_eq!(content.as_deref(), Some("Hello\nbaz"));
    assert_eq!(cursor.as_deref(), Some("0:5"));

    test.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Named(NamedKey::ArrowRight),
        code: Code::Unidentified,
        modifiers: word_modifier,
    });
    test.sync_and_update();
    let cursor = test
        .query(&find::element_type::<LabelElement>())
        .first()
        .and_then(|node| node.text());
    assert_eq!(cursor.as_deref(), Some("1:3"));

    test.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Named(NamedKey::Backspace),
        code: Code::Unidentified,
        modifiers: word_modifier,
    });
    test.sync_and_update();
    let content = test
        .query(&find::element_type::<ParagraphElement>())
        .first()
        .and_then(|node| node.downcast::<ParagraphElement>())
        .map(|paragraph| paragraph.to_string());
    let cursor = test
        .query(&find::element_type::<LabelElement>())
        .first()
        .and_then(|node| node.text());
    assert_eq!(content.as_deref(), Some("Hello\n"));
    assert_eq!(cursor.as_deref(), Some("1:0"));

    test.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Named(NamedKey::Backspace),
        code: Code::Unidentified,
        modifiers: word_modifier,
    });
    test.sync_and_update();
    let content = test
        .query(&find::element_type::<ParagraphElement>())
        .first()
        .and_then(|node| node.downcast::<ParagraphElement>())
        .map(|paragraph| paragraph.to_string());
    let cursor = test
        .query(&find::element_type::<LabelElement>())
        .first()
        .and_then(|node| node.text());
    assert_eq!(content.as_deref(), Some(""));
    assert_eq!(cursor.as_deref(), Some("0:0"));
}

#[test]
fn arrow_down_clamps_to_last_line_end() {
    let mut editor = RopeEditor::new(
        "Hello! Rustaceans\nHello".to_string(),
        TextSelection::new_cursor(17),
        4,
        EditorHistory::new(Duration::from_millis(10)),
    );

    editor.cursor_down(None, None);

    assert_eq!(editor.cursor_row(), 1);
    assert_eq!(editor.cursor_col(), 5);

    editor.cursor_up(None, None);

    assert_eq!(editor.cursor_row(), 0);
    assert_eq!(editor.cursor_col(), 5);

    let mut editor = RopeEditor::new(
        "Hello! Rustaceans\u{2028}Hi\nHello".to_string(),
        TextSelection::new_cursor(17),
        4,
        EditorHistory::new(Duration::from_millis(10)),
    );

    editor.cursor_down(None, None);

    assert_eq!(editor.cursor_row(), 1);
    assert_eq!(editor.cursor_col(), 2);
}

#[test]
fn clipboard_shortcuts() {
    fn app() -> impl IntoElement {
        let mut editable = use_editable(|| "Hello 🦀".to_string(), EditableConfig::new);
        let text = editable.editor().read().text().into_owned();
        rect()
            .on_global_key_down(move |event: Event<KeyboardEventData>| {
                editable.process_event(EditableEvent::KeyDown {
                    key: &event.key,
                    modifiers: event.modifiers,
                    editor_line: None,
                    holder: None,
                });
            })
            .child(label().text(text))
    }

    let mut test = launch_test(app);
    let shortcut = |test: &mut TestingRunner, character: &str| {
        test.send_event(PlatformEvent::Keyboard {
            name: KeyboardEventName::KeyDown,
            key: Key::Character(character.to_string()),
            code: Code::Unidentified,
            modifiers: Modifiers::ctrl_or_meta(),
        });
        test.sync_and_update();
        test.handle_events_immediately();
        test.sync_and_update();
    };
    let content = |test: &TestingRunner| {
        test.query(&find::element_type::<LabelElement>())
            .first()
            .and_then(|node| node.text())
    };

    shortcut(&mut test, "a");
    shortcut(&mut test, "C");
    assert_eq!(content(&test).as_deref(), Some("Hello 🦀"));
    shortcut(&mut test, "X");
    assert_eq!(content(&test).as_deref(), Some(""));
    shortcut(&mut test, "V");
    assert_eq!(content(&test).as_deref(), Some("Hello 🦀"));
    test.write_text("!");
    assert_eq!(content(&test).as_deref(), Some("Hello 🦀!"));
}

#[test]
fn paste_replaces_selection() {
    let mut editor = RopeEditor::new(
        "Hello world".to_string(),
        TextSelection::new_cursor(0),
        4,
        EditorHistory::new(Duration::from_millis(10)),
    );
    editor.set_selection((6, 11));
    assert!(editor.paste("🦀").contains(TextEvent::TEXT_CHANGED));
    assert_eq!(editor.text(), "Hello 🦀");
    assert_eq!(editor.cursor_pos(), 8);
    assert_eq!(editor.get_selection_range(), None);
    assert!(editor.paste("").is_empty());
    editor.set_selection((0, 6));
    assert!(editor.paste("").contains(TextEvent::TEXT_CHANGED));
    assert_eq!(editor.text(), "🦀");
}

#[test]
fn home_end_navigation() {
    let mut editor = RopeEditor::new(
        "Hello Rustaceans\nHello".to_string(),
        TextSelection::new_cursor(3),
        4,
        EditorHistory::new(Duration::from_millis(10)),
    );

    let press = |editor: &mut RopeEditor, key: NamedKey, modifiers: Modifiers| {
        editor.process_key(&Key::Named(key), &modifiers, None, None, false, true, true);
    };

    press(&mut editor, NamedKey::End, Modifiers::empty());
    assert_eq!(editor.cursor_pos(), 16);

    press(&mut editor, NamedKey::Home, Modifiers::empty());
    assert_eq!(editor.cursor_pos(), 0);

    press(&mut editor, NamedKey::End, Modifiers::ctrl_or_meta());
    assert_eq!(editor.cursor_pos(), 22);

    press(&mut editor, NamedKey::Home, Modifiers::ctrl_or_meta());
    assert_eq!(editor.cursor_pos(), 0);

    press(&mut editor, NamedKey::End, Modifiers::SHIFT);
    assert_eq!(editor.get_selection(), Some((0, 16)));
}
