//! The type that a value shows, as far as the code of it tells: a literal, an operator's result or
//! a parameter whose type is written. It's for a message, and nothing is looked up.

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::decls::script_function::params::Params;
use crate::parser::foreign::is_foreign_null;
use crate::parser::parts::{end_of_part, end_of_unit};
use crate::parser::tag_starts::TagStarts;

/// The type of an element.
pub(super) const MARKUP: &str = "Markup";

/// What the type of a value is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ValueType {
    Is(String),
    /// `null` alone, which could be of any type that allows it.
    Null,
    /// It's an assignment, which gives nothing.
    Assigns,
}

impl ValueType {
    fn is(ty: &str) -> Self {
        Self::Is(ty.to_owned())
    }

    /// The type `ty` when `null` is allowed too.
    pub(crate) fn or_null(ty: String) -> String {
        if ty.ends_with('?') {
            ty
        } else {
            format!("{ty}?")
        }
    }
}

/// The one type that several values have, as far as each shows its own.
#[derive(Debug, Default)]
pub(super) struct SharedType {
    told: Option<String>,
    has_null: bool,
    /// Whether one doesn't show its type, or two differ.
    is_untold: bool,
}

impl SharedType {
    pub(super) fn add(&mut self, ty: Option<ValueType>) {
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
            Some(ValueType::Assigns) | None => self.is_untold = true,
        }
    }

    /// Takes `ty` for the type of all of them but a `null`, whatever they show.
    pub(super) fn set(&mut self, ty: &str) {
        (self.told, self.is_untold) = (Some(ty.to_owned()), false);
    }

    /// `None` where they don't tell it, and with no values.
    pub(super) fn get(self) -> Option<ValueType> {
        match self.told {
            _ if self.is_untold => None,
            Some(ty) if self.has_null => Some(ValueType::Is(ValueType::or_null(ty))),
            Some(ty) => Some(ValueType::Is(ty)),
            None => self.has_null.then_some(ValueType::Null),
        }
    }
}

/// The type of the value that starts with `first`.
pub(crate) fn type_shown_by(p: &mut Parser<'_>, first: Ahead) -> Option<ValueType> {
    value_type(p, first, &Params::default())
}

/// The most tokens and brackets of a value that are read for its type.
const MOST_UNITS: usize = 48;

/// How many brackets inside others are read.
const MOST_DEPTH: usize = 8;

/// The most items of a list that are read for its type.
const MOST_ITEMS: usize = 48;

/// [`type_shown_by`], in the body of a function that has `params`.
pub(super) fn value_type(p: &mut Parser<'_>, first: Ahead, params: &Params) -> Option<ValueType> {
    type_from(p, first, params, MOST_DEPTH)
}

fn type_from(p: &mut Parser<'_>, first: Ahead, params: &Params, depth: usize) -> Option<ValueType> {
    let depth = depth.checked_sub(1)?;
    let mut units = Vec::new();
    let (mut token, mut before) = (first, SyntaxKind::EQ);
    let mut tags = TagStarts::after(before);
    loop {
        let ends = matches!(
            token.kind,
            SyntaxKind::EOF
                | SyntaxKind::SEMI
                | SyntaxKind::COMMA
                | SyntaxKind::R_PAREN
                | SyntaxKind::R_BRACKET
                | SyntaxKind::R_BRACE
        );
        if ends || (!units.is_empty() && token.starts_another(before)) {
            return type_of(p, &units, params, depth);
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
        let end = end_of_unit(p, token);
        units.push(Ahead { end, ..token });
        tags.pass(token.kind);
        before = if opens(token.kind) {
            tags.pass(SyntaxKind::R_PAREN);
            SyntaxKind::R_PAREN
        } else {
            token.kind
        };
        token = code_at(p, end);
    }
}

/// The type of the value made of `units`, each a token or a pair of brackets with what's in it: by
/// the operator that's applied last.
fn type_of(
    p: &mut Parser<'_>,
    units: &[Ahead],
    params: &Params,
    depth: usize,
) -> Option<ValueType> {
    let find = |kind: SyntaxKind| units.iter().position(|unit| unit.kind == kind);
    if find(SyntaxKind::FAT_ARROW).is_some() {
        return None;
    }
    if (0..units.len()).any(|at| assigns(units, at)) {
        return Some(ValueType::Assigns);
    }
    if find(SyntaxKind::QUESTION).is_some() {
        return type_of_branches(p, units, params, depth);
    }
    // `a || "x"` gives one of the two, and both are of one type.
    let last_choice = units.iter().rposition(|unit| {
        matches!(
            unit.kind,
            SyntaxKind::PIPE_PIPE | SyntaxKind::AMP_AMP | SyntaxKind::QUESTION_QUESTION
        )
    });
    if let Some(choice) = last_choice {
        return type_of(p, units.get(choice + 1..)?, params, depth);
    }
    if find(SyntaxKind::ELEMENT).is_some() {
        return Some(ValueType::is(MARKUP));
    }
    match units.iter().filter(|unit| compares(unit.kind)).count() {
        0 => {}
        1 => return Some(ValueType::is("boolean")),
        _ => return None, // `f<T>(a)` among them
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
        return type_of_sum(p, units, &pluses, params, depth);
    }
    if !operators.is_empty() {
        return Some(ValueType::is("number"));
    }
    match units {
        [unit] => type_of_unit(p, *unit, params, depth),
        [first, ..] if first.kind == SyntaxKind::BANG => Some(ValueType::is("boolean")),
        [first, ..] if first.kind == SyntaxKind::MINUS => Some(ValueType::is("number")),
        _ => None,
    }
}

/// The type of `units`, which the `+` at each of `pluses` joins: a text where one part is, and a
/// number where all are.
fn type_of_sum(
    p: &mut Parser<'_>,
    units: &[Ahead],
    pluses: &[usize],
    params: &Params,
    depth: usize,
) -> Option<ValueType> {
    let (text, number) = (ValueType::is("string"), ValueType::is("number"));
    let mut start = 0;
    let mut all_numbers = true;
    for &end in pluses.iter().chain([&units.len()]) {
        let part = type_of(p, units.get(start..end)?, params, depth);
        if part.as_ref() == Some(&text) {
            return part;
        }
        all_numbers &= part.as_ref() == Some(&number);
        start = end + 1;
    }
    all_numbers.then_some(number)
}

/// The type of `units`, which are `a ? b : c`, or several of those in one another: the one type of
/// all they may give. Where one gives markup, that's the type whatever the others show, as in a
/// function's block.
fn type_of_branches(
    p: &mut Parser<'_>,
    units: &[Ahead],
    params: &Params,
    depth: usize,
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
        let ty = type_of(p, branch, params, depth);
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
fn type_of_unit(
    p: &mut Parser<'_>,
    unit: Ahead,
    params: &Params,
    depth: usize,
) -> Option<ValueType> {
    match unit.kind {
        SyntaxKind::NUMBER => Some(ValueType::is("number")),
        SyntaxKind::STRING_CLOSE => Some(ValueType::is("string")),
        SyntaxKind::KW_TRUE | SyntaxKind::KW_FALSE => Some(ValueType::is("boolean")),
        SyntaxKind::KW_NULL => Some(ValueType::Null),
        SyntaxKind::NAME => match &p.text()[unit.start..unit.end] {
            name if is_foreign_null(name) => Some(ValueType::Null),
            name => params.type_of(name).map(ValueType::is),
        },
        SyntaxKind::L_PAREN => {
            let first = code_at(p, unit.start + "(".len());
            type_from(p, first, params, depth)
        }
        SyntaxKind::L_BRACKET => match type_of_items(p, unit, params, depth)? {
            ValueType::Is(ty) => Some(ValueType::Is(format!("List<{ty}>"))),
            ValueType::Null | ValueType::Assigns => None,
        },
        _ => None,
    }
}

/// The type of each item of the list that starts with `open`, where they have one. Another list
/// spread into it, `...rest`, says nothing.
fn type_of_items(
    p: &mut Parser<'_>,
    open: Ahead,
    params: &Params,
    depth: usize,
) -> Option<ValueType> {
    let mut shared = SharedType::default();
    let mut item = code_at(p, open.start + "[".len());
    for _ in 0..MOST_ITEMS {
        if item.kind == SyntaxKind::R_BRACKET {
            break;
        }
        if item.kind != SyntaxKind::PLACEHOLDER {
            shared.add(type_from(p, item, params, depth));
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

/// Whether `kind` is an operator that gives a number, or, for a `+`, a text.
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
