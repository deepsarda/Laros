//! What stands behind an `is` in a condition, for the advice that writes the condition in Laros. An
//! `is` tests for one type there, so where another language tests for more of them, `a is Circle |
//! Square` or `a is Circle or Square`, each gets a test of its own: `a is Circle || a is Square`
//! (Language specification → Expressions → is, rule 1).

use super::pieces::{Kind, Piece, Tokens};

/// The tests for what stands behind an `is`, when that's more than one type or value.
pub(super) struct Several {
    /// Each test, as it stands behind the value: `is Circle`, or `== null`.
    pub(super) tests: Vec<String>,
    /// How many tokens they're written in, with a `not` before them.
    pub(super) len: usize,
}

impl Several {
    /// Those at the start of `tokens`, straight after the `is`.
    pub(super) fn after_is(tokens: Tokens<'_, '_>) -> Option<Self> {
        let is_negated = tokens.after(&["not"]).is_some();
        let mut len = usize::from(is_negated);
        let first = tokens.0.get(len)?;
        let (test, its_len) = if let Some(literal) = literal_in_laros(first, is_negated) {
            (format!("== {literal}"), 1)
        } else {
            test_for_type(Tokens(&tokens.0[len..]))?
        };
        len += its_len;
        let mut tests = vec![test];
        while let Some((test, its_len)) = further_test(Tokens(&tokens.0[len..])) {
            tests.push(test);
            len += its_len;
        }
        (tests.len() > 1).then_some(Self { tests, len })
    }

    /// Whether an `is` with more than one type behind it stands anywhere in `tokens`.
    pub(super) fn are_in(tokens: Tokens<'_, '_>) -> bool {
        let mut pieces = tokens.0.iter().enumerate();
        pieces.any(|(at, piece)| {
            matches!(piece.text(), "is" | "instanceof")
                && Self::after_is(tokens.around(at).1).is_some()
        })
    }
}

/// The literal that `piece` is, as Laros writes it. Other languages have names for some, but alone
/// `None` may be a case of a union, so a name is a literal only `after_not`.
pub(super) fn literal_in_laros<'p>(piece: &'p Piece<'_>, after_not: bool) -> Option<&'p str> {
    let is_number = |text: &str| text.starts_with(|c: char| c.is_ascii_digit());
    match (piece.kind, piece.text()) {
        (Kind::Text, text) | (Kind::Word, text @ ("null" | "true" | "false")) => Some(text),
        (Kind::Word, text) if is_number(text) => Some(text),
        (Kind::Word, _) if !after_not => None,
        (Kind::Word, "None" | "undefined" | "nil") => Some("null"),
        (Kind::Word, "True") => Some("true"),
        (Kind::Word, "False") => Some("false"),
        _ => None,
    }
}

/// The test for the type or the value behind the `|` or the `or` that `tokens` start with, and how many
/// of them that takes. `None` where the `or` stands between two conditions.
fn further_test(tokens: Tokens<'_, '_>) -> Option<(String, usize)> {
    let further = tokens.after(&["|"]).or_else(|| tokens.after(&["or"]))?;
    let first = further.0.first()?;
    let (test, len) = match first.text() {
        "undefined" | "nil" => ("== null".to_owned(), 1),
        "true" | "false" => return None,
        _ => literal_in_laros(first, false).map_or_else(
            || test_for_type(further),
            |literal| Some((format!("== {literal}"), 1)),
        )?,
    };
    // In `a is Admin or Plan.Free == plan` it's the operand of another operator.
    let is_whole = further.0.get(len).is_none_or(|next| {
        matches!(
            next.text(),
            "and" | "or" | "&&" | "||" | "??" | "|" | "," | ";" | ":" | ")" | "]" | "}"
        )
    });
    is_whole.then_some((test, len + 1))
}

/// The test for the type at the start of `tokens`, and how many of them it takes. The fields of a case,
/// as in `Square(1)`, are part of it: no test has those, so an advice with them isn't shown.
fn test_for_type(tokens: Tokens<'_, '_>) -> Option<(String, usize)> {
    let mut len = len_of_type(tokens)?;
    let rest = Tokens(&tokens.0[len..]);
    let has_fields = rest.0.first().is_some_and(|next| next.text() == "(");
    if has_fields && let Some((_, after)) = rest.split_brackets() {
        len = tokens.0.len() - after.0.len();
    }
    let written = Tokens(&tokens.0[..len]).written();
    Some((format!("is {written}"), len))
}

/// How many of `tokens` the type at their start takes: `db.Todo`, `List<Todo>` or `Todo?`. `None` for
/// the name of a value, which starts lowercase.
pub(super) fn len_of_type(tokens: Tokens<'_, '_>) -> Option<usize> {
    let pieces = tokens.0;
    let mut len = 1;
    while pieces.get(len).is_some_and(|dot| dot.text() == ".") {
        len += 2;
    }
    let name = pieces.get(len - 1)?;
    let is_type = name.kind == Kind::Word
        && (matches!(name.text(), "string" | "number" | "boolean")
            || name.text().starts_with(char::is_uppercase));
    if !is_type {
        return None;
    }
    let is_next = |len: usize, sign: &str| {
        let next: Option<&Piece<'_>> = pieces.get(len);
        next.is_some_and(|next| next.text() == sign && next.blanks().is_empty())
    };
    if is_next(len, "<") {
        let mut open = 0_usize;
        let close = pieces[len..].iter().position(|piece| {
            match piece.text() {
                "<" => open += 1,
                ">" => open -= 1,
                _ => {}
            }
            open == 0
        });
        len += close? + 1;
    }
    Some(len + usize::from(is_next(len, "?")))
}
