//! JavaScript's spread, `...a`, is "code left out" with a value after it, wherever a value, an
//! entry or a parameter goes: one error over the whole of it, the value it spreads included, and
//! what stands around it reads on. Laros has no spread: `appendedAll` and `with` do what it does
//! (API reference → 3.10 JavaScript globals and what replaces them), and the fix writes the one
//! that fits where it stands.

use laros_diagnostics::{NoteId, messages::S068};
use laros_syntax::SyntaxKind;

use crate::{Entry, assert_errors, assert_tree, at, diag};

macro_rules! spread {
    ($($name:ident: $line:literal, $spread:literal, $fix:expr;)*) => {$(
        #[test]
        fn $name() {
            let input = concat!("function void f() {\n  ", $line, "\n  y = 2\n}\n");
            let checked = assert_errors(
                Entry::File,
                input,
                &[diag(S068 { fix: $fix }, at(input, $spread, 0), $spread)],
            );
            assert_eq!(checked.count(SyntaxKind::ASSIGN_STMT), 2);
        }
    )*};
}

spread! {
    a_map_spread_into_a_map: "x = { ...a, \"b\": 1 }", "...a",
        NoteId::SpreadInBraces.with(["a"]);
    a_map_spread_after_an_entry: "x = { \"b\": 1, ...a }", "...a",
        NoteId::SpreadInBraces.with(["a"]);
    a_calls_value_spread_into_a_map: "x = { ...a.b(c), \"b\": 1 }", "...a.b(c)",
        NoteId::SpreadInBraces.with(["a.b(c)"]);
    a_record_spread_into_a_record: "x = Todo { ...a, done: true }", "...a",
        NoteId::SpreadInBraces.with(["a"]);
    a_list_spread_into_a_list: "x = [1, ...a]", "...a",
        NoteId::SpreadInList.with(["a"]);
    a_list_spread_before_an_item: "x = [...a, 1]", "...a",
        NoteId::SpreadInList.with(["a"]);
    a_map_spread_alone_in_its_braces: "x = { ...a }", "...a",
        NoteId::SpreadInBraces.with(["a"]);
    a_record_spread_after_a_field: "x = Todo { done: true, ...a }", "...a",
        NoteId::SpreadInBraces.with(["a"]);
    a_members_list_spread_into_a_list: "x = [...f(1).b, 2]", "...f(1).b",
        NoteId::SpreadInList.with(["f(1).b"]);
    a_spread_as_a_lambdas_only_parameter: "x = (...args) => args", "...args",
        NoteId::TakeAList.with(["List<string> args"]);
    a_list_spread_into_a_calls_arguments: "x = f(...a ?? b)", "...a ?? b",
        NoteId::SpreadInCall.with(["a ?? b"]);
    a_list_spread_after_an_argument: "x = f(1, ...a)", "...a",
        NoteId::SpreadInCall.with(["a"]);
    a_spread_where_a_value_goes: "x = ...a", "...a",
        NoteId::SpreadElsewhere.with(["a"]);
    a_spread_after_a_lambdas_parameters: "x = (number a, ...b) => 1", "...b",
        NoteId::TakeAList.with(["List<string> b"]);
}

/// The errors above are the same with every form. A tree is kept once for each way the parser recovers.
#[test]
fn the_whole_trees_of_spreads() {
    for (name, entry, input) in [
        (
            "a_map_spread_after_an_entry",
            Entry::File,
            "function void f() {\n  x = { \"b\": 1, ...a }\n  y = 2\n}\n",
        ),
        (
            "a_map_spread_alone_in_its_braces",
            Entry::File,
            "function void f() {\n  x = { ...a }\n  y = 2\n}\n",
        ),
        (
            "a_record_spread_after_a_field",
            Entry::File,
            concat!(
                "function void f() {\n",
                "  x = Todo { done: true, ...a }\n",
                "  y = 2\n",
                "}\n"
            ),
        ),
        (
            "a_list_spread_after_an_argument",
            Entry::File,
            "function void f() {\n  x = f(1, ...a)\n  y = 2\n}\n",
        ),
        (
            "a_spread_where_a_value_goes",
            Entry::File,
            "function void f() {\n  x = ...a\n  y = 2\n}\n",
        ),
    ] {
        assert_tree(name, entry, input);
    }
}
