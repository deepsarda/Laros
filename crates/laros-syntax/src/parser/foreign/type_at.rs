//! A type read ahead of the cursor, however it's written.

use laros_base::TextRange;

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::foreign::laros_name_of;
use crate::parser::foreign::laros_type::{LarosType, in_laros, in_laros_leaving_any_out};
use crate::parser::type_scan::{LtBelow, TypeNames};

/// How a type is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Form {
    /// As Laros writes one.
    Laros,
    /// As Laros writes one, but for a name or a type inside it: `int`, `List<string[]>`. What's
    /// wrong with those is told where they're read.
    Inside,
    /// As TypeScript writes one: `string[]`, `string | null`, `{ id: string }`.
    TypeScript,
    /// With more `?`s than the one a type takes: `string??`.
    Marked,
    /// `void`, which no value has.
    Void,
}

/// A type, from one lookahead token up to another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TypeAt {
    pub(crate) start: usize,
    pub(crate) end: usize,
    pub(crate) form: Form,
}

impl TypeAt {
    /// Whether the type itself is no value's in Laros, whatever stands inside it.
    pub(crate) const fn is_refused(self) -> bool {
        matches!(self.form, Form::TypeScript | Form::Marked | Form::Void)
    }

    /// Whether it's one word that another language has for a number, a text or a `boolean`: `int`.
    pub(crate) fn is_foreign_word(self, p: &mut Parser<'_>) -> bool {
        self.end == self.start + 1 && is_foreign_word(p, self.start)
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
        p.nth(self.start) == SyntaxKind::NAME
            && !p
                .nth_text(self.start)
                .starts_with(|c: char| c.is_ascii_uppercase())
    }

    /// Whether a value could start the same way, up to what follows it: `short ? a : b`, `Pro ?? a`.
    pub(crate) fn may_start_a_value(self, p: &mut Parser<'_>) -> bool {
        let ends_in_mark = matches!(
            p.nth(self.end - 1),
            SyntaxKind::QUESTION | SyntaxKind::QUESTION_QUESTION
        );
        self.form == Form::Marked
            || (ends_in_mark && self.end == self.start + 2 && self.starts_lowercase(p))
    }

    /// Whether no statement may end inside it: each of its lines, outside its brackets, goes on below,
    /// like `lib` above `.Thing` (Language specification → Lexical structure → Statements and line
    /// breaks).
    pub(crate) fn is_in_one_statement(self, p: &mut Parser<'_>) -> bool {
        let mut depth = 0usize;
        for n in self.start..self.end {
            let kind = p.nth(n);
            if n > self.start && depth == 0 && p.nth_break_before(n) {
                let goes_on = [p.nth(n - 1), kind].iter().any(|kind| {
                    matches!(
                        kind,
                        SyntaxKind::DOT | SyntaxKind::FAT_ARROW | SyntaxKind::PIPE
                    )
                });
                if !goes_on {
                    return false;
                }
            }
            match kind {
                SyntaxKind::L_PAREN
                | SyntaxKind::LT
                | SyntaxKind::L_BRACE
                | SyntaxKind::L_BRACKET => depth += 1,
                SyntaxKind::R_PAREN
                | SyntaxKind::GT
                | SyntaxKind::R_BRACE
                | SyntaxKind::R_BRACKET => depth = depth.saturating_sub(1),
                _ => {}
            }
        }
        true
    }

    pub(crate) fn range(self, p: &mut Parser<'_>) -> TextRange {
        tokens_range(p, self.start, self.end)
    }

    /// The type as Laros writes it.
    pub(crate) fn in_laros(self, p: &mut Parser<'_>) -> LarosType {
        let written = self.range(p);
        in_laros(p, written)
    }

    /// [`Self::in_laros`], with a `…` for a type of any value in it.
    pub(crate) fn in_laros_leaving_any_out(self, p: &mut Parser<'_>) -> LarosType {
        let written = self.range(p);
        in_laros_leaving_any_out(p, written)
    }
}

/// The type at lookahead token `n`, with `names` for types. In code a value can start the same
/// way, like `Pro ?? a`, so there what follows has to tell.
pub(crate) fn type_at(p: &mut Parser<'_>, n: usize, names: TypeNames) -> Option<TypeAt> {
    read_type_at(p, n, names, LtBelow::TypeArgs)
}

/// [`type_at`] for a type that a statement may end with, so the line below it may be an element.
pub(super) fn type_in_statement_at(
    p: &mut Parser<'_>,
    n: usize,
    names: TypeNames,
) -> Option<TypeAt> {
    read_type_at(p, n, names, LtBelow::Element)
}

/// The type at lookahead token `n`, with `names` for types, where a `<` on the line below a name
/// is `lt_below`.
fn read_type_at(
    p: &mut Parser<'_>,
    n: usize,
    names: TypeNames,
    lt_below: LtBelow,
) -> Option<TypeAt> {
    if p.nth(n) == SyntaxKind::KW_VOID {
        let nullable = p.nth(n + 1) == SyntaxKind::QUESTION;
        return Some(TypeAt {
            start: n,
            end: n + 1 + usize::from(nullable),
            form: Form::Void,
        });
    }
    let scanned = p.scan_type_named(n, names, lt_below)?;
    let mut end = scanned.end;
    while matches!(
        p.nth(end),
        SyntaxKind::QUESTION | SyntaxKind::QUESTION_QUESTION
    ) && !p.nth_break_before(end)
    {
        end += 1;
    }
    let form = if scanned.typescript {
        Form::TypeScript
    } else if end > scanned.end {
        Form::Marked
    } else if p
        .scan_type_named(n, TypeNames::Laros, lt_below)
        .is_some_and(|laros| laros.end == end)
    {
        Form::Laros
    } else {
        Form::Inside
    };
    Some(TypeAt {
        start: n,
        end,
        form,
    })
}

/// [`type_at`] in code, for a type that starts like none of the values there: no `{`, `[` or text.
pub(crate) fn type_in_code_at(p: &mut Parser<'_>, n: usize) -> Option<TypeAt> {
    let starts_like_one = matches!(
        p.nth(n),
        SyntaxKind::NAME
            | SyntaxKind::KW_STRING
            | SyntaxKind::KW_NUMBER
            | SyntaxKind::KW_BOOLEAN
            | SyntaxKind::KW_NEVER
            | SyntaxKind::KW_SELF_TYPE
            | SyntaxKind::KW_VOID
            | SyntaxKind::L_PAREN
    );
    starts_like_one
        .then(|| type_at(p, n, TypeNames::Foreign))
        .flatten()
}

/// Whether lookahead token `n` names a type as another language does: `int`, `bool`.
pub(crate) fn is_foreign_word(p: &mut Parser<'_>, n: usize) -> bool {
    p.nth(n) == SyntaxKind::NAME && laros_name_of(p.nth_text(n)).is_some()
}

/// The text from lookahead token `start` up to token `end`.
pub(crate) fn tokens_range(p: &mut Parser<'_>, start: usize, end: usize) -> TextRange {
    let first = p.nth_range(start);
    first.cover(p.nth_range(end - 1))
}
