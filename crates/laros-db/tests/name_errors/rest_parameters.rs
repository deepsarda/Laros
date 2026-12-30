//! A rest parameter, `...rest`, is one error at its `...`, and "one mistake gives one message" (Compiler →
//! 12. Diagnostics → What stops a flood of follow-on errors): its name counts as declared, and a
//! call may pass any number of arguments, since nobody knows how many it would have taken.

use laros_diagnostics::words::Place;

use crate::{
    Expected, assert_declares, assert_errors, leftover, no_foreign_type, no_type_parameter,
    not_laros, of_word, unknown_or_text,
};

const LR: &str = "lib/a.lr";
const COMPONENT: &str = "components/a.component.lr";

/// The error at the `...` of a rest parameter.
fn no_rest() -> Expected {
    of_word("...", Place::Parameter)
}

/// Rest parameters, the names they declare, marked, and the types of another language in them.
const RESTS: [(&str, &str, &[&str]); 3] = [
    ("«...»rest", "«rest»", &[]),
    ("«...»rest: number[]", "«rest»", &[]),
    ("«...»others: «Array»<string>", "«others»", &["Array"]),
];

/// Each list whose parameters a body reads, with `§` for the parameter and `¤` for its names.
const PLACES: [(&str, &str); 6] = [
    (LR, "function void f(§) { log.info(¤, «wrong1») }\n"),
    (
        LR,
        "function void f(number n, §) { log.info(n, ¤, «wrong1») }\n",
    ),
    (
        LR,
        "function void each(() => void run) { run() }\nfunction void f() { each((§) => log.info(¤, «wrong1»)) }\n",
    ),
    (
        LR,
        "function void f() {\n  function void g(number n, §) { log.info(n, ¤, «wrong1») }\n  g(1)\n}\n",
    ),
    (
        COMPONENT,
        "component A(§) { <button on:click=@{() => log.info(¤, «wrong1»)}>a</button> }\n",
    ),
    // A folder for each parameter below.
    (
        "routes/[rest]/[others]/[other]/page.lr",
        "page Home(§) { <button on:click=@{() => log.info(¤, «wrong1»)}>a</button> }\n",
    ),
];

#[test]
fn the_names_of_a_rest_parameter_are_declared_and_no_others() {
    for (written, names, types) in RESTS {
        let types = types.iter().map(|name| no_foreign_type(name));
        let errors: Vec<Expected> = [no_rest()]
            .into_iter()
            .chain(types)
            .chain([unknown_or_text("wrong1")])
            .collect();
        for (path, text) in PLACES {
            assert_declares((path, text), (written, "number other"), names, &errors);
        }
    }
}

/// Java's has no reader of its own: the `...` doesn't fit there, and no name in the body is a second error.
#[test]
fn a_rest_parameter_as_in_java_is_one_error_at_its_dots() {
    let text = "function void f(string«...» rest) { log.info(rest, wrong1) }\n";
    assert_errors(&[(LR, text)], &[leftover("...")]);
}

#[test]
fn a_call_of_a_function_with_a_rest_parameter_may_pass_any_number_of_arguments() {
    for arguments in ["", "1", "1, 2", "1, 2, 3, 4"] {
        println!("{arguments}");
        let file = format!(
            "function void f(«...»rest: number[]) {{ log.info(rest) }}\nfunction void g() {{ f({arguments}) }}\n"
        );
        assert_errors(&[(LR, &file)], &[no_rest()]);
    }
}

/// Where no union of the file has a case `Date` or `Proxy`, each is that name of JavaScript's, which
/// is an error of its own.
#[test]
fn a_union_case_and_an_interfaces_function_with_a_rest_parameter_are_declared() {
    let declarations = concat!(
        "union U = Date(«...»rest) | Proxy(number a)\n",
        "interface I { function void f(«...»rest: number[]) }\n",
    );
    let uses = concat!(
        "function «U» one() { return «Date»(\"a\", \"b\") }\n",
        "function «U» two() { return «Proxy»(a: 1) }\n",
        "function void g<T>(T i) where T is «I» { i.f(1, 2) }\n",
    );
    let declared = format!("{declarations}{}", uses.replace(['«', '»'], ""));
    assert_errors(&[(LR, &declared)], &[no_rest(), no_rest()]);
    assert_errors(
        &[(LR, uses)],
        &[
            no_type_parameter("U"),
            not_laros("Date"),
            no_type_parameter("U"),
            not_laros("Proxy"),
            no_type_parameter("I"),
        ],
    );
}
