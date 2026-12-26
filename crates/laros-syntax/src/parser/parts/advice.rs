//! How a message shows the code of some parts.

/// `text`, the code of some parts, as a message shows it: written over lines, its form alone.
pub(in crate::parser) fn on_one_line(text: &str) -> String {
    let bracket = text.find(['{', '[', '(']).filter(|_| text.contains('\n'));
    let Some(open) = bracket else {
        return text.to_owned();
    };
    let form = match text.as_bytes()[open] {
        b'{' => "{ … }",
        b'[' => "[ … ]",
        _ => "( … )",
    };
    format!("{}{form}", &text[..open])
}
