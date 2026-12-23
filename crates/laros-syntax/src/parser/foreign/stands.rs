//! Where a statement written as in another language stands, since what its error says to write has to
//! be right there too: an arm of a `match` holds a statement only in braces, and an `@{ }` in markup
//! holds constants and then a value.

use laros_diagnostics::{Arg, NoteId};

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::ahead::code_at;
use crate::parser::foreign::laros_type::LarosType;
use crate::parser::foreign::pair::{After, Pair};
use crate::parser::foreign::report::{short_value, words_before, written_in};
use crate::parser::foreign::type_of_value_at;
use crate::parser::parts::end_of_brackets;
use crate::parser::stmt::StmtList;

/// Where a statement stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Stands {
    /// Among statements of any kind.
    Freely,
    /// After the `=>` of a `match`'s arm, which holds one only in braces.
    InAnArm,
    /// In an `@{ }` in markup, which holds constants and then a value.
    InAnInsertion,
}

impl Stands {
    /// Where the statement at the cursor does, in a list of kind `list`.
    pub(crate) fn here(p: &Parser<'_>, list: StmtList) -> Self {
        // Straight after a `=>` it's an arm's: a lambda's body is a block, or no statement.
        let after_arrow = p
            .last_token_range()
            .is_some_and(|last| &p.text()[last] == "=>");
        if after_arrow {
            Self::InAnArm
        } else if list == StmtList::Insertion {
            Self::InAnInsertion
        } else {
            Self::Freely
        }
    }
}

/// The advice for the declaration of `name` that `pair` is meant to be, where one can't stand as
/// it is. `ty` is its type in Laros, and `example` writes it up to its name.
pub(super) fn advice_there(
    p: &mut Parser<'_>,
    pair: Pair,
    ty: Option<&LarosType>,
    example: &str,
    name: &str,
    stands: Stands,
) -> Option<Arg> {
    let value = value_of(p, pair);
    if stands == Stands::Freely || (stands == Stands::InAnInsertion && !goes_above(p, pair, value))
    {
        return None;
    }
    // Whether the declaration in the advice is the one to write, and not only like it.
    let is_exact = match ty {
        Some(ty) => !ty.holds_anything,
        None => value.is_some_and(|value| type_of_value_at(p, value).is_some()),
    };
    let declaration = if pair.after == After::End && example.contains(" = ") {
        example.to_owned() // with a value to start with
    } else {
        format!("{example}{}", or_left_out(short_value(p, pair)))
    };
    if stands == Stands::InAnInsertion {
        let advice = if is_exact {
            NoteId::WriteAboveTheMarkup
        } else {
            NoteId::WriteAboveTheMarkupWithType
        };
        let args = [Arg::Text(declaration.into()), Arg::Text(name.into())];
        return Some(Arg::Note(advice, args.into()));
    }
    let lacks_eq = pair.after == After::ColonValue;
    let has_type = is_exact && (lacks_eq || ty.is_some());
    let advice = match (lacks_eq, has_type) {
        (true, true) => NoteId::PutInBracesWithEq,
        (true, false) => NoteId::PutInBracesWithTypeAndEq,
        (false, true) => NoteId::PutInBraces,
        (false, false) => NoteId::PutInBracesWithType,
    };
    Some(written_in(advice, declaration))
}

/// The ` = value` of a statement in a message, or that one goes there.
pub(super) fn or_left_out(value: String) -> String {
    if value.is_empty() {
        " = …".to_owned()
    } else {
        value
    }
}

/// Where the value of `pair` starts, if it has one.
fn value_of(p: &mut Parser<'_>, pair: Pair) -> Option<usize> {
    match pair.after {
        After::Value => Some(pair.name + 2),
        After::ColonValue => Some(pair.name + 3),
        After::Type(ty) if p.nth(ty.end) == SyntaxKind::EQ => Some(ty.end + 1),
        _ => None,
    }
}

/// Whether the declaration `pair` in an `@{ }`, whose value starts at lookahead token `value`, goes
/// above the markup: the block's own value is missing after it, or it's no constant.
fn goes_above(p: &mut Parser<'_>, pair: Pair, value: Option<usize>) -> bool {
    if !words_before(p, pair).is_empty() {
        return true;
    }
    let last = value.or(pair.end()).unwrap_or(pair.name + 1) - 1;
    let read_to = p.nth_range(last).end().into();
    is_last_in_brackets(p, read_to)
}

/// Whether nothing stands after the value at byte `at` in the brackets around it. A line ends the
/// value where its last token can, unless the next goes on with a `.`.
fn is_last_in_brackets(p: &mut Parser<'_>, mut at: usize) -> bool {
    // Whether the statement could end before the token.
    let mut may_end = false;
    loop {
        let token = code_at(p, at);
        at = match token.kind {
            SyntaxKind::R_BRACE | SyntaxKind::R_BRACKET | SyntaxKind::R_PAREN | SyntaxKind::EOF => {
                return true;
            }
            SyntaxKind::SEMI => {
                let after = code_at(p, token.end).kind;
                return matches!(after, SyntaxKind::R_BRACE | SyntaxKind::EOF);
            }
            kind if may_end && token.break_before && kind != SyntaxKind::DOT => return false,
            SyntaxKind::L_BRACE | SyntaxKind::L_BRACKET | SyntaxKind::L_PAREN => {
                may_end = true;
                match end_of_brackets(p, token.start) {
                    Some(end) => end,
                    None => return true,
                }
            }
            kind => {
                may_end = kind.can_end_statement();
                token.end
            }
        };
    }
}
