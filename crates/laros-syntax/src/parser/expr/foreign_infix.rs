//! Operators of other languages between two values: words like `and`, `in` and `as`, signs like `<>`,
//! `?:` and `..`, and JavaScript's shifts and `|` (Language specification → Lexical structure → Operators
//! and punctuation).
//!
//! [`foreign_infix_at`] is the one place that tells whether one stands after a value. The operators,
//! the end of a statement and the start of one all ask it, so each is the same one error wherever a
//! value can go on. The tokens that only JavaScript has, like `===` and `&`, are the lexer's to tell.

use laros_diagnostics::{Arg, NoteId, words::Place};

use crate::SyntaxKind;
use crate::parser::expr::pratt::{ReadExpr, binary, parse_right_side};
use crate::parser::expr::{at_line_without_type, atoms, operators};
use crate::parser::foreign::laros_name_of;
use crate::parser::{Parser, decls};

/// An operator of another language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ForeignInfix {
    /// `and`, `or` or `instanceof`: the word stands for this operator of Laros's.
    Word(SyntaxKind),
    /// `<>` or `?:`, two tokens that stand for this operator.
    Sign(SyntaxKind),
    /// `as` or `satisfies`, which has a type on its right.
    OfType,
    /// `in` or `not in`, which Laros writes as a call.
    Membership { negated: bool },
    /// `<<`, `>>`, `>>>` or `|`, of so many tokens.
    Bitwise(usize),
    /// `..` or `..=`, of so many tokens.
    Range(usize),
}

impl ForeignInfix {
    /// The one of Laros's it stands for, if it has the same meaning.
    pub(super) const fn counterpart(self) -> Option<SyntaxKind> {
        match self {
            Self::Word(kind) | Self::Sign(kind) => Some(kind),
            Self::OfType | Self::Membership { .. } | Self::Bitwise(_) | Self::Range(_) => None,
        }
    }

    /// How tight one that Laros has nothing alike for binds, [among Laros's](operators::binding_power).
    pub(super) const fn binding_power(self) -> u8 {
        match self {
            Self::Bitwise(1) => 6,
            Self::Bitwise(_) | Self::Range(_) => 12,
            _ => 11,
        }
    }
}

/// The operator of another language at the cursor, straight after a value.
pub(super) fn foreign_infix_at(p: &mut Parser<'_>) -> Option<ForeignInfix> {
    match p.current() {
        SyntaxKind::NAME => word_at(p, 0, true),
        SyntaxKind::LT if at_not_equal(p) => Some(ForeignInfix::Sign(SyntaxKind::BANG_EQ)),
        SyntaxKind::LT if touches(p, 1, SyntaxKind::LT) => Some(ForeignInfix::Bitwise(2)),
        SyntaxKind::GT if touches(p, 1, SyntaxKind::GT) => {
            let is_unsigned = touches(p, 2, SyntaxKind::GT);
            Some(ForeignInfix::Bitwise(if is_unsigned { 3 } else { 2 }))
        }
        SyntaxKind::PIPE => Some(ForeignInfix::Bitwise(1)),
        SyntaxKind::DOT if touches(p, 1, SyntaxKind::DOT) => {
            let has_end = touches(p, 2, SyntaxKind::EQ);
            Some(ForeignInfix::Range(if has_end { 3 } else { 2 }))
        }
        SyntaxKind::QUESTION if at_elvis(p) => {
            Some(ForeignInfix::Sign(SyntaxKind::QUESTION_QUESTION))
        }
        _ => None,
    }
}

/// The word of another language's operator at lookahead token `n`, straight after a name on its
/// line, or `None` where the name may be a type and the word what it declares.
pub(super) fn infix_word_at(p: &mut Parser<'_>, n: usize) -> Option<ForeignInfix> {
    // A line that ends with the word is a declaration still being typed where the first word may
    // start one, as in `Todo in`, `int in` and `let in`.
    let may_be_last = n == 1 && p.at(SyntaxKind::NAME) && {
        let first = p.current_text();
        first.starts_with(char::is_lowercase)
            && !matches!(first, "let" | "const" | "var")
            && laros_name_of(first).is_none()
    };
    word_at(p, n, may_be_last)
}

/// Whether the word at lookahead token `n`, straight after a name on its line, is one of these.
pub(crate) fn is_infix_word(p: &mut Parser<'_>, n: usize) -> bool {
    infix_word_at(p, n).is_some()
}

/// The word at lookahead token `n`, after a value. Each is an ordinary name in Laros, so it's one
/// only where no name can stand.
///
/// On the value's line that's before what starts another value, and, if the word `may_be_last`, where
/// the line or what holds the value ends after it, or another operator stands there: the right side
/// may stand below, or be missing. At a line's start it's only before what no name goes on with, since
/// `in(a)` and `and - 1` are whole lines.
fn word_at(p: &mut Parser<'_>, n: usize, may_be_last: bool) -> Option<ForeignInfix> {
    if p.nth(n) != SyntaxKind::NAME || (n == 0 && p.after_tag()) {
        return None;
    }
    let is_not_in = p.nth_is_contextual_kw(n, "not")
        && p.nth_is_contextual_kw(n + 1, "in")
        && !p.nth_break_before(n + 1);
    let word = match p.nth_text(n) {
        "and" => ForeignInfix::Word(SyntaxKind::AMP_AMP),
        "or" => ForeignInfix::Word(SyntaxKind::PIPE_PIPE),
        "instanceof" => ForeignInfix::Word(SyntaxKind::KW_IS),
        "as" | "satisfies" => ForeignInfix::OfType,
        "in" => ForeignInfix::Membership { negated: false },
        "not" if is_not_in => ForeignInfix::Membership { negated: true },
        _ => return None,
    };
    let right = n + if is_not_in { 2 } else { 1 };
    let next = p.nth(right);
    // `for names as n {` is a loop of Svelte's or PHP's, whose name is `n`, and `for n in names {` one
    // of Python's. In `if n in names {` it's the operator.
    let may_name_item = matches!(word, ForeignInfix::OfType | ForeignInfix::Membership { .. });
    if may_name_item && p.in_bare_header() && !p.in_condition() {
        return None;
    }
    let line_ends = p.nth_break_before(right);
    let has_right = match word {
        ForeignInfix::OfType => starts_type(next),
        ForeignInfix::Word(SyntaxKind::KW_IS) => next == SyntaxKind::NAME,
        _ => starts_right_side(next),
    };
    let told = if p.nth_break_before(n) {
        has_right && !line_ends && follows_no_name(next)
    } else if line_ends {
        may_be_last
    } else {
        has_right || (may_be_last && (ends_value(next) || operators::is_infix_op(next)))
    };
    told.then_some(word)
}

/// Whether a token of `kind` ends what holds a value, or parts the value from the next.
pub(super) const fn ends_value(kind: SyntaxKind) -> bool {
    matches!(
        kind,
        SyntaxKind::R_PAREN
            | SyntaxKind::R_BRACKET
            | SyntaxKind::R_BRACE
            | SyntaxKind::COMMA
            | SyntaxKind::SEMI
            | SyntaxKind::KW_ELSE
            | SyntaxKind::EOF
    )
}

/// Whether a `<>` stands at the cursor that compares. `f<>(1)` lacks its type arguments, and at a
/// line's start `<>text` is a tag without its name.
pub(super) fn at_not_equal(p: &mut Parser<'_>) -> bool {
    if !p.at(SyntaxKind::LT) || !touches(p, 1, SyntaxKind::GT) {
        return false;
    }
    let right_touches = p.nth_is_contiguous_with_prev(2);
    if p.current_break_before() {
        return !right_touches && !p.nth_break_before(2);
    }
    !p.after_tag()
        && (p.blank_before_current() || p.nth(2) != SyntaxKind::L_PAREN || !right_touches)
}

/// Whether a `?:` stands at the cursor. In a map's key that is the `?` of the key and its `:`, unless
/// no value follows and a blank stands before it, as no `?` of Laros's has: `{ a ?: }`.
pub(super) fn at_elvis(p: &mut Parser<'_>) -> bool {
    p.at(SyntaxKind::QUESTION)
        && touches(p, 1, SyntaxKind::COLON)
        && (!p.in_map_key() || (p.blank_before_current() && ends_value(p.nth(2))))
}

/// Whether lookahead token `n` is of `kind`, and touches the one before it.
fn touches(p: &mut Parser<'_>, n: usize, kind: SyntaxKind) -> bool {
    p.nth(n) == kind && p.nth_is_contiguous_with_prev(n)
}

pub(super) fn starts_right_side(kind: SyntaxKind) -> bool {
    operators::is_prefix_op(kind) || atoms::is_primary_start(kind)
}

/// Whether a token of `kind` starts a value and goes on with no name before it.
pub(super) const fn follows_no_name(kind: SyntaxKind) -> bool {
    match kind {
        SyntaxKind::L_PAREN
        | SyntaxKind::L_BRACKET
        | SyntaxKind::L_BRACE
        | SyntaxKind::AT_BRACE
        | SyntaxKind::PLACEHOLDER => false,
        SyntaxKind::BANG => true,
        kind => atoms::is_primary_start(kind),
    }
}

pub(super) const fn starts_type(kind: SyntaxKind) -> bool {
    matches!(
        kind,
        SyntaxKind::NAME
            | SyntaxKind::KW_STRING
            | SyntaxKind::KW_NUMBER
            | SyntaxKind::KW_BOOLEAN
            | SyntaxKind::KW_FUNCTION
            | SyntaxKind::KW_VOID
            | SyntaxKind::KW_NEVER
    )
}

/// Takes the word or the sign at the cursor, which stands for `operator`, as that token, with its error.
pub(super) fn bump_as_counterpart(p: &mut Parser<'_>, operator: SyntaxKind) {
    let before = p.checkpoint();
    if p.at(SyntaxKind::NAME) {
        p.bump_remap(Some(operator));
    } else {
        p.bump_joined(operator, 2);
    }
    if let Some(at) = p.span_since(before) {
        p.error_of_word(&p.text()[at], Place::Between, at);
    }
}

pub(crate) fn write_instead(laros: &str) -> Arg {
    Arg::Note(NoteId::WriteInstead, [Arg::Text(laros.into())].into())
}

/// Reads the operator `op` at the cursor, which Laros has nothing alike for, and its right side.
pub(super) fn parse_unlike(p: &mut Parser<'_>, left: ReadExpr, op: ForeignInfix) -> ReadExpr {
    match op {
        ForeignInfix::OfType => parse_type_after_value(p, left),
        ForeignInfix::Membership { negated } => {
            parse_membership(p, left, negated, 1 + usize::from(negated))
        }
        ForeignInfix::Range(2) => parse_unknown(p, left, op, "..", 2),
        ForeignInfix::Range(signs) => parse_unknown(p, left, op, "..=", signs),
        _ => parse_bitwise(p, left, op),
    }
}

/// `c as T`: what the value would be is unknown, so the whole is an error node.
fn parse_type_after_value(p: &mut Parser<'_>, left: ReadExpr) -> ReadExpr {
    let whole = left.whole.precede(p);
    let (word, at) = (p.current_text(), p.current_range());
    p.error_of_word(word, Place::Between, at);
    p.bump();
    // Where the line ends behind the word, the type is missing, and what stands below is whole.
    let line_ends = p.current_break_before() && !p.goes_on_over_lines();
    if !line_ends && !at_line_without_type(p) && starts_type(p.current()) {
        decls::parse_tested_type(p);
    }
    ReadExpr::operand(whole.complete(p, SyntaxKind::ERROR))
}

/// `a in b` or `a not in b`, whose operator is that many `words`.
pub(super) fn parse_membership(
    p: &mut Parser<'_>,
    left: ReadExpr,
    negated: bool,
    words: usize,
) -> ReadExpr {
    let word = if negated { "not in" } else { "in" };
    parse_unknown(p, left, ForeignInfix::Membership { negated }, word, words)
}

/// `op` at the cursor, `written` in the table of words and that many `tokens` long, with its right side: a
/// `BIN_EXPR` with the operator in an error node, so both sides are known and what they give isn't.
fn parse_unknown(
    p: &mut Parser<'_>,
    left: ReadExpr,
    op: ForeignInfix,
    written: &str,
    tokens: usize,
) -> ReadExpr {
    let whole = left.whole.precede(p);
    let before = p.checkpoint();
    let operator = p.start();
    for _ in 0..tokens {
        p.bump();
    }
    operator.complete(p, SyntaxKind::ERROR);
    if let Some(at) = p.span_since(before) {
        p.error_of_word(written, Place::Between, at);
    }
    let right = parse_right_side(p, written, op.binding_power());
    binary(whole.complete(p, SyntaxKind::BIN_EXPR), right, None)
}

/// `a << b` or `a | b`, a function of `math` in Laros. Its own tokens aren't the lexer's to tell, so it's
/// reported here.
fn parse_bitwise(p: &mut Parser<'_>, left: ReadExpr, infix: ForeignInfix) -> ReadExpr {
    let (op, word) = match infix {
        ForeignInfix::Bitwise(1) => (SyntaxKind::PIPE, "|"),
        ForeignInfix::Bitwise(3) => (SyntaxKind::REFUSED_USHR, ">>>"),
        _ if p.at(SyntaxKind::LT) => (SyntaxKind::REFUSED_SHL, "<<"),
        _ => (SyntaxKind::REFUSED_SHR, ">>"),
    };
    let whole = left.whole.precede(p);
    let before = p.checkpoint();
    p.bump_joined(op, word.len());
    if let Some(at) = p.span_since(before) {
        p.error_of_word(word, Place::Between, at);
    }
    let right = parse_right_side(p, "operator", infix.binding_power());
    let whole = whole.complete(p, SyntaxKind::BIN_EXPR);
    binary(whole, right, None)
}
