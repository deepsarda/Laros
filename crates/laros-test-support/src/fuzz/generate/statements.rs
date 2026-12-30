//! Statements, by the block they stand in, and the arms and patterns of a `match` (Language
//! specification → Statements, Patterns, and Markup → Markup statements).

use super::Writer;
use crate::fuzz::words::OUT_OF_PLACE;

/// What a block of statements is the body of: it decides which statements may stand in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Ctx {
    /// A function's, a lambda's, a timer's or an effect's body.
    Function,
    /// A component's, a page's or a layout's body: markup, state, `mount`, `effect` and `ref`.
    Ui,
    /// A branch, a row or an arm inside one, or the block of an `@if`, an `@for` or a `@catch`:
    /// markup and constants.
    Branch,
    Test,
    /// A store's body: values and functions alone.
    Store,
}

/// What the arms of a `match` hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Arms {
    /// Values: the `match` is one.
    Values,
    /// Statements of a function: nothing uses the value of the `match`.
    Statements,
    /// Statements of a test, `assert`, `mock` and `provide` among them.
    TestStatements,
    /// Markup statements, each shown.
    Markup,
}

impl Ctx {
    /// What a branch or a row of a statement in this block holds.
    pub(super) const fn of_a_branch(self) -> Self {
        match self {
            Self::Ui | Self::Branch => Self::Branch,
            Self::Function | Self::Test | Self::Store => self,
        }
    }

    /// What the arms of a `match` that's a statement in this block hold.
    pub(super) const fn arms(self) -> Arms {
        match self {
            Self::Ui | Self::Branch => Arms::Markup,
            Self::Test => Arms::TestStatements,
            Self::Function | Self::Store => Arms::Statements,
        }
    }
}

impl Writer<'_> {
    /// Statements of a body, each on its own line.
    pub(super) fn body_statements(&mut self, depth: u32, ctx: Ctx) {
        for i in 0..self.rng.between(1, 5) {
            if self.full() && i > 0 {
                break;
            }
            self.start_line(i == 0);
            self.statement(depth, ctx);
        }
    }

    /// Statements with no block around them: a snippet's.
    pub(super) fn statements(&mut self, depth: u32, ctx: Ctx) {
        let mut first = true;
        while first || !self.full() {
            if !first {
                self.newline();
            }
            first = false;
            self.statement(depth, ctx);
        }
    }

    /// The block of a statement or a declaration, its statements one level less deep.
    pub(super) fn statement_block(&mut self, depth: u32, ctx: Ctx) {
        self.block(|w| {
            if depth > 0 {
                w.body_statements(depth - 1, ctx);
            }
        });
    }

    /// A block of a scope of its own, which no `break` in it leaves: a function's, a lambda's.
    pub(super) fn scope_block(&mut self, depth: u32, ctx: Ctx) {
        let in_loop = std::mem::replace(&mut self.in_loop, false);
        self.statement_block(depth, ctx);
        self.in_loop = in_loop;
    }

    /// The block of a function or a lambda, whose `return` leaves it.
    pub(super) fn function_block(&mut self, depth: u32) {
        let in_after_response = std::mem::replace(&mut self.in_after_response, false);
        self.scope_block(depth, Ctx::Function);
        self.in_after_response = in_after_response;
    }

    /// `after response { ... }`.
    pub(super) fn after_response(&mut self, depth: u32) {
        self.text("after response ");
        let in_after_response = std::mem::replace(&mut self.in_after_response, true);
        self.scope_block(depth, Ctx::Function);
        self.in_after_response = in_after_response;
    }

    /// One statement `ctx` takes; now and then, in a rough text, one it refuses.
    pub(super) fn statement(&mut self, depth: u32, ctx: Ctx) {
        if self.rough(12) {
            return self.out_of_place(depth, ctx);
        }
        let inner = depth.saturating_sub(1);
        if self.rng.one_in(3) {
            return self.statement_with_a_word_after(inner, ctx);
        }
        match ctx {
            Ctx::Function => self.code_statement(inner, ctx),
            Ctx::Test if self.rng.one_in(3) => self.test_statement(inner),
            Ctx::Test => self.code_statement(inner, ctx),
            Ctx::Ui if self.rng.one_in(2) => self.body_decl(inner),
            Ctx::Ui | Ctx::Branch => self.markup_statement(inner, ctx),
            Ctx::Store => self.store_member(inner),
        }
    }

    /// A statement or a piece of one where the grammar takes none of its kind.
    fn out_of_place(&mut self, depth: u32, ctx: Ctx) {
        match self.rng.below(8) {
            0 => self.markup_control(depth),
            1 => self.head_block(depth),
            2 => self.style_block(depth),
            3 => {
                self.text("@{");
                self.expr(depth);
                self.close("}");
            }
            4 => self.body_decl(depth),
            5 => self.test_statement(depth),
            6 => {
                let word = self.pick(OUT_OF_PLACE);
                self.text(word);
                self.text(" ");
                self.expr(depth);
            }
            _ => {
                let other = *self.rng.pick(&[Ctx::Function, Ctx::Ui, Ctx::Store]);
                if other != ctx {
                    self.markup_statement(depth, other);
                }
            }
        }
    }

    fn code_statement(&mut self, depth: u32, ctx: Ctx) {
        match self.rng.below(20) {
            0..=4 => {
                if self.rng.one_in(15) {
                    self.allow();
                }
                let head = self.pick(&["", "", "mut "]);
                self.value_decl(head, depth);
            }
            5 | 6 => self.assignment(depth),
            7 | 8 => self.if_statement(depth, ctx),
            9 => self.for_statement(depth, ctx),
            10 => self.while_statement(depth, ctx),
            11 => self.match_expr(depth, ctx.arms()),
            12 if ctx == Ctx::Function && self.takes_return() => self.return_statement(depth),
            13 if self.in_loop => self.loop_word(),
            14 => self.function(depth),
            15 => self.comment_among_statements(depth),
            16 if ctx == Ctx::Function => self.after_response(depth),
            _ => self.value_statement(depth),
        }
    }

    fn return_statement(&mut self, depth: u32) {
        self.text("return");
        if self.rng.below(4) > 0 {
            self.text(" ");
            self.expr(depth);
        }
    }

    /// `break` or `continue`.
    fn loop_word(&mut self) {
        let word = self.pick(&["break", "continue"]);
        self.text(word);
    }

    /// A comment on a line of its own, or, on one line, before a statement: it's none itself, and
    /// between two `;` it would leave them in a row, which is a syntax error.
    fn comment_among_statements(&mut self, depth: u32) {
        self.comment();
        if self.is_on_one_line() {
            self.text(" ");
            self.value_statement(depth);
        }
    }

    fn markup_statement(&mut self, depth: u32, ctx: Ctx) {
        match self.rng.below(14) {
            0..=4 => self.element(depth),
            5 | 6 => self.if_statement(depth, Ctx::Branch),
            7 => self.for_statement(depth, Ctx::Branch),
            8 => self.match_expr(depth, Arms::Markup),
            9 => self.string_literal(depth),
            10 => self.comment_among_statements(depth),
            11 if ctx == Ctx::Ui => self.timer(depth),
            12 => self.value_decl("", depth),
            _ => self.value_statement(depth),
        }
    }

    /// A statement that only a test has, and often more of them in a row: a test mocks and provides several
    /// things, then asserts.
    pub(super) fn test_statement(&mut self, depth: u32) {
        loop {
            let head = self.pick(&[
                "mock listTodos => ",
                "mock db.todos.forUser => ",
                "provide ",
                "provide ",
                "assert ",
                "assert ",
            ]);
            self.text(head);
            if self.rng.one_in(2) {
                self.value_before_a_word(depth);
            } else {
                self.expr(depth);
            }
            if self.full() || self.rng.one_in(2) {
                break;
            }
            self.start_line(false);
        }
    }

    /// `Target = value`, or one of the other assignment operators.
    pub(super) fn assignment(&mut self, depth: u32) {
        let name = self.value_name();
        self.text(name);
        for _ in 0..self.rng.below(3) {
            if self.rng.one_in(3) {
                self.index(depth.min(1));
            } else {
                self.text(".");
                let field = self.value_name();
                self.text(field);
            }
        }
        let op = self.pick(&[" =", " =", " +=", " -=", " *=", " /=", " %="]);
        self.text(op);
        self.space_or_break();
        self.expr(depth);
    }

    /// An `if` whose branches are blocks, its `else` now and then on a line of its own.
    pub(super) fn if_statement(&mut self, depth: u32, ctx: Ctx) {
        self.if_head(depth, ctx);
        while self.rng.one_in(4) {
            self.space_or_line_before_else();
            self.text("else ");
            self.if_head(depth, ctx);
        }
        if self.rng.one_in(2) {
            self.space_or_line_before_else();
            self.text("else ");
            self.statement_block(depth, ctx);
        }
    }

    fn if_head(&mut self, depth: u32, ctx: Ctx) {
        self.text("if ");
        self.condition(depth);
        self.statement_block(depth, ctx);
    }

    /// `(value) `, the condition of an `if` or a `while`.
    pub(super) fn condition(&mut self, depth: u32) {
        self.text("(");
        self.expr(depth);
        self.close(")");
        self.text(" ");
    }

    pub(super) fn space_or_line_before_else(&mut self) {
        if self.rng.one_in(6) {
            self.newline();
        } else {
            self.text(" ");
        }
    }

    pub(super) fn for_statement(&mut self, depth: u32, ctx: Ctx) {
        self.text("for ");
        self.for_header(depth, ctx == Ctx::Branch);
        let in_loop = std::mem::replace(&mut self.in_loop, ctx != Ctx::Branch);
        self.statement_block(depth, ctx);
        self.in_loop = in_loop;
    }

    /// `(T x of items; key x.id) `, its key only when `keyed`.
    pub(super) fn for_header(&mut self, depth: u32, keyed: bool) {
        self.text("(");
        self.ty_or_function_type(1);
        self.text(" ");
        let name = self.value_name();
        self.text(name);
        self.text(" of ");
        self.expr(depth.min(2));
        if keyed && !self.rough(3) {
            self.text("; key ");
            self.text(name);
            self.text(".id");
        }
        self.close(")");
        self.text(" ");
    }

    pub(super) fn while_statement(&mut self, depth: u32, ctx: Ctx) {
        self.text("while ");
        self.condition(depth);
        let in_loop = std::mem::replace(&mut self.in_loop, true);
        self.statement_block(depth, ctx);
        self.in_loop = in_loop;
    }

    /// `match (value) { ... }`.
    pub(super) fn match_expr(&mut self, depth: u32, arms: Arms) {
        self.text("match ");
        self.condition(depth.min(2));
        self.block(|w| w.match_arms(depth, arms));
    }

    /// The arms of a `match`, each on its own line.
    pub(super) fn match_arms(&mut self, depth: u32, arms: Arms) {
        for i in 0..self.rng.between(1, 4) {
            self.start_line(i == 0);
            self.pattern(depth.min(2));
            self.text(" => ");
            self.arm_body(depth, arms);
        }
    }

    fn arm_body(&mut self, depth: u32, arms: Arms) {
        let inner = depth.saturating_sub(1);
        match (arms, self.rng.below(6)) {
            (Arms::Values, 0) => self.value_block(inner),
            (Arms::Statements, 0) => self.statement_block(depth, Ctx::Function),
            (Arms::Statements, 1) => self.for_statement(inner, Ctx::Function),
            (Arms::Statements, 2) => self.if_statement(inner, Ctx::Function),
            (Arms::Statements, 3) => self.statement_without_a_value(inner, Ctx::Function),
            (Arms::TestStatements, 0) => self.statement_block(depth, Ctx::Test),
            (Arms::TestStatements, 1) => self.for_statement(inner, Ctx::Test),
            (Arms::TestStatements, 2) => self.if_statement(inner, Ctx::Test),
            (Arms::TestStatements, 3) => self.statement_without_a_value(inner, Ctx::Test),
            (Arms::Markup, 0) => self.statement_block(depth, Ctx::Branch),
            (Arms::Markup, 1) => self.for_statement(inner, Ctx::Branch),
            (Arms::Markup, 2) => self.if_statement(inner, Ctx::Branch),
            (Arms::Markup, 3 | 4) => self.element(depth),
            (_, 5) => self.value_before_a_word(depth),
            _ => self.expr(depth),
        }
    }

    /// One that an arm holds without braces where nothing has to use the value of the `match`.
    fn statement_without_a_value(&mut self, depth: u32, ctx: Ctx) {
        match self.rng.below(4) {
            0 if self.in_loop => self.loop_word(),
            1 if ctx == Ctx::Function && self.takes_return() => self.return_statement(depth),
            2 => self.while_statement(depth, ctx),
            _ => self.assignment(depth),
        }
    }

    /// A pattern: one alternative, or cases and values that bind nothing with `|` between them.
    fn pattern(&mut self, depth: u32) {
        const VALUES: &[&str] = &[
            "\"a\"", "\"\"", "1", "-1.5", "10m", "true", "null", "Plan.Pro",
        ];
        if self.rng.one_in(6) {
            for i in 0..self.rng.between(2, 3) {
                if i > 0 {
                    self.text(" | ");
                }
                let case = if self.rng.one_in(3) {
                    self.pick(VALUES)
                } else {
                    self.case_name()
                };
                self.text(case);
            }
            return;
        }
        self.single_pattern(depth);
    }

    fn single_pattern(&mut self, depth: u32) {
        match self.rng.below(12) {
            0 => self.text("_"),
            1 => {
                let literal = self.number();
                self.text(literal);
            }
            2..=4 if depth > 0 => {
                if self.rng.one_in(6) {
                    let union = self.pick(&["Plan.", "Shape.", "stripe.Event."]);
                    self.text(union);
                }
                let case = self.case_name();
                self.text(case);
                if self.rng.one_in(6) {
                    return;
                }
                self.text("(");
                let count = self.rng.below(3);
                self.comma_list(count, |w, _| w.pattern(depth - 1));
                self.close(")");
            }
            5 | 6 => {
                self.ty(1);
                self.text(" ");
                let name = self.any_name();
                self.text(name);
            }
            7 => {
                let name = if self.rng.one_in(2) {
                    self.contextual_name()
                } else {
                    self.value_name()
                };
                self.text(name);
            }
            8 => {
                let literal =
                    self.pick(&["\"a\"", "\"\"", "true", "false", "null", "-1", "-0.5e3"]);
                self.text(literal);
            }
            _ => {
                let case = self.case_name();
                self.text(case);
            }
        }
    }
}
