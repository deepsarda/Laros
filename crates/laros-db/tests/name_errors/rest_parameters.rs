//! A rest parameter, `...rest`, is one error over it, and "one mistake gives one message" (Compiler →
//! 12. Diagnostics → What stops a flood of follow-on errors): its name counts as declared, and a
//! call may pass any number of arguments, since nobody knows how many it would have taken.

use laros_diagnostics::Code;

use crate::{Expected, assert_errors, error, unknown};

const LR: &str = "lib/a.lr";
const COMPONENT: &str = "components/a.component.lr";

/// The one error over a rest parameter, which is `list` in Laros.
fn no_rest(list: &str) -> Expected {
    error(
        Code::S068,
        "`...` isn't valid Laros code",
        &format!("Take a list instead, like: {list}"),
    )
}

/// Rest parameters, the names they declare, and the list they are in Laros.
const RESTS: [(&str, &str, &str); 5] = [
    ("...rest", "rest", "List<string> rest"),
    ("...rest: number[]", "rest", "List<number> rest"),
    ("...others: Array<string>", "others", "List<string> others"),
    ("...[a, b]", "a, b", "List<string> items"),
    ("...{ length }", "length", "List<string> items"),
];

/// Each list whose parameters a body reads, with `§` for the parameter and `¤` for its names.
const PLACES: [(&str, &str); 6] = [
    (LR, "function void f(«§») { log.info(¤) }\n"),
    (LR, "function void f(number n, «§») { log.info(n, ¤) }\n"),
    (
        LR,
        "function void each(() => void run) { run() }\nfunction void f() { each((«§») => log.info(¤)) }\n",
    ),
    (
        LR,
        "function void f() {\n  function void g(number n, «§») { log.info(n, ¤) }\n  g(1)\n}\n",
    ),
    (
        COMPONENT,
        "component A(«§») { <button on:click=@{() => log.info(¤)}>a</button> }\n",
    ),
    (
        "routes/page.lr",
        "page Home(«§») { <button on:click=@{() => log.info(¤)}>a</button> }\n",
    ),
];

#[test]
fn the_names_of_a_rest_parameter_are_declared_and_no_others() {
    for (written, names, list) in RESTS {
        for (path, text) in PLACES {
            println!("{written} in {text}");
            let file = text.replace('§', written);
            assert_errors(&[(path, &file.replace('¤', names))], &[no_rest(list)]);
            let file = file.replace('¤', &format!("{names}, «wrong1»"));
            assert_errors(&[(path, &file)], &[no_rest(list), unknown("wrong1", None)]);
        }
    }
}

#[test]
fn a_call_of_a_function_with_a_rest_parameter_may_pass_any_number_of_arguments() {
    for arguments in ["", "1", "1, 2", "1, 2, 3, 4"] {
        println!("{arguments}");
        let file = format!(
            "function void f(«...rest: number[]») {{ log.info(rest) }}\nfunction void g() {{ f({arguments}) }}\n"
        );
        assert_errors(&[(LR, &file)], &[no_rest("List<number> rest")]);
    }
}

#[test]
fn a_union_case_and_an_interfaces_function_with_a_rest_parameter_are_declared() {
    let file = concat!(
        "union U = One(«...rest») | Two(number a)\n",
        "interface I { function void f(«...rest: number[]») }\n",
        "function U one() { return One(\"a\", \"b\") }\n",
        "function U two() { return Two(a: 1) }\n",
        "function void g(I i) { i.f(1, 2) }\n",
    );
    assert_errors(
        &[(LR, file)],
        &[no_rest("List<string> rest"), no_rest("List<number> rest")],
    );
}
