//! A type read ahead of the cursor, however it's written: Laros's own scan reads one of Laros's, and
//! [`end_of_type`] tells where any other ends.

use laros_base::TextRange;

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::name_case::starts_uppercase;
use crate::parser::Parser;
use crate::parser::foreign::MOST_TYPE_TOKENS;
use crate::parser::foreign::names::{is_foreign_type_name, laros_name_of};
use crate::parser::parts::{TYPE_PREFIXES, end_of_type};
use crate::parser::stmt::close_of_parens;

/// How a type is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Form {
    /// As Laros writes one.
    Laros,
    /// As another language does, all of it or a part: `string[]`, `{ id: string }`, `int`, `List<int>`.
    TypeScript,
    /// `void`, which no value has.
    Void,
}

/// Which names are types where one is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TypeNames {
    /// The ones that start uppercase, and other languages' lowercase ones: `int`, `any`. Any other may be
    /// a value's there.
    Known,
    /// Any name: nothing else can stand there.
    Any,
}

/// A type, from one lookahead token up to another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TypeAt {
    pub(crate) start: usize,
    pub(crate) end: usize,
    pub(crate) form: Form,
}

impl TypeAt {
    /// Whether a `&` joins it out of others: `User & Address`.
    pub(crate) fn is_joined(self, p: &mut Parser<'_>) -> bool {
        (self.start..self.end).any(|n| p.nth(n) == SyntaxKind::REFUSED_BIT_AND)
    }

    /// Whether it's one word that another language has for a number, a text or a `boolean`: `int`.
    pub(crate) fn is_foreign_word(self, p: &mut Parser<'_>) -> bool {
        self.end == self.start + 1 && is_foreign_word(p, self.start)
    }

    /// Whether it's [such a word](Self::is_foreign_word), or one with a `?` after it.
    pub(crate) fn is_word_for_type(self, p: &mut Parser<'_>) -> bool {
        is_foreign_word(p, self.start)
            && (self.start + 1..self.end).all(|n| p.nth(n) == SyntaxKind::QUESTION)
    }

    /// The type, once the cursor stands at it.
    pub(super) const fn at_cursor(self) -> Self {
        Self {
            start: 0,
            end: self.end - self.start,
            form: self.form,
        }
    }

    /// Whether it starts with a lowercase name, as no type of Laros's does.
    pub(crate) fn starts_lowercase(self, p: &mut Parser<'_>) -> bool {
        p.nth(self.start) == SyntaxKind::NAME && !starts_uppercase(p.nth_text(self.start))
    }

    /// Whether a value could start the same way, up to what follows it: `short ? a : b`.
    pub(crate) fn may_start_a_value(self, p: &mut Parser<'_>) -> bool {
        self.end == self.start + 2
            && p.nth(self.end - 1) == SyntaxKind::QUESTION
            && self.starts_lowercase(p)
    }

    /// Whether no statement may end inside it, as between a name and a `<` on the line below.
    pub(crate) fn is_in_one_statement(self, p: &mut Parser<'_>) -> bool {
        let start = p.nth_offset(self.start);
        end_of_type(p, start).last >= p.nth_end(self.end - 1)
    }

    pub(crate) fn range(self, p: &mut Parser<'_>) -> TextRange {
        tokens_range(p, self.start, self.end)
    }
}

/// The type at lookahead token `n`, with `names` for types. A value can start the same way, like
/// `Pro ?? a`, so what follows has to tell.
pub(crate) fn type_at(p: &mut Parser<'_>, n: usize, names: TypeNames) -> Option<TypeAt> {
    let laros = p.scan_type_lookahead(n);
    if laros.is_none() && !starts_type(p, n, names) {
        return None;
    }
    let ty = read(p, n)?;
    // Laros's own may go on below, where another language's ends.
    let end = laros.map_or(ty.end, |end| end.max(ty.end));
    Some(TypeAt { end, ..ty })
}

/// [`type_at`] in code, where a lowercase name may well be a value's.
pub(crate) fn type_in_code_at(p: &mut Parser<'_>, n: usize) -> Option<TypeAt> {
    type_at(p, n, TypeNames::Known)
}

/// The type at lookahead token `n` behind a name, with `names` for types: after TypeScript's `:`, or
/// straight there. `name: "x"` may well be a field and its value, but `name: "x" | "y"` is none.
pub(crate) fn type_behind_at(p: &mut Parser<'_>, n: usize, names: TypeNames) -> Option<TypeAt> {
    let starts_one = match p.nth(n) {
        // Python's `list[str]` too.
        SyntaxKind::NAME => {
            names_type(p, n, names)
                || TYPE_PREFIXES.contains(&p.nth_text(n))
                || p.nth(n + 1) == SyntaxKind::L_BRACKET
        }
        SyntaxKind::L_PAREN => starts_type(p, n, names),
        SyntaxKind::L_BRACE
        | SyntaxKind::L_BRACKET
        | SyntaxKind::PIPE
        | SyntaxKind::REFUSED_BIT_AND => true,
        SyntaxKind::STRING_OPEN | SyntaxKind::NUMBER => p.nth(n + 1) == SyntaxKind::PIPE,
        kind => kind.is_reserved_keyword(),
    };
    starts_one.then(|| read(p, n)).flatten()
}

/// Reads the type that starts at lookahead token `n`.
fn read(p: &mut Parser<'_>, n: usize) -> Option<TypeAt> {
    let start = p.nth_offset(n);
    let last = end_of_type(p, start).last;
    let end = p.nth_at_offset(last);
    let form = if p.nth(n) == SyntaxKind::KW_VOID {
        Form::Void
    } else if p.scan_type_lookahead(n).is_some_and(|laros| laros >= end) {
        Form::Laros
    } else {
        Form::TypeScript
    };
    (end > n).then_some(TypeAt {
        start: n,
        end,
        form,
    })
}

/// Whether lookahead token `n` starts a type, with `names` for types. Parentheses do so around a whole
/// type, or before the one behind their `=>`: `(string text) => void`. A lambda has its body there, and so has
/// one in a lambda: `() => () => raise Missing`.
fn starts_type(p: &mut Parser<'_>, n: usize, names: TypeNames) -> bool {
    if p.nth(n) != SyntaxKind::L_PAREN {
        // `High < low > b` compares.
        let args = last_of_name(p, n) + 1;
        let takes_type = p.nth(args) != SyntaxKind::LT
            || p.nth(args + 1) == SyntaxKind::L_PAREN
            || names_type(p, args + 1, names);
        return takes_type && names_type(p, n, names);
    }
    let Some(close) = close_of_parens(p, n) else {
        return false;
    };
    if p.nth(close + 1) == SyntaxKind::FAT_ARROW {
        let mut behind = close + 2;
        while behind - n < MOST_TYPE_TOKENS
            && let Some(close) = close_of_parens(p, behind)
            && p.nth(close + 1) == SyntaxKind::FAT_ARROW
        {
            behind = close + 2;
        }
        p.nth(behind) == SyntaxKind::L_PAREN || names_type(p, behind, names)
    } else {
        names == TypeNames::Any
            || (names_type(p, n + 1, names) && read(p, n + 1).is_some_and(|ty| ty.end == close))
    }
}

/// The last token of the name at lookahead token `n`, a member's after its module's: `dom.Event`.
pub(crate) fn last_of_name(p: &mut Parser<'_>, n: usize) -> usize {
    let mut last = n;
    while p.nth(last + 1) == SyntaxKind::DOT && p.nth(last + 2) == SyntaxKind::NAME {
        last += 2;
    }
    last
}

/// Whether a type's name stands at lookahead token `n`.
fn names_type(p: &mut Parser<'_>, n: usize, names: TypeNames) -> bool {
    match p.nth(n) {
        SyntaxKind::KW_VOID => true,
        kind if kind.is_type_word() => true,
        SyntaxKind::NAME => {
            let last = last_of_name(p, n);
            let name = p.nth_text(last);
            names == TypeNames::Any
                || starts_uppercase(name)
                || (last == n && is_foreign_type_name(name))
        }
        _ => false,
    }
}

/// Whether lookahead token `n` names a type as another language does: `int`, `bool`.
pub(crate) fn is_foreign_word(p: &mut Parser<'_>, n: usize) -> bool {
    p.nth(n) == SyntaxKind::NAME && laros_name_of(p.nth_text(n)).is_some()
}

/// The text from lookahead token `start` up to token `end`, with all of a string that's among them.
pub(crate) fn tokens_range(p: &mut Parser<'_>, start: usize, end: usize) -> TextRange {
    let first = p.nth_range(start);
    let last = range_usize(p.nth_offset(end - 1), p.nth_end(end - 1));
    first.cover(last)
}
