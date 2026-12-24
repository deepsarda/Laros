//! A value or a block that ends right before a word: one that goes on with it, like `else`,
//! `cleanup` and `is`, or one that starts the next statement, arm, field or declaration, like
//! `mock`, `mount` and `record`. Most of these words are ordinary names wherever they aren't
//! keywords (Language specification → Lexical structure → Keywords → Contextual keywords), so
//! only where the value ends tells which one a word is.

use super::Writer;
use super::statements::{Arms, Ctx};
use crate::fuzz::smooth_words::{CONTEXTUAL_WORDS, TEST_WORDS};

/// How a value ends, right before the word.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum End {
    /// In a name, a literal, a `)` or a `]`.
    Plain,
    /// In the `?` that passes an error up.
    QuestionMark,
    /// In the `}` of a `match`, an `if`, a record, a map or a timer.
    Brace,
    Element,
    /// In the value, or the assignment, that's a lambda's body.
    Lambda,
    /// In the block that's a lambda's body.
    LambdaBlock,
}

/// Each end, and twice the two that come up least on their own.
const ENDS: [End; 8] = [
    End::Plain,
    End::QuestionMark,
    End::Brace,
    End::Element,
    End::Lambda,
    End::Lambda,
    End::LambdaBlock,
    End::LambdaBlock,
];

impl Writer<'_> {
    /// A word that's a keyword elsewhere, as a name. In a test, `assert`, `mock` and `provide` are
    /// never names (Statements → Statements in a test, rule 1).
    pub(super) fn contextual_name(&mut self) -> &'static str {
        loop {
            let word = self.pick(CONTEXTUAL_WORDS);
            if !(self.in_test && TEST_WORDS.contains(&word)) {
                return word;
            }
        }
    }

    /// A name where one is declared, or stands after a `.` or before a `:`: now and then a word
    /// that's a keyword elsewhere.
    pub(super) fn any_name(&mut self) -> &'static str {
        if self.rng.one_in(8) {
            self.contextual_name()
        } else {
            self.value_name()
        }
    }

    /// A value that ends in any of the ways one can.
    pub(super) fn value_before_a_word(&mut self, depth: u32) {
        let end = *self.rng.pick(&ENDS);
        self.value_ending(depth, end);
    }

    /// A value, where one is expected, whose last token is `end`'s.
    fn value_ending(&mut self, depth: u32, end: End) {
        let depth = depth.min(2);
        match end {
            End::Plain => self.plain_value(depth),
            End::QuestionMark => {
                let start = self.pick(&["", "", "await ", "x."]);
                self.text(start);
                self.call_with_a_question_mark(depth);
            }
            End::Brace => match self.rng.below(5) {
                0 => self.match_expr(depth, Arms::Values),
                1 => {
                    self.text("if ");
                    self.condition(depth);
                    self.value_block(depth);
                    self.space_or_line_before_else();
                    self.text("else ");
                    self.value_block(depth);
                }
                2 => self.record_literal(depth),
                3 => self.map(depth),
                _ => self.timer(depth),
            },
            End::Element => self.element(depth),
            End::Lambda => {
                self.lambda_head();
                match self.rng.below(5) {
                    0 => {
                        let name = self.value_name();
                        self.text(name);
                        self.text(" = ");
                        self.plain_value(depth);
                    }
                    1 => self.element(depth),
                    2 => self.call_with_a_question_mark(depth),
                    _ => self.plain_value(depth),
                }
            }
            End::LambdaBlock => {
                self.lambda_head();
                self.function_block(depth);
            }
        }
    }

    fn plain_value(&mut self, depth: u32) {
        match self.rng.below(8) {
            0 | 1 => {
                let name = self.value_name();
                self.text(name);
            }
            2 | 3 => {
                let number = self.number();
                self.text(number);
            }
            4 => self.string_literal(0),
            5 => self.list(depth.min(1)),
            6 => {
                let name = self.value_name();
                self.text(name);
                self.text(" is ");
                self.ty_with_no_question_mark(1);
            }
            _ => self.plain_call(depth),
        }
    }

    fn plain_call(&mut self, depth: u32) {
        let name = self.value_name();
        self.text(name);
        self.args(depth.min(1));
    }

    fn call_with_a_question_mark(&mut self, depth: u32) {
        self.plain_call(depth);
        self.text("?");
    }

    /// One statement in which a word goes on with a value or a block, or two, the second of which
    /// starts with a word.
    pub(super) fn statement_with_a_word_after(&mut self, depth: u32, ctx: Ctx) {
        let end = *self.rng.pick(&ENDS);
        if self.rng.one_in(3) {
            return self.statement_going_on(depth, ctx, end);
        }
        if ctx == Ctx::Test && self.rng.one_in(3) {
            self.match_expr(depth, ctx.arms());
            self.start_line(false);
            return self.test_statement(depth);
        }
        self.statement_ending(depth, ctx, end);
        self.start_line(false);
        self.statement_from_a_word(depth, ctx);
    }

    fn statement_going_on(&mut self, depth: u32, ctx: Ctx, end: End) {
        match self.rng.below(9) {
            0..=4 if ctx == Ctx::Ui => {
                // Most mounted values come from a call that can throw.
                let end = if self.rng.one_in(3) {
                    End::QuestionMark
                } else {
                    end
                };
                self.declared("mount ");
                self.value_ending(depth, end);
                self.cleanup_clause(depth);
            }
            5 if matches!(ctx, Ctx::Ui | Ctx::Branch) => {
                self.text("for (");
                self.ty(1);
                self.text(" x of ");
                self.value_ending(depth, end);
                self.text("; key x.id) ");
                self.statement_block(depth, Ctx::Branch);
            }
            // A lambda ends with its block, so nothing goes on with it.
            6 if end != End::LambdaBlock => {
                self.declared("");
                self.value_ending(depth, end);
                self.space_or_line_before_else();
                self.text("is ");
                self.ty_with_no_question_mark(1);
            }
            7 => {
                self.declared("");
                let number = self.pick(&["10", "1_000", "0.5", "3"]);
                self.text(number);
                let duration = self.pick(&[" per 1m", " per 24h", " per 500ms"]);
                self.text(duration);
            }
            _ => {
                self.declared("");
                self.text("if ");
                self.condition(depth);
                self.value_ending(depth, end);
                self.space_or_line_before_else();
                self.text("else ");
                self.value_before_a_word(depth);
            }
        }
    }

    /// `T x = `, after `head`.
    fn declared(&mut self, head: &str) {
        self.text(head);
        self.ty(2);
        self.text(" ");
        let name = self.any_name();
        self.text(name);
        self.text(" =");
        self.space_or_break();
    }

    /// `cleanup { … }`, after a `mount`'s value or an `effect`'s block, with at least one statement,
    /// often an element. Not after a value that ends in a `raise` alone, which would take the
    /// `cleanup` for its error: such a `raise` stands only in a `Failed` arm, so no program that
    /// compiles has one there.
    pub(super) fn cleanup_clause(&mut self, depth: u32) {
        if self.roughness.is_smooth() && self.out.ends_with("raise") {
            return;
        }
        self.space_or_line_before_else();
        self.text("cleanup ");
        let in_loop = std::mem::replace(&mut self.in_loop, false);
        self.block(|w| {
            w.start_line(true);
            if w.rng.one_in(2) {
                w.element(depth.min(1));
            } else {
                w.statement(depth.min(2), Ctx::Function);
            }
            if w.rng.one_in(3) {
                w.start_line(false);
                w.element(depth.min(1));
            }
        });
        self.in_loop = in_loop;
    }

    /// A declaration of a constant at a file's top level, above what starts with a word.
    pub(super) fn constant_before_a_word(&mut self, depth: u32) {
        self.declared("");
        self.value_before_a_word(depth);
    }

    /// A statement `ctx` takes whose last token is `end`'s.
    fn statement_ending(&mut self, depth: u32, ctx: Ctx, end: End) {
        if end == End::Brace && ctx != Ctx::Store && self.rng.below(3) > 0 {
            return self.statement_ending_in_a_block(depth, ctx);
        }
        let in_code = matches!(ctx, Ctx::Function | Ctx::Test);
        match (self.rng.below(6), end) {
            (0 | 1, _) if in_code => {
                let name = self.value_name();
                self.text(name);
                self.text(" = ");
                self.value_ending(depth, end);
            }
            (2, _) if ctx == Ctx::Function && self.takes_return() => {
                self.text("return ");
                self.value_ending(depth, end);
            }
            (3 | 4, End::Plain) if ctx != Ctx::Store => self.plain_call(depth),
            (3 | 4, End::QuestionMark) if ctx != Ctx::Store => {
                self.call_with_a_question_mark(depth);
            }
            (3 | 4, End::Element) if ctx != Ctx::Store => self.element(depth),
            _ => {
                self.declared("");
                self.value_ending(depth, end);
            }
        }
    }

    fn statement_ending_in_a_block(&mut self, depth: u32, ctx: Ctx) {
        match (self.rng.below(6), ctx) {
            (0, Ctx::Function | Ctx::Test) => self.while_statement(depth, ctx),
            (0, Ctx::Ui) => {
                self.text("effect ");
                self.scope_block(depth, Ctx::Function);
            }
            (1, Ctx::Function) => self.after_response(depth),
            (1, Ctx::Test | Ctx::Ui) => self.function(depth),
            (2, Ctx::Function | Ctx::Ui | Ctx::Branch) => {
                self.if_statement(depth, ctx.of_a_branch());
            }
            (3, _) => self.for_statement(depth, ctx.of_a_branch()),
            _ => self.match_expr(depth, ctx.arms()),
        }
    }

    /// A statement whose first word is a keyword of `ctx`, or a name that's a keyword elsewhere.
    fn statement_from_a_word(&mut self, depth: u32, ctx: Ctx) {
        let as_a_keyword = ctx == Ctx::Store || self.rng.below(3) > 0;
        match ctx {
            Ctx::Test if as_a_keyword => self.test_statement(depth),
            Ctx::Ui if as_a_keyword => match self.rng.below(10) {
                0 | 1 => {
                    self.text("effect ");
                    self.scope_block(depth, Ctx::Function);
                }
                2 | 3 => {
                    self.text("ref ");
                    self.ty(1);
                    self.text(" ");
                    let name = self.any_name();
                    self.text(name);
                }
                4 => self.timer(depth),
                5 => self.body_decl(depth),
                _ => {
                    let head = self.pick(&[
                        "mount ",
                        "mount ",
                        "derived ",
                        "source ",
                        "url mut ",
                        "local mut ",
                    ]);
                    self.declared(head);
                    self.value_before_a_word(depth);
                }
            },
            Ctx::Store => self.store_member(depth),
            Ctx::Function | Ctx::Test | Ctx::Ui | Ctx::Branch => {
                self.statement_from_a_contextual_name(depth, ctx);
            }
        }
    }

    /// `word(…)`, `word.x(…)` or, in code that changes variables, `word = …`.
    fn statement_from_a_contextual_name(&mut self, depth: u32, ctx: Ctx) {
        let word = self.contextual_name();
        self.text(word);
        match self.rng.below(4) {
            0 | 1 if matches!(ctx, Ctx::Function | Ctx::Test) => {
                let op = self.pick(&[" = ", " = ", " += "]);
                self.text(op);
                self.value_before_a_word(depth);
            }
            2 => {
                self.text(".");
                let member = self.any_name();
                self.text(member);
                self.args(depth.min(1));
            }
            // What stands in the parentheses may be a type's name, as it is after a word that
            // starts a declaration, like `mount (Todo)? x`.
            3 if self.rng.one_in(2) => {
                let argument = self.pick(&["(Pending)", "(Plan.Pro)", "(Todo {})", "(Set())"]);
                self.text(argument);
            }
            _ => self.args(depth.min(1)),
        }
    }
}
