//! Every construct that nests parses at 1,000 levels with no error and no stack overflow, and is
//! one error at the opening that makes 1,001 (Compiler → 10. The front end → The parser →
//! Recovery, "Nesting stops at 1,000 levels": "It keeps one count of the openings that rule
//! counts, open around it: brackets, blocks, elements, holes, and the `<` of a list of type
//! arguments").

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use super::on_small_stack;
use crate::{Entry, check, diag};

/// One construct that holds itself: `before`, then `open` once for each repetition, `middle`,
/// `close` as often, and `after`.
struct Nested {
    entry: Entry,
    before: &'static str,
    open: &'static str,
    middle: &'static str,
    close: &'static str,
    after: &'static str,
    /// The openings `before` leaves open around the first repetition.
    around: usize,
    /// Each opening of `open` in order, and how many of the repetition's own are open once it is,
    /// itself included: `match (a) { _ => ` is `("(", 1)` and `("{", 1)`, since its `)` comes
    /// first.
    openings: &'static [(&'static str, usize)],
    /// The openings one repetition leaves open around the next.
    levels: usize,
    /// The node each repetition makes one of.
    kind: SyntaxKind,
}

const LIMIT: usize = 1_000;

impl Nested {
    fn input(&self, repetitions: usize) -> String {
        [
            self.before,
            &self.open.repeat(repetitions),
            self.middle,
            &self.close.repeat(repetitions),
            self.after,
        ]
        .concat()
    }

    /// The first opening over the limit: the repetition that holds it, counted from `0`, its
    /// place in the input, and its text.
    fn first_over(&self) -> (usize, usize, &'static str) {
        for repetition in 0.. {
            let mut from = 0;
            for &(opening, own) in self.openings {
                let at = from
                    + self.open[from..]
                        .find(opening)
                        .expect("an opening of `open`");
                from = at + opening.len();
                if self.around + repetition * self.levels + own > LIMIT {
                    let start = self.before.len() + repetition * self.open.len() + at;
                    return (repetition, start, opening);
                }
            }
        }
        unreachable!("every repetition opens a level")
    }

    fn assert_the_limit(self) {
        let (fits, at, opening) = self.first_over();
        let checked = check(self.entry, &self.input(fits));
        assert_eq!(checked.diags, [], "{fits} repetitions of {:?}", self.open);
        assert_eq!(
            checked.count(self.kind),
            fits,
            "{:?} in {fits} repetitions of {:?}",
            self.kind,
            self.open
        );
        assert_eq!(checked.count(SyntaxKind::ERROR), 0);

        let checked = check(self.entry, &self.input(fits + 1));
        assert_eq!(
            checked.diags,
            [diag(
                Code::S019,
                at..at + opening.len(),
                opening,
                "this code nests more than 1,000 levels deep, counting brackets, blocks and elements together",
                "Move part of it into a function or a component of its own.",
            )],
            "{} repetitions of {:?}",
            fits + 1,
            self.open
        );
    }
}

macro_rules! nested {
    ($($name:ident: $entry:ident, $before:literal, $open:literal, $middle:literal, $close:literal,
        $after:literal, around $around:literal, $openings:expr, levels $levels:literal, $kind:ident;)*) => {$(
        #[test]
        fn $name() {
            on_small_stack(|| {
                Nested {
                    entry: Entry::$entry,
                    before: $before,
                    open: $open,
                    middle: $middle,
                    close: $close,
                    after: $after,
                    around: $around,
                    openings: &$openings,
                    levels: $levels,
                    kind: SyntaxKind::$kind,
                }
                .assert_the_limit();
            });
        }
    )*};
}

mod values {
    use super::*;

    nested! {
        a_method_call: Body, "x = ", "a.f(", "1", ")", "\n",
            around 0, [("(", 1)], levels 1, CALL_EXPR;
        a_named_argument: Body, "x = ", "f(a: ", "1", ")", "\n",
            around 0, [("(", 1)], levels 1, ARG_LIST;
        an_index: Body, "x = ", "a[", "1", "]", "\n",
            around 0, [("[", 1)], levels 1, INDEX_EXPR;
        a_map: Body, "x = ", "{ \"a\": ", "1", " }", "\n",
            around 0, [("{", 1)], levels 1, MAP_EXPR;
        a_maps_key: Body, "x = ", "{ (", "1", "): 1 }", "\n",
            around 0, [("{", 1), ("(", 2)], levels 2, MAP_EXPR;
        a_lambda_with_a_block: Body, "x = ", "() => { ", "g", " }", "\n",
            around 0, [("(", 1), ("{", 1)], levels 1, LAMBDA_EXPR;
        a_lambda_in_a_call: Body, "x = ", "f(() => ", "1", ")", "\n",
            around 0, [("(", 1), ("(", 2)], levels 1, LAMBDA_EXPR;
        an_if_values_block: Body, "x = ", "if (a) { ", "1", " } else { 1 }", "\n",
            around 0, [("(", 1), ("{", 1)], levels 1, CONDITION;
        an_if_values_else_block: Body, "x = ", "if (a) { 1 } else { ", "1", " }", "\n",
            around 0, [("(", 1), ("{", 1), ("{", 1)], levels 1, CONDITION;
        an_if_values_condition: Body, "x = ", "if (", "a", ") 1 else 2", "\n",
            around 0, [("(", 1)], levels 1, IF_EXPR;
        a_timers_length: Body, "", "after(", "a", ") { }", "\n",
            around 0, [("(", 1)], levels 1, TIMER_EXPR;
        a_matchs_subject: Body, "x = ", "match (", "a", ") { _ => 1 }", "\n",
            around 0, [("(", 1)], levels 1, MATCH_EXPR;
        a_match_arms_block: Body, "x = ", "match (a) { _ => { ", "1", " } }", "\n",
            around 0, [("(", 1), ("{", 1), ("{", 2)], levels 2, MATCH_EXPR;
        an_element_in_a_strings_hole: Body, "x = ", "\"${<b>@{", "a", "}</b>}\"", "\n",
            around 0, [("${", 1), ("<", 2), ("@{", 3)], levels 3, STRING_INTERP;
        a_case_pattern: Body, "x = match (a) { ", "A(", "_", ")", " => 1 }\n",
            around 1, [("(", 1)], levels 1, CASE_PAT;
        a_case_pattern_after_a_bar: Body, "x = match (a) { ", "A(B | C(", "_", "))", " => 1 }\n",
            around 1, [("(", 1), ("(", 2)], levels 2, OR_PAT;
    }
}

mod statements {
    use super::*;

    nested! {
        an_if_statement: Body, "", "if (a) { ", "g", " }", "\n",
            around 0, [("(", 1), ("{", 1)], levels 1, IF_STMT;
        an_else_block: Body, "", "if (a) { } else { ", "g", " }", "\n",
            around 0, [("(", 1), ("{", 1), ("{", 1)], levels 1, ELSE_BRANCH;
        a_for_statement: Body, "", "for (number a of b) { ", "g", " }", "\n",
            around 0, [("(", 1), ("{", 1)], levels 1, FOR_STMT;
        a_while_statement: Body, "", "while (a) { ", "g", " }", "\n",
            around 0, [("(", 1), ("{", 1)], levels 1, WHILE_STMT;
        a_match_statement: Body, "", "match (a) { _ => ", "g", " }", "\n",
            around 0, [("(", 1), ("{", 1)], levels 1, MATCH_EXPR;
        an_effect: Body, "", "effect { ", "g", " }", "\n",
            around 0, [("{", 1)], levels 1, EFFECT_DECL;
        a_timer: Body, "", "after(1.seconds) { ", "g", " }", "\n",
            around 0, [("(", 1), ("{", 1)], levels 1, TIMER_EXPR;
        a_function_in_a_function: Body, "", "function void f() { ", "g", " }", "\n",
            around 0, [("(", 1), ("{", 1)], levels 1, FUNCTION_DECL;
    }
}

mod markup {
    use super::*;

    nested! {
        an_insertion: Body, "x = ", "<b>@{", "a", "}</b>", "\n",
            around 0, [("<", 1), ("@{", 2)], levels 2, INSERTION_EXPR;
        an_attributes_value: Body, "x = ", "<b a=@{", "a", "}></b>", "\n",
            around 0, [("<", 1), ("@{", 2)], levels 2, ATTR_VALUE_HOLE;
        a_hole_in_a_quoted_attribute: Body, "x = ", "<b a=\"@{", "a", "}\"></b>", "\n",
            around 0, [("<", 1), ("@{", 2)], levels 2, TAG_ATTRIBUTE;
        an_at_if: Content, "", "<b>@if (a) { ", "", " }</b>", "\n",
            around 0, [("<", 1), ("(", 2), ("{", 2)], levels 2, MARKUP_IF;
        an_at_ifs_else: Content, "", "<b>@if (a) { } else { ", "", " }</b>", "\n",
            around 0, [("<", 1), ("(", 2), ("{", 2), ("{", 2)], levels 2, ELSE_BRANCH;
        an_at_for: Content, "", "<b>@for (number a of b; key a) { ", "", " }</b>", "\n",
            around 0, [("<", 1), ("(", 2), ("{", 2)], levels 2, MARKUP_FOR;
        an_at_match: Content, "", "<b>@match (a) { _ => ", "null", " }</b>", "\n",
            around 0, [("<", 1), ("(", 2), ("{", 2)], levels 2, MATCH_ARM;
    }
}

mod types {
    use super::*;

    nested! {
        a_type_argument_in_a_record: File, "record R { ", "List<", "number", ">", " a }\n",
            around 1, [("<", 1)], levels 1, TYPE_ARG_LIST;
        a_type_in_parentheses: Body, "", "(", "number", ")", " x = 1\n",
            around 0, [("(", 1)], levels 1, PAREN_TYPE;
        a_function_types_parameter: Body, "", "(", "number", ") => number", " x = 1\n",
            around 0, [("(", 1)], levels 1, FUNCTION_TYPE;
        a_nullable_type: Body, "", "(", "number", ")?", " x = 1\n",
            around 0, [("(", 1)], levels 1, NULLABLE_TYPE;
        a_function_parameters_parameter: File, "function void f(", "void a(", "", ")", ") { }\n",
            around 1, [("(", 1)], levels 1, PARAM;
    }
}

mod declarations {
    use super::*;

    nested! {
        a_parameters_default: File, "function void f(number a = ", "(", "1", ")", ") { }\n",
            around 1, [("(", 1)], levels 1, PAREN_EXPR;
        a_fields_default: File, "record R { number a = ", "(", "1", ")", " }\n",
            around 1, [("(", 1)], levels 1, PAREN_EXPR;
        an_attributes_argument: File, "@a(", "f(", "1", ")", ")\nfunction void f() { }\n",
            around 1, [("(", 1)], levels 1, CALL_EXPR;
        a_heads_value: File, "page P() { head { title: ", "(", "\"\"", ")", " } }\n",
            around 2, [("(", 1)], levels 1, PAREN_EXPR;
        an_impls_functions_block:
            File, "impl A for B { function void f() { ", "if (a) { ", "g", " }", " } }\n",
            around 2, [("(", 1), ("{", 1)], levels 1, IF_STMT;
        a_config_block: File, "config {\n", "a {\n", "", "}\n", "}\n",
            around 1, [("{", 1)], levels 1, CONFIG_ENTRY;
        a_config_settings_map: File, "config { a: ", "{ \"b\": ", "1", " }", " }\n",
            around 1, [("{", 1)], levels 1, MAP_ENTRY;
        a_stores_functions_block:
            File, "store S { function void f() { ", "if (a) { ", "g", " }", " } }\n",
            around 2, [("(", 1), ("{", 1)], levels 1, IF_STMT;
        an_env_entrys_default: File, "config { env { string a = ", "(", "\"\"", ")", " } }\n",
            around 2, [("(", 1)], levels 1, PAREN_EXPR;
    }
}
