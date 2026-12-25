//! A type read ahead of the cursor, however it's written.

use laros_base::TextRange;

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::Parser;
use crate::parser::ahead::code_at;
use crate::parser::expr::is_type_of_file;
use crate::parser::foreign::laros_name_of;
use crate::parser::foreign::laros_type::{
    LarosType, in_laros, in_laros_by_its_end, in_laros_leaving_any_out,
};
use crate::parser::foreign::none::is_optional_type;
use crate::parser::parts::{end_of_brackets, end_of_type};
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
    /// As only TypeScript writes one, `keyof User`, and nothing is known of it but where it ends.
    Untold,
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
        matches!(
            self.form,
            Form::TypeScript | Form::Untold | Form::Marked | Form::Void
        )
    }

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
                        SyntaxKind::DOT
                            | SyntaxKind::FAT_ARROW
                            | SyntaxKind::PIPE
                            | SyntaxKind::REFUSED_BIT_AND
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
        if self.form == Form::Untold {
            return in_laros_by_its_end(p, written);
        }
        in_laros(p, written)
    }

    /// [`Self::in_laros`], with a `…` for a type of any value in it.
    pub(crate) fn in_laros_leaving_any_out(self, p: &mut Parser<'_>) -> LarosType {
        let written = self.range(p);
        if self.form == Form::Untold {
            return in_laros_by_its_end(p, written);
        }
        in_laros_leaving_any_out(p, written)
    }
}

/// The type at lookahead token `n`, with `names` for types. In code a value can start the same
/// way, like `Pro ?? a`, so there what follows has to tell.
pub(crate) fn type_at(p: &mut Parser<'_>, n: usize, names: TypeNames) -> Option<TypeAt> {
    read_type_at(p, n, names, LtBelow::TypeArgs)
}

/// The type at lookahead token `n` where nothing else can stand, as after TypeScript's `:`, with
/// `names` for types. There one that [`type_at`] doesn't know, or not all of, is a type too:
/// `keyof User`, `Foo & Bar`.
pub(crate) fn whole_type_at(
    p: &mut Parser<'_>,
    n: usize,
    names: TypeNames,
    lt_below: LtBelow,
) -> Option<TypeAt> {
    let is_readonly = p.nth_is_contextual_kw(n, "readonly") && type_starts_at(p, n + 1);
    let joins = matches!(p.nth(n), SyntaxKind::PIPE | SyntaxKind::REFUSED_BIT_AND);
    if is_readonly || joins {
        // Neither says more of the type after it: `readonly string[]`, and a `|` before the first.
        if let Some(ty) = read_type_at(p, n + 1, names, lt_below) {
            return Some(TypeAt {
                start: n,
                form: Form::TypeScript,
                ..ty
            });
        }
    }
    let known = read_type_at(p, n, names, lt_below);
    let named = match known {
        None if names != TypeNames::Any => read_type_at(p, n, TypeNames::Any, lt_below),
        _ => known,
    };
    // `name: "x"` may well be a field and its value.
    let starts_like_one = p.nth(n) == SyntaxKind::NAME
        || p.nth(n).is_reserved_keyword()
        || matches!(
            p.nth(n),
            SyntaxKind::L_PAREN | SyntaxKind::L_BRACE | SyntaxKind::L_BRACKET
        );
    // A name that no type has may well be a value's, unless the type follows it: `mask: a & b`, and
    // `keyof User`.
    let may_be_a_value = known.is_none()
        && names != TypeNames::Any
        && p.nth(n) == SyntaxKind::NAME
        && p.nth_text(n).starts_with(|c: char| c.is_ascii_lowercase())
        && !type_starts_at(p, n + 1);
    if !starts_like_one || may_be_a_value {
        return known;
    }
    let start = p.nth_offset(n);
    let last = end_of_type(p, start).last;
    if !is_whole_type(p, start, last) {
        return known;
    }
    let end = p.nth_at_offset(last);
    // `Foo & bar` is read to its end, by names that no type has.
    let is_joined = known.is_none() && named.is_some_and(|ty| ty.is_joined(p));
    if end <= named.map_or(n, |ty| ty.end) && !is_joined {
        return known;
    }
    Some(TypeAt {
        start: n,
        end,
        form: Form::Untold,
    })
}

/// Whether lookahead token `n` starts a type, on the line of the one before it.
fn type_starts_at(p: &mut Parser<'_>, n: usize) -> bool {
    let starts_one = matches!(
        p.nth(n),
        SyntaxKind::NAME
            | SyntaxKind::KW_STRING
            | SyntaxKind::KW_NUMBER
            | SyntaxKind::KW_BOOLEAN
            | SyntaxKind::L_PAREN
            | SyntaxKind::L_BRACKET
            | SyntaxKind::L_BRACE
    );
    starts_one && !p.nth_break_before(n)
}

/// Whether each bracket and each `<` in what may be a type, from byte `at` up to byte `end`, closes
/// there, and no lambda does: `a => b` and `() => { … }` are no function types.
fn is_whole_type(p: &mut Parser<'_>, mut at: usize, end: usize) -> bool {
    let mut args = 0usize;
    let mut before = SyntaxKind::COLON;
    while at < end {
        let token = code_at(p, at);
        if token.kind == SyntaxKind::FAT_ARROW && before != SyntaxKind::L_PAREN
            || token.kind == SyntaxKind::L_BRACE && before == SyntaxKind::FAT_ARROW
        {
            return false;
        }
        before = token.kind; // a `(` stands for all of its brackets
        at = match token.kind {
            SyntaxKind::L_PAREN | SyntaxKind::L_BRACE | SyntaxKind::L_BRACKET => {
                let Some(after) = end_of_brackets(p, token.start) else {
                    return false;
                };
                after
            }
            SyntaxKind::EOF => break,
            _ => token.end,
        };
        match token.kind {
            SyntaxKind::LT => args += 1,
            SyntaxKind::GT => args = args.saturating_sub(1),
            _ => {}
        }
    }
    args == 0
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
    if let Some(ty) = optional_at(p, n, names, lt_below) {
        return Some(ty);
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

/// The `Optional[str]` at lookahead token `n`, as Python and Scala write a type or nothing.
fn optional_at(
    p: &mut Parser<'_>,
    n: usize,
    names: TypeNames,
    lt_below: LtBelow,
) -> Option<TypeAt> {
    let is_one = p.nth(n) == SyntaxKind::NAME
        && p.nth(n + 1) == SyntaxKind::L_BRACKET
        && is_optional_type(p.nth_text(n));
    let word = p.nth_range(n);
    if !is_one || is_type_of_file(p, &p.text()[word]) {
        return None;
    }
    let inside = p.scan_type_named(n + 2, names, lt_below)?;
    (p.nth(inside.end) == SyntaxKind::R_BRACKET).then_some(TypeAt {
        start: n,
        end: inside.end + 1,
        form: Form::TypeScript,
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

/// The text from lookahead token `start` up to token `end`, with all of a string that's among them.
pub(crate) fn tokens_range(p: &mut Parser<'_>, start: usize, end: usize) -> TextRange {
    let first = p.nth_range(start);
    let last = range_usize(p.nth_offset(end - 1), p.nth_end(end - 1));
    first.cover(last)
}
