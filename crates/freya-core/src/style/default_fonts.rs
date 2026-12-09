use std::borrow::Cow;

pub fn default_fonts() -> Vec<Cow<'static, str>> {
    system_ui_fonts()
        .iter()
        .copied()
        .chain(["Noto Sans", "Arial"])
        .map(Cow::Borrowed)
        .collect()
}

pub(crate) fn system_ui_fonts() -> &'static [&'static str] {
    if cfg!(target_os = "windows") {
        &["Segoe UI", "Segoe UI Emoji"]
    } else if cfg!(target_os = "macos") {
        &[".AppleSystemUIFont"]
    } else if cfg!(target_os = "linux") {
        &["Ubuntu", "Adwaita Sans"]
    } else if cfg!(target_os = "android") {
        &["Roboto"]
    } else {
        &[]
    }
}

/// Returns the platform's monospace families in preference order.
pub fn default_monospace_fonts() -> Vec<Cow<'static, str>> {
    let platform_fonts: &[&str] = if cfg!(target_os = "windows") {
        &["Cascadia Mono", "Consolas"]
    } else if cfg!(target_os = "macos") {
        &["Menlo"]
    } else if cfg!(target_os = "linux") {
        &["Ubuntu Mono", "Adwaita Mono", "DejaVu Sans Mono"]
    } else if cfg!(target_os = "android") {
        &["monospace"]
    } else {
        &[]
    };

    platform_fonts
        .iter()
        .copied()
        .chain(["Noto Sans Mono", "Courier New"])
        .map(Cow::Borrowed)
        .collect()
}
