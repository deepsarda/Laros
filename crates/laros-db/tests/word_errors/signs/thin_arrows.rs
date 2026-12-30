//! `(number n) -> n + 1`, as Java and Kotlin write a function without a name. Laros writes this arrow with
//! a `=`. The one in `user->name` has a row of its own, since it means something else.

use laros_diagnostics::words::Place::{Between, Lambda};

use super::in_values::WHOLE;
use super::{COMPONENT, File, Found, LR, assert_all, check_sign, program, row_of};
use crate::places::VALUES;
use crate::{Code, Fixed, error_of_row, errors_of, shown_in};

#[test]
fn a_thin_arrow_of_a_lambda_is_one_error_wherever_a_lambda_stands() {
    let whole: [File<'_>; 5] = [
        (LR, "function void go() { log.info(\"a\", b: §) }\n"),
        (LR, "function void go() { log.info(\"a\", b: [§]) }\n"),
        (LR, "function (number) => number go() { return § }\n"),
        (
            LR,
            "function void go() {\n  (number) => number a = §\n  log.info(\"a\", b: a(1))\n}\n",
        ),
        (
            COMPONENT,
            "component C() { <button on:click=@{§}>a</button> }\n",
        ),
    ];
    assert_all(|wrong| {
        for code in [
            "() «->» save()",
            "() «->» open",
            "()«->»save()",
            "(number n) «->» n + 1",
            "(number n) «->» -n",
            "(number n) «->» n - 1 > 0",
            "(number n) «->» { log.info(\"a\", n: n) }",
            "(number n) «->» {\n    save()\n    return n\n  }",
            "(number n, string s) «->» s",
            "(List<number> l) «->» l[0]",
        ] {
            check_sign(wrong, &whole, (Lambda, "->", code));
        }
        for code in [
            "counts.map((number each) «->» each + 1)",
            "counts.filter((number each) «->» each > 1).length",
            "counts.map((number each) «->» { return each * 2 })",
        ] {
            check_sign(wrong, &WHOLE, (Lambda, "->", code));
            check_sign(wrong, &VALUES, (Lambda, "->", code));
        }
    });
}

/// Between two names that it touches, `->` reads a member, and that error tells of the lambda too. Behind
/// parameters it's a lambda's.
#[test]
fn each_thin_arrow_has_the_error_of_what_it_means() {
    let file = "function void go() {\n  §\n}\n";
    let (text, marks) = program(
        file,
        concat!(
            "log.info(\"a\", b: user«->»name)\n",
            "  counts.map(n«->»n + 1)\n",
            "  log.info(\"a\", b: counts.map((number n) «->» n))",
        ),
    );
    let expected = [
        error_of_row(row_of((Between, "->", "")), "->", &text, marks[0].clone()),
        error_of_row(row_of((Between, "->", "")), "->", &text, marks[1].clone()),
        error_of_row(row_of((Lambda, "->", "")), "->", &text, marks[2].clone()),
    ];
    assert_eq!(shown_in(&[(LR, &text)]), expected, "{text}");
}

/// `n -> n + 1` lacks the type of `n`, too. That comes first on the line, and the arrow has its error once
/// the type is there. What the lambda does knows its parameter all the same.
#[test]
fn a_thin_arrow_behind_a_parameter_with_no_type_is_found_beside_the_missing_type() {
    let file = "function void go() {\n  counts.map(§)\n  save()\n}\n";
    for (code, like, shown, with_type) in [
        (
            "«n» «->» n + 1",
            "Write it in parentheses with its type in front, for example: `(number price) => price * 2`.",
            "Write it in parentheses with its type in front: `(number n)`.",
            "(number n) -> n + 1",
        ),
        (
            "(«n») «->» n + 1",
            "Put one in front of the name, for example: `string n`.",
            "Put it in front of the name: `number n`.",
            "(number n) -> n + 1",
        ),
    ] {
        let (text, marks) = program(file, code);
        let no_type = Found {
            code: Code::S103,
            range: Some(marks[0].clone()),
            said: [String::from("`n` doesn't have a type"), String::from(like)],
            fixed: None,
        };
        let arrow = error_of_row(row_of((Lambda, "->", code)), "->", &text, marks[1].clone());
        assert_eq!(
            errors_of(&[(LR, &text)]),
            [no_type.clone(), arrow],
            "{text}"
        );
        // `counts` says the type, once the whole file is read.
        let with_its_type = Found {
            said: [String::from("`n` doesn't have a type"), String::from(shown)],
            fixed: Some(Fixed {
                text: program(file, with_type).0,
                safe: true,
            }),
            ..no_type
        };
        assert_eq!(shown_in(&[(LR, &text)]), [with_its_type], "{text}");
    }
}

/// The type of a function has the arrow of Laros, and a `-` with a `>` behind it may be two operators.
#[test]
fn correct_code_like_a_thin_arrow_has_no_error() {
    let files = [
        "function number go((number) => number f) { return f(1) }\n",
        "function (number) => string go() { return (number n) => \"@{n}\" }\n",
        "function void go((() => void)? f, List<(number) => string> all) { log.info(\"a\", f: f, all: all) }\n",
        "record R { (number) => string shown }\n",
        "function boolean go(number a, number b) { return a - b > a - (b) }\n",
        "function boolean go(number a, number b) { return a -b > a -(b) && a > b }\n",
        "function number go(number a, number b) { return if (a > -b) a-b else a- -b }\n",
        "function List<number> go(number a) { return counts.map((number n) => n - a) }\n",
    ];
    assert_all(|wrong| {
        for file in files {
            let (text, _) = program(file, "");
            wrong.check_correct(&[(LR, &text)]);
        }
    });
}
