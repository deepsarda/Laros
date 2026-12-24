//! Python's `in` and `not in` in the condition of an `if` or a `while`, as the calls that Laros has
//! for them (Language specification → Statements → Statements of other languages). In a loop's header
//! an `in` parts the item from the list, so [`operators_in_laros`] has no operator for one.

use laros_diagnostics::{Arg, NoteId};

use super::numbers::UNKNOWN;
use super::operators::{LONGEST, operators_in_laros, write_tokens};
use super::pieces::{Kind, Piece, Tokens};

/// What the parentheses of a header hold, as Laros writes it.
#[derive(Debug, Clone, Default)]
pub(crate) struct InLaros {
    pub(crate) code: String,
    /// The calls that stand for an `in` in it, for where what they search is a text: `s.includes(a)`
    /// for the `s.has(a)` in `code`. A literal shows what it is, so it has only the one in `code`.
    for_texts: Vec<String>,
}

impl From<String> for InLaros {
    fn from(code: String) -> Self {
        Self {
            code,
            for_texts: Vec::new(),
        }
    }
}

impl InLaros {
    /// What stands for a part that Laros may write some other way.
    pub(crate) fn unknown() -> Self {
        Self::from(UNKNOWN.to_owned())
    }

    /// The advice to write the header of `keyword` with this in its parentheses.
    pub(crate) fn write_instead(&self, keyword: &str) -> Arg {
        let line = format!("{keyword} ({}) {{ … }}", self.code);
        self.with_texts(&line, NoteId::WriteInstead, NoteId::WriteInsteadOrInAText)
    }

    /// The advice to write the header of `keyword` so, where it lacks its parentheses.
    pub(crate) fn write_in_parens(&self, keyword: &str) -> Arg {
        let line = format!("{keyword} ({}) {{", self.code);
        self.with_texts(&line, NoteId::WriteIt, NoteId::WriteItOrInAText)
    }

    /// `line`, which holds this, in the note `alone`, or in `or_in_a_text` with the calls for a text.
    fn with_texts(&self, line: &str, alone: NoteId, or_in_a_text: NoteId) -> Arg {
        let line = Arg::Text(line.into());
        if self.for_texts.is_empty() {
            return Arg::Note(alone, [line].into());
        }
        let calls = self.for_texts.iter();
        let calls = calls.map(|call| Arg::Text(call.as_str().into())).collect();
        Arg::Note(
            or_in_a_text,
            [line, Arg::Note(NoteId::BareNames, calls)].into(),
        )
    }
}

/// Whether the header of `keyword`, with its `@` or without, holds a condition.
pub(crate) fn holds_condition(keyword: &str) -> bool {
    matches!(keyword.trim_start_matches('@'), "if" | "while")
}

/// What's `written` in the header of `keyword`, as Laros writes it: with
/// [its operators](operators_in_laros), and in a condition with a call for each `in`. `None` where
/// Laros may write it some other way.
pub(crate) fn header_in_laros(keyword: &str, written: Tokens<'_, '_>) -> Option<InLaros> {
    let searches = if holds_condition(keyword) {
        with_calls(written, |laros| write_condition(written, laros))
    } else {
        None
    };
    searches.or_else(|| Some(operators_in_laros(written)?.into()))
}

/// The condition that's true where `written` isn't, as Laros writes it. `None` where Laros may write a
/// part of it some other way.
pub(crate) fn opposite_in_laros(written: Tokens<'_, '_>) -> Option<InLaros> {
    let search = with_calls(written, |laros| write_opposite(written, laros));
    if search.is_some() {
        return search;
    }
    let laros = operators_in_laros(written)?;
    let positive = written.after(&["!"]).or_else(|| written.after(&["not"]));
    let opposite = match positive {
        Some(positive) if positive.is_path() => positive.written(),
        _ if written.is_path() => format!("!{laros}"),
        _ => format!("!({laros})"),
    };
    Some(opposite.into())
}

/// What `write` adds for the condition `written`, with a call for each `in`. `None` for one with none.
fn with_calls(
    written: Tokens<'_, '_>,
    write: impl FnOnce(&mut InLaros) -> Option<()>,
) -> Option<InLaros> {
    if written.len() > LONGEST || !holds_search(written) {
        return None;
    }
    let mut laros = InLaros::default();
    write(&mut laros)?;
    Some(laros)
}

/// Adds `condition` to `laros`: tests with an `and` or an `or` between them, which bind looser than an
/// `in` and a `not`.
fn write_condition(condition: Tokens<'_, '_>, laros: &mut InLaros) -> Option<()> {
    let mut rest = condition;
    while let Some((at, joiner)) = first_joiner(rest) {
        let (side, after) = rest.around(at);
        write_side(side, laros)?;
        laros.code.push_str(&format!(" {joiner} "));
        rest = after;
    }
    write_side(rest, laros)
}

/// Adds one side of an `and` or an `or`.
fn write_side(side: Tokens<'_, '_>, laros: &mut InLaros) -> Option<()> {
    if holds_search(side) {
        write_test(side, false, laros)
    } else {
        write_tokens(side, &mut laros.code)
    }
}

/// Adds the opposite of `condition`, which holds an `in`.
fn write_opposite(condition: Tokens<'_, '_>, laros: &mut InLaros) -> Option<()> {
    if first_joiner(condition).is_none() {
        return write_test(condition, true, laros); // `not (a in xs)` is one call
    }
    laros.code.push_str("!(");
    write_condition(condition, laros)?;
    laros.code.push(')');
    Some(())
}

/// Adds `test`, which holds an `in`, or its opposite when it `is_negated`.
fn write_test(test: Tokens<'_, '_>, is_negated: bool, laros: &mut InLaros) -> Option<()> {
    let mut outside = test.outside_brackets();
    if let Some((at, _)) = outside.find(|&(at, _)| is_search(test, at)) {
        let (value, list) = test.around(at);
        return write_search(value, list, is_negated, laros);
    }
    let positive = test.after(&["not"]).or_else(|| test.after(&["!"]));
    if let Some(positive) = positive {
        return write_test(positive, !is_negated, laros);
    }
    let inside = test.inside("(", ")")?;
    if is_negated {
        return write_opposite(inside, laros);
    }
    laros.code.push('(');
    write_condition(inside, laros)?;
    laros.code.push(')');
    Some(())
}

/// Adds the call for `value in list`, or for `value not in list`, whose `not` ends `value`.
fn write_search(
    mut value: Tokens<'_, '_>,
    list: Tokens<'_, '_>,
    mut is_negated: bool,
    laros: &mut InLaros,
) -> Option<()> {
    // Python's `not` binds looser than its `in`.
    let positive = value.before(&["not"]).or_else(|| value.after(&["not"]));
    if let Some(positive) = positive {
        is_negated = !is_negated;
        value = positive;
    }
    if !is_operand(value) || !is_operand(list) {
        return None;
    }
    // With a `,` in them, they hold several values.
    let inside = value.inside("(", ")");
    let inside = inside.filter(|inside| inside.find(&[","]).is_none());
    let (mut argument, mut receiver) = (String::new(), String::new());
    write_tokens(inside.unwrap_or(value), &mut argument)?;
    write_tokens(list, &mut receiver)?;
    if list
        .outside_brackets()
        .any(|(_, piece)| is_arithmetic(piece))
    {
        receiver = format!("({receiver})");
    }
    let not = if is_negated { "!" } else { "" };
    let call = |method: &str| format!("{not}{receiver}.{method}({argument})");
    if let Some(method) = method_of_literal(list) {
        laros.code.push_str(&call(method));
    } else {
        laros.code.push_str(&call("has"));
        laros.for_texts.push(call("includes"));
    }
    Some(())
}

/// The method that searches `list`, when that's a literal: of a list or of a text.
fn method_of_literal(list: Tokens<'_, '_>) -> Option<&'static str> {
    match list.0 {
        [text] if text.kind == Kind::Text => Some("includes"),
        _ => list.inside("[", "]").map(|_| "has"),
    }
}

/// Whether `tokens` are one side of an `in`: a value, or a sum of values.
fn is_operand(tokens: Tokens<'_, '_>) -> bool {
    let is_part = |piece: &Piece<'_>| match piece.kind {
        Kind::Text => true,
        Kind::OpenText | Kind::Comment => false,
        Kind::Word => !matches!(
            piece.text(),
            "in" | "not" | "and" | "or" | "is" | "as" | "instanceof"
        ),
        Kind::Sign => {
            is_arithmetic(piece) || matches!(piece.text(), "." | "?." | "?" | "(" | ")" | "[" | "]")
        }
    };
    !tokens.is_empty() && tokens.outside_brackets().all(|(_, piece)| is_part(piece))
}

fn is_arithmetic(piece: &Piece<'_>) -> bool {
    piece.kind == Kind::Sign && matches!(piece.text(), "+" | "-" | "*" | "/" | "%")
}

/// Whether an `in` with a value on each side stands anywhere in `tokens`.
fn holds_search(tokens: Tokens<'_, '_>) -> bool {
    (0..tokens.0.len()).any(|at| is_search(tokens, at))
}

/// Whether the token at `at` is an `in` with a value on each side.
fn is_search(tokens: Tokens<'_, '_>, at: usize) -> bool {
    tokens.0[at].text() == "in" && is_between_values(tokens, at)
}

/// The first `and` or `or` that stands in no brackets, however it's written, and Laros's operator for it.
fn first_joiner(tokens: Tokens<'_, '_>) -> Option<(usize, &'static str)> {
    tokens.outside_brackets().find_map(|(at, piece)| {
        let laros = match piece.text() {
            "and" | "&&" => "&&",
            "or" | "||" => "||",
            _ => return None,
        };
        is_between_values(tokens, at).then_some((at, laros))
    })
}

fn is_between_values(tokens: Tokens<'_, '_>, at: usize) -> bool {
    let (before, after) = tokens.around(at);
    before.0.last().is_some_and(Piece::ends_value)
        && after.0.first().is_some_and(Piece::starts_value)
}
