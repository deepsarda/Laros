//! JavaScript's `new` in a whole program (Language specification → Modules → Replaced JavaScript
//! built-ins; API reference → 3.10 JavaScript globals and what replaces them). Where Laros writes the
//! object in one way, the error at the `new` says it all, so the class's name isn't looked up beside it.
//! Where that goes by what the object is for, the `new` gives way to the class's name, which gets the error
//! that it has without one. What's in the `( )` is looked up as anywhere.
//!
//! What the error says to write is put in its place here, and leaves no error. A class that nothing
//! declares may be a union's case, so whether there is one waits for the types, and none is here.

use laros_diagnostics::{
    NoteId,
    messages::{S149, S156},
};

use crate::advice_put_into_the_program::{Advised, assert_advice_works};
use crate::{
    Expected, assert_errors, error, no_foreign_type, not_laros, unknown_function, unknown_or_text,
};

const LR: &str = "lib/a.lr";

/// `S149` at a `new`.
fn no_new(advice: &str) -> Expected {
    error(S149 {
        word: "new",
        fix: advice,
    })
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
fn a_new_is_the_one_error_where_laros_writes_the_object_in_one_way() {
    for (object, advice) in [
        ("«new» Set(xs)", "Write `Set.from(xs)` instead."),
        ("«new» Map<string, User>()", "Write `{}` instead."),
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

/// "`new Date()` is about the `Date`" (`docs/errors.md` → One error for a line).
#[test]
fn the_classs_name_is_the_one_error_where_what_to_write_goes_by_what_the_object_is_for() {
    for (object, class) in [
        ("new «Date»()", "Date"),
        ("new «Date»", "Date"),
        ("new «Date»(a).getTime()", "Date"),
        ("new «Error»(a)", "Error"),
        ("new «RegExp»(a)", "RegExp"),
        ("new «Intl»", "Intl"),
        ("new «Intl».NumberFormat(a).format(1)", "Intl"),
        ("new «Intl.Collator»().compare(a, b)", "Intl.Collator"),
        ("new «URL»(a, b)", "URL"),
        ("new «WeakMap»<User, string>()", "WeakMap"),
        ("new «Promise»((resolve) => resolve(1))", "Promise"),
        (
            "new «Promise»((resolve, reject) => { reject(a) })",
            "Promise",
        ),
        ("new «Promise»(r => { r(a) })", "Promise"),
    ] {
        println!("{object}");
        assert_errors(&[(LR, &with(object))], &[not_laros(class)]);
    }
}

/// Only the class's name is part of the error of a `new`.
#[test]
fn a_name_in_the_parentheses_of_a_new_is_looked_up_as_ever() {
    let nope = unknown_or_text("nope");
    for (object, of_the_new, other) in [
        (
            "«new» Set(«nope»)",
            no_new("Write `Set.from(nope)` instead."),
            nope.clone(),
        ),
        (
            "«new» Set([a, «nope»])",
            no_new("Write `Set(a, nope)` instead."),
            nope.clone(),
        ),
        (
            "«new» Map([[\"a\", «nope»]])",
            no_new("Write `{ \"a\": nope }` instead."),
            nope.clone(),
        ),
        ("new «Date»(«nope»)", not_laros("Date"), nope.clone()),
        ("new «RegExp»(«nope», a)", not_laros("RegExp"), nope.clone()),
        (
            "«new» Stripe(«nope»).b",
            no_new("Call the class's name: Stripe(nope).b."),
            nope,
        ),
        (
            "new «Promise»((resolve) => «nope»(resolve))",
            not_laros("Promise"),
            unknown_function("nope"),
        ),
        (
            "new «Promise»((resolve) => «setTimeout»(resolve, 5))",
            not_laros("Promise"),
            not_laros("setTimeout"),
        ),
        (
            "new «Error»(«Date.now»())",
            not_laros("Error"),
            not_laros("Date.now"),
        ),
    ] {
        println!("{object}");
        assert_errors(&[(LR, &with(object))], &[of_the_new, other]);
    }
}

/// "A name your file declares or imports is yours", so there's nothing to say of the name in either
/// stage.
#[test]
fn a_new_before_a_class_of_the_projects_own_says_to_call_it() {
    let days = "newtype Date(number)\nnewtype Day(number)\n";
    let file = concat!(
        "import { Date, Day as Proxy } from \"./days\"\n",
        "union Outcome = Done | Error(string text)\n",
        "function void f() {\n",
        "  log.info(\n",
        "    «new» Date(1),\n",
        "    «new» Proxy(1),\n",
        "    «new» Error(\"a\"),\n",
        "    «new» RegExp(1),\n",
        "  )\n",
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
    let no_reg_exp = not_laros("RegExp");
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

/// A type's name isn't called, so there it's `Regex`, "a pattern, in Unicode mode" (API reference → 1.1
/// The types at a glance).
#[test]
fn reg_exp_as_a_type_is_replaced_by_regex_too() {
    let no_reg_exp = no_foreign_type("RegExp");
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

/// "Where a call of one is the value of a `const`, … the line's error is the one about the name". With the
/// value on the next line, the `const` has its own.
#[test]
fn a_reducer_is_the_same_error_by_itself_and_as_a_consts_value() {
    let file = concat!(
        "function number step(number state, string action) { return state + action.length }\n",
        "function void f() {\n",
        "  log.info(«useReducer»(step, 0))\n",
        "  const [state, dispatch] = «useReducer»(step, 0)\n",
        "  «const» [below, send] =\n    «useReducer»(step, 0)\n",
        "  log.info(state, dispatch, below, send)\n",
        "}\n",
    );
    assert_errors(
        &[(LR, file)],
        &[
            not_laros("useReducer"),
            not_laros("useReducer"),
            error(S156 {
                word: "const",
                fix: NoteId::WriteItAndItsUses.with([
                    "mut number below = 0",
                    "below = step(below, …)",
                    "send(…)",
                ]),
            }),
            not_laros("useReducer"),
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
            error(S149 {
                word: "Array.from(new Set(nope))",
                fix: NoteId::WriteInstead.with(["nope.distinct()"]),
            }),
            unknown_or_text("nope"),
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
            "text.graphemes",
            "text.graphemes(a)",
        ],
        [
            "new Intl.NumberFormat(\"en\").format(1)",
            "format",
            "format.number(1)",
        ],
        ["new Number(a)", "number.parse(text)", "number.parse(a)"],
        ["new Array(3)", "List.range", "List.range(0, 3)"],
        ["new RegExp(a)", "regex", "regex(\"a\")"],
        ["new Error(a)", "panic", "panic(a)"],
        ["new User(a)", "User { … }", "User { id: a }"],
        ["new User({ id: a })", "User { … }", "User { id: a }"],
    ]);
}
