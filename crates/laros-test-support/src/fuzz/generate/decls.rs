//! Types, parameters and clauses, and the declarations of code: functions, records, unions,
//! newtypes, interfaces and `impl` blocks, and values (Language specification → Types,
//! Declarations, and Effects and contexts → Clauses).

use super::Writer;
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
            self.comma_list(count, |w, _| w.type_argument(depth - 1));
            self.close(">");
        } else {
            let dotted = self.pick(&[
                "Stripe.Checkout.Session",
                "stripe.Page<Todo>",
                "dom.HTMLCanvasElement",
            ]);
            self.text(dotted);
        }
    }

    /// A type argument: `void` is one too, and so is a function's type.
    fn type_argument(&mut self, depth: u32) {
        if self.rng.one_in(12) {
            self.text("void");
        } else {
            self.ty_or_function_type(depth);
        }
    }

    /// A type as a parameter, a field or a type argument may write it: a function's type too,
    /// in parentheses when the function may be missing, or any other type in them.
    pub(super) fn ty_or_function_type(&mut self, depth: u32) {
        match self.rng.below(40) {
            0 | 1 => self.function_type(),
            2 | 3 => {
                self.text("(");
                self.function_type();
                self.close(")");
                self.text("?");
            }
            4 => {
                self.text("(");
                self.ty_with_no_question_mark(depth);
                // One `?` at most: in the parentheses, or after them.
                let end = self.pick(&[")", "?)", ")?"]);
                self.close(end);
            }
            _ => self.ty(depth),
        }
    }

    fn function_type(&mut self) {
        self.text("(");
        let count = self.rng.below(3);
        self.comma_list(count, |w, _| w.ty_or_function_type(1));
        self.close(")");
        self.text(" => ");
        self.return_type();
    }

    fn return_type(&mut self) {
        if self.rng.one_in(3) {
            self.text("void");
        } else {
            self.ty_or_function_type(2);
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
                // A signature's own parameters are any parameters: one of them may be a signature.
                return if w.rng.one_in(4) && !w.overfull() {
                    w.params(0);
                } else {
                    w.typed_names(1);
                };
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
    pub(super) fn typed_names(&mut self, least: usize) {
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

    /// `(@email T a, U b)`, the fields of a union's case: unlike a function's parameters, they take
    /// attributes.
    fn case_fields(&mut self) {
        self.text("(");
        let count = self.rng.between(1, 2);
        self.comma_list(count, |w, _| w.field(12, 1));
        self.close(")");
    }

    /// A field's type and name, with attributes before them one time in `attributes_one_in`.
    fn field(&mut self, attributes_one_in: usize, depth: u32) {
        let start = self.out.len();
        self.field_attributes(attributes_one_in);
        if self.out.len() > start {
            // Never a function's type: the `(` after `@email` would open its arguments.
            self.ty(depth);
        } else {
            self.ty_or_function_type(depth);
        }
        self.text(" ");
        let name = self.value_name();
        self.text(name);
    }

    /// Now and then the attributes of a field, each before its type or on a line of its own.
    fn field_attributes(&mut self, one_in: usize) {
        if !self.rng.one_in(one_in) {
            return;
        }
        for _ in 0..self.rng.between(1, 2) {
            let attribute = self.pick(&["@email", "@length(min: 1, max: 80)", "@named(\"at\")"]);
            self.text(attribute);
            if self.rng.one_in(3) {
                self.newline();
            } else {
                self.text(" ");
            }
        }
    }

    pub(super) fn type_params(&mut self) {
        if self.rng.one_in(8) {
            let params = self.pick(&["<T>", "<T, U>", "<Key, Value2,>"]);
            self.text(params);
        }
    }

    /// The clauses after the parameter list of a `function`, a `page`, a `layout` or a `component`, each now and
    /// then on a line of its own. "In v1, only a function can have a `where` clause" (Language specification →
    /// Types → Generics, rule 2), a component has no `requires`, and a function that isn't exposed has neither that
    /// nor a `uses` (Effects and contexts → Clauses). `keyword` is `expose` for an exposed function.
    pub(super) fn clauses(&mut self, keyword: &str) {
        const OF_A_FUNCTION: &[&str] = &[
            "where T is Comparable",
            "where T is Comparable, U is lib.Named",
        ];
        const REQUIRES: &[&str] = &[
            "requires Viewer",
            "requires Viewer, Session",
            "requires auth.Viewer",
        ];
        const USES: &[&str] = &[
            "uses Theme",
            "uses Viewer?, Theme",
            "uses lib.Theme?, Theme",
        ];
        const REPORTS: &[&str] = &["reports ReportProgress", "reports List<Progress>?"];
        let is_a_function = matches!(keyword, "function" | "expose");
        for _ in 0..self.rng.below(6).saturating_sub(3) {
            self.space_or_break();
            let clauses = if is_a_function && self.rng.one_in(5) {
                OF_A_FUNCTION
            } else if keyword == "function" || self.rng.one_in(3) {
                REPORTS
            } else if keyword != "component" && self.rng.one_in(2) {
                REQUIRES
            } else {
                USES
            };
            let clause = self.pick(clauses);
            self.text(clause);
        }
    }

    pub(super) fn function(&mut self, depth: u32) {
        self.function_with_clauses("function", depth);
    }

    pub(super) fn exposed_function(&mut self, depth: u32) {
        self.text("expose ");
        self.function_with_clauses("expose", depth);
    }

    fn function_with_clauses(&mut self, keyword: &str, depth: u32) {
        self.function_head(depth);
        self.clauses(keyword);
        self.text(" ");
        self.function_block(depth);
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

    /// `{ ... }` around `count` items of a list whose separators are commas and line breaks alike
    /// (`Fields(X)`): one kind in the whole block, or both.
    pub(super) fn fields_block(&mut self, count: usize, mut item: impl FnMut(&mut Self)) {
        let commas = *self.rng.pick(&[0, 0, 1, 2]);
        self.block(|w| {
            for i in 0..count {
                if i > 0 && (commas == 2 || commas == 1 && w.rng.one_in(2)) {
                    w.text(",");
                    w.space_or_break();
                } else {
                    w.start_line(i == 0);
                }
                item(w);
            }
            if count > 0 && commas == 2 && w.rng.one_in(3) {
                w.text(",");
                w.ends_with_a_comma();
            }
        });
    }

    /// The fields of a record or a collection.
    pub(super) fn record_fields(&mut self) {
        let count = self.rng.below(5);
        self.fields_block(count, |w| {
            w.comment_above(6);
            w.field(8, 2);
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
        let leading_bar = self.rng.one_in(10);
        for i in 0..self.rng.between(1, 4) {
            if on_lines {
                self.indent += 1;
                self.newline();
                self.indent -= 1;
                self.text("| ");
            } else if i > 0 || leading_bar {
                self.text(" | ");
            } else {
                self.text(" ");
            }
            self.field_attributes(20);
            self.union_member();
        }
    }

    fn union_member(&mut self) {
        match self.rng.below(8) {
            0 => {
                self.text("type ");
                if self.rng.one_in(3) {
                    let ty = self.pick(&["Paged<Todo>", "Stripe.Event", "stripe.Page<Todo>"]);
                    self.text(ty);
                } else {
                    let ty = self.type_name();
                    self.text(ty);
                }
            }
            1 | 2 => {
                let case = self.case_name();
                self.text(case);
                self.case_fields();
            }
            3 => {
                let member = self.pick(&[
                    "string",
                    "number",
                    "boolean",
                    "List<Todo>",
                    "Map<string, Todo?>",
                    "Stripe.Charge",
                    "stripe.Page<Todo>",
                ]);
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
        self.ty_or_function_type(1);
        self.close(")");
    }

    pub(super) fn interface_or_impl(&mut self, depth: u32) {
        let head = self.pick(&[
            "interface Comparable ",
            "impl Comparable for Version ",
            "impl Customer ",
            "impl lib.Named for Customer ",
            "impl Comparable for lib.Version ",
        ]);
        self.text(head);
        let count = self.rng.below(3);
        self.lines_block(count, |w| {
            if head.starts_with("interface") {
                // A signature has no type parameters. `Self` stands only here (Interfaces, rule 1).
                if w.rng.one_in(3) {
                    let signature = w.pick(&[
                        "function boolean same(Self other)",
                        "function Self next(Self? last, List<Self> rest)",
                        "function Self? parent()",
                    ]);
                    return w.text(signature);
                }
                w.function_name();
                w.params(0);
            } else {
                w.comment_above(8);
                if w.rng.one_in(6) {
                    w.attributes();
                }
                w.function(depth.saturating_sub(1));
            }
        });
    }

    /// `head T x = value`, where `head` is nothing or a modifier.
    pub(super) fn value_decl(&mut self, head: &str, depth: u32) {
        self.text(head);
        self.ty_or_function_type(2);
        self.text(" ");
        let name = self.any_name();
        self.text(name);
        self.text(" =");
        self.space_or_break();
        self.expr(depth);
    }
}
