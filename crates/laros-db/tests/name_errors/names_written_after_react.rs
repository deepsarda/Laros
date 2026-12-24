//! "After `React.` these names get the same error, at the whole `React.useState`. Before any other
//! member the error is 'Laros has no `React`'. Neither says to import it" (API reference → 3.10
//! JavaScript globals and what replaces them).

use laros_diagnostics::Code;

use crate::{Expected, assert_errors, assert_no_errors, error};

const COMPONENT: &str = "components/a.component.lr";
const LR: &str = "lib/a.lr";

/// React's names, and what each one's advice says to use.
const NAMES: [(&str, &str); 12] = [
    (
        "useState",
        "`mut number count = 0` for a value that changes",
    ),
    (
        "useReducer",
        "`mut number state = 0`, and `state = reducer(state, …)` for `dispatch(…)`",
    ),
    (
        "useEffect",
        "`effect { … }`, or `mount` for what's made once",
    ),
    (
        "useLayoutEffect",
        "`effect { … }`, or `mount` for what's made once",
    ),
    ("useMemo", "a `derived` value"),
    ("useRef", "`ref` for an element, or `mut` for a value"),
    ("useCallback", "the function by itself"),
    ("memo", "the component by itself"),
    ("forwardRef", "the component by itself"),
    ("useContext", "a `store`"),
    ("createContext", "a `store`"),
    (
        "Fragment",
        "what's inside it by itself: markup holds any number of children side by side",
    ),
];

fn no(name: &str, instead: &str) -> Expected {
    error(
        Code::F008,
        &format!("Laros has no `{name}`"),
        &format!("Use {instead}."),
    )
}

fn no_react() -> Expected {
    no(
        "React",
        "Laros's own state and markup, like `mut number count = 0` and `<p>@{count}</p>`",
    )
}

/// Each place where code stands, with `§` for the code.
const PLACES: [(&str, &str); 9] = [
    (LR, "function void go() { § }\n"),
    (LR, "function void go() { log.info(§) }\n"),
    (LR, "function void go() { log.info(() => [1, §]) }\n"),
    (LR, "function void go() { log.info(\"a ${§} b\") }\n"),
    (LR, "string a = §\n"),
    (LR, "record R { string a = § }\n"),
    ("lib/a.store.lr", "store S { mut number n = § }\n"),
    (
        COMPONENT,
        "component C() {\n  mut number n = §\n  <p>a</p>\n}\n",
    ),
    (
        COMPONENT,
        "component C() { <p title=@{§}>@{«wrong1»}</p> }\n",
    ),
];

/// Asserts that `written`, which marks its errors, has `expected` in each place.
#[track_caller]
fn assert_in_every_place(written: &str, expected: &[Expected]) {
    for (path, place) in PLACES {
        println!("{written} in {place}");
        let file = place.replace('§', written);
        let mut expected = expected.to_vec();
        if place.contains("wrong1") {
            // An error behind it is still found.
            expected.push(crate::unknown("wrong1", None));
        }
        assert_errors(&[(path, &file)], &expected);
    }
}

#[test]
fn a_name_of_react_after_react_is_one_error_over_both() {
    for (name, instead) in NAMES {
        for after in ["", "(0)", "(() => 1, [])", ".current", "(1).b"] {
            let written = format!("«React.{name}»{after}");
            assert_in_every_place(&written, &[no(name, instead)]);
        }
    }
}

#[test]
fn any_other_member_of_react_is_an_error_at_react() {
    // The last three are the table's, but no names of React's.
    for member in [
        "createElement(\"p\")",
        "version",
        "Children.map(1)",
        "StrictMode",
        "useStates(0)",
        "usestate(0)",
        "print(1)",
        "props",
        "undefined",
    ] {
        assert_in_every_place(&format!("«React».{member}"), &[no_react()]);
    }
}

#[test]
fn what_is_given_to_a_name_after_react_is_looked_up_as_ever() {
    let file = concat!(
        "function void go() {\n",
        "  «React.useEffect»(() => { log.info(«wrong1») }, [«wrong2»])\n",
        "  «React».render(«wrong3»)\n",
        "}\n",
    );
    let unknown = |name| crate::unknown(name, None);
    assert_errors(
        &[(LR, file)],
        &[
            no(
                "useEffect",
                "`effect { … }`, or `mount` for what's made once",
            ),
            unknown("wrong1"),
            unknown("wrong2"),
            no_react(),
            unknown("wrong3"),
        ],
    );
}

#[test]
fn a_member_of_react_that_is_changed_is_an_error_too() {
    let file = "function void go() {\n  «React».version = 1\n  «React.useState» = 1\n}\n";
    assert_errors(
        &[(LR, file)],
        &[
            no_react(),
            no(
                "useState",
                "`mut number count = 0` for a value that changes",
            ),
        ],
    );
}

/// "One that your file declares or imports is yours."
#[test]
fn react_is_the_files_own_where_the_file_declares_or_imports_it() {
    let uses = "log.info(React.useState(0), React.createElement(\"p\"), React.version)";
    for declaration in [
        "import React from \"react\"",
        "import * as React from \"react\"",
        "import { React } from \"./b\"",
        "record React { string version }",
    ] {
        println!("{declaration}");
        let file = format!("{declaration}\nfunction void go() {{ {uses} }}\n");
        assert_no_errors(&[
            (LR, &file),
            ("lib/b.lr", "export record React { string version }\n"),
        ]);
    }
    // Another name for the module is no `React`.
    let file = concat!(
        "import * as R from \"react\"\n",
        "function void go() { log.info(R.useState(0), «React.useState»(0), «React».version) }\n",
    );
    assert_errors(
        &[(LR, file)],
        &[
            no(
                "useState",
                "`mut number count = 0` for a value that changes",
            ),
            no_react(),
        ],
    );
}

/// "Neither says to import it": and an import of one name doesn't bring `React` along.
#[test]
fn an_import_of_a_name_of_reacts_leaves_react_itself_undeclared() {
    let file = concat!(
        "import { useState } from \"react\"\n",
        "function void go() { log.info(useState(0), «React.useState»(0)) }\n",
    );
    let instead = "`mut number count = 0` for a value that changes";
    assert_errors(&[(LR, file)], &[no("useState", instead)]);
}

/// The error is the one place's: a member of another value may have any of the names.
#[test]
fn a_member_of_another_value_may_have_the_name_of_one_of_reacts() {
    for (name, _) in NAMES {
        println!("{name}");
        let file = format!(
            "import * as own from \"./own\"\nfunction void go(Own a) {{ log.info(own.{name}(1), a.{name}, a.React.{name}) }}\nrecord Own {{ number n }}\n"
        );
        let other = format!("export function number {name}(number a) {{ return a }}\n");
        // A capitalized name is no function's.
        if name != "Fragment" {
            assert_no_errors(&[(LR, &file), ("lib/own.lr", &other)]);
        }
    }
}
