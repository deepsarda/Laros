//! Words of other languages that stand before a value, and their assignments, which Laros has none
//! of (`S149`): JavaScript's `new`, `typeof` and a lambda's `async`, Python's `not`, and `^=` and
//! `??=` (Language specification → Lexical structure → Operators and punctuation).
//!
//! Each word is an ordinary name in Laros, so it's read as an operator only where no valid code has
//! a name: before a value on its line. There it's one error, and where Laros has an operator that
//! means the same, the tree holds that one, so what stands around the word is read as it was meant.

use laros_base::TextRange;
use laros_diagnostics::{Arg, Code, NoteId};

use crate::SyntaxKind;
use crate::parser::ahead::code_at;
use crate::parser::expr::called_class::{before_question, without_new};
use crate::parser::expr::code_to_write::{
    code_in, needs_parens_behind_not, quote_code, write_form_in_advice,
};
use crate::parser::expr::foreign_infix::{follows_no_name, infix_word_at, write_instead};
use crate::parser::expr::new_by_target::{NewByTarget, new_by_target_at};
use crate::parser::expr::new_class::{ReplacedClass, replaced_class_at};
use crate::parser::expr::new_list::{NewList, new_list_at};
use crate::parser::expr::pratt::op_display;
use crate::parser::expr::{at_cleanup, lambda, quote_operand};
use crate::parser::loop_text::{Tokens, opposite_in_laros};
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
        kind => follows_no_name(kind),
    };
    (starts_operand && !p.nth_break_before(1)).then_some(word)
}

/// What the `new` at the cursor makes, where Laros writes more than the word another way.
#[derive(Debug)]
pub(super) enum NewValue<'a> {
    /// A class that Laros has something else for.
    Class(ReplacedClass),
    /// A list or a set with its items in braces.
    List(NewList),
    /// An object whose class stands before its name.
    ByTarget(NewByTarget<'a>),
}

/// The [value](NewValue) that starts with a `new` at the cursor, if one does.
pub(super) fn new_value_at<'a>(p: &mut Parser<'a>) -> Option<NewValue<'a>> {
    if !p.at_contextual_kw("new") {
        return None;
    }
    if let Some(list) = new_list_at(p) {
        Some(NewValue::List(list))
    } else if let Some(object) = new_by_target_at(p) {
        Some(NewValue::ByTarget(object))
    } else {
        replaced_class_at(p).map(NewValue::Class)
    }
}

impl NewValue<'_> {
    /// Reads the `new` at the cursor, what it makes, and what goes on after that.
    pub(super) fn parse(self, p: &mut Parser<'_>) -> CompletedMarker {
        match self {
            Self::Class(class) => class.parse(p),
            Self::List(list) => list.parse(p),
            Self::ByTarget(object) => object.parse(p),
        }
    }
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
    if word == PrefixWord::Not {
        // With the blank behind it, which the `!` doesn't need.
        let value = p.current_range().start();
        p.write_in_advice(TextRange::new(at.start(), value.max(at.end())), "!");
    }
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

    pub(super) fn is_new(&self) -> bool {
        self.word == PrefixWord::New
    }

    /// Ends the word's node after `value`, the one read after it, and reports the word. A value that
    /// isn't there has an error of its own.
    pub(super) fn close(
        self,
        p: &mut Parser<'_>,
        value: Option<CompletedMarker>,
    ) -> Option<CompletedMarker> {
        if let (Some(value), Some(operand)) = (value, p.span_since(self.operand)) {
            self.report(p, value, operand);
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

    /// Reports the word before `value`, which stands at `operand`.
    fn report(&self, p: &mut Parser<'_>, value: CompletedMarker, operand: TextRange) {
        let kind = value.kind(p);
        let quote = quote_code(p, operand);
        let is_compound = needs_parens_behind_not(kind);
        let (fix, replacement) = match self.word {
            PrefixWord::New => (without_new(p, kind, operand, self.operand), None),
            PrefixWord::Typeof => {
                // JavaScript's `typeof a ? b : c` tests `a`.
                let value = if kind == SyntaxKind::ERROR {
                    let tested = before_question(p, operand);
                    quote_code(p, tested)
                } else {
                    quote_operand(p, value).unwrap_or(quote)
                };
                (Arg::Note(NoteId::TestTheTypeWithIs, [value].into()), None)
            }
            PrefixWord::Not if is_compound => (self.negated(p, operand), None),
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

impl OpenPrefix {
    /// The advice for this `not` before the test at `tested`: the opposite of one that Laros [writes
    /// another way](test_in_another_form), like `!l.has(a)` for `not a in l`, and any other in
    /// parentheses. All other advice writes it so too.
    fn negated(&self, p: &mut Parser<'_>, tested: TextRange) -> Arg {
        let other_form = test_in_another_form(p, tested);
        let tested = other_form.unwrap_or(tested);
        let opposite = other_form.and_then(|test| {
            opposite_in_laros(Tokens::of(&p.pieces_in(test.into())), |code| {
                p.takes_not(code)
            })
        });
        let code = match &opposite {
            Some(opposite) => opposite.code.clone(),
            None => format!("!({})", code_in(p, tested)),
        };
        write_form_in_advice(p, self.at.cover(tested), self.at, |_| Some(code));
        match opposite {
            Some(opposite) => {
                opposite.with_texts(&opposite.code, NoteId::WriteIt, NoteId::WriteItOrInAText)
            }
            None => Arg::Note(NoteId::NotInParens, [quote_code(p, tested)].into()),
        }
    }
}

/// The test at the start of `code`, which was read, where advice writes another form for it and it's all
/// there is, but for a `?` behind it that goes on with it, `a in l ? b : c`.
fn test_in_another_form(p: &mut Parser<'_>, code: TextRange) -> Option<TextRange> {
    let first = p.not_copied_in(code).first()?;
    let test = first.at;
    let is_form = test.start() == code.start() && first.instead.is_some();
    let is_all =
        test.end() == code.end() || code_at(p, test.end().into()).kind == SyntaxKind::QUESTION;
    (is_form && is_all).then_some(test)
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

/// An assignment's operator, as one token.
#[derive(Debug, Clone, Copy)]
pub(super) struct AssignOp<'a> {
    pub(super) text: &'a str,
    /// Where it stands.
    pub(super) range: Option<TextRange>,
    /// Whether Laros has none of it, which is [still to be reported](refuse_assign_op).
    pub(super) is_refused: bool,
}

/// How the value that an assignment like `x += y` gives `x` is worked out from `x` and `y`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Operation {
    /// By this operator between them.
    Operator(SyntaxKind),
    /// By a call of this function with both.
    Function(&'static str),
}

impl AssignOp<'_> {
    /// `None` for `=` and `:=`, which work nothing out, and for `~=`, which is no language's
    /// assignment.
    pub(super) fn operation(self) -> Option<Operation> {
        Some(match self.text {
            "+=" => Operation::Operator(SyntaxKind::PLUS),
            "-=" => Operation::Operator(SyntaxKind::MINUS),
            "*=" => Operation::Operator(SyntaxKind::STAR),
            "/=" => Operation::Operator(SyntaxKind::SLASH),
            "%=" => Operation::Operator(SyntaxKind::PERCENT),
            "??=" => Operation::Operator(SyntaxKind::QUESTION_QUESTION),
            "&&=" => Operation::Operator(SyntaxKind::AMP_AMP),
            "||=" => Operation::Operator(SyntaxKind::PIPE_PIPE),
            "**=" => Operation::Function("math.pow"),
            "&=" => Operation::Function("math.bitAnd"),
            "|=" => Operation::Function("math.bitOr"),
            "^=" => Operation::Function("math.bitXor"),
            "<<=" => Operation::Function("math.shiftLeft"),
            ">>=" => Operation::Function("math.shiftRight"),
            ">>>=" => Operation::Function("math.shiftRightUnsigned"),
            _ => return None,
        })
    }
}

/// Takes the assignment's operator at the cursor, as one token, and gives back its text. One that
/// Laros has none of is reported.
pub(crate) fn bump_assign_op<'a>(p: &mut Parser<'a>) -> &'a str {
    let op = take_assign_op(p);
    refuse_assign_op(p, op);
    op.text
}

/// [`bump_assign_op`], which leaves the report to the caller.
pub(super) fn take_assign_op<'a>(p: &mut Parser<'a>) -> AssignOp<'a> {
    let before = p.checkpoint();
    let shift = shift_assign_len(p, 0);
    let is_refused = shift.is_some() || p.at(SyntaxKind::REFUSED_ASSIGN);
    let first = p.current_text();
    if let Some(len) = shift {
        p.bump_joined(SyntaxKind::REFUSED_ASSIGN, len);
    } else {
        p.bump();
    }
    if is_refused {
        p.note_refused_operator();
    }
    let range = p.span_since(before);
    AssignOp {
        text: range.map_or(first, |range| &p.text()[range]),
        range,
        is_refused,
    }
}

/// Reports `op`, if Laros has none of it.
pub(super) fn refuse_assign_op(p: &mut Parser<'_>, op: AssignOp<'_>) {
    let Some(range) = op.range.filter(|_| op.is_refused) else {
        return;
    };
    let in_full = match op.operation() {
        Some(Operation::Operator(operator)) => Some(format!("x {} y", op_display(operator))),
        Some(Operation::Function(function)) => Some(format!("{function}(x, y)")),
        None => None,
    };
    let fix = match in_full {
        Some(in_full) => Arg::Note(NoteId::AssignInFull, [Arg::Text(in_full.into())].into()),
        // `~=` is some languages' `!=`.
        None => note(NoteId::CompareOrAssign),
    };
    p.error_at(Code::S149, range, [p.quote(range), fix]);
}
