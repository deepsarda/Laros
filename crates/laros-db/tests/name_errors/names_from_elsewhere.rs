//! "The names people bring along from React and from other languages get the same error, like
//! '`useState` comes from React, and Laros doesn't need it', with what to write. As with the names above, one that your file declares or
//! imports is yours" (API reference → 3.10 JavaScript globals and what replaces them).

use laros_diagnostics::{Arg, NoteId, messages::S156};

use crate::{
    Expected, assert_errors, assert_no_errors, error, not_laros, unknown, unknown_or_text,
};

const PATH: &str = "lib/a.lr";

/// Where a name of the table is another language's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Meant {
    Anywhere,
    /// By itself it may as well be a variable that nobody declared: `len`, `range`.
    Called,
}

use Meant::{Anywhere, Called};

/// The table's names. The tag `f` has tests of its own, and so have `this`, `props` and `Fragment`,
/// which go by where they stand.
const NAMES: [(&str, Meant); 26] = [
    ("useState", Anywhere),
    ("useReducer", Anywhere),
    ("useEffect", Anywhere),
    ("useLayoutEffect", Anywhere),
    ("useMemo", Anywhere),
    ("useRef", Anywhere),
    ("useCallback", Anywhere),
    ("memo", Called),
    ("forwardRef", Anywhere),
    ("useContext", Anywhere),
    ("createContext", Anywhere),
    ("undefined", Anywhere),
    ("nil", Anywhere),
    ("print", Anywhere),
    ("println", Anywhere),
    ("printf", Anywhere),
    ("len", Called),
    ("range", Called),
    ("str", Called),
    ("require", Called),
    ("not", Called),
    ("typeof", Called),
    ("onMount", Called),
    ("onDestroy", Called),
    ("lambda", Anywhere),
    ("super", Anywhere),
];

/// What stands around a name that's a value of its own, where it may also be a text without its quotes.
const WHOLE_VALUES: [&str; 5] = [
    "log.info(§)",
    "[1, §]",
    "string a = §",
    "title=@{§}",
    "go(string a = §)",
];

/// Each place where code stands, with `§` for the code.
const PLACES: [(&str, &str); 16] = [
    (PATH, "function void go() { § }\n"),
    (PATH, "function void go() { log.info(§) }\n"),
    (PATH, "function void go() { log.info(() => [1, §]) }\n"),
    (PATH, "function void go() { log.info(\"a @{§} b\") }\n"),
    (PATH, "function void go() { if (§ != 1) { return } }\n"),
    (
        PATH,
        "function void go() { function void inner() { log.info(§) }; inner() }\n",
    ),
    (PATH, "function void go(string a = §) { log.info(a) }\n"),
    (PATH, "string a = §\n"),
    (PATH, "record R { string a = § }\n"),
    (
        PATH,
        "record R { string s }\nimpl R { function void go() { log.info(§) } }\n",
    ),
    ("lib/a.test.lr", "test \"a\" { log.info(§) }\n"),
    ("lib/a.store.lr", "store S { mut number n = § }\n"),
    (
        "components/a.component.lr",
        "component C() { <p>@{§}</p> }\n",
    ),
    (
        "components/a.component.lr",
        "component C() { <p title=@{§}>a</p> }\n",
    ),
    (
        "components/a.component.lr",
        "component C() { <b on:click=@{() => §}>a</b> }\n",
    ),
    (
        "routes/page.lr",
        "page P() {\n  head { title: § }\n  <p>a</p>\n}\n",
    ),
];

#[test]
fn a_name_from_react_or_another_language_is_one_error_with_its_laros_form_wherever_its_called() {
    for (name, _) in NAMES {
        for (path, place) in PLACES {
            println!("{name} in {place}");
            let file = place.replace('§', &format!("«{name}»(1)"));
            assert_errors(&[(path, &file)], &[not_laros(name)]);
        }
    }
}

/// `items.forEach(print)`. By itself `len` or `range` is a variable that's missing, and "`x.length`"
/// would point away from that.
#[test]
fn a_name_by_itself_is_one_from_elsewhere_unless_it_could_be_a_missing_variable() {
    for (name, meant) in NAMES {
        for (path, place) in PLACES {
            println!("{name} in {place}");
            let whole = WHOLE_VALUES.iter().any(|around| place.contains(around));
            let expected = match (name, meant) {
                ("undefined" | "nil", _) => not_laros(name).rewritten_as("null"),
                (_, Anywhere) => not_laros(name),
                (_, Called) if whole => unknown_or_text(name),
                (_, Called) => unknown(name, None),
            };
            let file = place.replace('§', &format!("«{name}»"));
            assert_errors(&[(path, &file)], &[expected]);
        }
    }
}

/// Before a member nothing is called either, and there `null` isn't what to write for `undefined`:
/// a swap would leave `null.size`.
#[test]
fn a_name_before_a_member_has_no_safe_edit() {
    for (name, meant) in NAMES {
        let expected = match meant {
            Anywhere => not_laros(name),
            Called => unknown(name, None),
        };
        for member in ["size", "size()", "size.width"] {
            println!("{name}.{member}");
            let file = format!("function void go() {{ log.info(«{name}».{member}) }}\n");
            assert_errors(&[(PATH, &file)], std::slice::from_ref(&expected));
        }
    }
}

/// "`undefined`, `nil` | `null`", which `laros fix` writes wherever one of them is a value alone.
#[test]
fn undefined_and_nil_are_rewritten_as_null() {
    for name in ["undefined", "nil"] {
        let null = not_laros(name).rewritten_as("null");
        for code in [
            "if (x == «§») { log.info(1) }",
            "if («§» != x) { log.info(1) }",
            "log.info(x ?? «§»)",
            "log.info(a: «§»)",
            "log.info([«§»], («§»))",
            "x = «§»",
            "return «§»",
            "x = if (x == 1) «§» else 2",
        ] {
            println!("{code}");
            let code = code.replace('§', name);
            let file = format!(
                "function number? go() {{\n  mut number? x = 1\n  {code}\n  return x\n}}\n"
            );
            let count = code.matches('«').count();
            assert_errors(&[(PATH, &file)], &vec![null.clone(); count]);
        }
    }
}

/// "One that your file declares or imports is yours", as `memo` and `print` below are.
#[test]
fn a_name_the_file_declares_or_imports_is_its_own() {
    let other = concat!(
        "export function number §(number a) { return a }\n",
        "export function number other() { return 1 }\n",
    );
    for name in NAMES.map(|(name, _)| name).into_iter().chain(["f"]) {
        for file in [
            "function number §(number a) { return a }\nfunction void go() { log.info(§(1), §) }\n",
            "number § = 1\nfunction void go() { log.info(§(1), §, §.size) }\n",
            "function void go(number §) { log.info(§(1), §, §.size) }\n",
            "function void go() {\n  number § = 1\n  log.info(§(1), §, §.size)\n}\n",
            "function void go() {\n  function number §() { return 1 }\n  log.info(§(1), §)\n}\n",
            "function void go(List<number> l) { for (number § of l) { log.info(§(1), §) } }\n",
            "function void go(List<number> l) { l.forEach((number §) => log.info(§(1), §)) }\n",
            "function number go(Result<number, string> r) { return match (r) { Ok(§) => §(1); Err => 1 } }\n",
            "import { § } from \"./b.server\"\nfunction void go() { log.info(§(1), §) }\n",
            "import * as § from \"./b.server\"\nfunction void go() { log.info(§.other(), §) }\n",
            "import { § } from \"react-use\"\nfunction void go() { log.info(§(1), §, §.size) }\n",
            "import § from \"dayjs\"\nfunction void go() { log.info(§(1), §, §.size) }\n",
        ] {
            println!("{name} in {file}");
            let [file, other] = [file, other].map(|text| text.replace('§', name));
            assert_no_errors(&[("lib/a.server.lr", &file), ("lib/b.server.lr", &other)]);
        }
    }
}

/// What a name after a `.`, or before a `:`, is called is its value's or its function's business:
/// "`dom.window.print()`" is the browser's own.
#[test]
fn a_member_a_field_or_an_argument_may_have_any_of_the_names() {
    for name in NAMES.map(|(name, _)| name).into_iter().chain(["f"]) {
        println!("{name}");
        let file = concat!(
            "record R { number § }\n",
            "function void take(number §) { }\n",
            "function void go(R r) {\n",
            "  R other = { §: 1 }\n",
            "  take(§: 1)\n",
            "  log.info(r.§, r.§(1), r?.§, other.with(§: 2), R { §: 3 })\n",
            "}\n",
        );
        assert_no_errors(&[(PATH, &file.replace('§', name))]);
    }
    assert_no_errors(&[(
        "components/a.component.lr",
        "component C() { <button on:click=@{() => dom.window.print()}>Print</button> }\n",
    )]);
}

/// Only where its name is declared: `print` is one function's variable here, and no other's.
#[test]
fn a_name_that_another_function_declares_is_still_one_from_elsewhere() {
    let print = not_laros("print");
    assert_errors(
        &[(
            PATH,
            concat!(
                "function void one(number print) { log.info(print) }\n",
                "function void two() { «print»(1) }\n",
                "function void three() { if (true) { number print = 1; log.info(print) }; «print»(1) }\n",
            ),
        )],
        &[print.clone(), print],
    );
}

/// A value from React or Node is the error of the function's name, in `names_declared_as_in_react.rs`. What
/// the function is given there is a value as any other, also where the word's advice copies it: that one is
/// read where the value is on the next line.
#[test]
fn a_name_given_to_a_function_from_elsewhere_is_looked_up_as_ever() {
    let state = ["mut … count = wrong1", "count = …", "setCount(…)"];
    let of_a_ref = ["mut … count = wrong1", "count", "count.current"];
    for (names, function, advice) in [
        ("[count, setCount]", "useState", Some(state)),
        ("count", "useRef", Some(of_a_ref)),
        ("count", "useCallback", None),
        ("count", "require", None),
    ] {
        println!("const {names} = {function}(wrong1)");
        let value = format!("«{function}»(«wrong1»)");
        let expected = [not_laros(function), unknown_or_text("wrong1")];
        let file = in_go(&format!("const {names} = {value}"));
        assert_errors(&[(PATH, &file)], &expected);
        let Some(advice) = advice else { continue };
        let file = in_go(&format!("«const» {names} =\n    {value}"));
        let of_the_word = no_const(NoteId::WriteItAndItsUses.with(advice));
        let expected: Vec<Expected> = [of_the_word].into_iter().chain(expected).collect();
        assert_errors(&[(PATH, &file)], &expected);
    }
}

/// `S156` at a `const`.
fn no_const(advice: Arg) -> Expected {
    error(S156 {
        word: "const",
        fix: advice,
    })
}

/// A function that starts with `declaration`, which declares `count`, and reads it.
fn in_go(declaration: &str) -> String {
    format!("function void go() {{\n  {declaration}\n  log.info(count)\n}}\n")
}

/// The advice of the word writes `null` for it, and whoever reads the one of `useState` alone has the value
/// left.
#[test]
fn undefined_given_to_a_function_from_elsewhere_is_an_error_beside_it() {
    for name in ["undefined", "nil"] {
        println!("{name}");
        let value = format!("«useState»(«{name}»)");
        let expected = [not_laros("useState"), not_laros(name).rewritten_as("null")];
        let file = in_go(&format!("const [count, setCount] = {value}"));
        assert_errors(&[(PATH, &file)], &expected);
        let file = in_go(&format!("«const» [count, setCount] =\n    {value}"));
        let of_the_word = no_const(NoteId::WriteItAndItsUses.with([
            "mut …? count = null",
            "count = …",
            "setCount(…)",
        ]));
        let expected: Vec<Expected> = [of_the_word].into_iter().chain(expected).collect();
        assert_errors(&[(PATH, &file)], &expected);
    }
}

/// A value read out of what the call gives has no form of its own in the table.
#[test]
fn a_call_from_elsewhere_that_goes_on_leaves_the_type_open() {
    let file = in_go("const count = «useRef»(0).current");
    assert_errors(&[(PATH, &file)], &[not_laros("useRef")]);
    let file = in_go("«const» count =\n    «useRef»(0).current");
    assert_errors(
        &[(PATH, &file)],
        &[
            no_const(NoteId::WriteOneLike.with([Arg::from(NoteId::AType), Arg::from("… count")])),
            not_laros("useRef"),
        ],
    );
}

/// "It goes by the name alone, even where the file has a function of its own called that, since such
/// a line is an error in any case." Any other call is the function's.
#[test]
fn a_function_of_the_files_own_is_told_the_laros_form_after_a_const_alone() {
    let file = concat!(
        "function number useRef(number n) { return n }\n",
        "function void go() {\n",
        "  «const» x = useRef(1)\n",
        "  number y = useRef(2)\n",
        "  log.info(x, y, useRef(3))\n",
        "}\n",
    );
    let form = no_const(NoteId::WriteItAndItsUses.with(["mut number x = 1", "x", "x.current"]));
    assert_errors(&[(PATH, file)], &[form]);
}
