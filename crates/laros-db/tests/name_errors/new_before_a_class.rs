//! JavaScript's `new` in a whole program. The error at the `new` says it all, so the class's name isn't
//! looked up beside it, and what's in its `( )` is, as anywhere (Language specification → Modules →
//! Replaced JavaScript built-ins; API reference → 3.10 JavaScript globals and what replaces them).
//! Without the `new`, the name alone gets the same table's error.
//!
//! What the error says to write is put in its place here, and leaves no error. A class that nothing
//! declares may be a union's case, so whether there is one waits for the types, and none is here.

use laros_diagnostics::Code;

use crate::advice_put_into_the_program::{Advised, assert_advice_works};
use crate::{Expected, assert_errors, error, unknown};

const LR: &str = "lib/a.lr";

const DATE: &str = "Use `time.now()` and the date types.";
const PROMISE: &str = "Use line order in server code, browser functions and worker functions, and an \
                       `Async` in components.";
const PATTERN: &str =
    "Use `regex(\"…\")`, with its pattern written out as a string, and its type `Regex`.";

/// `S149` at a `new`.
fn no_new(advice: &str) -> Expected {
    error(Code::S149, "Laros has no `new`", advice)
}

/// `F008` at a name that Laros has something else for.
fn replaced(name: &str, advice: &str) -> Expected {
    error(Code::F008, &format!("Laros has no `{name}`"), advice)
}

/// A program with `code` as an argument, where the names of [`IN_SCOPE`] are declared.
fn with(code: &str) -> String {
    IN_SCOPE.1.replace('§', code)
}

/// What the objects below are made with, a class of a package, and one of the file's own.
const IN_SCOPE: (&str, &str) = (
    LR,
    concat!(
        "import Stripe from \"some-package\"\n",
        "import * as ui from \"other-package\"\n",
        "newtype Item(number)\n",
        "record User { string id }\n",
        "function void f(List<User> users, List<string> xs, List<MapEntry<string, number>> pairs, string a, string b, Bytes bytes) {\n",
        "  log.info(§)\n",
        "}\n",
    ),
);

/// `S149` is a mistake of the grammar and `F008` one of the names, so it takes the whole program to
/// see that there's only one.
#[test]
fn a_new_is_the_one_error_and_its_classs_name_is_no_other() {
    for (object, advice) in [
        ("«new» Date()", DATE),
        ("«new» Date", DATE),
        ("«new» Date(a).getTime()", DATE),
        ("«new» Error(a)", "Use `Result`, `?` and `panic`."),
        ("«new» RegExp(a)", PATTERN),
        ("«new» Intl.NumberFormat(a).format(1)", "Use `format.…`."),
        ("«new» URL(a, b)", "Use `Url`."),
        (
            "«new» WeakMap<User, string>()",
            "Write this code without `WeakMap`: Laros has none, and needs nothing in its place.",
        ),
        ("«new» Set(xs)", "Write `Set.from(xs)` instead."),
        ("«new» Map<string, User>()", "Write `{}` instead."),
        ("«new» Promise((resolve) => resolve(1))", PROMISE),
        ("«new» Promise((resolve, reject) => { reject(a) })", PROMISE),
        ("«new» Promise(r => { r(a) })", PROMISE),
        ("«new» Stripe(a)", "Call the class's name: Stripe(a)."),
        ("«new» Item(1)", "Call the class's name: Item(1)."),
        ("«new» User(a)", "Write `User { … }` instead."),
        ("«new» Set([...xs])", "Write `Set.from(xs)` instead."),
        ("«new» ui.Card(a).b", "Call the class's name: ui.Card(a).b."),
    ] {
        println!("{object}");
        assert_errors(&[(LR, &with(object))], &[no_new(advice)]);
    }
}

/// Only the class's name is part of the error at the `new`.
#[test]
fn a_name_in_the_parentheses_of_a_new_is_looked_up_as_ever() {
    let nope = unknown("nope", None);
    for (object, advice, others) in [
        (
            "«new» Set(«nope»)",
            "Write `Set.from(nope)` instead.",
            vec![nope.clone()],
        ),
        (
            "«new» Set([a, «nope»])",
            "Write `Set(a, nope)` instead.",
            vec![nope.clone()],
        ),
        (
            "«new» Map([[\"a\", «nope»]])",
            "Write `{ \"a\": nope }` instead.",
            vec![nope.clone()],
        ),
        ("«new» Date(«nope»)", DATE, vec![nope.clone()]),
        ("«new» RegExp(«nope», a)", PATTERN, vec![nope.clone()]),
        (
            "«new» Stripe(«nope»).b",
            "Call the class's name: Stripe(nope).b.",
            vec![nope.clone()],
        ),
        (
            "«new» Promise((resolve) => «nope»(resolve))",
            PROMISE,
            vec![nope],
        ),
        (
            "«new» Promise((resolve) => «setTimeout»(resolve, 5))",
            PROMISE,
            vec![replaced(
                "setTimeout",
                "Use `after(500ms) { ... }` to run code once, or `every(...)` to repeat.",
            )],
        ),
        (
            "«new» Error(«Date».now())",
            "Use `Result`, `?` and `panic`.",
            vec![replaced("Date", "Use `time.now()`.")],
        ),
    ] {
        println!("{object}");
        let mut expected = vec![no_new(advice)];
        expected.extend(others);
        assert_errors(&[(LR, &with(object))], &expected);
    }
}

/// "A name your file declares or imports is yours", so there's nothing to say of the name in either
/// stage.
#[test]
fn a_new_before_a_class_of_the_projects_own_says_to_call_it() {
    let days = "export newtype Date(number)\nexport newtype Day(number)\n";
    let file = concat!(
        "import { Date, Day as Proxy } from \"./days\"\n",
        "union Outcome = Done | Error(string text)\n",
        "function void f() {\n",
        "  log.info(«new» Date(1), «new» Proxy(1), «new» Error(\"a\"), «new» RegExp(1))\n",
        "}\n",
        "newtype RegExp(number)\n",
    );
    assert_errors(
        &[("lib/days.lr", days), (LR, file)],
        &[
            no_new("Call the class's name: Date(1)."),
            no_new("Call the class's name: Proxy(1)."),
            no_new("Call the class's name: Error(\"a\")."),
            no_new("Call the class's name: RegExp(1)."),
        ],
    );
}

/// "`RegExp`, `new RegExp("a", "i")` | `regex("a", ignoreCase: true)`": the name is replaced with a
/// `new` before it or not.
#[test]
fn reg_exp_by_itself_is_replaced_by_regex() {
    let no_reg_exp = replaced("RegExp", PATTERN);
    for code in [
        "«RegExp»(\"a\")",
        "«RegExp»(a, \"i\")",
        "«RegExp»",
        "«RegExp».escape(a)",
        "xs.map(«RegExp»)",
    ] {
        println!("{code}");
        assert_errors(&[(LR, &with(code))], std::slice::from_ref(&no_reg_exp));
    }
}

/// A type's name isn't called, so the words name `Regex` too, "a pattern, in Unicode mode" (API
/// reference → 1.1 The types at a glance).
#[test]
fn reg_exp_as_a_type_is_replaced_by_regex_too() {
    let no_reg_exp = replaced("RegExp", PATTERN);
    for file in [
        "function void g(«RegExp» r) { log.info(r) }\n",
        "function void g(«RegExp»? r, List<string> xs) { log.info(r, xs) }\n",
        "function void g(List<«RegExp»> all) { log.info(all) }\n",
        "function «RegExp» g() { return regex(\"a\") }\n",
        "function void g() {\n  «RegExp» r = regex(\"a\")\n  log.info(r)\n}\n",
        "function void g() { log.info((«RegExp» r) => r) }\n",
        "record Rule { «RegExp» pattern }\n",
        "«RegExp» digits = regex(\"a\")\n",
    ] {
        println!("{file}");
        assert_errors(&[(LR, file)], std::slice::from_ref(&no_reg_exp));
    }
    assert_advice_works(&[Advised {
        place: (LR, "function void g(§ r) { log.info(r) }\n"),
        written: "RegExp",
        advice: "Regex",
        followed: "Regex",
    }]);
}

/// "Where a call of one is the value of a `const`, … both together are one error, whose advice is the
/// Laros form".
#[test]
fn a_reducer_is_one_error_by_itself_and_one_with_its_const() {
    let file = concat!(
        "function number step(number state, string action) { return state + action.length }\n",
        "function void f() {\n",
        "  log.info(«useReducer»(step, 0))\n",
        "  «const» [state, dispatch] = useReducer(step, 0)\n",
        "  log.info(state, dispatch)\n",
        "}\n",
    );
    assert_errors(
        &[(LR, file)],
        &[
            replaced(
                "useReducer",
                "Use `mut number state = 0`, and `state = reducer(state, …)` for `dispatch(…)`.",
            ),
            error(
                Code::S156,
                "Laros has no `const`",
                "Write `mut number state = 0`, and `state = step(state, …)` for `dispatch(…)`.",
            ),
        ],
    );
}

/// The rows of a table of objects in [`IN_SCOPE`], each with the code its error shows and what stands
/// there once that's followed.
#[track_caller]
fn assert_each_advice_works(rows: &[[&str; 3]]) {
    let rows: Vec<Advised<'_>> = rows
        .iter()
        .map(|&[written, advice, followed]| Advised {
            place: IN_SCOPE,
            written,
            advice,
            followed,
        })
        .collect();
    assert_advice_works(&rows);
}

/// The advice is the object's whole code, so it's put there as it stands.
#[test]
fn the_code_that_the_error_writes_for_an_object_has_no_error_in_its_place() {
    let regex = "regex(\"a\", ignoreCase: true, multiline: true, dotAll: true)";
    let rows = [
        ["new Set(xs)", "Set.from(xs)"],
        ["new Set<string>(xs)", "Set.from(xs)"],
        [
            "new Set(xs.map((string x) => x.trim()))",
            "Set.from(xs.map((string x) => x.trim()))",
        ],
        ["new Set()", "Set()"],
        ["new Set", "Set()"],
        ["new Set([])", "Set()"],
        ["new Set<string>()", "Set<string>()"],
        ["new Set([...xs])", "Set.from(xs)"],
        ["new Set([a, b])", "Set(a, b)"],
        ["new Set([\n    a,\n    b,\n  ])", "Set(a, b)"],
        ["new Map()", "{}"],
        ["new Map", "{}"],
        ["new Map<string, number>()", "{}"],
        ["new Map([[\"a\", 1]])", "{ \"a\": 1 }"],
        [
            "new Map([\n    [\"a\", 1],\n    [\"b\", 2],\n  ])",
            "{ \"a\": 1, \"b\": 2 }",
        ],
        ["new Map([[1, a]])", "{ 1: a }"],
        ["new Map(pairs)", "Map.from(pairs)"],
        ["new Map([...pairs])", "Map.from(pairs)"],
        [
            "new Map(users.map((User u) => [u.id, u]))",
            "users.indexedBy((User u) => u.id)",
        ],
        [
            "new Map(xs.map((string x) => [x.trim(), x]))",
            "xs.indexedBy((string x) => x.trim())",
        ],
        ["new RegExp(\"a\")", "regex(\"a\")"],
        ["new RegExp(\"a\", \"i\")", "regex(\"a\", ignoreCase: true)"],
        ["new RegExp(\"a\", \"gimsu\")", regex],
        ["new RegExp(\"^\\\\d+$\", \"g\")", "regex(\"^\\\\d+$\")"],
        ["new Array()", "[]"],
        ["new Array(a, b)", "[a, b]"],
        ["new Object()", "{}"],
        ["new Stripe(a)", "Stripe(a)"],
        ["new Stripe", "Stripe()"],
        ["new Stripe(a).b.c(1)", "Stripe(a).b.c(1)"],
        ["new Item(1)", "Item(1)"],
        ["new ui.Card", "ui.Card()"],
        ["new ui.Card(a).b", "ui.Card(a).b"],
        ["new ui.Card<string>(a).b.c", "ui.Card<string>(a).b.c"],
    ]
    .map(|[written, advice]| [written, advice, advice]);
    assert_each_advice_works(&rows);
}

/// The advice is for the object alone, and what goes on after it stays.
#[test]
fn the_code_goes_before_the_members_that_stood_after_the_object() {
    assert_each_advice_works(&[
        ["new Set(xs).has(a)", "Set.from(xs)", "Set.from(xs).has(a)"],
        ["new Map().get(a)", "{}", "{}.get(a)"],
        [
            "new RegExp(\"a\", \"i\").test(b)",
            "regex(\"a\", ignoreCase: true)",
            "regex(\"a\", ignoreCase: true).test(b)",
        ],
    ]);
}

/// "`List<T> distinct()` | Drops repeats, keeping the first | Replaces `[...new Set(a)]`": the advice
/// is for the whole of it.
#[test]
fn a_list_made_of_a_new_set_is_one_error_and_distinct_has_none() {
    let rows = [
        ["[...new Set(xs)]", "xs.distinct()"],
        ["Array.from(new Set(xs))", "xs.distinct()"],
        ["Array.from(new Set<string>(xs))", "xs.distinct()"],
        [
            "[...new Set(xs.map((string x) => x.trim()))]",
            "xs.map((string x) => x.trim()).distinct()",
        ],
        ["[...new Set([a, b])]", "[a, b].distinct()"],
        ["[...new Set(xs ?? [a])]", "(xs ?? [a]).distinct()"],
    ]
    .map(|[written, advice]| [written, advice, advice]);
    assert_each_advice_works(&rows);
    assert_errors(
        &[(LR, &with("«Array.from(new Set(«nope»))»"))],
        &[
            error(
                Code::S149,
                "Laros has no `Array.from(new Set(nope))`",
                "Write `nope.distinct()` instead.",
            ),
            unknown("nope", None),
        ],
    );
}

/// Where what to write goes by what the object is for, the advice names it, and a use of it is right.
#[test]
fn what_the_error_names_for_an_object_is_there_in_laros() {
    assert_each_advice_works(&[
        ["new Date()", "time.now()", "time.now()"],
        ["new URL(\"https://a.b\")", "Url", "Url(\"https://a.b\")"],
        ["new URL(a)", "Url", "Url.parse(a)"],
        [
            "new TextEncoder().encode(a)",
            "Bytes.from(text)",
            "Bytes.from(a)",
        ],
        [
            "new TextDecoder().decode(bytes)",
            "string.from(bytes)",
            "string.from(bytes)",
        ],
        [
            "new Intl.Collator().compare(a, b)",
            "text.compare(a, b)",
            "text.compare(a, b)",
        ],
        [
            "new Intl.Segmenter(\"en\").segment(a)",
            "text.graphemes(s)",
            "text.graphemes(a)",
        ],
        [
            "new Intl.NumberFormat(\"en\").format(1)",
            "format.…",
            "format.number(1)",
        ],
        ["new Number(a)", "number.parse(text)", "number.parse(a)"],
        ["new Array(3)", "List.range", "List.range(0, 3)"],
        ["new RegExp(a)", "regex(\"…\")", "regex(\"a\")"],
        ["new Error(a)", "panic", "panic(a)"],
        ["new User(a)", "User { … }", "User { id: a }"],
        ["new User({ id: a })", "User { … }", "User { id: a }"],
    ]);
}
