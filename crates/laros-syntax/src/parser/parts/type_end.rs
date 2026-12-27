//! Where a type ends that's written as in TypeScript, `React.ComponentProps<typeof Button>`, read
//! ahead of the cursor: after a value taken apart, after the `)` of a function or a lambda, and in type
//! parameters. **It tells where the type ends, and not whether it's a right one**: it's part of a
//! mistake already.

use crate::SyntaxKind;
use crate::name_case::starts_uppercase;
use crate::parser::Parser;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::foreign::{MOST_TYPE_TOKENS, close_of_type_args, is_foreign_type_name};
use crate::parser::parts::end_of_brackets;

/// Where a type ends.
#[derive(Debug, Clone, Copy)]
pub(in crate::parser) struct TypeEnd {
    /// The end of its last token.
    pub(in crate::parser) last: usize,
    /// The first token that isn't part of it.
    pub(in crate::parser) next: Ahead,
}

/// The words that stand before a type and are part of it.
pub(in crate::parser) const TYPE_PREFIXES: &[&str] = &[
    "abstract", "asserts", "infer", "keyof", "new", "readonly", "typeof", "unique",
];

/// Where the type at byte `at` ends. Brackets and a `< >` are passed whole, and one that nothing closes
/// isn't part of it.
pub(in crate::parser) fn end_of_type(p: &mut Parser<'_>, at: usize) -> TypeEnd {
    // `C(A |` with a `B)` below holds two cases, and no type `A |` with the name `B`.
    let breaks_end = !p.in_list_or_parens();
    let mut last = at;
    // What the next token stands after: brackets by the one that opens them, and a `:` where a type
    // has to follow.
    let mut before = SyntaxKind::COLON;
    let mut next = code_at(p, at);
    for _ in 0..MOST_TYPE_TOKENS {
        if !goes_on(before, next.kind, next.break_before && breaks_end) {
            break;
        }
        let end = match next.kind {
            SyntaxKind::L_PAREN | SyntaxKind::L_BRACKET | SyntaxKind::L_BRACE => {
                end_of_brackets(p, next.start)
            }
            SyntaxKind::LT => close_of_type_args(p, next).map(|close| close.end),
            _ => Some(next.end),
        };
        let Some(end) = end else {
            break;
        };
        let is_prefix = TYPE_PREFIXES.contains(&&p.text()[next.start..next.end]);
        before = if is_prefix {
            SyntaxKind::COLON
        } else {
            next.kind
        };
        last = end;
        next = code_at(p, last);
    }
    TypeEnd { last, next }
}

/// Whether a token of kind `next` goes on with a type whose last token is of kind `before`. Where a line may
/// have ended before it, `is_below`, only a `|`, a `&` or a `.` does so, and what stands below one that ends
/// its line is something else. But a name behind a `.` is a member on whatever line it stands, as in the call
/// `page((P).` above `title(a))`. In brackets no line break ends anything.
fn goes_on(before: SyntaxKind, next: SyntaxKind, is_below: bool) -> bool {
    let joins = matches!(next, SyntaxKind::PIPE | SyntaxKind::REFUSED_BIT_AND);
    match before {
        SyntaxKind::COLON if joins => true,
        SyntaxKind::DOT if next == SyntaxKind::NAME => true,
        SyntaxKind::COLON
        | SyntaxKind::PIPE
        | SyntaxKind::REFUSED_BIT_AND
        | SyntaxKind::DOT
        | SyntaxKind::FAT_ARROW
        | SyntaxKind::KW_IS => starts_type(next) && !is_below,
        _ if joins || next == SyntaxKind::DOT => true,
        _ if is_below => false,
        _ => match next {
            SyntaxKind::L_BRACKET | SyntaxKind::QUESTION => true,
            SyntaxKind::LT | SyntaxKind::KW_IS => before == SyntaxKind::NAME,
            // After any other type it's a lambda's: `(): string => a`.
            SyntaxKind::FAT_ARROW => before == SyntaxKind::L_PAREN,
            _ => false,
        },
    }
}

fn starts_type(kind: SyntaxKind) -> bool {
    kind.is_reserved_keyword()
        || matches!(
            kind,
            SyntaxKind::NAME
                | SyntaxKind::NUMBER
                | SyntaxKind::STRING_CLOSE
                | SyntaxKind::L_PAREN
                | SyntaxKind::L_BRACKET
                | SyntaxKind::L_BRACE
        )
}

/// Where the `=>` starts of a lambda with its return type at byte `at`, after the `:`, if one does.
/// A name alone that's no type's is a parameter instead, as in the map `{ (a): b => c }`.
pub(in crate::parser) fn arrow_after_type(p: &mut Parser<'_>, at: usize) -> Option<usize> {
    let first = code_at(p, at);
    let ty = end_of_type(p, at);
    let is_param = first.kind == SyntaxKind::NAME
        && ty.last == first.end
        && !is_types_name(&p.text()[first.start..first.end]);
    (ty.next.kind == SyntaxKind::FAT_ARROW && !is_param).then_some(ty.next.start)
}

/// Whether the name `word`, where a value's could stand too, is a type's: it starts uppercase, or a
/// language has it for one of its own.
fn is_types_name(word: &str) -> bool {
    starts_uppercase(word)
        || is_foreign_type_name(word)
        || matches!(word, "symbol" | "this" | "undefined")
}
