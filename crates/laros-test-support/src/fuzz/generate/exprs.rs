//! Expressions (Language specification → Expressions), by where they stand: anywhere a value is
//! expected, as an operand, and at the start of a statement, where the first token decides what
//! the statement is.

use super::Writer;
use super::statements::{Arms, Ctx};
use super::type_lists::{ends_in_misplaced_types, starts_with_a_parenthesis, types_before_a_name};
use crate::fuzz::smooth_words::RESERVED_WORDS;
use crate::fuzz::words::REFUSED_OPS;

impl Writer<'_> {
    /// An expression where a value is expected: after `=`, `(`, `,`, `:`, `=>` or `return`.
    pub(super) fn expr(&mut self, depth: u32) {
        if depth == 0 || self.overfull() {
            return self.atom();
        }
        let inner = depth - 1;
        match self.rng.below(26) {
            0..=4 => self.atom(),
            5..=8 => self.binary(inner),
            9 => self.unary(inner),
            10 | 11 => self.call(inner),
            12 => self.postfix_chain(inner),
            13 => self.lambda(inner),
            14 | 15 => self.if_value(inner),
            16 => self.match_expr(inner, Arms::Values),
            17 => self.record_literal(inner),
            18 => self.list(inner),
            19 => self.element(inner),
            20 => self.map(inner),
            21 => self.leaves(inner),
            22 if self.rng.one_in(3) => self.timer(inner),
            22 => {
                let rate = self.pick(&["10 per 1m", "0.5 per 200ms"]);
                self.text(rate);
            }
            _ => self.string_literal(inner),
        }
    }

    /// An expression at the start of a statement. It never starts with a token that continues
    /// the line above, or that starts something else there: a `-`, a `{`, or a type's name
    /// with a `<` after it (Statements and line breaks, rule 2; Markup → Where a tag can
    /// start, rule 2). An `if` there is a statement, whose branches are blocks.
    pub(super) fn value_statement(&mut self, depth: u32) {
        match self.rng.below(16) {
            0..=3 => {
                let name = self.value_name();
                self.text(name);
                self.args(depth);
            }
            4 => {
                let call =
                    self.pick(&["Theme.toggle", "Set", "number.parse", "UserId", "log.info"]);
                self.text(call);
                self.args(depth);
            }
            5 => self.postfix_chain(depth),
            6 => self.paren(depth),
            7 => {
                let name = self.value_name();
                self.text(name);
                self.operators(depth);
            }
            8 => self.string_literal(depth),
            9 => self.list(depth),
            10 => self.leaves(depth),
            11 => self.record_literal(depth),
            12 => {
                let op = self.pick(&["!", "await "]);
                self.text(op);
                self.operand(depth);
            }
            13 => {
                let word = self.pick(&["nothing", "null", "self", "true"]);
                self.text(word);
            }
            14 => self.element(depth),
            _ => {
                let name = self.value_name();
                self.text(name);
            }
        }
    }

    /// A block whose value is its last statement.
    pub(super) fn value_block(&mut self, depth: u32) {
        self.block(|w| {
            let constants = w.rng.below(3);
            for i in 0..constants {
                w.start_line(i == 0);
                w.value_decl("", depth.min(1));
            }
            w.start_line(constants == 0);
            w.value_statement(depth);
        });
    }

    fn paren(&mut self, depth: u32) {
        self.text("(");
        self.with_no_declaration(|this| this.expr(depth));
        self.close(")");
    }

    /// A value straight after a `(` or an insertion's `@{`, where `High < Low > b` is a type and a
    /// name and no comparison: they would be a lambda's parameter or a constant (Expressions →
    /// Lambdas, rule 1; Markup → Where a tag can start, rule 2).
    pub(super) fn with_no_declaration(&mut self, write: impl FnOnce(&mut Self)) {
        let start = self.out.len();
        write(self);
        if let Some(end) = types_before_a_name(&self.out[start..]) {
            self.out.insert(start + end, '=');
        }
    }

    /// Two to four operands. A chain mixes `??` with neither `&&` nor `||`, which would need
    /// parentheses (Precedence, rule 1).
    fn binary(&mut self, depth: u32) {
        self.operand(depth);
        self.operators(depth);
    }

    pub(super) fn operators(&mut self, depth: u32) {
        const LOGIC: &[&str] = &[
            "+", "-", "*", "/", "%", "==", "!=", "<", ">", "<=", ">=", "&&", "||",
        ];
        const NULLISH: &[&str] = &["??", "??", "+", "-", "*", "==", "<"];
        let ops = if self.rng.one_in(4) { NULLISH } else { LOGIC };
        for _ in 0..self.rng.between(1, 3) {
            if self.rng.one_in(8) {
                self.text(" is ");
                self.ty(1);
                if ops == NULLISH {
                    return;
                }
                self.text(" &&");
                self.space_or_break();
                self.operand(depth);
            } else {
                let op = if self.rough(8) {
                    self.pick(REFUSED_OPS)
                } else {
                    self.pick(ops)
                };
                // A line may start with any operator but `-`, which also starts a value.
                let starts_a_line = op != "-" && !self.is_on_one_line() && self.rng.one_in(12);
                let closes_types = op == ">" && ends_in_misplaced_types(&self.out);
                if starts_a_line {
                    self.newline();
                } else {
                    self.text(" ");
                }
                let after_op = self.out.len() + op.len();
                self.text(op);
                if starts_a_line {
                    self.text(" ");
                } else {
                    self.space_or_break();
                }
                self.operand(depth);
                if closes_types && starts_with_a_parenthesis(&self.out[after_op..]) {
                    self.out.insert(after_op, '=');
                }
            }
        }
    }

    /// An operand of an operator: nothing that goes on as far as an expression can (a lambda, an
    /// `if`, a `raise`) and no tag, unless it's in parentheses.
    fn operand(&mut self, depth: u32) {
        if depth == 0 || self.overfull() {
            return self.atom();
        }
        let inner = depth - 1;
        match self.rng.below(12) {
            0..=3 => self.atom(),
            4 | 5 => self.call(inner),
            6 => self.postfix_chain(inner),
            7 | 8 => self.paren(inner),
            9 => self.list(inner),
            10 => self.unary(inner),
            _ => self.string_literal(inner),
        }
    }

    fn unary(&mut self, depth: u32) {
        let op = self.pick(&["!", "-", "await ", "- ", "!!", "!await ", "-await "]);
        self.text(op);
        if !op.starts_with('-') || op.ends_with("await ") {
            return self.operand(depth);
        }
        // Two `-` in a row are JavaScript's `--`, so what follows never starts with one.
        match self.rng.below(3) {
            0 => self.paren(depth),
            1 => {
                let number = self.number();
                self.text(number);
            }
            _ => {
                let name = self.value_name();
                self.text(name);
            }
        }
    }

    fn call(&mut self, depth: u32) {
        let name = self.value_name();
        self.text(name);
        self.type_args_of_a_call();
        self.args(depth);
    }

    fn type_args_of_a_call(&mut self) {
        if self.rng.one_in(6) {
            self.text("<");
            let count = self.rng.between(1, 2);
            self.comma_list(count, |w, _| w.ty(1));
            self.close(">");
        }
    }

    /// A value, then members, calls, indexes and `?`s.
    fn postfix_chain(&mut self, depth: u32) {
        match self.rng.below(8) {
            0 => self.text("self"),
            1 => self.list(depth.min(1)),
            2 => self.paren(depth),
            3 => {
                let base = self.pick(&[
                    "Theme",
                    "Viewer",
                    "Link",
                    "db.todos",
                    "number",
                    "string",
                    "boolean",
                    "\"a, b\"",
                    "10m",
                    "Point { x: 1 }",
                    "Plan.Pro",
                ]);
                self.text(base);
                self.text(".");
                let member = self.value_name();
                self.text(member);
            }
            _ => {
                let name = self.value_name();
                self.text(name);
            }
        }
        let mut after_question_mark = false;
        for _ in 0..self.rng.between(1, 3) {
            let passes_up = std::mem::replace(&mut after_question_mark, false);
            match self.rng.below(8) {
                0 => self.index(depth),
                1 => self.args(depth),
                2 => {
                    self.args(depth);
                    self.text("?");
                    after_question_mark = true;
                }
                _ => {
                    // `??` would be the operator.
                    self.member(if passes_up { &["."] } else { &[".", ".", "?."] });
                    if self.rng.one_in(2) {
                        self.type_args_of_a_call();
                        self.args(depth);
                    }
                }
            }
        }
        if self.rough(6) {
            let refused = self.pick(&["!", "?.x", " ? 1 : 2", "as Todo"]);
            self.text(refused);
        }
    }

    pub(super) fn index(&mut self, depth: u32) {
        self.text("[");
        self.expr(depth);
        self.close("]");
    }

    /// One of `dots`, then a member's name.
    pub(super) fn member(&mut self, dots: &'static [&'static str]) {
        // A chain's `.` may start a line.
        if !self.is_on_one_line() && self.rng.one_in(10) {
            self.indent += 1;
            self.newline();
            self.indent -= 1;
        }
        let dot = self.pick(dots);
        self.text(dot);
        let name = if self.rng.one_in(10) {
            self.pick(RESERVED_WORDS)
        } else {
            self.value_name()
        };
        self.text(name);
    }

    pub(super) fn args(&mut self, depth: u32) {
        self.text("(");
        let positional = self.rng.below(3);
        let named = self.rng.below(4).saturating_sub(2);
        self.comma_list(positional + named, |w, i| {
            if i >= positional {
                let label = w.any_name();
                w.text(label);
                w.text(": ");
            }
            w.expr(depth);
        });
        self.close(")");
    }

    /// `(T a, U b) => `.
    pub(super) fn lambda_head(&mut self) {
        self.text("(");
        let count = self.rng.below(3);
        self.comma_list(count, |w, _| {
            w.ty_or_function_type(1);
            w.text(" ");
            let name = w.value_name();
            w.text(name);
        });
        self.close(")");
        self.text(" => ");
    }

    /// A lambda: typed parameters, then a value, an assignment or a block.
    pub(super) fn lambda(&mut self, depth: u32) {
        self.lambda_head();
        match self.rng.below(5) {
            0 => self.function_block(depth),
            1 => self.assignment(depth),
            _ => self.expr(depth),
        }
    }

    fn if_value(&mut self, depth: u32) {
        self.text("if ");
        self.condition(depth);
        self.branch(depth);
        self.space_or_line_before_else();
        if self.rough(8) {
            return;
        }
        self.text("else ");
        self.branch(depth);
    }

    fn branch(&mut self, depth: u32) {
        if self.rng.one_in(4) {
            self.value_block(depth);
        } else {
            self.expr(depth);
        }
    }

    pub(super) fn record_literal(&mut self, depth: u32) {
        if self.rng.one_in(10) {
            let ty = self.pick(&["Stripe.Charge", "stripe.checkout.Session"]);
            self.text(ty);
        } else {
            let ty = self.type_name();
            self.text(ty);
        }
        self.text(" ");
        self.fields(depth, 0);
    }

    /// `{ name: value, ... }`, with commas or with a line for each, of at least `least` fields.
    fn fields(&mut self, depth: u32, least: usize) {
        let count = self.rng.between(least, 3);
        let field = |w: &mut Self| {
            let name = w.any_name();
            w.text(name);
            w.text(": ");
            if w.rng.one_in(3) {
                w.value_before_a_word(depth);
            } else {
                w.expr(depth);
            }
        };
        if self.rng.one_in(4) {
            self.fields_block(count, field);
        } else {
            self.text("{ ");
            self.comma_list(count, |w, _| field(w));
            self.close(" }");
        }
    }

    pub(super) fn list(&mut self, depth: u32) {
        self.text("[");
        let count = self.rng.below(4);
        self.comma_list(count, |w, _| {
            if w.rng.one_in(20) {
                // Only where no block may stand.
                w.text("{}");
            } else {
                w.expr(depth);
            }
        });
        self.close("]");
    }

    /// A map of at least one entry: an empty `{}` is a block in some of a value's places.
    pub(super) fn map(&mut self, depth: u32) {
        self.text("{ ");
        let count = self.rng.between(1, 3);
        self.comma_list(count, |w, _| {
            // Any expression is a key: the first `:` says that these braces hold a map.
            let key = w.pick(&[
                "\"a\"",
                "\"Asha\"",
                "1",
                "mode",
                "\"function\"",
                "\"${mode}\"",
                "p.id",
                "UserId(\"u1\")",
                "(a + b)",
                "Plan.Pro",
                "-1",
                "10m",
                "true",
            ]);
            w.text(key);
            w.text(": ");
            w.expr(depth);
        });
        self.close(" }");
    }

    /// `raise e`, a `raise` that passes on what a `Failed` arm matched, or `notFound`: a value that
    /// leaves.
    fn leaves(&mut self, depth: u32) {
        if self.rng.one_in(2) {
            self.text("notFound");
        } else if self.rng.one_in(6) {
            self.text("raise");
        } else {
            self.text("raise ");
            self.expr(depth);
        }
    }

    /// `after(3s) { ... }`, `every(1m) { ... }` or `everyFrame(Duration step) { ... }`.
    pub(super) fn timer(&mut self, depth: u32) {
        let head = self.pick(&[
            "after(3s) ",
            "every(1m) ",
            "everyFrame(Duration step) ",
            "every(",
        ]);
        self.text(head);
        if head.ends_with('(') {
            self.expr(depth.min(1));
            self.close(")");
            self.text(" ");
        }
        self.scope_block(depth, Ctx::Function);
    }

    fn atom(&mut self) {
        match self.rng.below(10) {
            0..=3 => {
                let name = self.value_name();
                self.text(name);
            }
            4 | 5 => {
                let number = self.number();
                self.text(number);
            }
            6 => {
                let literal = self.pick(&["true", "false", "null", "nothing", "self"]);
                self.text(literal);
            }
            7 => {
                let case = self.pick(&[
                    "Shape.Circle(2)",
                    "Circle(2)",
                    "UserId(\"u1\")",
                    "Plan.Pro",
                    "Pending",
                    "Set()",
                    "Set<Todo>()",
                    "Map<string, number>()",
                    "(10 per 1m)",
                    "(1_000 per 0.5h)",
                ]);
                self.text(case);
            }
            _ => self.string_literal(0),
        }
    }
}
