//! JavaScript's spread, `...a`, is "code left out" with a value after it, wherever a value, an
//! entry or a parameter goes: one error over the whole of it, the value it spreads included, and
//! what stands around it reads on. Laros has no spread: `appendedAll` and `with` do what it does
//! (API reference → 3.10 JavaScript globals and what replaces them), and the fix writes the one
//! that fits where it stands.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::{Entry, assert_parse, at, diag};

macro_rules! spread {
    ($($name:ident: $line:literal, $spread:literal, $fix:literal;)*) => {$(
        #[test]
        fn $name() {
            let input = concat!("function void f() {\n  ", $line, "\n  y = 2\n}\n");
            let checked = assert_parse(
                stringify!($name),
                Entry::File,
                input,
                &[diag(
                    Code::S068,
                    at(input, $spread, 0),
                    $spread,
                    "`...` isn't valid Laros code",
                    $fix,
                )],
            );
            assert_eq!(checked.count(SyntaxKind::ASSIGN_STMT), 2);
        }
    )*};
}

spread! {
    a_map_spread_into_a_map: "x = { ...a, \"b\": 1 }", "...a",
        "To copy a with a change, use its `with`: a.with(name: value) for a record, a.with(key, value) for a map.";
    a_map_spread_after_an_entry: "x = { \"b\": 1, ...a }", "...a",
        "To copy a with a change, use its `with`: a.with(name: value) for a record, a.with(key, value) for a map.";
    a_calls_value_spread_into_a_map: "x = { ...a.b(c), \"b\": 1 }", "...a.b(c)",
        "To copy a.b(c) with a change, use its `with`: a.b(c).with(name: value) for a record, a.b(c).with(key, value) for a map.";
    a_record_spread_into_a_record: "x = Todo { ...a, done: true }", "...a",
        "To copy a with a change, use its `with`: a.with(name: value) for a record, a.with(key, value) for a map.";
    a_list_spread_into_a_list: "x = [1, ...a]", "...a",
        "To join lists, write a.appendedAll(more). To add one item, write a.appended(item).";
    a_list_spread_before_an_item: "x = [...a, 1]", "...a",
        "To join lists, write a.appendedAll(more). To add one item, write a.appended(item).";
    a_map_spread_alone_in_its_braces: "x = { ...a }", "...a",
        "To copy a with a change, use its `with`: a.with(name: value) for a record, a.with(key, value) for a map.";
    a_record_spread_after_a_field: "x = Todo { done: true, ...a }", "...a",
        "To copy a with a change, use its `with`: a.with(name: value) for a record, a.with(key, value) for a map.";
    a_members_list_spread_into_a_list: "x = [...f(1).b, 2]", "...f(1).b",
        "To join lists, write f(1).b.appendedAll(more). To add one item, write f(1).b.appended(item).";
    a_spread_as_a_lambdas_only_parameter: "x = (...args) => args", "...args",
        "Take a list instead, like: List<string> args";
    a_list_spread_into_a_calls_arguments: "x = f(...a ?? b)", "...a ?? b",
        "Write each argument, or let the function take a list and pass a ?? b.";
    a_list_spread_after_an_argument: "x = f(1, ...a)", "...a",
        "Write each argument, or let the function take a list and pass a.";
    a_spread_where_a_value_goes: "x = ...a", "...a",
        "Write out what it stands for.";
    a_spread_after_a_lambdas_parameters: "x = (number a, ...b) => 1", "...b",
        "Take a list instead, like: List<string> b";
}
