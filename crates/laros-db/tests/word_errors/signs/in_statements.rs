//! Signs that give a variable a new value, on a line of their own.

use laros_diagnostics::words::Place::{Behind, Between};

use super::{
    COMPONENT, File, Fixed, Found, LR, Sign, assert_all, check_sign, program, row_of, without_fix,
};

/// Where a statement stands, with `§` for it, and variables to change in each.
const STATEMENTS: [File<'_>; 14] = [
    (LR, "function void go() { VARIABLES; § }\n"),
    (
        LR,
        "function void go() {\n  VARIABLES\n  §\n  log.info(\"a\", b: count, c: label, d: shown)\n}\n",
    ),
    (
        LR,
        "function void go() {\n  VARIABLES\n  if (open) { § }\n}\n",
    ),
    (
        LR,
        "function void go() {\n  VARIABLES\n  if (open) {\n    save()\n  } else {\n    §\n  }\n}\n",
    ),
    (
        LR,
        "function void go() {\n  VARIABLES\n  while (ready) {\n    §\n    save()\n  }\n}\n",
    ),
    (
        LR,
        "function void go() {\n  VARIABLES\n  for (number n of counts) {\n    log.info(\"a\", n: n)\n    §\n  }\n}\n",
    ),
    (
        LR,
        "function void go() {\n  VARIABLES\n  match (width) {\n    1 => { § }\n    _ => save()\n  }\n}\n",
    ),
    (
        LR,
        "function void go() {\n  VARIABLES\n  counts.forEach((number n) => {\n    §\n    log.info(\"a\", n: n)\n  })\n}\n",
    ),
    (
        "lib/a.store.lr",
        "store S {\n  VARIABLES\n  function void more() { § }\n}\n",
    ),
    (
        "lib/a.test.lr",
        "test \"a\" {\n  VARIABLES\n  §\n  assert count == 1\n}\n",
    ),
    // An `effect` can't change state, only a variable of its own.
    (
        COMPONENT,
        "component C() {\n  effect {\n    VARIABLES\n    §\n  }\n  <p>a</p>\n}\n",
    ),
    (
        COMPONENT,
        "component C() {\n  VARIABLES\n  <button on:click=@{() => { § }}>a</button>\n}\n",
    ),
    // The one value of a lambda may be an assignment.
    (
        COMPONENT,
        "component C() {\n  VARIABLES\n  <button on:click=@{() => §}>a</button>\n}\n",
    ),
    (
        LR,
        "function void go() {\n  VARIABLES\n  counts.forEach((number n) => §)\n}\n",
    ),
];

fn statements() -> Vec<(&'static str, String)> {
    let variables = "mut number count = 0; mut string? label = null; mut boolean shown = true";
    STATEMENTS
        .iter()
        .map(|(path, file)| (*path, file.replace("VARIABLES", variables)))
        .collect()
}

/// The assignments that Laros has no sign for.
const ASSIGNMENTS: [Sign<'_>; 11] = [
    (Between, "??=", "label «??=» \"none\""),
    (Between, "??=", "label «??=» maybe?.name ?? \"none\""),
    (Between, "||=", "shown «||=» open"),
    (Between, "&&=", "shown «&&=» open && ready"),
    (Between, "**=", "count «**=» 2"),
    (Between, "&=", "count «&=» 4"),
    (Between, "|=", "count «|=» width"),
    (Between, "^=", "count «^=» 4"),
    (Between, "<<=", "count «<<=» 1"),
    (Between, ">>=", "count «>>=» 1"),
    (Between, ">>>=", "count «>>>=» 1"),
];

#[test]
fn an_assignment_of_another_language_is_one_error_wherever_a_statement_stands() {
    assert_all(|wrong| {
        for (path, file) in statements() {
            for sign in ASSIGNMENTS {
                check_sign(wrong, &[(path, &file)], sign);
            }
        }
    });
}

/// `return cache ??= make()` is everyday JavaScript, but an assignment has no value in Laros.
#[test]
fn an_assignment_of_another_language_whose_value_is_used_is_the_same_one_error() {
    let used = [
        "return §",
        "string? a = §",
        "log.info(\"a\", b: §)",
        "log.info(\"a\", b: (§))",
    ];
    assert_all(|wrong| {
        for code in used {
            let file = format!(
                "function string? go() {{\n  mut string? label = null\n  {code}\n  return label\n}}\n"
            );
            for sign in &ASSIGNMENTS[..2] {
                check_sign(wrong, &[(LR, &file)], *sign);
            }
        }
    });
}

/// On a line of its own, `count++` is `count += 1`, and nothing else can be meant.
#[test]
fn a_count_on_a_line_of_its_own_is_one_error_whose_quick_fix_adds_one() {
    assert_all(|wrong| {
        for (path, file) in statements() {
            for (word, code, fixed) in [
                ("++", "count«++»", "count += 1"),
                ("--", "count«--»", "count -= 1"),
                ("++", "«++»count", "count += 1"),
                ("--", "«--»count", "count -= 1"),
            ] {
                let (text, marks) = program(&file, code);
                let (fixed, _) = program(&file, fixed);
                let error = Found {
                    fixed: Some(Fixed {
                        text: fixed.clone(),
                        safe: true,
                    }),
                    ..without_fix(row_of((Behind, word, code)), word, marks[0].clone())
                };
                wrong.check_shown((path, &text), &[error]);
                wrong.check_shown((path, &fixed), &[]);
            }
        }
    });
}

/// `user!.name = "Bo"` and `user->name = "Bo"` give a field a value, and only the sign is wrong.
#[test]
fn a_sign_in_what_gets_a_value_is_one_error() {
    let file = "function void go() {\n  mut User found = find()\n  mut List<number> all = [1]\n  §\n  log.info(\"a\", b: found, c: all)\n}\n";
    assert_all(|wrong| {
        for sign in [
            (Behind, "!", "found«!».name = \"Bo\""),
            (Between, "->", "found«->»name = \"Bo\""),
            (Between, "->", "found«->»age += 1"),
            (Behind, "![", "all«!»[0] = 2"),
            (Behind, "?.[", "all«?.»[0] = 2"),
        ] {
            check_sign(wrong, &[(LR, file)], sign);
        }
    });
}
