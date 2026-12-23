//! Words and operators of other languages that Laros has none of (`S149`): JavaScript's `new`,
//! `typeof`, `instanceof`, `as` and a lambda's `async`, Python's `not`, `and` and `or`, and assignments like `^=` and
//! `??=` (Language specification → Lexical structure → Operators and punctuation).
//!
//! Each word is an ordinary name in Laros, so it's read as an operator only where no valid code has
//! a name: before a value on its line, or between two. There it's one error, and where Laros has an
//! operator that means the same, the tree holds that one, so what stands around the word is read as
//! it was meant.

use laros_base::TextRange;
use laros_diagnostics::{Arg, Code, NoteId};

use crate::SyntaxKind;
use crate::parser::expr::{at_cleanup, atoms, lambda, pratt};
use crate::parser::{Checkpoint, CompletedMarker, Marker, Parser, note};

/// A word that stands before a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PrefixWord {
    /// `new Foo(1)`.
    New,
    /// `typeof c`.
    Typeof,
    /// `not c`.
    Not,
}

/// The word of [`PrefixWord`] at the cursor. Only what no name goes on with may follow: `not (a)` is
/// a call, and `not - 1` a subtraction.
pub(super) fn prefix_word_at(p: &mut Parser<'_>) -> Option<PrefixWord> {
    if !p.at(SyntaxKind::NAME) {
        return None;
    }
    let word = match p.current_text() {
        "new" => PrefixWord::New,
        "typeof" => PrefixWord::Typeof,
        "not" => PrefixWord::Not,
        _ => return None,
    };
    let next = p.nth(1);
    let starts_operand = match next {
        // `mount T x = new cleanup { … }` goes on after a value.
        SyntaxKind::NAME => !at_cleanup(p, 1),
        SyntaxKind::BANG => true,
        SyntaxKind::L_PAREN
        | SyntaxKind::L_BRACKET
        | SyntaxKind::L_BRACE
        | SyntaxKind::AT_BRACE
        | SyntaxKind::PLACEHOLDER => false,
        kind => atoms::is_primary_start(kind),
    };
    (starts_operand && !p.nth_break_before(1)).then_some(word)
}

/// A word read before its value, whose node holds both.
#[derive(Debug)]
pub(super) struct OpenPrefix {
    word: PrefixWord,
    at: TextRange,
    node: Option<Marker>,
    /// Where its value starts.
    operand: Checkpoint,
}

/// Takes `word`, at the cursor.
pub(super) fn bump_prefix_word(p: &mut Parser<'_>, word: PrefixWord) -> OpenPrefix {
    let at = p.current_range();
    let m = p.start();
    // `not c` is read as `!c`. `new` is a node of its own, so the call after it stays whole.
    p.bump_remap((word == PrefixWord::Not).then_some(SyntaxKind::BANG));
    let node = if word == PrefixWord::New {
        m.complete(p, SyntaxKind::ERROR);
        None
    } else {
        Some(m)
    };
    OpenPrefix {
        word,
        at,
        node,
        operand: p.checkpoint(),
    }
}

impl OpenPrefix {
    /// Whether the value after the word is all that binds tighter than `&&`, as after Python's
    /// `not`.
    pub(super) fn takes_comparison(&self) -> bool {
        self.word == PrefixWord::Not
    }

    /// Ends the word's node after `value`, the one read after it, and reports the word. A value that
    /// isn't there has an error of its own.
    pub(super) fn close(
        self,
        p: &mut Parser<'_>,
        value: Option<CompletedMarker>,
    ) -> Option<CompletedMarker> {
        if let (Some(value), Some(operand)) = (value, p.span_since(self.operand)) {
            self.report(p, value.kind(p), operand);
        }
        let Some(node) = self.node else {
            return value;
        };
        let kind = if self.word == PrefixWord::Not {
            SyntaxKind::PREFIX_EXPR
        } else {
            SyntaxKind::ERROR
        };
        Some(node.complete(p, kind))
    }

    /// Reports the word before `operand`, a node of `kind`.
    fn report(&self, p: &mut Parser<'_>, kind: SyntaxKind, operand: TextRange) {
        let quote = p.quote(operand);
        let is_compound = matches!(kind, SyntaxKind::BIN_EXPR | SyntaxKind::IS_EXPR);
        let (fix, replacement) = match self.word {
            PrefixWord::New => {
                let is_call = kind == SyntaxKind::CALL_EXPR;
                let call = Arg::Text(if is_call { "" } else { "()" }.into());
                (
                    Arg::Note(NoteId::CallTheClassName, [quote, call].into()),
                    None,
                )
            }
            PrefixWord::Typeof => {
                let fix = Arg::Note(NoteId::TestTheTypeWithIs, [quote].into());
                (fix, None)
            }
            PrefixWord::Not if is_compound => {
                (Arg::Note(NoteId::NotInParens, [quote].into()), None)
            }
            PrefixWord::Not => (write_instead("!"), Some("!")),
        };
        let args = [p.quote(self.at), fix];
        if let Some(replacement) = replacement {
            p.error_with_fix(Code::S149, self.at, args, replacement);
        } else {
            p.error_at(Code::S149, self.at, args);
        }
    }
}

/// Whether what stands at the cursor, where a statement or an arm's value starts, is one of these
/// words or a name with one after it, and no declaration, as `not c = 1` is.
pub(crate) fn at_foreign_word(p: &mut Parser<'_>) -> bool {
    if lambda::at_async_lambda(p) {
        return true;
    }
    if prefix_word_at(p).is_some() {
        return p.nth(2) != SyntaxKind::EQ || p.nth_break_before(2);
    }
    p.at(SyntaxKind::NAME) && !p.nth_break_before(1) && infix_word_at(p, 1).is_some()
}

/// The operator that the word at lookahead token `n`, straight after a value, stands for, or the
/// word itself as a `NAME` for `as`, which Laros has nothing for.
pub(super) fn infix_word_at(p: &mut Parser<'_>, n: usize) -> Option<SyntaxKind> {
    if p.nth(n) != SyntaxKind::NAME || p.nth_break_before(n + 1) {
        return None;
    }
    let next = p.nth(n + 1);
    let (operator, goes_on) = match p.nth_text(n) {
        "and" => (SyntaxKind::AMP_AMP, starts_right_side(next)),
        "or" => (SyntaxKind::PIPE_PIPE, starts_right_side(next)),
        "instanceof" => (SyntaxKind::KW_IS, next == SyntaxKind::NAME),
        "as" => {
            let starts_type = matches!(
                next,
                SyntaxKind::NAME
                    | SyntaxKind::KW_STRING
                    | SyntaxKind::KW_NUMBER
                    | SyntaxKind::KW_BOOLEAN
                    | SyntaxKind::KW_FUNCTION
                    | SyntaxKind::KW_VOID
                    | SyntaxKind::KW_NEVER
            );
            // `for names as n {` is a loop of Svelte's or PHP's, whose name is `n`.
            (SyntaxKind::NAME, starts_type && !p.in_bare_header())
        }
        _ => return None,
    };
    goes_on.then_some(operator)
}

fn starts_right_side(kind: SyntaxKind) -> bool {
    pratt::is_prefix_op(kind) || atoms::is_primary_start(kind)
}

/// Takes the word at the cursor, which stands for `operator`, as that token, and reports it.
pub(super) fn bump_infix_word(p: &mut Parser<'_>, operator: SyntaxKind) {
    let at = p.current_range();
    let laros = match operator {
        SyntaxKind::AMP_AMP => "&&",
        SyntaxKind::PIPE_PIPE => "||",
        _ => "is",
    };
    let args = [p.quote(at), write_instead(laros)];
    p.bump_remap(Some(operator));
    p.error_with_fix(Code::S149, at, args, laros);
}

fn write_instead(laros: &'static str) -> Arg {
    Arg::Note(NoteId::WriteInstead, [Arg::Text(laros.into())].into())
}

/// Whether an assignment's operator starts at lookahead token `n`: `=`, `+=` and the like, or one
/// that Laros has none of, as `^=`.
pub(crate) fn at_assign_op(p: &mut Parser<'_>, n: usize) -> bool {
    match p.nth(n) {
        SyntaxKind::EQ
        | SyntaxKind::PLUS_EQ
        | SyntaxKind::MINUS_EQ
        | SyntaxKind::STAR_EQ
        | SyntaxKind::SLASH_EQ
        | SyntaxKind::PERCENT_EQ
        | SyntaxKind::REFUSED_ASSIGN => true,
        _ => shift_assign_len(p, n).is_some(),
    }
}

/// How many tokens the `<<=`, `>>=` or `>>>=` at lookahead token `n` is. The lexer can't join them,
/// since a `>` may close type arguments.
fn shift_assign_len(p: &mut Parser<'_>, n: usize) -> Option<usize> {
    let mut touches = |at: usize, kind| p.nth(at) == kind && p.nth_is_contiguous_with_prev(at);
    if touches(n + 1, SyntaxKind::LT_EQ) {
        return (p.nth(n) == SyntaxKind::LT).then_some(2);
    }
    if !touches(n + 1, SyntaxKind::GT) {
        return None;
    }
    let len = if touches(n + 2, SyntaxKind::GT) { 4 } else { 3 };
    (touches(n + len - 1, SyntaxKind::EQ) && p.nth(n) == SyntaxKind::GT).then_some(len)
}

/// Takes the assignment's operator at the cursor, as one token, and gives back its text. One that
/// Laros has none of is reported.
pub(crate) fn bump_assign_op<'a>(p: &mut Parser<'a>) -> &'a str {
    let before = p.checkpoint();
    if let Some(len) = shift_assign_len(p, 0) {
        p.bump_joined(SyntaxKind::REFUSED_ASSIGN, len);
    } else if p.at(SyntaxKind::REFUSED_ASSIGN) {
        p.bump();
    } else {
        let op = p.current_text();
        p.bump();
        return op;
    }
    let Some(range) = p.span_since(before) else {
        return "=";
    };
    let op = &p.text()[range];
    let in_full = match op {
        "**=" => "math.pow(x, y)",
        "&=" => "math.bitAnd(x, y)",
        "|=" => "math.bitOr(x, y)",
        "^=" => "math.bitXor(x, y)",
        "<<=" => "math.shiftLeft(x, y)",
        ">>=" => "math.shiftRight(x, y)",
        ">>>=" => "math.shiftRightUnsigned(x, y)",
        "??=" => "x ?? y",
        "&&=" => "x && y",
        "||=" => "x || y",
        _ => "",
    };
    // `~=` is no language's assignment, and some languages' `!=`.
    let fix = if in_full.is_empty() {
        note(NoteId::CompareOrAssign)
    } else {
        Arg::Note(NoteId::AssignInFull, [Arg::Text(in_full.into())].into())
    };
    p.error_at(Code::S149, range, [p.quote(range), fix]);
    op
}
