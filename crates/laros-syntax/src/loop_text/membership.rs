//! Python's `in` and `not in` in the condition of an `if` or a `while`, as the calls that Laros has
//! for them (Language specification → Statements → Statements of other languages). In a loop's header
//! an `in` parts the item from the list, so [`operators_in_laros`] has no operator for one.

use laros_diagnostics::{Arg, NoteId};

use super::numbers::UNKNOWN;
use super::operators::{Kind, LONGEST, Piece, operators_in_laros, pieces_of, write_pieces};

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

    /// `line`, which holds this, in backquotes.
    pub(crate) fn quoted(&self, line: &str) -> Arg {
        self.with_texts(line, NoteId::Quoted, NoteId::QuotedOrInAText)
    }

    /// `line` in the note `alone`, or in `or_in_a_text` with the calls for a text.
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
pub(crate) fn header_in_laros(keyword: &str, written: &str) -> Option<InLaros> {
    let searches = if holds_condition(keyword) {
        searches_in_laros(written)
    } else {
        None
    };
    searches.or_else(|| Some(operators_in_laros(written)?.into()))
}

/// The opposite of the condition `written`, when an `in` stands in it and Laros has a call for each.
pub(crate) fn opposite_search(written: &str) -> Option<InLaros> {
    searches_in_laros(&format!("not ({written})"))
}

/// `condition` with a call for each `in` in it. `None` for one with none, and where Laros may write a
/// part of it some other way.
fn searches_in_laros(condition: &str) -> Option<InLaros> {
    if condition.len() > LONGEST {
        return None;
    }
    let pieces = pieces_of(condition);
    if !holds_search(&pieces) {
        return None;
    }
    let mut laros = InLaros::default();
    write_condition(&pieces, &mut laros)?;
    Some(laros)
}

/// Adds the condition `pieces` to `laros`: tests with an `and` or an `or` between them, which bind
/// looser than an `in` and a `not`.
fn write_condition(pieces: &[Piece<'_>], laros: &mut InLaros) -> Option<()> {
    let mut rest = pieces;
    while let Some((at, joiner)) = first_joiner(rest) {
        write_side(&rest[..at], laros)?;
        laros.code.push_str(joiner);
        rest = &rest[at + 1..];
    }
    write_side(rest, laros)
}

/// Adds one side of an `and` or an `or`, with the blanks around it.
fn write_side(side: &[Piece<'_>], laros: &mut InLaros) -> Option<()> {
    let test = without_blanks(side);
    laros.code.push_str(blank_text(side.first()));
    if holds_search(test) {
        write_test(test, false, laros)?;
    } else {
        write_pieces(test, &mut laros.code)?;
    }
    if !test.is_empty() {
        laros.code.push_str(blank_text(side.last()));
    }
    Some(())
}

/// Adds `test`, which holds an `in`, or its opposite when it `is_negated`.
fn write_test(test: &[Piece<'_>], is_negated: bool, laros: &mut InLaros) -> Option<()> {
    let mut outside = outside_brackets(test);
    if let Some((at, _)) = outside.find(|&(at, _)| is_search(test, at)) {
        return write_search(&test[..at], &test[at + 1..], is_negated, laros);
    }
    if let [not, rest @ ..] = test
        && matches!(not.text, "not" | "!")
    {
        return write_test(without_blanks(rest), !is_negated, laros);
    }
    let inside = inside_pair(test, "(", ")")?;
    if is_negated && first_joiner(inside).is_none() {
        return write_test(without_blanks(inside), true, laros); // `not (a in xs)` is one call
    }
    laros.code.push_str(if is_negated { "!(" } else { "(" });
    write_condition(inside, laros)?;
    laros.code.push(')');
    Some(())
}

/// Adds the call for `value in list`, or for `value not in list`, whose `not` ends `value`.
fn write_search(
    value: &[Piece<'_>],
    list: &[Piece<'_>],
    mut is_negated: bool,
    laros: &mut InLaros,
) -> Option<()> {
    let (mut value, list) = (without_blanks(value), without_blanks(list));
    if let [before @ .., not] = value
        && not.text == "not"
    {
        is_negated = !is_negated;
        value = without_blanks(before);
    }
    // Python's `not` binds looser than its `in`.
    if let [not, after @ ..] = value
        && not.text == "not"
    {
        is_negated = !is_negated;
        value = without_blanks(after);
    }
    if !is_operand(value) || !is_operand(list) {
        return None;
    }
    // With a `,` in them, they hold several values.
    let inside = inside_pair(value, "(", ")");
    let inside = inside.filter(|inside| inside.iter().all(|piece| piece.text != ","));
    let (mut argument, mut receiver) = (String::new(), String::new());
    write_pieces(inside.unwrap_or(value), &mut argument)?;
    write_pieces(list, &mut receiver)?;
    if outside_brackets(list).any(|(_, piece)| is_arithmetic(piece)) {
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
fn method_of_literal(list: &[Piece<'_>]) -> Option<&'static str> {
    match list {
        [text] if text.kind == Kind::Text => Some("includes"),
        _ => inside_pair(list, "[", "]").map(|_| "has"),
    }
}

/// Whether `pieces` are one side of an `in`: a value, or a sum of values.
fn is_operand(pieces: &[Piece<'_>]) -> bool {
    let is_part = |piece: &Piece<'_>| match piece.kind {
        Kind::Blank | Kind::Text => true,
        Kind::OpenText => false,
        Kind::Word => !matches!(
            piece.text,
            "in" | "not" | "and" | "or" | "is" | "as" | "instanceof"
        ),
        Kind::Sign => {
            is_arithmetic(piece) || matches!(piece.text, "." | "?." | "?" | "(" | ")" | "[" | "]")
        }
    };
    !pieces.is_empty() && outside_brackets(pieces).all(|(_, piece)| is_part(piece))
}

fn is_arithmetic(piece: &Piece<'_>) -> bool {
    matches!(piece.text, "+" | "-" | "*" | "/" | "%")
}

/// Whether an `in` with a value on each side stands anywhere in `pieces`.
fn holds_search(pieces: &[Piece<'_>]) -> bool {
    (0..pieces.len()).any(|at| is_search(pieces, at))
}

/// Whether the piece at `at` is an `in` with a value on each side.
fn is_search(pieces: &[Piece<'_>], at: usize) -> bool {
    pieces[at].text == "in" && is_between_values(pieces, at)
}

/// The first `and` or `or` that stands in no brackets, however it's written, and Laros's operator for it.
fn first_joiner(pieces: &[Piece<'_>]) -> Option<(usize, &'static str)> {
    outside_brackets(pieces).find_map(|(at, piece)| {
        let laros = match piece.text {
            "and" | "&&" => "&&",
            "or" | "||" => "||",
            _ => return None,
        };
        is_between_values(pieces, at).then_some((at, laros))
    })
}

fn is_between_values(pieces: &[Piece<'_>], at: usize) -> bool {
    let (before, after) = (&pieces[..at], &pieces[at + 1..]);
    let before = before.iter().rfind(|piece| piece.kind != Kind::Blank);
    let after = after.iter().find(|piece| piece.kind != Kind::Blank);
    before.is_some_and(Piece::ends_value) && after.is_some_and(Piece::starts_value)
}

/// What stands between the brackets `open` and `close`, when that one pair is all of `pieces`.
fn inside_pair<'p, 'a>(
    pieces: &'p [Piece<'a>],
    open: &str,
    close: &str,
) -> Option<&'p [Piece<'a>]> {
    let [first, inside @ .., last] = pieces else {
        return None;
    };
    let is_pair = first.text == open && last.text == close && outside_brackets(pieces).count() == 2;
    is_pair.then_some(inside)
}

/// Each of `pieces` that stands in no brackets, with its place. The brackets themselves are among them.
fn outside_brackets<'p, 'a>(
    pieces: &'p [Piece<'a>],
) -> impl Iterator<Item = (usize, &'p Piece<'a>)> {
    let mut open = 0_usize;
    pieces
        .iter()
        .enumerate()
        .filter(move |(_, piece)| match piece.text {
            "(" | "[" | "{" => {
                open += 1;
                open == 1
            }
            ")" | "]" | "}" => {
                open = open.saturating_sub(1);
                open == 0
            }
            _ => open == 0,
        })
}

/// The text of a piece that's blank.
fn blank_text<'a>(piece: Option<&Piece<'a>>) -> &'a str {
    piece
        .filter(|piece| piece.kind == Kind::Blank)
        .map_or("", |blank| blank.text)
}

fn without_blanks<'p, 'a>(pieces: &'p [Piece<'a>]) -> &'p [Piece<'a>] {
    let pieces = match pieces {
        [first, rest @ ..] if first.kind == Kind::Blank => rest,
        _ => pieces,
    };
    match pieces {
        [rest @ .., last] if last.kind == Kind::Blank => rest,
        _ => pieces,
    }
}
