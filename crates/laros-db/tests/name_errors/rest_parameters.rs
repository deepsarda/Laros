//! A rest parameter, `...rest`, is one error over it, and "one mistake gives one message" (Compiler →
//! 12. Diagnostics → What stops a flood of follow-on errors): its name counts as declared, and a
//! call may pass any number of arguments, since nobody knows how many it would have taken.

use laros_diagnostics::{NoteId, messages::S068};

use crate::{
    Expected, assert_declares, assert_errors, error, no_type_parameter, not_laros, unknown_or_text,
};

const LR: &str = "lib/a.lr";
const COMPONENT: &str = "components/a.component.lr";

/// The one error over a rest parameter, which is `list` in Laros.
fn no_rest(list: &str) -> Expected {
    error(S068 {
        fix: NoteId::TakeAList.with([list]),
    })
}

/// Rest parameters, the names they declare, marked, and the list they are in Laros.
const RESTS: [(&str, &str, &str); 5] = [
    ("...rest", "«rest»", "List<string> rest"),
    ("...rest: number[]", "«rest»", "List<number> rest"),
    (
        "...others: Array<string>",
        "«others»",
        "List<string> others",
    ),
    ("...[a, b]", "«a», «b»", "List<string> items"),
    ("...{ length }", "«length»", "List<string> items"),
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
    (
        "routes/page.lr",
        "page Home(§) { <button on:click=@{() => log.info(¤, «wrong1»)}>a</button> }\n",
    ),
];

#[test]
fn the_names_of_a_rest_parameter_are_declared_and_no_others() {
    for (written, names, list) in RESTS {
        for (path, text) in PLACES {
            let marked = format!("«{written}»");
            assert_declares(
                (path, text),
                (&marked, "number other"),
                names,
                &[no_rest(list), unknown_or_text("wrong1")],
            );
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

/// Where no union of the file has a case `Date` or `Proxy`, each is that name of JavaScript's, which
/// is an error of its own.
#[test]
fn a_union_case_and_an_interfaces_function_with_a_rest_parameter_are_declared() {
    let declarations = concat!(
        "union U = Date(«...rest») | Proxy(number a)\n",
        "interface I { function void f(«...rest: number[]») }\n",
    );
    let uses = concat!(
        "function «U» one() { return «Date»(\"a\", \"b\") }\n",
        "function «U» two() { return «Proxy»(a: 1) }\n",
        "function void g(«I» i) { i.f(1, 2) }\n",
    );
    let declared = format!("{declarations}{}", uses.replace(['«', '»'], ""));
    assert_errors(
        &[(LR, &declared)],
        &[no_rest("List<string> rest"), no_rest("List<number> rest")],
    );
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
