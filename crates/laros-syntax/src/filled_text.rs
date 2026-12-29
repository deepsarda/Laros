//! The texts that Laros fills in: those of the config's `runtimeText`, and the `message:` of a built-in check
//! (API reference → 11.1 Forms → What a built-in check says; 17.7 The runtime's own text). What stands in their
//! `@{ }` is no code: it's one of the values that Laros has for the text.

/// The texts that have values, by the key of `runtimeText` or by the check, and those values. It has every check
/// with a `message:`, those without a value too. A key that isn't here has none.
const FILLED_TEXTS: &[(&str, &[&str])] = &[
    ("tooShort", &["min"]),
    ("tooFew", &["min"]),
    ("tooLong", &["max"]),
    ("tooMany", &["max"]),
    ("fileTooLarge", &["size"]),
    ("@length", &["min", "max"]),
    ("@maxSize", &["size"]),
    ("@email", &[]),
    ("@uuid", &[]),
    ("@accept", &[]),
];

/// The values that the text `key` of `runtimeText` may insert.
#[must_use]
pub fn values_of_runtime_text(key: &str) -> &'static [&'static str] {
    let row = FILLED_TEXTS.iter().find(|(text, _)| *text == key);
    row.map_or(&[], |(_, values)| values)
}

/// The check `attribute`, as a message calls it, and the values that its `message:` may insert. `None` for an
/// attribute that is no built-in check.
#[must_use]
pub fn values_of_check(attribute: &str) -> Option<(&'static str, &'static [&'static str])> {
    let row = FILLED_TEXTS
        .iter()
        .find(|(text, _)| text.strip_prefix('@') == Some(attribute))?;
    Some(*row)
}
