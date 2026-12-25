//! Python's `in`, `not in` and `is not` in a condition, as Laros writes them: a call for an `in`, and a
//! `!` before what an `is` tests (Language specification → Statements → Statements of other languages).
//! An `is` with [more than one type](Several) behind it is as many tests.
//! In a loop's header an `in` parts the item from the list, so [`operators_in_laros`] has no operator
//! for one.

use laros_diagnostics::{Arg, NoteId};

use super::numbers::UNKNOWN;
use super::operators::{LONGEST, operators_in_laros, write_tokens};
use super::pieces::{Kind, Piece, Tokens};
use super::tested_types::{Several, len_of_type, literal_in_laros};

/// What the parentheses of a header hold, as Laros writes it.
#[derive(Debug, Clone, Default)]
pub(crate) struct InLaros {
    pub(crate) code: String,
    /// The calls that stand for an `in` in it, for where what they search is a text: `s.includes(a)`
    /// for the `s.has(a)` in `code`. A literal shows what it is, so it has only the one in `code`.
    pub(crate) for_texts: Vec<String>,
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

    /// Whether it's what [stands for a part](Self::unknown), and shows nothing.
    pub(crate) fn is_unknown(&self) -> bool {
        self.code == UNKNOWN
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
    pub(crate) fn with_texts(&self, line: &str, alone: NoteId, or_in_a_text: NoteId) -> Arg {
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

/// Where a test stands in the condition that's written.
#[derive(Debug, Clone, Copy, Default)]
struct Place {
    /// The opposite of the test is written.
    is_negated: bool,
    /// An `&&` stands beside it, which binds tighter than an `||`.
    is_beside_and: bool,
}

impl Place {
    const fn negated(self) -> Self {
        Self {
            is_negated: !self.is_negated,
            ..self
        }
    }
}

/// Whether the header of `keyword`, with its `@` or without, holds a condition.
pub(crate) fn holds_condition(keyword: &str) -> bool {
    matches!(keyword.trim_start_matches('@'), "if" | "while")
}

/// What's `written` in the header of `keyword`, as Laros writes it: with
/// [its operators](operators_in_laros), and in a condition with what it has for an `in` and an `is
/// not`. `None` where Laros may write it some other way.
pub(crate) fn header_in_laros(keyword: &str, written: Tokens<'_, '_>) -> Option<InLaros> {
    let searches = if holds_condition(keyword) {
        with_tests(written, |laros| write_condition(written, laros))
    } else {
        None
    };
    searches.or_else(|| Some(operators_in_laros(written)?.into()))
}

/// The condition that's true where `written` isn't, as Laros writes it. `None` where Laros may write a
/// part of it some other way. `takes_not` tells whether a `!` straight before some code is of all of it,
/// or needs parentheses around that code.
pub(crate) fn opposite_in_laros(
    written: Tokens<'_, '_>,
    takes_not: impl Fn(&str) -> bool,
) -> Option<InLaros> {
    if let Some([_, opposite]) = both_ways_in_laros(written) {
        return Some(opposite);
    }
    let laros = operators_in_laros(written)?;
    // The opposite of `!a` is `a`, and that of `!(a == b)` is `a == b`. A `not` is of more than a `!`
    // is: `not a == b` is `!(a == b)`.
    let negated = written.after(&["!"]).or_else(|| written.after(&["not"]));
    if let Some(negated) = negated {
        let operand = operators_in_laros(negated)?;
        if takes_not(&operand) || laros == format!("!({operand})") {
            let bare = negated.inside("(", ")").unwrap_or(negated);
            return Some(operators_in_laros(bare)?.into());
        }
    }
    let opposite = if takes_not(&laros) {
        format!("!{laros}")
    } else {
        format!("!({laros})")
    };
    Some(opposite.into())
}

/// The condition `written` and the one that's true where it isn't, as Laros writes them. `None` for one
/// with [no test](is_test) that Laros has other words for, and where it may write a part some other way.
pub(crate) fn both_ways_in_laros(written: Tokens<'_, '_>) -> Option<[InLaros; 2]> {
    Some([
        with_tests(written, |laros| write_condition(written, laros))?,
        with_tests(written, |laros| {
            write_opposite(written, Place::default(), laros)
        })?,
    ])
}

/// What `write` adds for the condition `written`. `None` for one with [no test](is_test) that Laros has
/// other words for.
fn with_tests(
    written: Tokens<'_, '_>,
    write: impl FnOnce(&mut InLaros) -> Option<()>,
) -> Option<InLaros> {
    if written.len() > LONGEST || !holds_test(written) {
        return None;
    }
    let mut laros = InLaros::default();
    write(&mut laros)?;
    Some(laros)
}

/// Adds `condition` to `laros`: tests with an `and` or an `or` between them, which bind looser than an
/// `in`, an `is` and a `not`.
fn write_condition(condition: Tokens<'_, '_>, laros: &mut InLaros) -> Option<()> {
    let mut rest = condition;
    let mut before = "";
    while let Some((at, joiner)) = first_joiner(rest) {
        let (side, after) = rest.around(at);
        write_side(side, before == "&&" || joiner == "&&", laros)?;
        laros.code.push_str(&format!(" {joiner} "));
        (rest, before) = (after, joiner);
    }
    write_side(rest, before == "&&", laros)
}

/// Adds one side of an `and` or an `or`.
fn write_side(side: Tokens<'_, '_>, is_beside_and: bool, laros: &mut InLaros) -> Option<()> {
    if holds_test(side) {
        let place = Place {
            is_beside_and,
            ..Place::default()
        };
        write_test(side, place, laros)
    } else {
        write_tokens(side, &mut laros.code)
    }
}

/// Adds the opposite of `condition`, which holds a [test](is_test), at `place`.
fn write_opposite(condition: Tokens<'_, '_>, place: Place, laros: &mut InLaros) -> Option<()> {
    if first_joiner(condition).is_none() {
        let place = Place {
            is_negated: true,
            ..place
        };
        return write_test(condition, place, laros); // `not (a in xs)` is one call
    }
    laros.code.push_str("!(");
    write_condition(condition, laros)?;
    laros.code.push(')');
    Some(())
}

/// Adds `test`, which holds [one](is_test), at `place`.
fn write_test(test: Tokens<'_, '_>, place: Place, laros: &mut InLaros) -> Option<()> {
    let mut outside = test.outside_brackets();
    if let Some((at, word)) = outside.find(|&(at, _)| is_test(test, at)) {
        let (value, tested) = test.around(at);
        return if word.text() == "in" {
            write_search(value, tested, place.is_negated, laros)
        } else {
            write_is(value, tested, place, laros)
        };
    }
    let positive = test.after(&["not"]).or_else(|| test.after(&["!"]));
    if let Some(positive) = positive {
        return write_test(positive, place.negated(), laros);
    }
    let inside = test.inside("(", ")")?;
    if place.is_negated {
        return write_opposite(inside, place, laros);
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

/// Adds the test for `value is tested`, or for `value is not tested`, whose `not` starts `tested`. A
/// literal has no type to test for, so that's compared.
fn write_is(
    mut value: Tokens<'_, '_>,
    mut tested: Tokens<'_, '_>,
    mut place: Place,
    laros: &mut InLaros,
) -> Option<()> {
    // Python's `not` binds looser than its `is`.
    if let Some(positive) = value.after(&["not"]) {
        place = place.negated();
        value = positive;
    }
    let several = Several::after_is(tested);
    let literal = literal_after_is(tested);
    let all_tested = tested.0.len();
    if let Some(positive) = tested.after(&["not"]) {
        place = place.negated();
        tested = positive;
    }
    if let Some(several) = several {
        // Any other value than a name or a path of fields would run once for each test.
        if several.len != all_tested || !value.is_path() {
            return None;
        }
        let value = value.written();
        let tests = several.tests.iter().map(|test| format!("{value} {test}"));
        let code = tests.collect::<Vec<_>>().join(" || ");
        laros.code.push_str(&match place {
            Place {
                is_negated: true, ..
            } => format!("!({code})"),
            Place {
                is_beside_and: true,
                ..
            } => format!("({code})"),
            _ => code,
        });
        return Some(());
    }
    let is_type = len_of_type(tested) == Some(tested.0.len());
    if !is_operand(value) || !(is_type || is_operand(tested)) {
        return None;
    }
    let mut left = String::new();
    write_tokens(value, &mut left)?;
    laros.code.push_str(&match (literal, place.is_negated) {
        (Some(literal), false) => format!("{left} == {literal}"),
        (Some(literal), true) => format!("{left} != {literal}"),
        (None, false) => format!("{left} is {}", tested.written()),
        (None, true) => format!("!({left} is {})", tested.written()),
    });
    Some(())
}

/// The literal that follows an `is` in `tested`, with a `not` before it or without, as Laros writes it.
fn literal_after_is<'p>(tested: Tokens<'p, '_>) -> Option<&'p str> {
    let after_not = tested.after(&["not"]);
    let [piece] = after_not.unwrap_or(tested).0 else {
        return None;
    };
    literal_in_laros(piece, after_not.is_some())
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
        Kind::Text | Kind::Element => true,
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

/// Whether [a test that Laros has other words for](is_test) stands anywhere in `tokens`.
fn holds_test(tokens: Tokens<'_, '_>) -> bool {
    (0..tokens.0.len()).any(|at| is_test(tokens, at))
}

/// Whether the token at `at` is an `in` with a value on each side, or an `is` before a `not`, a literal
/// or [more than one type](Several).
fn is_test(tokens: Tokens<'_, '_>, at: usize) -> bool {
    let is_between = || is_between_values(tokens, at);
    let has_several = || Several::after_is(tokens.around(at).1).is_some();
    match tokens.0[at].text() {
        "in" => is_between(),
        "is" => {
            let next = Tokens(tokens.0.get(at + 1..at + 2).unwrap_or_default());
            let is_other = next.is(&["not"]) || literal_after_is(next).is_some();
            (is_other || has_several()) && is_between()
        }
        "instanceof" => has_several() && is_between(),
        _ => false,
    }
}

/// The first `and` or `or` between two conditions that stands in no brackets, however it's written, and
/// Laros's operator for it. One between two types of an `is` is none.
fn first_joiner(tokens: Tokens<'_, '_>) -> Option<(usize, &'static str)> {
    let mut types_end = None;
    tokens.outside_brackets().find_map(|(at, piece)| {
        let (_, after) = tokens.around(at);
        if types_end.is_some_and(|end| at < end) {
            return None;
        }
        let laros = match piece.text() {
            "and" | "&&" => "&&",
            "or" | "||" => "||",
            "is" | "instanceof" => {
                types_end = len_of_tested(after).map(|len| at + 1 + len);
                return None;
            }
            _ => return None,
        };
        // The `>` of `a is List<Todo>` ends a value, as no other does.
        let is_between = if types_end == Some(at) {
            after.0.first().is_some_and(Piece::starts_value)
        } else {
            is_between_values(tokens, at)
        };
        is_between.then_some((at, laros))
    })
}

/// How many of `tokens`, which stand behind an `is`, the types take that it tests for.
fn len_of_tested(tokens: Tokens<'_, '_>) -> Option<usize> {
    if let Some(several) = Several::after_is(tokens) {
        return Some(several.len);
    }
    let not = usize::from(tokens.after(&["not"]).is_some());
    Some(not + len_of_type(Tokens(&tokens.0[not..]))?)
}

fn is_between_values(tokens: Tokens<'_, '_>, at: usize) -> bool {
    let (before, after) = tokens.around(at);
    before.0.last().is_some_and(Piece::ends_value)
        && after.0.first().is_some_and(Piece::starts_value)
}
