//! A declared name with the first letter of its kind, for the error at one with the other, and for
//! whoever looks such a name up (Language specification → Lexical structure → Names, rule 7).

use laros_diagnostics::{Arg, NoteId};

use crate::SyntaxKind;

/// The name that a declaration called `name` is to have when it starts with the wrong letter: the
/// one its error writes. Its kind's names start with an uppercase letter, or, when they don't
/// (`uppercase`), with a lowercase one or a `_`.
///
/// `None` for a name that starts as it should, and for one whose error gives no other: `_1` has no
/// letter to change, `Match` would be a keyword, and `Größe` isn't a name in either case.
#[must_use]
pub fn right_name(name: &str, uppercase: bool) -> Option<String> {
    let starts_uppercase = name.starts_with(|c: char| c.is_ascii_uppercase());
    if starts_uppercase == uppercase || !name.is_ascii() {
        None
    } else if uppercase {
        starting_uppercase(name)
    } else {
        Some(in_lower_camel_case(name)).filter(|right| !is_keyword(right))
    }
}

/// What a value or a function called `name` is called in Laros, for a message that writes its
/// declaration: with a capital, the [`right_name`].
pub(crate) fn name_of_value(name: &str) -> String {
    right_name(name, false).unwrap_or_else(|| name.to_owned())
}

fn is_keyword(name: &str) -> bool {
    SyntaxKind::from_keyword(name).is_reserved_keyword()
}

/// The fix at `name`, which has to start with a lowercase letter and starts with an uppercase one.
/// `written` quotes it.
pub(crate) fn lowercase_fix(written: Arg, name: &str) -> Arg {
    let right = in_lower_camel_case(name);
    let (note, args) = if is_keyword(&right) {
        (NoteId::LowercaseIsAKeyword, vec![Arg::Text(right.into())])
    } else {
        (NoteId::RenameTo, vec![written, Arg::Text(right.into())])
    };
    Arg::Note(note, args.into())
}

/// The fix at `written`, a variable of `env` with the name that the server has for it, like
/// `STRIPE_KEY`: to write `declaration`, which calls it `stripeKey`, and which environment variable that
/// reads. `None` for a name that starts as it should, and for one whose error gives no other.
pub(crate) fn fix_in_env(written: &str, declaration: String) -> Option<Arg> {
    let reads = variable_read_by(&right_name(written, false)?);
    let args = [declaration, reads].map(|text| Arg::Text(text.into()));
    Some(Arg::Note(NoteId::WriteForVariable, args.into()))
}

/// The environment variable that the variable `name` of `env` reads: `DATABASE_URL` for `databaseUrl`,
/// and `MY_HTTP_SERVER` for `myHTTPServer` (API reference → 17.2 Environment variables).
fn variable_read_by(name: &str) -> String {
    in_words(name, '_').to_ascii_uppercase()
}

/// What the file of a declaration called `name` is called, without its ending: `todo-item` for
/// `TodoItem`.
#[must_use]
pub fn file_name_for(name: &str) -> String {
    in_words(name, '-').to_ascii_lowercase()
}

/// `name` with a `between` in front of each of its words after the first.
fn in_words(name: &str, between: char) -> String {
    let mut out = String::new();
    let mut letters = name.chars().peekable();
    let mut before: Option<char> = None;
    while let Some(letter) = letters.next() {
        let is_before_lowercase = letters.peek().is_some_and(char::is_ascii_lowercase);
        let starts_a_word = before.is_some_and(|before| {
            before.is_ascii_lowercase()
                || before.is_ascii_digit()
                || before.is_ascii_uppercase() && is_before_lowercase
        });
        if letter.is_ascii_uppercase() && starts_a_word {
            out.push(between);
        }
        out.push(letter);
        before = Some(letter);
    }
    out
}

/// The fix at `name`, which has to start with an uppercase letter and doesn't. `written` quotes it.
pub(crate) fn uppercase_fix(written: Arg, name: &str) -> Arg {
    match starting_uppercase(name) {
        Some(right) => Arg::Note(NoteId::RenameTo, [written, Arg::Text(right.into())].into()),
        None => Arg::Note(NoteId::StartWithUppercase, [].into()),
    }
}

/// `name` with an uppercase first letter, and no `_` before it: `Todo_item` for `todo_item`, and
/// `Todo` for `_todo`. `None` when it then starts with no letter, as `_1` does.
fn starting_uppercase(name: &str) -> Option<String> {
    let word = name.trim_start_matches('_');
    let first = word.chars().next().filter(char::is_ascii_alphabetic)?;
    let rest = &word[first.len_utf8()..];
    Some(format!("{}{rest}", first.to_ascii_uppercase()))
}

/// `name`, which starts with an uppercase letter, as a constant is named: `MAX_SIZE` is
/// `maxSize`, `Title` is `title` and `URLBase` is `urlBase`.
pub(crate) fn in_lower_camel_case(name: &str) -> String {
    let shouted = !name.contains(|c: char| c.is_ascii_lowercase());
    if shouted {
        let mut words = name.split('_').filter(|word| !word.is_empty());
        let mut out = words.next().unwrap_or_default().to_ascii_lowercase();
        for word in words {
            let mut rest = word.chars();
            out.extend(rest.next());
            out.push_str(&rest.as_str().to_ascii_lowercase());
        }
        return out;
    }
    let capitals = name.bytes().take_while(u8::is_ascii_uppercase).count();
    // The last of several capitals starts the next word, when a lowercase letter follows it.
    let next_word = name
        .as_bytes()
        .get(capitals)
        .is_some_and(u8::is_ascii_lowercase);
    let first_word = if capitals > 1 && next_word {
        capitals - 1
    } else {
        capitals
    };
    let (first, rest) = name.split_at(first_word);
    format!("{}{rest}", first.to_ascii_lowercase())
}

/// `text`'s words as a type is named: `UserRole` for `user_role`. `None` when it starts with no
/// letter.
pub(crate) fn in_upper_camel_case(text: &str) -> Option<String> {
    let words = text.split(|c: char| !c.is_ascii_alphanumeric());
    let name: String = words
        .filter_map(|word| {
            let first = word.chars().next()?;
            Some(first.to_ascii_uppercase().to_string() + &word[first.len_utf8()..])
        })
        .collect();
    name.starts_with(|c: char| c.is_ascii_uppercase())
        .then_some(name)
}
