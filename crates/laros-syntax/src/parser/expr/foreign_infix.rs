//! Operators of other languages between two values: words like `and`, `in` and `as`, signs like `<>`
//! and `?:`, and JavaScript's shifts and `|` (Language specification → Lexical structure → Operators
//! and punctuation).
//!
//! [`foreign_infix_at`] is the one place that tells whether one stands after a value. The operators,
//! the end of a statement and the start of one all ask it, so each is the same one error wherever a
//! value can go on. The tokens that only JavaScript has, like `===` and `&`, are the lexer's to tell.

use laros_diagnostics::{Arg, NoteId, messages::S149};

use crate::SyntaxKind;
use crate::lexer::refused::{Operand, code_of, operator_message};
use crate::parser::expr::code_to_write::{
    LEFT_OUT, code_in, operand_in, quote_code, quote_operand_at, write_form_in_advice,
};
use crate::parser::expr::pratt::{ReadExpr, binary, parse_right_side};
use crate::parser::expr::refused::{RefusedInfix, Side};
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
    /// `as`, which Laros has nothing for.
    Cast,
    /// `in` or `not in`, which Laros writes as a call.
    Membership { negated: bool },
    /// `<<`, `>>`, `>>>` or `|`, of so many tokens.
    Bitwise(usize),
}

impl ForeignInfix {
    /// The one of Laros's it stands for, if it has the same meaning.
    pub(super) const fn counterpart(self) -> Option<SyntaxKind> {
        match self {
            Self::Word(kind) | Self::Sign(kind) => Some(kind),
            Self::Cast | Self::Membership { .. } | Self::Bitwise(_) => None,
        }
    }

    /// How tight one that Laros has nothing alike for binds, [among Laros's](operators::binding_power).
    pub(super) const fn binding_power(self) -> u8 {
        match self {
            Self::Bitwise(1) => 6,
            Self::Bitwise(_) => 12,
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
        "as" => ForeignInfix::Cast,
        "in" => ForeignInfix::Membership { negated: false },
        "not" if is_not_in => ForeignInfix::Membership { negated: true },
        _ => return None,
    };
    let right = n + if is_not_in { 2 } else { 1 };
    let next = p.nth(right);
    // `for names as n {` is a loop of Svelte's or PHP's, whose name is `n`, and `for n in names {` one
    // of Python's. In `if n in names {` it's the operator.
    let may_name_item = matches!(word, ForeignInfix::Cast | ForeignInfix::Membership { .. });
    if may_name_item && p.in_bare_header() && !p.in_condition() {
        return None;
    }
    let line_ends = p.nth_break_before(right);
    let has_right = match word {
        ForeignInfix::Cast => starts_type(next),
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

/// Takes the word or the sign at the cursor, which stands for `operator`, as that token, and reports
/// it. All other advice writes Laros's.
pub(super) fn bump_as_counterpart(p: &mut Parser<'_>, operator: SyntaxKind) {
    let before = p.checkpoint();
    if p.at(SyntaxKind::NAME) {
        p.bump_remap(Some(operator));
    } else {
        p.bump_joined(operator, 2);
    }
    let laros = match operator {
        SyntaxKind::AMP_AMP => "&&",
        SyntaxKind::PIPE_PIPE => "||",
        SyntaxKind::BANG_EQ => "!=",
        SyntaxKind::QUESTION_QUESTION => "??",
        _ => "is",
    };
    if let Some(at) = p.span_since(before) {
        p.error_with_fix(
            S149 {
                word: p.quote(at),
                fix: write_instead(laros),
            },
            at,
            laros,
        );
        p.write_in_advice(at, laros);
    }
}

pub(crate) fn write_instead(laros: &str) -> Arg {
    Arg::Note(NoteId::WriteInstead, [Arg::Text(laros.into())].into())
}

/// Reads the operator `op` at the cursor, which Laros has nothing alike for, and its right side.
pub(super) fn parse_unlike(p: &mut Parser<'_>, left: ReadExpr, op: ForeignInfix) -> ReadExpr {
    match op {
        ForeignInfix::Cast => parse_cast(p, left),
        ForeignInfix::Membership { negated } => {
            parse_membership(p, left, negated, 1 + usize::from(negated))
        }
        _ => parse_bitwise(p, left, op),
    }
}

/// Whether the type after `instanceof` or `as` stands at the cursor.
fn at_type_after_word(p: &mut Parser<'_>) -> bool {
    !at_line_without_type(p) && starts_type(p.current())
}

/// `c as T`: what the value would be is unknown, so the whole is an error node.
fn parse_cast(p: &mut Parser<'_>, left: ReadExpr) -> ReadExpr {
    let cast = left.whole.precede(p);
    let (word, before) = (p.current_range(), p.checkpoint());
    p.bump(); // `as`
    // The advice quotes the type with the word, on one line. So where the line ends between them,
    // the type is missing, and what stands below is whole.
    let line_ends = p.current_break_before() && !p.goes_on_over_lines();
    if !line_ends && at_type_after_word(p) {
        decls::parse_tested_type(p);
    }
    if let Some(written) = p.span_since(before) {
        let fix = Arg::Note(NoteId::NoCast, [p.quote(written)].into());
        p.error_at(
            S149 {
                word: p.quote(word),
                fix,
            },
            word,
        );
        p.write_form_in_advice(written, word, "");
    }
    ReadExpr::ending_with_type(cast.complete(p, SyntaxKind::ERROR))
}

/// `a in b` or `a not in b`, whose operator is that many `words`: a `BIN_EXPR` with the words in an error
/// node, so both sides are known and what they give isn't.
pub(super) fn parse_membership(
    p: &mut Parser<'_>,
    left: ReadExpr,
    negated: bool,
    words: usize,
) -> ReadExpr {
    let value = left.whole.span(p);
    let test = left.whole.precede(p);
    let before = p.checkpoint();
    let operator = p.start();
    for _ in 0..words {
        p.bump();
    }
    operator.complete(p, SyntaxKind::ERROR);
    let op = p.span_since(before);
    let right = parse_right_side(
        p,
        "in",
        ForeignInfix::Membership { negated }.binding_power(),
    );
    if let (Some(tested), Some(op)) = (value, op) {
        let value = quote_code(p, tested);
        let searched = right.and_then(|right| Some((right.whole.span(p)?, right.whole.kind(p))));
        let method = searched.and_then(|(_, kind)| method_of_literal(kind));
        let whole = searched.map_or(op, |(list, _)| tested.cover(list));
        write_form_in_advice(p, whole, op, |p| {
            let (list, kind) = searched?;
            let not = if negated { "!" } else { "" };
            let [list, value] = [operand_in(p, list, kind), code_in(p, tested)];
            Some(format!("{not}{list}.{}({value})", method.unwrap_or("has")))
        });
        let list = match searched {
            Some((list, kind)) => quote_operand_at(p, list, kind),
            None => Arg::Text(LEFT_OUT.into()),
        };
        let fix = if let Some(method) = method {
            let parts = [list, Arg::Text(method.into()), value];
            let note = if negated {
                NoteId::TestTheLiteralForNone
            } else {
                NoteId::TestTheLiteral
            };
            Arg::Note(note, parts.into())
        } else {
            let note = if negated {
                NoteId::TestThatNoneHas
            } else {
                NoteId::TestWhatHasIt
            };
            Arg::Note(note, [list, value].into())
        };
        p.error_at(
            S149 {
                word: p.quote(op),
                fix,
            },
            op,
        );
    }
    binary(test.complete(p, SyntaxKind::BIN_EXPR), right, None)
}

/// The method that searches a value of `kind`, when that's a literal: of a list or of a text. Any other
/// value may be either.
const fn method_of_literal(kind: SyntaxKind) -> Option<&'static str> {
    match kind {
        SyntaxKind::LIST_EXPR => Some("has"),
        SyntaxKind::STRING_EXPR => Some("includes"),
        _ => None,
    }
}

/// `a << b` or `a | b`, a function of `math` in Laros. Its own tokens aren't the lexer's to tell, so it's
/// reported here.
fn parse_bitwise(p: &mut Parser<'_>, left: ReadExpr, infix: ForeignInfix) -> ReadExpr {
    let op = match infix {
        ForeignInfix::Bitwise(1) => SyntaxKind::PIPE,
        ForeignInfix::Bitwise(3) => SyntaxKind::REFUSED_USHR,
        _ if p.at(SyntaxKind::LT) => SyntaxKind::REFUSED_SHL,
        _ => SyntaxKind::REFUSED_SHR,
    };
    let side = Side::of(p, left);
    let whole = left.whole.precede(p);
    let before = p.checkpoint();
    match infix {
        ForeignInfix::Bitwise(tokens) if tokens > 1 => p.bump_joined(op, tokens),
        _ => p.bump(),
    }
    let refused = p.span_since(before).zip(side).map(|(at, side)| {
        if code_of(op).is_some() {
            p.error_at(operator_message(op, p.quote(at), &Operand::default()), at);
        }
        RefusedInfix::read(p, op, at, side)
    });
    let right = parse_right_side(p, "operator", infix.binding_power());
    if let Some(refused) = refused {
        refused.write_out(p, right);
    }
    binary(whole.complete(p, SyntaxKind::BIN_EXPR), right, None)
}
