//! The parameters of a function written as in Rust, Go, Swift, Kotlin or Python, as Laros writes
//! them, for a message. What TypeScript, Java and C# write is read as [theirs](param_at).
//!
//! ```text
//! (&self, id: &str)          string id
//! (id string, a, b int)      string id, number a, number b
//! (_ id: String, to b: Int)  string id, number b
//! (self, id, *rest)          … id, List<…> rest
//! ```
//!
//! A type that isn't told is a `…`.

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::decls::script_function::UNTOLD;
use crate::parser::decls::script_function::of_other_languages::type_of_another;
use crate::parser::decls::script_function::params::{
    NoneIn, Param, Params, after_modifiers, for_each_part, named, param_at, with_default,
};
use crate::parser::foreign::laros_name_of;
use crate::parser::parts::{PartEnd, end_of_part, end_of_unit};

/// What stands between two commas.
enum Part {
    /// A parameter.
    Param(Param),
    /// A name alone.
    Name(Param),
    /// One as Go writes it, whose type is the one of the names before it too: `a, b int`.
    OfGo(Param),
    /// None that Laros writes: `self`, which is the record an `impl` is for, and Python's `*` and
    /// `/` alone.
    None,
}

impl Params {
    /// The ones in the parentheses that open with `open`.
    pub(super) fn of_other_language(p: &mut Parser<'_>, open: Ahead) -> Self {
        let mut list: Vec<Param> = Vec::new();
        // Where the names alone start that end the list.
        let mut names = 0;
        for_each_part(p, open, |p, first| {
            let (part, end) = part_at(p, first);
            let (param, is_name) = match part {
                Part::Param(param) => (param, false),
                Part::Name(param) => (param, true),
                Part::OfGo(param) => {
                    for name in &mut list[names..] {
                        name.take_type_of(&param);
                    }
                    (param, false)
                }
                Part::None => return (0, end),
            };
            let chars = param.chars();
            list.push(param);
            if !is_name {
                names = list.len();
            }
            (chars, end)
        });
        Self(list)
    }
}

/// The part whose first token is `first`, and where what's read of it ends.
fn part_at(p: &mut Parser<'_>, first: Ahead) -> (Part, usize) {
    let mut first = first;
    while matches!(first.kind, SyntaxKind::REFUSED_BIT_AND | SyntaxKind::KW_MUT) {
        first = code_at(p, first.end); // `&mut self`, `mut rows: Vec<Row>`
    }
    match first.kind {
        SyntaxKind::KW_SELF => return (Part::None, end_of_part(p, first.start).last),
        SyntaxKind::SLASH => return (Part::None, first.end),
        SyntaxKind::STAR | SyntaxKind::REFUSED_STAR_STAR => return starred_at(p, first),
        _ => {}
    }
    let is_many = &p.text()[first.start..first.end] == "vararg";
    if let Some((name, colon)) = name_before_colon(p, first) {
        let (param, end) = with_type(p, name, colon.end, is_many);
        return (Part::Param(param), end);
    }
    let first = after_modifiers(p, first);
    let after = code_at(p, first.end);
    if first.kind == SyntaxKind::NAME && after.kind == SyntaxKind::EQ {
        let (param, end) = with_default(p, first, None, after, NoneIn::ForeignFunction);
        return (Part::Param(param), end);
    }
    if let Some((param, end)) = go_param_at(p, first) {
        return (Part::OfGo(param), end);
    }
    let (param, end) = param_at(p, first);
    let is_name = first.kind == SyntaxKind::NAME
        && matches!(after.kind, SyntaxKind::COMMA | SyntaxKind::R_PAREN);
    let part = if is_name {
        Part::Name(param)
    } else {
        Part::Param(param)
    };
    (part, end)
}

/// Python's `*args`, which is a list, or `**options`, a map, or a `*` alone.
fn starred_at(p: &mut Parser<'_>, star: Ahead) -> (Part, usize) {
    let name = code_at(p, star.end);
    if name.kind != SyntaxKind::NAME {
        return (Part::None, star.end);
    }
    let colon = code_at(p, name.end);
    let (ty, end) = if colon.kind == SyntaxKind::COLON {
        let end = end_of_written_type(p, colon.end);
        (type_between(p, colon.end, end.last, name), end.last)
    } else {
        (None, name.end)
    };
    let item = ty.as_deref().unwrap_or(UNTOLD);
    let ty = if star.kind == SyntaxKind::STAR {
        format!("List<{item}>")
    } else {
        format!("Map<string, {item}>")
    };
    (Part::Param(named(p, name, Some(ty), String::new())), end)
}

/// The name that the words from `first` on end with, and the `:` after it: the `b` of Swift's
/// `to b: Int`. A `::` is none.
fn name_before_colon(p: &Parser<'_>, first: Ahead) -> Option<(Ahead, Ahead)> {
    let is_word = |kind: SyntaxKind| {
        matches!(kind, SyntaxKind::NAME | SyntaxKind::UNDERSCORE) || kind.is_reserved_keyword()
    };
    let mut name = first;
    while is_word(name.kind) {
        let next = code_at(p, name.end);
        if next.kind == SyntaxKind::COLON {
            let is_name =
                name.kind == SyntaxKind::NAME && code_at(p, next.end).kind != SyntaxKind::COLON;
            return is_name.then_some((name, next));
        }
        name = next;
    }
    None
}

/// The parameter `name`, whose type starts at byte `at`, with its default value. It's a list of that
/// type where it takes `many` values.
fn with_type(p: &mut Parser<'_>, name: Ahead, at: usize, many: bool) -> (Param, usize) {
    let PartEnd { last, next } = end_of_written_type(p, at);
    let mut ty = type_between(p, at, last, name);
    if many {
        ty = Some(format!("List<{}>", ty.as_deref().unwrap_or(UNTOLD)));
    }
    if next.kind == SyntaxKind::EQ {
        let ty = ty.map(|ty| {
            let or_null = format!("{}?", ty.strip_suffix('?').unwrap_or(&ty));
            (ty, or_null)
        });
        return with_default(p, name, ty, next, NoneIn::ForeignFunction);
    }
    (named(p, name, ty, String::new()), last)
}

/// A parameter as Go writes it, a name and then its type: `id string`, `rows []Row`, `rest ...Row`.
/// The other languages write the type first, and no type of theirs is a word in lowercase that
/// isn't [known](laros_name_of).
fn go_param_at(p: &mut Parser<'_>, name: Ahead) -> Option<(Param, usize)> {
    let word = &p.text()[name.start..name.end];
    let may_be_name = name.kind == SyntaxKind::NAME
        && word.starts_with(|c: char| c.is_ascii_lowercase() || c == '_')
        && laros_name_of(word).is_none();
    if !may_be_name {
        return None;
    }
    let ty = code_at(p, name.end);
    let after = code_at(p, ty.end);
    let is_told = match ty.kind {
        SyntaxKind::STAR | SyntaxKind::L_BRACKET | SyntaxKind::PLACEHOLDER => true,
        SyntaxKind::KW_STRING => true,
        // Three words in a row are another language's: `out int x`.
        SyntaxKind::NAME => after.kind != SyntaxKind::NAME,
        _ => false,
    };
    if !is_told {
        return None;
    }
    let is_many = ty.kind == SyntaxKind::PLACEHOLDER;
    let start = if is_many { ty.end } else { ty.start };
    let (param, end) = with_type(p, name, start, is_many);
    Some((param, end))
}

/// The type from byte `at` to byte `last`, for what's called as the text of `name` says.
fn type_between(p: &Parser<'_>, at: usize, last: usize, name: Ahead) -> Option<String> {
    let written = p.text().get(at..last)?;
    type_of_another(p, written, &p.text()[name.start..name.end])
}

/// Where the type ends that starts at byte `at`: at the `,`, the `=` or the bracket after it. A `,`
/// in `< >` is its own.
fn end_of_written_type(p: &mut Parser<'_>, at: usize) -> PartEnd {
    let mut last = at;
    let mut angles = 0usize;
    let mut before = SyntaxKind::COLON;
    loop {
        let next = code_at(p, last);
        match next.kind {
            SyntaxKind::SEMI
            | SyntaxKind::EQ
            | SyntaxKind::R_PAREN
            | SyntaxKind::R_BRACE
            | SyntaxKind::R_BRACKET
            | SyntaxKind::EOF => return PartEnd { last, next },
            SyntaxKind::COMMA if angles == 0 => return PartEnd { last, next },
            SyntaxKind::LT => angles += 1,
            SyntaxKind::GT if before != SyntaxKind::MINUS => angles = angles.saturating_sub(1),
            _ => {}
        }
        before = next.kind;
        last = end_of_unit(p, next);
    }
}
