#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

use std::path::PathBuf;

use freya::{
    code_editor::*,
    prelude::*,
};
use ropey::Rope;

fn main() {
    launch(LaunchConfig::default().with_window(WindowConfig::new(app)));
}

fn app() -> impl IntoElement {
    use_init_theme(|| dark_theme().with_dark_code_editor());
    let a11y_id = use_a11y();
    let font_family = Platform::monospace_fonts()[0].clone();
    let editor = use_state(|| {
        let path = PathBuf::from("./crates/freya-code-editor/src/editor_ui.rs");
        let rope = Rope::from_str(&std::fs::read_to_string(&path).unwrap());
        let language = EditorLanguage::new(
            tree_sitter_rust::LANGUAGE,
            tree_sitter_rust::HIGHLIGHTS_QUERY,
        );
        let mut editor = CodeEditorData::new(rope, language);
        editor.set_theme(EditorSyntaxTheme {
            comment: (230, 230, 230).into(),
            ..EditorSyntaxTheme::dark()
        });
        editor.parse();
        editor.measure(14., &font_family);
        editor
    });

    CodeEditor::new(editor, a11y_id)
        .font_family(font_family)
        .background((20, 20, 20))
}
