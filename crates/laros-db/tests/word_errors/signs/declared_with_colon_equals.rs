//! `total := 5` makes a new variable in Go, and it does here too: the line has its one error, and no use
//! of the variable below adds another.

use std::ops::Range;

use laros_diagnostics::words::Place::Between;

use super::{
    COMPONENT, File, Fixed, Found, LR, Sign, assert_all, check_sign, program, row_of, without_fix,
};
use crate::{Code, error_of_row, shown_in, undeclared};

const SIGN: Sign<'_> = (Between, ":=", "total «:=» 5");

/// Every way to use a variable that `§` declares.
const USED_BELOW: [File<'_>; 9] = [
    (
        LR,
        "function void go() {\n  §\n  log.info(\"a\", b: total)\n}\n",
    ),
    (
        LR,
        "function number go() {\n  §\n  number a = total + 1\n  return a * total\n}\n",
    ),
    (
        LR,
        "function void go() {\n  §\n  if (total > 3) { log.info(\"a @{total}\") }\n  while (total < 3) { save() }\n}\n",
    ),
    (
        LR,
        "function void go() {\n  §\n  counts.forEach((number n) => log.info(\"a\", b: n + total))\n  function number more() { return total }\n  log.info(\"a\", b: more())\n}\n",
    ),
    (
        LR,
        "function void go() {\n  if (open) {\n    §\n    log.info(\"a\", b: total)\n  }\n}\n",
    ),
    (
        LR,
        "function void go() {\n  for (number n of counts) {\n    §\n    log.info(\"a\", b: total + n)\n  }\n}\n",
    ),
    (
        "lib/a.test.lr",
        "test \"a\" {\n  §\n  assert total == 5\n}\n",
    ),
    (
        COMPONENT,
        "component C() {\n  effect {\n    §\n    log.info(\"a\", b: total)\n  }\n  <p>a</p>\n}\n",
    ),
    (
        COMPONENT,
        "component C() {\n  <button on:click=@{() => {\n    §\n    log.info(\"a\", b: total)\n  }}>a</button>\n}\n",
    ),
];

#[test]
fn the_uses_of_a_variable_made_with_colon_equals_have_no_error() {
    assert_all(|wrong| {
        for code in [
            "total «:=» 5",
            "total«:=»5",
            "total «:=» width + height",
            "total «:=» counts.map((number n) => n * 2)[0]",
            "total «:=» if (open) 1 else 2",
        ] {
            check_sign(wrong, &USED_BELOW, (Between, ":=", code));
        }
    });
}

/// A variable is known in its own block. Anywhere else it's a name that nobody declared.
#[test]
fn a_variable_made_with_colon_equals_isnt_known_outside_its_block() {
    let file = "function void go() {\n  if (open) { § }\n  log.info(\"a\", b: «total»)\n}\n";
    let (text, marks) = program(file, SIGN.2);
    let expected = [
        error_of_row(row_of(SIGN), ":=", &text, marks[0].clone()),
        undeclared("total", marks[1].clone()),
    ];
    assert_eq!(shown_in(&[(LR, &text)]), expected, "{text}");
}

/// Where the variable is there already, `:=` gives it another value, and no error says that a name is
/// declared twice.
#[test]
fn colon_equals_for_a_variable_that_exists_is_the_same_one_error() {
    let files: [File<'_>; 3] = [
        (
            LR,
            "function void go() {\n  mut number total = 1\n  §\n  log.info(\"a\", b: total)\n}\n",
        ),
        (
            LR,
            "function void go() {\n  mut number total = 1\n  if (open) { § }\n  log.info(\"a\", b: total)\n}\n",
        ),
        (
            COMPONENT,
            "component C() {\n  mut number total = 1\n  <button on:click=@{() => { § }}>@{total}</button>\n}\n",
        ),
    ];
    assert_all(|wrong| check_sign(wrong, &files, SIGN));

    // Twice, each on a line of its own.
    let (text, marks) = program(
        "function void go() {\n  §\n  log.info(\"a\", b: total)\n}\n",
        "total «:=» 5\n  total «:=» 6",
    );
    let expected: Vec<Found> = marks
        .into_iter()
        .map(|mark| error_of_row(row_of(SIGN), ":=", &text, mark))
        .collect();
    assert_eq!(shown_in(&[(LR, &text)]), expected, "{text}");
}

/// Behind a type and a name, behind a member, and as all that a lambda does, only a `=` can be meant. So
/// there the quick fix writes it.
#[test]
fn colon_equals_where_only_an_equals_sign_can_be_meant_has_a_quick_fix() {
    let in_a_function = |code: &str| format!("function void go() {{\n  {code}\n}}\n");
    let files = [
        (
            LR,
            in_a_function("number total «:=» 5\n  log.info(\"a\", b: total)"),
        ),
        (
            LR,
            in_a_function("mut number total «:=» 5\n  total += 1\n  log.info(\"a\", b: total)"),
        ),
        (
            LR,
            in_a_function(
                "mut User found = find()\n  found.name «:=» \"Bo\"\n  log.info(\"a\", b: found)",
            ),
        ),
        (
            LR,
            in_a_function("mut List<number> all = [1]\n  all[0] «:=» 2\n  log.info(\"a\", b: all)"),
        ),
        (
            LR,
            String::from("number total «:=» 5\nfunction number go() { return total }\n"),
        ),
        (
            "lib/a.store.lr",
            String::from(
                "store S {\n  mut number total «:=» 5\n  function void more() { total = total + 1 }\n}\n",
            ),
        ),
        (
            COMPONENT,
            String::from(
                "component C() {\n  mut number total = 1\n  <button on:click=@{() => total «:=» 5}>@{total}</button>\n}\n",
            ),
        ),
        (
            COMPONENT,
            String::from("component C() {\n  mut number total «:=» 5\n  <p>@{total}</p>\n}\n"),
        ),
    ];
    assert_all(|wrong| {
        for (path, file) in files {
            let (text, marks) = program(&file, "");
            let (fixed, _) = program(&file.replace(":=", "="), "");
            let error = Found {
                fixed: Some(Fixed {
                    text: fixed.clone(),
                    safe: true,
                }),
                ..without_fix(row_of(SIGN), ":=", marks[0].clone())
            };
            wrong.check_shown((path, &text), &[error]);
            wrong.check_shown((path, &fixed), &[]);
        }
    });
}

/// `undefined` and `nil` are words of other languages too, and the line still has one error. Where the type
/// allows `null`, the quick fix writes that in their place. Where it doesn't, there's nothing to write.
#[test]
fn colon_equals_before_the_nothing_of_another_language_is_put_right_together_with_it() {
    let file =
        |code: &str| format!("function void go() {{\n  {code}\n  log.info(\"a\", b: label)\n}}\n");
    assert_all(|wrong| {
        for nothing in ["undefined", "nil"] {
            let (text, marks) = program(&file(&format!("string? label «:=» {nothing}")), "");
            let (fixed, _) = program(&file("string? label = null"), "");
            let error = without_fix(row_of(SIGN), ":=", marks[0].clone());
            let with_fix = Found {
                fixed: Some(Fixed {
                    text: fixed.clone(),
                    safe: true,
                }),
                ..error
            };
            wrong.check_shown((LR, &text), &[with_fix]);
            wrong.check_shown((LR, &fixed), &[]);

            let (text, marks) = program(&file(&format!("string label «:=» {nothing}")), "");
            let error = without_fix(row_of(SIGN), ":=", marks[0].clone());
            wrong.check_shown((LR, &text), &[error]);
        }
    });
}

/// An assignment needs braces as an arm of a `match`, so a `=` alone would leave the next mistake.
#[test]
fn colon_equals_in_an_arm_without_braces_has_no_quick_fix() {
    let file = "function void go() {\n  mut User found = find()\n  match (width) {\n    1 => §\n    _ => save()\n  }\n  log.info(\"a\", b: found)\n}\n";
    assert_all(|wrong| {
        check_sign(
            wrong,
            &[(LR, file)],
            (Between, ":=", "found.name «:=» \"Bo\""),
        );
    });
}

/// Python's `while (line := next())` and Go's `if`. A condition can't make a variable, and an assignment has
/// no value, so the error is the one that a `=` gets there (Language specification → Expressions, rule 2),
/// whose text is tested in `laros-syntax`. The variable is known in the block all the same.
#[test]
fn a_variable_made_in_a_condition_has_one_error_and_is_known_in_its_block() {
    let files = [
        "function void go() {\n  if (§) { log.info(\"a\", b: total) }\n}\n",
        "function void go() {\n  while (§) {\n    log.info(\"a\", b: total)\n  }\n}\n",
        "function void go() {\n  if (open) {\n    save()\n  } else if (§) {\n    log.info(\"a\", b: total)\n  }\n}\n",
    ];
    let conditions = [
        (Code::S176, "«total := find()»"),
        (Code::S173, "(total «:=» 5) > 3"),
        (Code::S173, "(total «:=» counts.length) != 1"),
        (Code::S173, "open && (total «:=» 5) == 2"),
    ];
    for file in files {
        for (code, condition) in conditions {
            let (text, marks) = program(file, condition);
            let found: Vec<(Code, Option<Range<usize>>)> = shown_in(&[(LR, &text)])
                .into_iter()
                .map(|error| (error.code, error.range))
                .collect();
            assert_eq!(found, [(code, Some(marks[0].clone()))], "{text}");
        }
    }
}
