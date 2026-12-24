//! The operators of other languages in a test, as Laros writes them: Python's words, JavaScript's
//! `===` and SQL's `<>` (Language specification → Lexical structure → Operators and punctuation).

use super::pieces::{Kind, Piece, Tokens};
use super::tested_types::{Several, len_of_type};

/// The longest test that's read, in bytes: a message writes out no longer one.
pub(super) const LONGEST: usize = 256;

/// `test` with Laros's operators: `a && !b` for `a and not b`. One that has only those stays as it is.
/// `None` where Laros writes one some other way, as it writes [a call](super::header_in_laros) for
/// Python's `in`, and for a test that's too long or lacks its end, like `a and` or `"a`.
pub(super) fn operators_in_laros(test: Tokens<'_, '_>) -> Option<String> {
    if test.len() > LONGEST {
        return None;
    }
    let mut written = String::with_capacity(test.len());
    write_tokens(test, &mut written)?;
    Some(written)
}

/// Laros's operator for the one that `piece` is between two values, and what's there for any other.
pub(super) fn operator_in_laros<'p>(piece: &'p Piece<'_>) -> &'p str {
    match piece.text() {
        "===" => "==",
        "!==" | "<>" => "!=",
        "and" => "&&",
        "or" => "||",
        "instanceof" => "is",
        "?:" => "??",
        text => text,
    }
}

impl Tokens<'_, '_> {
    /// Whether markup stands after one of Laros's `operators` outside brackets, whatever language that's
    /// written in: `&&` is Python's `and` too. The markup may be in parentheses, and start below its `(`.
    pub(crate) fn has_markup_after(self, operators: &[&str]) -> bool {
        self.outside_brackets().any(|(at, piece)| {
            let (_, after) = self.around(at);
            let mut shown = after.0.iter().skip_while(|piece| piece.text() == "(");
            let is_markup = match shown.next() {
                Some(first) => first.text().starts_with('<'),
                None => !after.is_empty(),
            };
            is_markup && operators.contains(&operator_in_laros(piece))
        })
    }
}

/// Adds `tokens` to `written` with Laros's operators. `None` where Laros has no operator for one, where
/// an `is` tests for [more than one type](Several), and where a string or what an operator needs lacks
/// its end.
pub(super) fn write_tokens(tokens: Tokens<'_, '_>, written: &mut String) -> Option<()> {
    if Several::are_in(tokens) {
        return None;
    }
    let pieces = tokens.0;
    // What the last token written was, when a value may go on from it.
    let mut ends_value = false;
    let mut is_after_is = false;
    let mut at = 0;
    while let Some(piece) = pieces.get(at) {
        if at > 0 {
            written.push_str(piece.blanks());
        }
        at += 1;
        if matches!(piece.kind, Kind::OpenText | Kind::Comment) {
            return None;
        }
        let next = pieces.get(at);
        let before_value = next.is_some_and(Piece::starts_value);
        let joins = ends_value && before_value;
        // `f<>(1)` lacks its type arguments.
        let is_call = next.is_some_and(|next| next.text() == "(" && next.blanks().is_empty());
        let (laros, is_replaced) = match piece.text() {
            "===" | "!==" => (operator_in_laros(piece), true),
            "and" | "or" | "instanceof" | "?:" if joins => (operator_in_laros(piece), true),
            "<>" if joins && !is_call => (operator_in_laros(piece), true),
            "not" if is_after_is => return None,
            "&" | "|" | "^" | "<<" | "**" if joins => return None,
            // No name stands straight after a value, so with nothing after it one lacks its other side.
            "in" | "as" | "not" | "and" | "or" | "instanceof" if ends_value => return None,
            "not" if before_value => {
                let operand = operand_of_not(Tokens(&pieces[at..]));
                write_not(operand, written)?;
                at += operand.0.len();
                ends_value = operand.0.last().is_some_and(Piece::ends_value);
                is_after_is = false;
                continue;
            }
            text => (text, false),
        };
        written.push_str(laros);
        // After an operator, a value starts.
        ends_value = !is_replaced && piece.ends_value();
        is_after_is = laros == "is";
        // The `<` and the `>` of a type compare nothing.
        let ty = Tokens(&pieces[at..]);
        if is_after_is && let Some(len) = len_of_type(ty) {
            written.push_str(ty.0[0].blanks());
            written.push_str(&Tokens(&ty.0[..len]).written());
            at += len;
            ends_value = true;
            is_after_is = false;
        }
    }
    Some(())
}

/// What a `not` before `tokens` tests: all up to an `and` or an `or`, since Python's binds looser than
/// what compares.
fn operand_of_not<'p, 'a>(tokens: Tokens<'p, 'a>) -> Tokens<'p, 'a> {
    let end = tokens.find(&["and", "or", "&&", "||", "??", ",", ":", ";", "=>"]);
    // A bracket around all of it closes before that.
    let mut open = 0_usize;
    let close = tokens.0.iter().position(|piece| match piece.text() {
        "(" | "[" | "{" => {
            open += 1;
            false
        }
        ")" | "]" | "}" if open > 0 => {
            open -= 1;
            false
        }
        ")" | "]" | "}" => true,
        _ => false,
    });
    let all = tokens.0.len();
    Tokens(&tokens.0[..end.unwrap_or(all).min(close.unwrap_or(all))])
}

/// Adds a `!` before `operand`, in parentheses when that's more than one value: a `!` binds tighter
/// than what compares.
fn write_not(operand: Tokens<'_, '_>, written: &mut String) -> Option<()> {
    let joins = |(nth, piece): (usize, &Piece<'_>)| match piece.kind {
        Kind::Word => matches!(piece.text(), "is" | "instanceof"),
        Kind::Sign => {
            nth > 0
                && !matches!(
                    piece.text(),
                    "." | "?." | "?" | "(" | ")" | "[" | "]" | "{" | "}"
                )
        }
        Kind::Text | Kind::OpenText | Kind::Comment => false,
    };
    let is_joined = operand.outside_brackets().any(joins);
    written.push_str(if is_joined { "!(" } else { "!" });
    write_tokens(operand, written)?;
    if is_joined {
        written.push(')');
    }
    Some(())
}
