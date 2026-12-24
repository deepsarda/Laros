//! The type that a value shows, as far as the code of it tells: a literal, an operator's result, or
//! a name whose type is known. It's for a message, and nothing is looked up.
//!
//! **It's never a guess.** This is the one reading of a value for its type, for a declaration's, a
//! default, a lambda's result or a `return`, and where the value doesn't show it, it says so: then
//! the message [has a `…`](type_to_write) there.

use laros_base::TextRange;

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::ahead::{Ahead, CodeTokens, code_at};
use crate::parser::decls::UNTOLD;
use crate::parser::foreign::is_foreign_null;
use crate::parser::parts::ahead::{end_of_part, end_of_unit};
use crate::parser::parts::call_type_args::Callee;
use crate::parser::tag_starts::TagStarts;

/// The type of an element.
pub(in crate::parser) const MARKUP: &str = "Markup";

/// What a value shows of its type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::parser) enum ValueType {
    Is(String),
    /// `null` alone, which could be of any type that allows it.
    Null,
    /// A list whose items don't tell theirs, as `[]` has none.
    List,
    /// It's an assignment, which gives nothing.
    Assigns,
}

impl ValueType {
    fn is(ty: &str) -> Self {
        Self::Is(ty.to_owned())
    }

    /// Whether it's the type `name`, or that one with `null` allowed too.
    fn is_of(&self, name: &str) -> bool {
        matches!(self, Self::Is(ty) if ty.trim_end_matches('?') == name)
    }

    /// The type `ty` when `null` is allowed too.
    pub(in crate::parser) fn or_null(ty: String) -> String {
        if ty.ends_with('?') {
            ty
        } else {
            format!("{ty}?")
        }
    }

    /// It as a message writes it, with a `…` for what the value doesn't show.
    pub(in crate::parser) fn text(self) -> String {
        match self {
            Self::Is(ty) => ty,
            Self::Null => Self::or_null(UNTOLD.to_owned()),
            Self::List => format!("List<{UNTOLD}>"),
            Self::Assigns => UNTOLD.to_owned(),
        }
    }
}

/// The type that a message writes for a value.
#[derive(Debug, Clone)]
pub(in crate::parser) struct TypeToWrite {
    /// With a `…` for what the value doesn't show: `List<…>` for `[]`, and `…` alone for `load()`.
    pub(in crate::parser) text: String,
    /// Whether the value shows all of it.
    pub(in crate::parser) is_told: bool,
}

impl TypeToWrite {
    fn of(shown: Option<ValueType>) -> Self {
        Self {
            is_told: matches!(shown, Some(ValueType::Is(_))),
            text: shown.map_or_else(|| UNTOLD.to_owned(), ValueType::text),
        }
    }
}

/// The type to write for the value that starts with `first`.
pub(in crate::parser) fn type_to_write(p: &mut Parser<'_>, first: Ahead) -> TypeToWrite {
    TypeToWrite::of(type_shown_by(p, first))
}

/// [`type_to_write`] for the value that is `written`, whatever follows it.
pub(in crate::parser) fn type_to_write_for(p: &mut Parser<'_>, written: TextRange) -> TypeToWrite {
    let first = code_at(p, written.start().into());
    TypeToWrite::of(type_up_to(p, first, written.end().into(), &|_| None))
}

/// The one type that several values have, as far as each shows its own.
#[derive(Debug, Default)]
pub(in crate::parser) struct SharedType {
    told: Option<String>,
    has_null: bool,
    /// Whether one doesn't show its type, or two differ.
    is_untold: bool,
}

impl SharedType {
    pub(in crate::parser) fn add(&mut self, ty: Option<ValueType>) {
        match ty {
            Some(ValueType::Is(ty)) => {
                let without_null = ty.strip_suffix('?');
                self.has_null |= without_null.is_some();
                let ty = without_null.unwrap_or(&ty);
                match &self.told {
                    Some(told) => self.is_untold |= told != ty,
                    None => self.told = Some(ty.to_owned()),
                }
            }
            Some(ValueType::Null) => self.has_null = true,
            Some(ValueType::List | ValueType::Assigns) | None => self.is_untold = true,
        }
    }

    /// Takes `ty` for the type of all of them but a `null`, whatever they show.
    pub(in crate::parser) fn set(&mut self, ty: &str) {
        (self.told, self.is_untold) = (Some(ty.to_owned()), false);
    }

    /// `None` where they don't tell it, and with no values.
    pub(in crate::parser) fn get(self) -> Option<ValueType> {
        match self.told {
            _ if self.is_untold => None,
            Some(ty) if self.has_null => Some(ValueType::Is(ValueType::or_null(ty))),
            Some(ty) => Some(ValueType::Is(ty)),
            None => self.has_null.then_some(ValueType::Null),
        }
    }
}

/// The type of a name in a value, where that's known: a parameter's, which is written.
pub(in crate::parser) type TypeOfName<'a> = dyn Fn(&str) -> Option<&'a str> + 'a;

/// The type of the value that starts with `first`. `None` where it can't be told.
pub(in crate::parser) fn type_shown_by(p: &mut Parser<'_>, first: Ahead) -> Option<ValueType> {
    type_shown_with(p, first, &|_| None)
}

/// [`type_shown_by`], with what's known of the names in it.
pub(in crate::parser) fn type_shown_with<'a>(
    p: &mut Parser<'_>,
    first: Ahead,
    type_of_name: &'a TypeOfName<'a>,
) -> Option<ValueType> {
    let end = p.text_end();
    type_up_to(p, first, end, type_of_name)
}

/// The most tokens and brackets of a value that are read for its type.
const MOST_UNITS: usize = 48;

/// How many brackets inside others are read.
const MOST_DEPTH: usize = 8;

/// The most items of a list that are read for its type.
const MOST_ITEMS: usize = 48;

/// What a value is read with.
#[derive(Clone, Copy)]
struct Reading<'a> {
    type_of_name: &'a TypeOfName<'a>,
    /// Where the value ends at the latest, in bytes.
    end: usize,
    /// How many brackets inside others are still read.
    depth: usize,
}

/// The type of the value that starts with `first` and ends at byte `end` at the latest.
fn type_up_to<'a>(
    p: &mut Parser<'_>,
    first: Ahead,
    end: usize,
    type_of_name: &'a TypeOfName<'a>,
) -> Option<ValueType> {
    let reading = Reading {
        type_of_name,
        end,
        depth: MOST_DEPTH,
    };
    type_from(p, first, reading)
}

fn type_from(p: &mut Parser<'_>, first: Ahead, reading: Reading<'_>) -> Option<ValueType> {
    let depth = reading.depth.checked_sub(1)?;
    let reading = Reading { depth, ..reading };
    let mut units = Vec::new();
    let (mut token, mut before) = (first, SyntaxKind::EQ);
    let mut tags = TagStarts::after(before);
    let mut callee = Callee::default();
    loop {
        let ends = token.start >= reading.end
            || matches!(
                token.kind,
                SyntaxKind::EOF
                    | SyntaxKind::SEMI
                    | SyntaxKind::COMMA
                    | SyntaxKind::R_PAREN
                    | SyntaxKind::R_BRACKET
                    | SyntaxKind::R_BRACE
            );
        if ends || (!units.is_empty() && token.starts_another(before)) {
            return type_of(p, &units, reading);
        }
        if units.len() == MOST_UNITS {
            return None;
        }
        if tags.starts_with(p, token) {
            let Some(end) = p.end_of_element(token.start) else {
                return Some(ValueType::is(MARKUP));
            };
            let kind = SyntaxKind::ELEMENT;
            units.push(Ahead { kind, end, ..token });
            before = SyntaxKind::SLASH_GT;
            tags.pass(before);
            token = code_at(p, end);
            continue;
        }
        if let Some(end) = callee.end_of_type_args(p, token) {
            let kind = SyntaxKind::TYPE_ARG_LIST;
            units.push(Ahead { kind, end, ..token });
            before = SyntaxKind::NAME; // it goes on as the name before it does
            tags.pass(before);
            token = code_at(p, end);
            continue;
        }
        let end = end_of_unit(p, token);
        // A string left open at its line's end is one too.
        let kind = CodeTokens::last_kind(token.kind);
        units.push(Ahead { kind, end, ..token });
        tags.pass(kind);
        before = if opens(kind) {
            tags.pass(SyntaxKind::R_PAREN);
            SyntaxKind::R_PAREN
        } else if matches!(before, SyntaxKind::DOT | SyntaxKind::QUESTION_DOT) {
            SyntaxKind::NAME // a field's, whatever the word is: `a.is`
        } else {
            kind
        };
        token = code_at(p, end);
    }
}

/// The type of the value made of `units`, each a token, a pair of brackets with what's in it or a
/// call's type arguments: by the operator that's applied last.
fn type_of(p: &mut Parser<'_>, units: &[Ahead], reading: Reading<'_>) -> Option<ValueType> {
    let find = |kind: SyntaxKind| units.iter().position(|unit| unit.kind == kind);
    if find(SyntaxKind::FAT_ARROW).is_some() {
        return None;
    }
    if (0..units.len()).any(|at| assigns(units, at)) {
        return Some(ValueType::Assigns);
    }
    if (0..units.len()).any(|at| chooses(units, at)) || starts_with_operator(units) {
        return None;
    }
    if find(SyntaxKind::QUESTION).is_some() {
        return type_of_branches(p, units, reading);
    }
    let joints: Vec<usize> = (0..units.len())
        .filter(|&at| matches!(units[at].kind, SyntaxKind::PIPE_PIPE | SyntaxKind::AMP_AMP))
        .collect();
    if !joints.is_empty() {
        return type_of_joined(p, units, &joints, reading);
    }
    // `a ?? "x"` gives one of the two, and both are of one type.
    let last_choice = units
        .iter()
        .rposition(|unit| unit.kind == SyntaxKind::QUESTION_QUESTION);
    if let Some(choice) = last_choice {
        return type_of(p, &units[choice + 1..], reading);
    }
    if find(SyntaxKind::ELEMENT).is_some() {
        return Some(ValueType::is(MARKUP));
    }
    match units.iter().filter(|unit| compares(unit.kind)).count() {
        0 => {}
        1 => return Some(ValueType::is("boolean")),
        _ => return None,
    }
    // An operator stands between two operands, and a sign before one.
    let operators: Vec<usize> = (1..units.len())
        .filter(|&at| calculates(units[at].kind) && ends_operand(units[at - 1].kind))
        .collect();
    let pluses: Vec<usize> = operators
        .iter()
        .copied()
        .filter(|&at| units[at].kind == SyntaxKind::PLUS)
        .collect();
    if !pluses.is_empty() {
        return type_of_sum(p, units, &pluses, reading);
    }
    if !operators.is_empty() {
        let operands = types_between(p, units, &operators, reading);
        return type_calculated_from(&operands);
    }
    match units {
        [unit] => type_of_unit(p, *unit, reading),
        [first, ..] if first.kind == SyntaxKind::BANG => Some(ValueType::is("boolean")),
        [first, operand @ ..] if first.kind == SyntaxKind::MINUS => {
            let operand = type_of(p, operand, reading);
            type_calculated_from(&[operand])
        }
        _ => None,
    }
}

/// The type of each part of `units` that the operators at `operators` stand between.
fn types_between(
    p: &mut Parser<'_>,
    units: &[Ahead],
    operators: &[usize],
    reading: Reading<'_>,
) -> Vec<Option<ValueType>> {
    let mut start = 0;
    let mut types = Vec::with_capacity(operators.len() + 1);
    for &end in operators.iter().chain([&units.len()]) {
        types.push(type_of(p, &units[start..end], reading));
        start = end + 1;
    }
    types
}

/// The type of what's calculated from values of the types `operands`: a number where each is one.
/// With any other it's that type's to say, so it can't be told: `pause * 2` is a `Duration` where
/// `pause` is, and so is one `Instant` less another.
fn type_calculated_from(operands: &[Option<ValueType>]) -> Option<ValueType> {
    let are_numbers = operands
        .iter()
        .all(|ty| ty.as_ref().is_some_and(|ty| ty.is_of("number")));
    are_numbers.then(|| ValueType::is("number"))
}

/// The type of `units`, which the `&&` and `||` at `joints` join: a `boolean` where a part is one, and
/// none is of another type. In JavaScript they give one of their values, so `name || "x"` is no
/// `boolean`, and what `a && b` is can't be told.
fn type_of_joined(
    p: &mut Parser<'_>,
    units: &[Ahead],
    joints: &[usize],
    reading: Reading<'_>,
) -> Option<ValueType> {
    let parts = types_between(p, units, joints, reading);
    let shown: Vec<ValueType> = parts.into_iter().flatten().collect();
    let is_boolean = !shown.is_empty() && shown.iter().all(|ty| ty.is_of("boolean"));
    is_boolean.then(|| ValueType::is("boolean"))
}

/// The type of `units`, which the `+` at each of `pluses` joins: a text where one part is, and
/// otherwise [what's calculated](type_calculated_from) from them.
fn type_of_sum(
    p: &mut Parser<'_>,
    units: &[Ahead],
    pluses: &[usize],
    reading: Reading<'_>,
) -> Option<ValueType> {
    let parts = types_between(p, units, pluses, reading);
    let text = ValueType::is("string");
    if parts.iter().flatten().any(|part| *part == text) {
        return Some(text);
    }
    type_calculated_from(&parts)
}

/// The type of `units`, which are `a ? b : c`, or several of those in one another: the one type of
/// all they may give. Where one gives markup, that's the type whatever the others show, as in a
/// function's block.
fn type_of_branches(
    p: &mut Parser<'_>,
    units: &[Ahead],
    reading: Reading<'_>,
) -> Option<ValueType> {
    let count = |kind: SyntaxKind| units.iter().filter(|unit| unit.kind == kind).count();
    if count(SyntaxKind::QUESTION) != count(SyntaxKind::COLON) {
        return None;
    }
    let mut shared = SharedType::default();
    let mut gives_markup = false;
    for part in
        units.split_inclusive(|unit| matches!(unit.kind, SyntaxKind::QUESTION | SyntaxKind::COLON))
    {
        let branch = match part.split_last() {
            Some((last, _)) if last.kind == SyntaxKind::QUESTION => continue, // a condition
            Some((last, branch)) if last.kind == SyntaxKind::COLON => branch,
            _ => part,
        };
        let ty = type_of(p, branch, reading);
        gives_markup |=
            matches!(&ty, Some(ValueType::Is(ty)) if ty.trim_end_matches('?') == MARKUP);
        shared.add(ty);
    }
    if gives_markup {
        shared.set(MARKUP);
    }
    shared.get()
}

/// The type of one token, or of what stands in one pair of brackets.
fn type_of_unit(p: &mut Parser<'_>, unit: Ahead, reading: Reading<'_>) -> Option<ValueType> {
    match unit.kind {
        SyntaxKind::NUMBER => Some(ValueType::is("number")),
        SyntaxKind::DURATION_LIT => Some(ValueType::is("Duration")),
        SyntaxKind::SIZE_LIT => Some(ValueType::is("Size")),
        SyntaxKind::PERCENT_LIT => Some(ValueType::is("Percent")),
        SyntaxKind::STRING_CLOSE => Some(ValueType::is("string")),
        SyntaxKind::KW_TRUE | SyntaxKind::KW_FALSE => Some(ValueType::is("boolean")),
        SyntaxKind::KW_NULL => Some(ValueType::Null),
        SyntaxKind::NAME => match &p.text()[unit.start..unit.end] {
            name if is_foreign_null(name) => Some(ValueType::Null),
            name => (reading.type_of_name)(name).map(ValueType::is),
        },
        SyntaxKind::L_PAREN => {
            let first = code_at(p, unit.start + "(".len());
            type_from(p, first, reading)
        }
        SyntaxKind::L_BRACKET => Some(match type_of_items(p, unit, reading) {
            Some(ValueType::Is(ty)) => ValueType::Is(format!("List<{ty}>")),
            _ => ValueType::List,
        }),
        _ => None,
    }
}

/// The type of each item of the list that starts with `open`, where they have one. Another list
/// spread into it, `...rest`, says nothing.
fn type_of_items(p: &mut Parser<'_>, open: Ahead, reading: Reading<'_>) -> Option<ValueType> {
    let mut shared = SharedType::default();
    let mut item = code_at(p, open.start + "[".len());
    for _ in 0..MOST_ITEMS {
        if item.kind == SyntaxKind::R_BRACKET {
            break;
        }
        if item.kind != SyntaxKind::PLACEHOLDER {
            shared.add(type_from(p, item, reading));
        }
        let after = end_of_part(p, item.start).next;
        if after.kind != SyntaxKind::COMMA {
            break;
        }
        item = code_at(p, after.end);
    }
    shared.get()
}

const fn opens(kind: SyntaxKind) -> bool {
    matches!(
        kind,
        SyntaxKind::L_PAREN | SyntaxKind::L_BRACKET | SyntaxKind::L_BRACE
    )
}

/// Whether a unit of `kind` may end a value, so an operator after it takes that as its first
/// operand.
fn ends_operand(kind: SyntaxKind) -> bool {
    kind.can_end_statement() || opens(kind)
}

/// Whether the word at `at` chooses between values, which aren't read: `if (a) b else c`. After a `.`
/// it's a member's name.
fn chooses(units: &[Ahead], at: usize) -> bool {
    let is_member = at
        .checked_sub(1)
        .map(|before| units[before].kind)
        .is_some_and(|before| matches!(before, SyntaxKind::DOT | SyntaxKind::QUESTION_DOT));
    !is_member
        && matches!(
            units[at].kind,
            SyntaxKind::KW_IF | SyntaxKind::KW_ELSE | SyntaxKind::KW_MATCH
        )
}

/// Whether `units` start with an operator that needs an operand before it, as the `/` of
/// JavaScript's `/ab/g` does.
fn starts_with_operator(units: &[Ahead]) -> bool {
    units.first().is_some_and(|first| {
        calculates(first.kind) && !matches!(first.kind, SyntaxKind::PLUS | SyntaxKind::MINUS)
    })
}

/// Whether an assignment's operator stands at `at`. The `=` of a `>=` is a token of its own.
fn assigns(units: &[Ahead], at: usize) -> bool {
    let unit = units[at];
    let is_of_comparison = unit.kind == SyntaxKind::EQ
        && at
            .checked_sub(1)
            .map(|before| units[before])
            .is_some_and(|before| before.kind == SyntaxKind::GT && before.end == unit.start);
    !is_of_comparison
        && matches!(
            unit.kind,
            SyntaxKind::EQ
                | SyntaxKind::PLUS_EQ
                | SyntaxKind::MINUS_EQ
                | SyntaxKind::STAR_EQ
                | SyntaxKind::SLASH_EQ
                | SyntaxKind::PERCENT_EQ
                | SyntaxKind::REFUSED_PLUS_PLUS
                | SyntaxKind::REFUSED_MINUS_MINUS
        )
}

const fn compares(kind: SyntaxKind) -> bool {
    matches!(
        kind,
        SyntaxKind::EQ_EQ
            | SyntaxKind::BANG_EQ
            | SyntaxKind::REFUSED_EQ_EQ_EQ
            | SyntaxKind::REFUSED_BANG_EQ_EQ
            | SyntaxKind::LT
            | SyntaxKind::LT_EQ
            | SyntaxKind::GT
    )
}

/// Whether `kind` is an operator that calculates, or, for a `+`, that may join texts.
const fn calculates(kind: SyntaxKind) -> bool {
    matches!(
        kind,
        SyntaxKind::PLUS
            | SyntaxKind::MINUS
            | SyntaxKind::STAR
            | SyntaxKind::SLASH
            | SyntaxKind::PERCENT
            | SyntaxKind::REFUSED_STAR_STAR
    )
}
