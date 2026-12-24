//! Operators of other languages between two values: words like `and`, `in` and `as`, signs like `<>`
//! and `?:`, and JavaScript's shifts and `|` (Language specification → Lexical structure → Operators
//! and punctuation).
//!
//! [`foreign_infix_at`] is the one place that tells whether one stands after a value. The operators,
//! the end of a statement and the start of one all ask it, so each is the same one error wherever a
//! value can go on. The tokens that only JavaScript has, like `===` and `&`, are the lexer's to tell.

use laros_base::{TextRange, TextSize};
use laros_diagnostics::{Arg, Code, NoteId};

use crate::SyntaxKind;
use crate::parser::expr::code_to_write::{
    code_in, operand_in, quote_code, quote_operand_at, write_form_in_advice,
};
use crate::parser::expr::pratt::{ReadExpr, binary, parse_right_side};
use crate::parser::expr::ternary::parse_ternary_after_type;
use crate::parser::expr::{at_line_without_type, atoms, pratt};
use crate::parser::foreign::laros_name_of;
use crate::parser::loop_text::Tokens;
use crate::parser::{CompletedMarker, Parser, decls, note};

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

    /// How tight one that Laros has nothing alike for binds: `|` as `||`'s neighbour `&&`, a shift
    /// as `+`, and the rest compare.
    pub(super) const fn binding_power(self) -> u8 {
        match self {
            Self::Bitwise(1) => 5,
            Self::Bitwise(_) => 11,
            _ => 9,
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
        has_right || (may_be_last && (ends_value(next) || pratt::is_infix_op(next)))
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
    pratt::is_prefix_op(kind) || atoms::is_primary_start(kind)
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

const fn starts_type(kind: SyntaxKind) -> bool {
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
        p.error_with_fix(Code::S149, at, [p.quote(at), write_instead(laros)], laros);
        p.write_in_advice(at, laros);
    }
    p.note_refused_operator();
}

pub(crate) fn write_instead(laros: &str) -> Arg {
    Arg::Note(NoteId::WriteInstead, [Arg::Text(laros.into())].into())
}

/// Reads the operator `op` at the cursor, which Laros has nothing alike for, and its right side.
pub(super) fn parse_unlike(p: &mut Parser<'_>, left: ReadExpr, op: ForeignInfix) -> ReadExpr {
    match op {
        ForeignInfix::Cast => parse_cast(p, left),
        ForeignInfix::Membership { negated } => parse_membership(p, left, negated),
        _ => parse_bitwise(p, left, op),
    }
}

/// Whether the type after `instanceof` or `as` stands at the cursor.
pub(super) fn at_type_after_word(p: &mut Parser<'_>) -> bool {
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
        p.error_at(Code::S149, word, [p.quote(word), fix]);
        p.write_in_advice(written, "");
    }
    let cast = cast.complete(p, SyntaxKind::ERROR);
    parse_ternary_after_type(p, cast)
}

/// `a in b` or `a not in b`: a `BIN_EXPR` with the words in an error node, so both sides are known
/// and what they give isn't.
fn parse_membership(p: &mut Parser<'_>, left: ReadExpr, negated: bool) -> ReadExpr {
    let value = left.whole.span(p);
    let test = left.whole.precede(p);
    let before = p.checkpoint();
    let words = p.start();
    p.bump();
    if negated {
        p.bump();
    }
    words.complete(p, SyntaxKind::ERROR);
    p.note_refused_operator();
    let op = p.span_since(before);
    let errors = p.recorded_errors();
    let right = parse_right_side(
        p,
        "in",
        ForeignInfix::Membership { negated }.binding_power(),
    );
    if let (Some(tested), Some(op)) = (value, op) {
        let value = quote_code(p, tested);
        let searched = right.and_then(|right| searched(p, right.whole, errors));
        let method = searched.and_then(|(_, kind)| method_of_literal(kind));
        let list = searched.map(|(list, kind)| quote_operand_at(p, list, kind));
        let whole = searched.map_or(op, |(list, _)| tested.cover(list));
        write_form_in_advice(p, whole, op, |p| {
            let (list, kind) = searched?;
            let not = if negated { "!" } else { "" };
            let [list, value] = [operand_in(p, list, kind), code_in(p, tested)];
            Some(format!("{not}{list}.{}({value})", method.unwrap_or("has")))
        });
        let method = method.map(|method| Arg::Text(method.into()));
        let fix = match (list, method, negated) {
            (Some(list), Some(method), false) => {
                Arg::Note(NoteId::TestTheLiteral, [list, method, value].into())
            }
            (Some(list), Some(method), true) => {
                Arg::Note(NoteId::TestTheLiteralForNone, [list, method, value].into())
            }
            (Some(list), None, false) => Arg::Note(NoteId::TestWhatHasIt, [list, value].into()),
            (Some(list), None, true) => Arg::Note(NoteId::TestThatNoneHas, [list, value].into()),
            (None, _, false) => Arg::Note(NoteId::TestWhatListHasIt, [value].into()),
            (None, _, true) => Arg::Note(NoteId::TestThatNoListHas, [value].into()),
        };
        p.error_at(Code::S149, op, [p.quote(op), fix]);
    }
    binary(test.complete(p, SyntaxKind::BIN_EXPR), right, None)
}

/// Where the value stands that an `in` searches, and what kind of value it is. That's `right`, read
/// since the error at `index`, without JavaScript's `? :` that was [read](super::ternary) as part of it.
fn searched(
    p: &Parser<'_>,
    right: CompletedMarker,
    index: usize,
) -> Option<(TextRange, SyntaxKind)> {
    /// More than a message shows, in bytes. A longer value isn't read again.
    const LONGEST: usize = 256;
    let all = right.span(p)?;
    let question = p.last_range_since(index, Code::S059);
    let list = question.and_then(|question| {
        let list = p.text()[TextRange::new(all.start(), question.start())].trim_end();
        let range = TextRange::at(all.start(), TextSize::of(list));
        // In brackets or in a string, the choice is only a part of the value.
        let is_whole = list.len() <= LONGEST && Tokens::of(&p.pieces_in(range.into())).is_closed();
        is_whole.then(|| (range, p.kind_of_inserted(list).unwrap_or(SyntaxKind::ERROR)))
    });
    Some(list.unwrap_or((all, right.kind(p))))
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

/// `a << b` or `a | b`, a function of `math` in Laros.
fn parse_bitwise(p: &mut Parser<'_>, left: ReadExpr, op: ForeignInfix) -> ReadExpr {
    let whole = left.whole.precede(p);
    let before = p.checkpoint();
    let (code, which) = match op {
        ForeignInfix::Bitwise(1) => {
            p.bump();
            (Code::S058, NoteId::Or)
        }
        ForeignInfix::Bitwise(3) => {
            p.bump_joined(SyntaxKind::REFUSED_USHR, 3);
            (Code::S057, NoteId::Shift)
        }
        _ => {
            let is_left = p.at(SyntaxKind::LT);
            let kind = if is_left {
                SyntaxKind::REFUSED_SHL
            } else {
                SyntaxKind::REFUSED_SHR
            };
            p.bump_joined(kind, 2);
            (Code::S057, NoteId::Shift)
        }
    };
    if let Some(range) = p.span_since(before) {
        report_bitwise(p, code, range, which);
    }
    p.note_refused_operator();
    let right = parse_right_side(p, "operator", op.binding_power());
    binary(whole.complete(p, SyntaxKind::BIN_EXPR), right, None)
}

fn report_bitwise(p: &mut Parser<'_>, code: Code, range: TextRange, which: NoteId) {
    p.error_at(code, range, [p.quote(range), note(which)]);
}
