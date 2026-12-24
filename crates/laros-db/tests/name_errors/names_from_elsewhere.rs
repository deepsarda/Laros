//! "The names people bring along from React and from other languages get the same error, 'Laros has
//! no `useState`', with what to write. As with the names above, one that your file declares or
//! imports is yours" (API reference → 3.10 JavaScript globals and what replaces them).

use laros_diagnostics::Code;

use crate::{Expected, assert_errors, assert_no_errors, error, unknown};

const PATH: &str = "lib/a.lr";

/// Where a name of the table is another language's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Meant {
    Anywhere,
    /// By itself it may as well be a variable that nobody declared: `len`, `range`.
    Called,
}

use Meant::{Anywhere, Called};

/// The table's names, and what each one's advice says to use. The tag `f` has tests of its own, and so
/// have `this`, `props` and `Fragment`, whose advice goes by where they stand.
const NAMES: [(&str, Meant, &str); 24] = [
    (
        "useState",
        Anywhere,
        "`mut number count = 0` for a value that changes",
    ),
    (
        "useReducer",
        Anywhere,
        "`mut number state = 0`, and `state = reducer(state, …)` for `dispatch(…)`",
    ),
    (
        "useEffect",
        Anywhere,
        "`effect { … }`, or `mount` for what's made once",
    ),
    (
        "useLayoutEffect",
        Anywhere,
        "`effect { … }`, or `mount` for what's made once",
    ),
    ("useMemo", Anywhere, "a `derived` value"),
    (
        "useRef",
        Anywhere,
        "`ref` for an element, or `mut` for a value",
    ),
    ("useCallback", Anywhere, "the function by itself"),
    ("memo", Called, "the component by itself"),
    ("forwardRef", Anywhere, "the component by itself"),
    ("useContext", Anywhere, "a `store`"),
    ("createContext", Anywhere, "a `store`"),
    ("undefined", Anywhere, "`null`"),
    ("nil", Anywhere, "`null`"),
    ("print", Anywhere, "`log.info(\"…\")`"),
    ("println", Anywhere, "`log.info(\"…\")`"),
    ("printf", Anywhere, "`log.info(\"…\")`"),
    ("len", Called, "`x.length`"),
    ("range", Called, "`List.range(0, n)`"),
    ("str", Called, "`\"${x}\"`"),
    ("require", Called, "an `import` at the top of the file"),
    ("not", Called, "`!`, like `!done`"),
    (
        "typeof",
        Called,
        "`is` to test the type of a value, like `x is string`",
    ),
    (
        "onMount",
        Called,
        "`effect { … }`, or `mount` for what's made once",
    ),
    (
        "super",
        Anywhere,
        "a union of the types, or a record inside a record: nothing inherits",
    ),
];

fn no(name: &str, instead: &str) -> Expected {
    error(
        Code::F008,
        &format!("Laros has no `{name}`"),
        &format!("Use {instead}."),
    )
}

/// Each place where code stands, with `§` for the code.
const PLACES: [(&str, &str); 16] = [
    (PATH, "function void go() { § }\n"),
    (PATH, "function void go() { log.info(§) }\n"),
    (PATH, "function void go() { log.info(() => [1, §]) }\n"),
    (PATH, "function void go() { log.info(\"a ${§} b\") }\n"),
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
    for (name, _, instead) in NAMES {
        for (path, place) in PLACES {
            println!("{name} in {place}");
            let file = place.replace('§', &format!("«{name}»(1)"));
            assert_errors(&[(path, &file)], &[no(name, instead)]);
        }
    }
}

/// `items.forEach(print)`. By itself `len` or `range` is a variable that's missing, and "`x.length`"
/// would point away from that.
#[test]
fn a_name_by_itself_is_one_from_elsewhere_unless_it_could_be_a_missing_variable() {
    for (name, meant, instead) in NAMES {
        let expected = match (name, meant) {
            ("undefined" | "nil", _) => no(name, instead).rewritten_as("null"),
            (_, Anywhere) => no(name, instead),
            (_, Called) => unknown(name, None),
        };
        for (path, place) in PLACES {
            println!("{name} in {place}");
            let file = place.replace('§', &format!("«{name}»"));
            assert_errors(&[(path, &file)], std::slice::from_ref(&expected));
        }
    }
}

/// Before a member nothing is called either, and there `null` isn't what to write for `undefined`:
/// a swap would leave `null.size`.
#[test]
fn a_name_before_a_member_has_no_safe_edit() {
    for (name, meant, instead) in NAMES {
        let expected = match meant {
            Anywhere => no(name, instead),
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
        let null = no(name, "`null`").rewritten_as("null");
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
    for name in NAMES.map(|(name, ..)| name).into_iter().chain(["f"]) {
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
            "import { § } from \"react\"\nfunction void go() { log.info(§(1), §, §.size) }\n",
            "import § from \"react\"\nfunction void go() { log.info(§(1), §, §.size) }\n",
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
    for name in NAMES.map(|(name, ..)| name).into_iter().chain(["f"]) {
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
    let print = no("print", "`log.info(\"…\")`");
    assert_errors(
        &[
            (
                PATH,
                concat!(
                    "function void one(number print) { log.info(print) }\n",
                    "function void two() { «print»(1) }\n",
                    "function void three() { if (true) { number print = 1; log.info(print) }; «print»(1) }\n",
                ),
            ),
            ("lib/b.lr", "function void print() { }\n"),
        ],
        &[print.clone(), print],
    );
}

/// A value from React or Node is one error with the word that declares it, in
/// `names_declared_as_in_react.rs`. What the function is given there is a value as any other, also
/// where the advice copies it.
#[test]
fn a_name_given_to_a_function_from_elsewhere_is_looked_up_as_ever() {
    let no_word =
        |word: &str, advice: &str| error(Code::S156, &format!("Laros has no `{word}`"), advice);
    for (declaration, word, advice) in [
        (
            "«const» [count, setCount] = useState(«wrong1»)",
            "const",
            "Write `mut … count = wrong1`, and `count = …` for `setCount(…)`.",
        ),
        (
            "«const» count = useRef(«wrong1»)",
            "const",
            "Write `mut … count = wrong1`, and `count` for `count.current`.",
        ),
        (
            "const count = «useCallback»(«wrong1»)",
            "useCallback",
            "Use the function by itself.",
        ),
        (
            "const count = «require»(«wrong1»)",
            "require",
            "Use an `import` at the top of the file.",
        ),
    ] {
        println!("{declaration}");
        let file = format!("function void go() {{\n  {declaration}\n  log.info(count)\n}}\n");
        assert_errors(
            &[(PATH, &file)],
            &[no_word(word, advice), unknown("wrong1", None)],
        );
    }
}

/// The advice writes `null` for it: "the values `undefined` and `nil` there add none either".
#[test]
fn undefined_given_to_a_function_from_elsewhere_is_no_error_of_its_own() {
    for name in ["undefined", "nil"] {
        println!("{name}");
        let file = format!(
            "function void go() {{\n  «const» [count, setCount] = useState({name})\n  log.info(count)\n}}\n"
        );
        let form = error(
            Code::S156,
            "Laros has no `const`",
            "Write `mut …? count = null`, and `count = …` for `setCount(…)`.",
        );
        assert_errors(&[(PATH, &file)], &[form]);
    }
}

/// A value read out of what the call gives has no form of its own in the table.
#[test]
fn a_call_from_elsewhere_that_goes_on_is_an_error_beside_the_declarations() {
    let file =
        "function void go() {\n  «const» count = «useRef»(0).current\n  log.info(count)\n}\n";
    assert_errors(
        &[(PATH, file)],
        &[
            error(
                Code::S156,
                "Laros has no `const`",
                "Write a type, like … count.",
            ),
            error(
                Code::F008,
                "Laros has no `useRef`",
                "Use `ref` for an element, or `mut` for a value.",
            ),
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
    let form = error(
        Code::S156,
        "Laros has no `const`",
        "Write `mut number x = 1`, and `x` for `x.current`.",
    );
    assert_errors(&[(PATH, file)], &[form]);
}
