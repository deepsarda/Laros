//! The name server code reaches a database file by, `db.<name>`, from the file's own name
//! (Language specification → Modules → File kinds).

use laros_base::{FilePath, Name};

/// What a database file is called: its file name without `.lr`, like `todos` of `db/todos.lr`. A
/// file spelled `todos.LR` is checked as `todos.lr` until it's renamed (`F020`).
#[must_use]
pub(crate) fn database_name(path: &FilePath) -> Option<&str> {
    let name = path.file_name();
    let at = name.len().checked_sub(".lr".len()).filter(|&at| at > 0)?;
    let (stem, ending) = name.split_at_checked(at)?;
    ending.eq_ignore_ascii_case(".lr").then_some(stem)
}

/// The name `db.<name>` reaches the database file `path` by. That's its [`database_name`], or,
/// when that isn't one plain name (`F052`), the one the error says to rename it to: code already
/// written for the new name has no error of its own.
#[must_use]
pub(crate) fn reached_as(path: &FilePath) -> Option<Name> {
    let written = database_name(path)?;
    let plain = plain_name_for(written);
    Some(Name::new(plain.as_deref().unwrap_or(written)))
}

/// Whether `text` is one plain name: letters `a` to `z` and `A` to `Z`, digits and `_`, with no
/// digit first (Lexical structure → Names, rules 1 and 2). A keyword is one too, since after
/// `db.` it's a member's name like any other.
#[must_use]
pub(crate) fn is_plain_name(text: &str) -> bool {
    text != "_" && !text.starts_with(|c: char| c.is_ascii_digit()) && text.chars().all(in_a_name)
}

/// The plain name nearest to `written`, or `written` itself when it is one: its parts written
/// together, each after the first with a capital, so `order-items` is `orderItems`. `None` when
/// that would drop a letter no name has, like the `ö` of `größe`, or leave nothing.
#[must_use]
pub(crate) fn plain_name_for(written: &str) -> Option<String> {
    if is_plain_name(written) {
        return Some(written.to_owned());
    }
    if written
        .chars()
        .any(|c| !c.is_ascii() && c.is_alphanumeric())
    {
        return None;
    }
    let mut plain = String::with_capacity(written.len() + 1);
    for part in written
        .split(|c| !in_a_name(c))
        .filter(|part| !part.is_empty())
    {
        let (first, rest) = part.split_at(1);
        if plain.is_empty() {
            if first.starts_with(|c: char| c.is_ascii_digit()) {
                plain.push('_');
            }
            plain.push_str(&first.to_ascii_lowercase());
        } else {
            plain.push_str(&first.to_ascii_uppercase());
        }
        plain.push_str(rest);
    }
    is_plain_name(&plain).then_some(plain)
}

/// Whether `written`, as code can write it after `db.`, is the start of `name` up to a character
/// no name holds, like `order` of `order-items`, or all of it.
#[must_use]
pub(crate) fn starts_name(written: &str, name: &str) -> bool {
    name.strip_prefix(written)
        .is_some_and(|rest| !rest.starts_with(in_a_name))
}

const fn in_a_name(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}
