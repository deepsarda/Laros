//! Types, parameters and clauses, and the declarations of code: functions, records, unions,
//! newtypes, interfaces and `impl` blocks, and values (Language specification → Types,
//! Declarations, and Effects and contexts → Clauses).

use super::Writer;
use super::statements::Ctx;
use crate::fuzz::smooth_words::SMOOTH_SIMPLE_TYPES;
use crate::fuzz::words::{GENERIC_TYPES, SIMPLE_TYPES};

impl Writer<'_> {
    /// A type, nested up to `depth` type arguments deep, nullable now and then.
    pub(super) fn ty(&mut self, depth: u32) {
        self.ty_with_no_question_mark(depth);
        if self.rng.one_in(8) {
            self.text("?");
        }
    }

    pub(super) fn ty_with_no_question_mark(&mut self, depth: u32) {
        let roll = self.rng.below(12);
        if depth == 0 || roll < 8 {
            let ty = self.pick(self.vocabulary(SIMPLE_TYPES, SMOOTH_SIMPLE_TYPES));
            self.text(ty);
        } else if roll < 11 {
            let generic = self.pick(GENERIC_TYPES);
            self.text(generic);
            self.text("<");
            let count = if self.rng.one_in(3) { 2 } else { 1 };
            self.comma_list(count, |w, _| w.ty(depth - 1));
            self.close(">");
        } else {
            self.text("Stripe.Checkout.Session");
        }
    }

    /// A type as a parameter, a field or a type argument may write it: a function's type too,
    /// in parentheses when the function may be missing.
    fn ty_or_function_type(&mut self, depth: u32) {
        match self.rng.below(20) {
            0 => self.function_type(),
            1 => {
                self.text("(");
                self.function_type();
                self.close(")");
                self.text("?");
            }
            _ => self.ty(depth),
        }
    }

    fn function_type(&mut self) {
        self.text("(");
        let count = self.rng.below(3);
        self.comma_list(count, |w, _| w.ty(1));
        self.close(")");
        self.text(" => ");
        self.return_type();
    }

    fn return_type(&mut self) {
        if self.rng.one_in(3) {
            self.text("void");
        } else {
            self.ty(2);
        }
    }

    /// The parameters of a function or a component: the ones every call passes, a function's
    /// signature among them, then the options, each with its default.
    pub(super) fn params(&mut self, depth: u32) {
        self.text("(");
        let positional = self.rng.below(3);
        let options = self.rng.below(4).saturating_sub(2);
        self.comma_list(positional + options, |w, i| {
            if i < positional && w.rng.one_in(6) {
                w.return_type();
                w.text(" ");
                let name = w.value_name();
                w.text(name);
                return w.typed_names(1);
            }
            w.ty_or_function_type(depth.min(2));
            w.text(" ");
            let name = w.value_name();
            w.text(name);
            if i >= positional {
                w.text(" = ");
                w.expr(depth.min(1));
            }
        });
        self.close(")");
    }

    /// `(T a, U b)`, of at least `least` names.
    fn typed_names(&mut self, least: usize) {
        self.text("(");
        let count = self.rng.between(least, least + 1);
        self.comma_list(count, |w, _| {
            w.ty(1);
            w.text(" ");
            let name = w.value_name();
            w.text(name);
        });
        self.close(")");
    }

    fn type_params(&mut self) {
        if self.rng.one_in(8) {
            let params = self.pick(&["<T>", "<T, U>"]);
            self.text(params);
        }
    }

    /// The clauses after a parameter list, each now and then on a line of its own.
    pub(super) fn clauses(&mut self) {
        const CLAUSES: &[&str] = &[
            "requires Viewer",
            "uses Theme",
            "uses Viewer?, Theme",
            "reports ReportProgress",
            "where T is Comparable",
        ];
        for _ in 0..self.rng.below(6).saturating_sub(3) {
            self.space_or_break();
            let clause = self.pick(CLAUSES);
            self.text(clause);
        }
    }

    pub(super) fn function(&mut self, depth: u32) {
        self.function_head(depth);
        self.clauses();
        self.text(" ");
        self.scope_block(depth, Ctx::Function);
    }

    fn function_head(&mut self, depth: u32) {
        self.function_name();
        self.type_params();
        self.params(depth);
    }

    /// `function T name`.
    fn function_name(&mut self) {
        self.text("function ");
        self.return_type();
        self.text(" ");
        let name = self.value_name();
        self.text(name);
    }

    /// `{ ... }` around `count` items, each on a line of its own or, in `{ a; b }`, after a `;`.
    fn lines_block(&mut self, count: usize, mut item: impl FnMut(&mut Self)) {
        self.block(|w| {
            for i in 0..count {
                w.start_line(i == 0);
                item(w);
            }
        });
    }

    pub(super) fn record(&mut self) {
        self.text("record ");
        let name = self.type_name();
        self.text(name);
        self.type_params();
        self.text(" ");
        self.record_fields();
    }

    /// The fields of a record or a collection.
    pub(super) fn record_fields(&mut self) {
        let count = self.rng.below(5);
        self.lines_block(count, |w| {
            w.comment_above(6);
            if w.rng.one_in(8) {
                let attribute =
                    w.pick(&["@email ", "@length(min: 1, max: 80) ", "@named(\"at\") "]);
                w.text(attribute);
                // Never a function's type: the `(` after `@email` would open its arguments.
                w.ty(2);
            } else {
                w.ty_or_function_type(2);
            }
            w.text(" ");
            let field = w.value_name();
            w.text(field);
            if w.rng.one_in(5) {
                w.text(" = ");
                w.expr(1);
            }
        });
    }

    pub(super) fn union(&mut self) {
        self.text("union ");
        let name = self.type_name();
        self.text(name);
        self.type_params();
        self.text(" =");
        let on_lines = self.rng.one_in(3) && !self.is_on_one_line();
        for i in 0..self.rng.between(1, 4) {
            if on_lines {
                self.indent += 1;
                self.newline();
                self.indent -= 1;
                self.text("| ");
            } else if i > 0 {
                self.text(" | ");
            } else {
                self.text(" ");
            }
            self.union_member();
        }
    }

    fn union_member(&mut self) {
        match self.rng.below(8) {
            0 => {
                self.text("type ");
                let ty = self.type_name();
                self.text(ty);
            }
            1 | 2 => {
                let case = self.case_name();
                self.text(case);
                self.typed_names(1);
            }
            3 => {
                let member = self.pick(&["string", "number", "List<Todo>", "Stripe.Charge"]);
                self.text(member);
            }
            _ => {
                let case = self.case_name();
                self.text(case);
            }
        }
    }

    pub(super) fn newtype(&mut self) {
        self.text("newtype ");
        let name = self.type_name();
        self.text(name);
        self.text("(");
        self.ty(1);
        self.close(")");
    }

    pub(super) fn interface_or_impl(&mut self, depth: u32) {
        let head = self.pick(&[
            "interface Comparable ",
            "impl Comparable for Version ",
            "impl Customer ",
        ]);
        self.text(head);
        let count = self.rng.between(1, 2);
        self.lines_block(count, |w| {
            if head.starts_with("interface") {
                // A signature has no type parameters.
                w.function_name();
                w.params(0);
            } else {
                w.comment_above(8);
                w.function(depth.saturating_sub(1));
            }
        });
    }

    /// `head T x = value`, where `head` is nothing or a modifier.
    pub(super) fn value_decl(&mut self, head: &str, depth: u32) {
        self.text(head);
        self.ty(2);
        self.text(" ");
        let name = self.any_name();
        self.text(name);
        self.text(" =");
        self.space_or_break();
        self.expr(depth);
    }
}
