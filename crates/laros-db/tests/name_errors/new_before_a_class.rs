//! JavaScript's `new` in a whole program (Language specification → Modules → Replaced JavaScript
//! built-ins; API reference → 3.10 JavaScript globals and what replaces them). It's one error, by the row of
//! the table of words. A class with a row of its own has that one, as `Date` does, and the `new` gives way
//! to it. What's in the `( )` is looked up as anywhere.
//!
//! A class that nothing declares may be a union's case, so whether there is one waits for the types, and
//! none is here.

use laros_diagnostics::words::Place;

use crate::advice_put_into_the_program::{Advised, assert_advice_works};
use crate::{
    Expected, assert_errors, no_foreign_type, not_laros, of_word, unknown_function, unknown_or_text,
};

const LR: &str = "lib/a.lr";

/// The error at a `new`, or at one with its class.
fn no_new(marked: &str) -> Expected {
    of_word(marked, Place::Before)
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

/// The `new` is a mistake of the grammar and a class that Laros hasn't got one of the names, so it takes the
/// whole program to see that there's only one.
#[test]
fn a_new_is_the_one_error_where_its_class_has_none() {
    for (object, marked) in [
        ("«new Set»(xs)", "new Set"),
        ("«new Map»<string, User>()", "new Map"),
        ("«new» Stripe(a)", "new"),
        ("«new» Item(1)", "new"),
        ("«new» User(a)", "new"),
        ("«new» ui.Card(a).b", "new"),
    ] {
        println!("{object}");
        assert_errors(&[(LR, &with(object))], &[no_new(marked)]);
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
        ("«new Set»(«nope»)", no_new("new Set"), nope.clone()),
        ("«new Set»([a, «nope»])", no_new("new Set"), nope.clone()),
        (
            "«new Map»([[\"a\", «nope»]])",
            no_new("new Map"),
            nope.clone(),
        ),
        ("new «Date»(«nope»)", not_laros("Date"), nope.clone()),
        ("new «RegExp»(«nope», a)", not_laros("RegExp"), nope.clone()),
        ("«new» Stripe(«nope»).b", no_new("new"), nope),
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
fn a_new_before_a_class_of_the_projects_own_is_the_one_error() {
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
        &[no_new("new"), no_new("new"), no_new("new"), no_new("new")],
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

/// "Where a call of one is the value of a `const`, … the line's error is the one about the name".
#[test]
fn a_reducer_is_the_same_error_by_itself_and_as_a_consts_value() {
    let file = concat!(
        "function number step(number state, string action) { return state + action.length }\n",
        "function void f() {\n",
        "  log.info(«useReducer»(step, 0))\n",
        "  const [state, dispatch] = «useReducer»(step, 0)\n",
        "  log.info(state, dispatch)\n",
        "}\n",
    );
    assert_errors(
        &[(LR, file)],
        &[not_laros("useReducer"), not_laros("useReducer")],
    );
}
