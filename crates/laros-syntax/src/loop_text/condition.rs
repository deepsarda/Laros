//! A test, or a value, in the header of a loop of another language, as Laros writes it.

use super::numbers::{UNKNOWN, bound};
use super::operators::operators_in_laros;
use super::{MAX_LIST_CHARS, is_value_name};

/// `while (n < 3) { … }` for the `header` of Go's `for n < 3 { … }`, which tests a value. `None` for
/// one that shows no test, or that Laros may write some other way, and for one that has a loop's words.
pub(crate) fn while_instead(header: &str) -> Option<String> {
    let header = operators_in_laros(header.trim())?;
    let is_test = header == "true"
        || header.contains(['<', '>', '!'])
        || ["==", "&&", "||"].iter().any(|test| header.contains(test));
    if !is_test {
        return None;
    }
    test_in_laros(&header).map(|test| while_line(&test))
}

/// The loop that goes on while `test` is true.
pub(super) fn while_line(test: &str) -> String {
    format!("while ({test}) {{ … }}")
}

/// `written`, a test, as Laros writes it: `i < todos.length` for Go's `i < len(todos)`. `None` when
/// Laros may write it some other way.
pub(crate) fn test_in_laros(written: &str) -> Option<String> {
    /// The longer of two that start alike stands first.
    const COMPARES: [&str; 6] = ["<=", ">=", "==", "!=", "<", ">"];
    let test = operators_in_laros(written.trim())?;
    let is_laros = is_shown(&test, "!<>=&|") && !has_type_args(&test);
    if !is_laros {
        return None;
    }
    let sides = COMPARES
        .iter()
        .find_map(|compare| Some((test.split_once(compare)?, compare)));
    if let Some(((left, right), compare)) = sides {
        let (left, right) = (bound(left), bound(right));
        if left != UNKNOWN && right != UNKNOWN {
            let is_null = matches!(right.as_str(), "undefined" | "nil" | "nullptr" | "NULL");
            let right = if is_null { "null" } else { &right };
            return Some(format!("{left} {compare} {right}"));
        }
    }
    Some(test)
}

/// `written`, a value that a counter starts at or changes by, as Laros writes it. `None` when Laros
/// may write it some other way.
pub(super) fn value_in_laros(written: &str) -> Option<String> {
    let number = bound(written);
    if number != UNKNOWN {
        return Some(number);
    }
    let value = written.trim();
    is_shown(value, "").then(|| value.to_owned())
}

/// Whether a message shows `text`, a value of the person's own: it's short, of nothing but names,
/// numbers, texts, calls, and the characters in `operators`, and has no operator of another language.
fn is_shown(text: &str, operators: &str) -> bool {
    const FOREIGN: [&str; 14] = [
        "++", "--", "**", "//", "/*", "<-", "->", "=>", "<>", "<<", ">>", "+=", "-=", "..",
    ];
    let is_plain = |c: char| {
        c.is_ascii_alphanumeric() || " _.()[]\"+-*/%,".contains(c) || operators.contains(c)
    };
    text.starts_with(|c: char| c.is_ascii_alphanumeric() || "(!_-\"[".contains(c))
        && text.ends_with(|c: char| c.is_ascii_alphanumeric() || ")]\"_".contains(c))
        && text.chars().count() <= MAX_LIST_CHARS
        && text.chars().all(is_plain)
        && !FOREIGN.iter().any(|other| text.contains(other))
        && !holds_loose_words(text)
        && !has_single_eq(text)
}

/// Whether `text` has a `=` that's no part of a comparison.
fn has_single_eq(text: &str) -> bool {
    let compared = ["==", "!=", "<=", ">="];
    let mut rest = text.to_owned();
    for compare in compared {
        rest = rest.replace(compare, "");
    }
    rest.contains('=')
}

/// Whether `text` starts with a type and what it holds, `List<string>`, or what's written of that so
/// far, `(List<string`: a comparison has a space before its `<`. A constant may have none, as in
/// `MAX<3`, but no type holds a number.
fn has_type_args(text: &str) -> bool {
    let Some((before, args)) = text.split_once('<') else {
        return false;
    };
    let is_in_word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let word = before.rsplit(|c| !is_in_word(c)).next();
    let is_type = word.is_some_and(|word| word.starts_with(|c: char| c.is_ascii_uppercase()));
    (is_type && !args.starts_with(|c: char| c.is_ascii_digit()))
        || (is_value_name(before) && args.contains('>'))
}

/// Whether the value `text` has a word that joins a loop's item and its list, or two words side by
/// side, which only an `is` joins.
fn holds_loose_words(text: &str) -> bool {
    let is_word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let words: Vec<_> = text.split_whitespace().collect();
    words.iter().any(|word| matches!(*word, "as" | "in" | "of"))
        || words.windows(2).any(|pair| {
            !pair.contains(&"is") && pair[0].ends_with(is_word) && pair[1].starts_with(is_word)
        })
}
