//! The operators of other languages in a test, as Laros writes them: Python's words, JavaScript's
//! `===` and SQL's `<>` (Language specification → Lexical structure → Operators and punctuation).

/// The longest test that's read, in bytes: a message writes out no longer one.
pub(super) const LONGEST: usize = 256;

/// The operators of more than one character that tell something here. Of two that start alike, the
/// longer stands first.
const SIGNS: [&str; 15] = [
    "===", "!==", "**", "<<", "<=", ">=", "<>", "==", "!=", "&&", "||", "??", "?.", "?:", "=>",
];

/// `test` with Laros's operators: `a && !b` for `a and not b`. One that has only those stays as it is.
/// `None` where Laros writes one some other way, as it writes [a call](super::header_in_laros) for
/// Python's `in`, and for a test that's too long or lacks its end, like `a and` or `"a`.
pub(crate) fn operators_in_laros(test: &str) -> Option<String> {
    if test.len() > LONGEST {
        return None;
    }
    let mut written = String::with_capacity(test.len());
    write_pieces(&pieces_of(test), &mut written)?;
    Some(written)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Blank,
    /// A name, a keyword or a number.
    Word,
    /// What stands in quotes, with them.
    Text,
    /// A quote that no other closes, with all that's after it.
    OpenText,
    /// An operator, a bracket, or any other character.
    Sign,
}

/// A part of a test, as it's written.
#[derive(Debug, Clone, Copy)]
pub(super) struct Piece<'a> {
    pub(super) kind: Kind,
    pub(super) text: &'a str,
}

impl Piece<'_> {
    pub(super) fn starts_value(&self) -> bool {
        match self.kind {
            Kind::Blank => false,
            Kind::Word => self.text != "is",
            Kind::Text | Kind::OpenText => true,
            Kind::Sign => matches!(self.text, "(" | "[" | "!" | "-" | "$"),
        }
    }

    pub(super) fn ends_value(&self) -> bool {
        match self.kind {
            Kind::Blank => false,
            Kind::Word => self.text != "is",
            Kind::Text | Kind::OpenText => true,
            Kind::Sign => matches!(self.text, ")" | "]" | "}" | "?"),
        }
    }
}

pub(super) fn pieces_of(test: &str) -> Vec<Piece<'_>> {
    let is_word = |c: char| c.is_alphanumeric() || c == '_';
    let mut pieces = Vec::new();
    let mut rest = test;
    while let Some(first) = rest.chars().next() {
        let (kind, len) = if first.is_whitespace() {
            (Kind::Blank, rest.find(|c: char| !c.is_whitespace()))
        } else if is_word(first) {
            (Kind::Word, rest.find(|c: char| !is_word(c)))
        } else if matches!(first, '"' | '\'' | '`') {
            let len = string_len(rest, first);
            let kind = len.map_or(Kind::OpenText, |_| Kind::Text);
            (kind, len)
        } else {
            let sign = SIGNS.iter().find(|sign| rest.starts_with(**sign));
            let len = sign.map_or(first.len_utf8(), |sign| sign.len());
            (Kind::Sign, Some(len))
        };
        let (text, after) = rest.split_at(len.unwrap_or(rest.len()));
        pieces.push(Piece { kind, text });
        rest = after;
    }
    pieces
}

/// How long the string is that `text` starts with, from its `quote` through the next that ends it.
/// `None` when none does.
fn string_len(text: &str, quote: char) -> Option<usize> {
    let mut at = quote.len_utf8();
    while let Some(c) = text[at..].chars().next() {
        let rest = &text[at..];
        at += match c {
            '\\' => rest.chars().take(2).map(char::len_utf8).sum::<usize>(),
            '$' if quote == '"' && rest.starts_with("${") => hole_len(rest),
            _ => c.len_utf8(),
        };
        if c == quote {
            return Some(at);
        }
    }
    None
}

/// How long the hole of a string is that `text` starts with, from its `${` through its `}`.
fn hole_len(text: &str) -> usize {
    let mut at = "$".len();
    let mut braces = 0_usize;
    while let Some(c) = text[at..].chars().next() {
        at += if c == '"' {
            string_len(&text[at..], c).unwrap_or(text.len() - at)
        } else {
            c.len_utf8()
        };
        match c {
            '{' => braces += 1,
            '}' => braces -= 1,
            _ => {}
        }
        if braces == 0 {
            break;
        }
    }
    at
}

/// Adds `pieces` to `written` with Laros's operators. `None` where Laros has no operator for one, and
/// where a string or what an operator needs lacks its end.
pub(super) fn write_pieces(pieces: &[Piece<'_>], written: &mut String) -> Option<()> {
    let mut last: Option<Piece<'_>> = None;
    let mut at = 0;
    while let Some(&piece) = pieces.get(at) {
        at += 1;
        if piece.kind == Kind::Blank {
            written.push_str(piece.text);
            continue;
        }
        if piece.kind == Kind::OpenText {
            return None;
        }
        let next = pieces[at..].iter().find(|next| next.kind != Kind::Blank);
        let before_value = next.is_some_and(Piece::starts_value);
        let after_value = last.is_some_and(|last| last.ends_value());
        let joins = after_value && before_value;
        let laros = match piece.text {
            "===" => "==",
            "!==" => "!=",
            "and" if joins => "&&",
            "or" if joins => "||",
            "instanceof" if joins => "is",
            "?:" if joins => "??",
            // `f<>(1)` lacks its type arguments.
            "<>" if joins && pieces[at..].first().is_none_or(|next| next.text != "(") => "!=",
            "not" if last.is_some_and(|last| last.text == "is") => return None,
            "&" | "|" | "^" | "<<" | "**" if joins => return None,
            // No name stands straight after a value, so with nothing after it one lacks its other side.
            "in" | "as" | "not" | "and" | "or" | "instanceof" if after_value => return None,
            "not" if before_value => {
                let operand = operand_of_not(&pieces[at..]);
                write_not(operand, written)?;
                at += operand.len();
                last = operand.last().copied();
                continue;
            }
            text => text,
        };
        written.push_str(laros);
        // After an operator, a value starts.
        last = Some(Piece {
            kind: if laros == piece.text {
                piece.kind
            } else {
                Kind::Sign
            },
            text: laros,
        });
    }
    Some(())
}

/// What a `not` before `pieces` tests: all up to an `and` or an `or`, since Python's binds looser than
/// what compares.
fn operand_of_not<'p, 'a>(pieces: &'p [Piece<'a>]) -> &'p [Piece<'a>] {
    let mut open = 0_usize;
    let end = pieces.iter().position(|piece| {
        match piece.text {
            "(" | "[" | "{" => open += 1,
            ")" | "]" | "}" if open > 0 => open -= 1,
            ")" | "]" | "}" | "and" | "or" | "&&" | "||" | "??" | "," | ":" | ";" | "=>" => {
                return open == 0;
            }
            _ => {}
        }
        false
    });
    let operand = &pieces[..end.unwrap_or(pieces.len())];
    match operand.split_last() {
        Some((last, before)) if last.kind == Kind::Blank => before,
        _ => operand,
    }
}

/// Adds a `!` before `operand`, in parentheses when that's more than one value: a `!` binds tighter
/// than what compares.
fn write_not(operand: &[Piece<'_>], written: &mut String) -> Option<()> {
    let operand = match operand.split_first() {
        Some((first, rest)) if first.kind == Kind::Blank => rest,
        _ => operand,
    };
    let mut open = 0_usize;
    let is_joined = operand.iter().enumerate().any(|(nth, piece)| {
        match piece.text {
            "(" | "[" | "{" => open += 1,
            ")" | "]" | "}" => open = open.saturating_sub(1),
            _ => {}
        }
        nth > 0
            && open == 0
            && match piece.kind {
                Kind::Word => matches!(piece.text, "is" | "instanceof"),
                Kind::Sign => !matches!(piece.text, "." | "?." | "?" | ")" | "]" | "}"),
                Kind::Blank | Kind::Text | Kind::OpenText => false,
            }
    });
    written.push_str(if is_joined { "!(" } else { "!" });
    write_pieces(operand, written)?;
    if is_joined {
        written.push(')');
    }
    Some(())
}
