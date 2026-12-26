//! Words of other languages that stand before a value, which Laros has none of (`S149`): JavaScript's
//! `new`, `typeof` and a lambda's `async`, and Python's `not` (Language specification → Lexical
//! structure → Operators and punctuation).
//!
//! Each word is an ordinary name in Laros, so it's read as an operator only where no valid code has
//! a name: before a value on its line. There it's one error, and where Laros has an operator that
//! means the same, the tree holds that one, so what stands around the word is read as it was meant.

use laros_base::TextRange;
use laros_diagnostics::{Arg, Code, NoteId, messages::S149, words::Place};

use crate::SyntaxKind;
use crate::parser::expr::called_class::without_new;
use crate::parser::expr::code_to_write::{
    code_in, needs_parens_behind_not, quote_code, write_form_in_advice,
};
use crate::parser::expr::foreign_infix::{follows_no_name, infix_word_at, write_instead};
use crate::parser::expr::new_by_target::{NewByTarget, new_by_target_at};
use crate::parser::expr::new_class::{ReplacedClass, replaced_class_at};
use crate::parser::expr::new_list::{NewList, new_list_at};
use crate::parser::expr::typeof_test::test_instead;
use crate::parser::expr::{at_cleanup, lambda};
use crate::parser::loop_text::{Tokens, opposite_in_laros};
use crate::parser::{Checkpoint, CompletedMarker, Marker, Parser};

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
    Class(ReplacedClass<'a>),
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
            Self::Class(class) => {
                let from = p.current_range().start();
                let value = class.parse(p);
                if let Some(span) = value.span(p) {
                    leave_gap_without_form(p, span);
                    // The `new` before a name that's looked up isn't in the value's node.
                    if from < span.start() {
                        leave_gap_without_form(p, TextRange::new(from, span.end()));
                    }
                }
                value
            }
            Self::List(list) => list.parse(p),
            Self::ByTarget(object) => object.parse(p),
        }
    }
}

/// Has all advice around `made`, an object of a class that Laros replaces, write a `…` for it, unless its own
/// error says what the code is: for a `new Date()` that depends on what it's for.
fn leave_gap_without_form(p: &mut Parser<'_>, made: TextRange) {
    let written = p.not_copied_in(made).first();
    if written.is_none_or(|part| part.at.start() != made.start()) {
        p.write_gap_in_advice(made);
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
        let with_blank = TextRange::new(at.start(), value.max(at.end()));
        p.write_form_in_advice(with_blank, at, "!");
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

/// Takes Rust's `&` or `&mut` at the cursor, before a value, as an error node. The lexer reported the `&` as
/// one between two values, since it can't tell the two apart.
pub(super) fn bump_borrow(p: &mut Parser<'_>) {
    let before = p.checkpoint();
    let node = p.start();
    p.bump();
    let sign = p.span_since(before);
    let is_mut = p.at(SyntaxKind::KW_MUT) && !p.current_break_before();
    if is_mut {
        p.bump();
    }
    node.complete(p, SyntaxKind::ERROR);
    let own = sign.and_then(|sign| p.error_since(before, Code::S159, sign));
    if let (Some(own), Some(at)) = (own, p.span_since(before)) {
        let word = if is_mut { "&mut" } else { "&" };
        p.replace_with_word(own, word, Place::Before, at);
        let value = p.current_range().start().max(at.end());
        p.write_form_in_advice(TextRange::new(at.start(), value), at, "");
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
        let is_compound = needs_parens_behind_not(kind);
        let (fix, replacement) = match self.word {
            PrefixWord::New => (without_new(p, kind, operand, self.operand), None),
            PrefixWord::Typeof => (test_instead(p, self.at, operand, kind), None),
            PrefixWord::Not if is_compound => (self.negated(p, operand), None),
            // The `...` has an error that writes all of `...not a` another way.
            PrefixWord::Not if self.is_spread(p) => (write_instead("!"), None),
            PrefixWord::Not => (write_instead("!"), Some("!")),
        };
        let message = S149 {
            word: p.quote(self.at),
            fix,
        };
        if let Some(replacement) = replacement {
            p.error_with_fix(message, self.at, replacement);
        } else {
            p.error_at(message, self.at);
        }
    }
}

impl OpenPrefix {
    /// Whether the word stands behind JavaScript's `...`.
    fn is_spread(&self, p: &Parser<'_>) -> bool {
        p.text()[..usize::from(self.at.start())]
            .trim_end()
            .ends_with("...")
    }

    /// The advice for this `not` before the test at `tested`: the opposite of one that Laros [writes
    /// another way](is_in_another_form), like `!l.has(a)` for `not a in l`, and any other in
    /// parentheses. All other advice writes it so too.
    fn negated(&self, p: &mut Parser<'_>, tested: TextRange) -> Arg {
        let opposite = if is_in_another_form(p, tested) {
            opposite_in_laros(Tokens::of(&p.pieces_in(tested.into())), |code| {
                p.takes_not(code)
            })
        } else {
            None
        };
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

/// Whether `code`, which was read, is a test that advice writes another form for.
fn is_in_another_form(p: &Parser<'_>, code: TextRange) -> bool {
    let first = p.not_copied_in(code).first();
    first.is_some_and(|first| first.at == code && first.instead.is_some())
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
