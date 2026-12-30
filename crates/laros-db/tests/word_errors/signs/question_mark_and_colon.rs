//! JavaScript's `open ? 1 : 2`. Laros has a `?` of its own, behind a call that can fail and behind a type,
//! so the two signs together are what makes it a mistake. It's the one error of its row, at the `?`, and
//! says nothing of the values around it.

use laros_diagnostics::words::Place::Between;

use super::in_values::WHOLE;
use super::{
    COMPONENT, File, Found, LR, Sign, assert_all, check_sign, program, row_of, without_fix,
};

const SIGN: Sign<'_> = (Between, "? :", "open «?» 1 : 2");

/// Where a value of any type stands alone on its lines.
const PLACES: [File<'_>; 5] = [
    (LR, "function void go() {\n  log.info(\"a\", b: §)\n}\n"),
    (
        LR,
        "function void go() {\n  mut string? a = null\n  a = §\n  log.info(\"a\", b: a)\n}\n",
    ),
    (LR, "function string? go() {\n  return §\n}\n"),
    (
        LR,
        "function void go() {\n  Map<string, string?> a = {\n    \"a\": §,\n    \"b\": null,\n  }\n  log.info(\"a\", b: a)\n}\n",
    ),
    (
        COMPONENT,
        "component C() {\n  <p>\n    a @{§} b\n  </p>\n}\n",
    ),
];

#[test]
fn a_question_mark_and_a_colon_are_one_error_wherever_a_value_stands() {
    assert_all(|wrong| {
        for choice in [
            "open «?» ready : true",
            "width > height «?» open : !ready",
            "open«?»ready:true",
        ] {
            check_sign(wrong, &WHOLE, (Between, "? :", choice));
        }
    });
}

#[test]
fn a_question_mark_and_a_colon_are_one_error_whatever_stands_around_them() {
    assert_all(|wrong| {
        for choice in [
            // The test.
            "open && ready «?» \"a\" : \"b\"",
            "!open «?» \"a\" : \"b\"",
            "(open) «?» \"a\" : \"b\"",
            "maybe == null «?» \"a\" : \"b\"",
            "counts.isEmpty «?» \"a\" : \"b\"",
            "counts.any((number n) => n > 1) «?» \"a\" : \"b\"",
            "counts[0] > 1 «?» \"a\" : \"b\"",
            "nick «?» nick : \"b\"",
            // The two values.
            "open «?» null : \"b\"",
            "open «?» user.name : null",
            "open «?» -1 : +1",
            "open «?» width - 1 : height + 1",
            "open «?» find().name : user.greet()",
            "open «?» [1, 2] : []",
            "open «?» { \"a\": 1 } : { \"b\": 2 }",
            "open «?» User { name: \"a\", age: 1 } : user",
            "open «?» \"a ? b : c\" : \"d: e\"",
            "open «?» \"@{user.name}: a\" : \"b\"",
            "open «?» (user.name) : (\"b\")",
            "open «?» maybe?.name : nick ?? \"b\"",
            "open «?» if (ready) \"a\" else \"b\" : \"c\"",
            "open «?» <b>a: b</b> : <i>c</i>",
            "open «?» <b>a</b> : null",
            "(open «?» \"a\" : \"b\")",
            // A chain is one error, too.
            "open «?» 1 : ready ? 2 : 3",
            "open «?» 1 : ready ? 2 : width > 1 ? 3 : 4",
            "open «?» (ready ? 1 : 2) : 3",
            "open «?» ready ? 1 : 2 : 3",
            // Over lines.
            "open\n      «?» \"a\"\n      : \"b\"",
            "open «?»\n      \"a\" :\n      \"b\"",
            "open\n      «?» 1\n      : ready\n      ? 2\n      : 3",
            "(\n      open «?» \"a\" : \"b\"\n    )",
        ] {
            check_sign(wrong, &PLACES, (Between, "? :", choice));
        }
    });
}

/// As a statement, where no one uses the value.
#[test]
fn a_question_mark_and_a_colon_are_one_error_as_a_statement() {
    let files = [
        (LR, "function void go() {\n  §\n  save()\n}\n"),
        (LR, "function void go() { if (ready) { § } }\n"),
        (
            LR,
            "function void go() { counts.forEach((number n) => §) }\n",
        ),
        (
            LR,
            "function void go() {\n  match (width) {\n    1 => §\n    _ => save()\n  }\n}\n",
        ),
        (
            COMPONENT,
            "component C() { <button on:click=@{() => §}>a</button> }\n",
        ),
    ];
    assert_all(|wrong| {
        for choice in [
            "open «?» save() : log.info(\"a\")",
            "open «?» save() : null",
            "open «?» log.info(\"a\", b: 1) : ready ? save() : null",
        ] {
            check_sign(wrong, &files, (Between, "? :", choice));
        }
    });
}

/// What the choice stands in may have a mistake too. The first one on the line is shown, and what's below
/// is read as if there were none.
#[test]
fn a_choice_with_a_second_mistake_is_still_one_error() {
    let file = "function void go() {\n  string? a = §\n  log.info(\"a\", b: a)\n}\n";
    assert_all(|wrong| {
        for choice in [
            "open «?» nick : (`a)",
            "open «?» nick : ('a)",
            "open «?» nick : (user.greet()",
            "open «?» nick : ((nick)",
            "open «?» nick : async function () { save() }",
            "open «?» function () { save() } : nick",
            "open «?» nick : count++",
            "open «?» nope : nope",
        ] {
            let (text, marks) = program(file, choice);
            let error: Found = without_fix(row_of(SIGN), "? :", marks[0].clone());
            wrong.check_shown((LR, &text), &[error]);
        }
    });
}

/// Every `?` and `:` that Laros has, with the two of them on one line where that's correct.
#[test]
fn a_question_mark_and_a_colon_of_laros_are_correct() {
    let declared = "union Lost = Gone | Late\nfunction Result<User, Lost> load(number id) { return Ok(user) }\nfunction User? lookUp(number id) { return maybe }\n";
    let in_a_function = |code: &str| {
        (
            LR,
            format!(
                "{declared}function Result<User, Lost> go() {{\n  {code}\n  return Ok(user)\n}}\n"
            ),
        )
    };
    let mut files: Vec<(&str, String)> = [
        "load(1)?",
        "load(1)?\n  save()",
        "load(1) ?\n  log.info(\"a\", b: 1)",
        "User a = load(1)?\n  log.info(\"a\", b: a)",
        "log.info(\"a\", b: load(1)?, c: 1)",
        "log.info(\"a\", b: lookUp(1)?.name, c: lookUp(2)?.age)",
        "string a = (load(1)?).greet()\n  log.info(a)",
        "Map<string, User> a = { \"a\": load(1)?, \"b\": load(2)? }\n  log.info(\"a\", b: a)",
        "List<User> a = [load(1)?, load(2)?]\n  log.info(\"a\", b: a)",
        "User a = User { name: (load(1)?).name, age: (load(2)?).age }\n  log.info(\"a\", b: a)",
        "User a = if (open) load(1)? else load(2)?\n  log.info(\"a\", b: a)",
        "if ((load(1)?).age > 1) { save() }",
        "for (number n of counts) { log.info(\"a\", b: load(n)?) }",
        "match (lookUp(1)?.age) {\n    1 => log.info(\"a\", b: load(1)?)\n    _ => save()\n  }",
        "log.info(\"@{(load(1)?).name}: @{(load(2)?).name}\")",
        "string? a = maybe?.name\n  log.info(\"a\", b: a, c: maybe?.greet() ?? \"b\")",
        "User? a = if (open) user else null\n  log.info(\"a\", b: a?.name)",
        "(number?) => number a = (number? n) => n ?? 1\n  log.info(\"a\", b: a(1))",
        "Map<string, number?> a = { \"a\": null, \"b\": 1 }\n  log.info(\"a\", b: a)",
        "log.info(\"open ? 1 : 2\")",
    ]
    .into_iter()
    .map(in_a_function)
    .collect();
    files.extend([
        (LR, String::from("record R { string? a = null; number? b }\nfunction R go(R? r = null, number? n = 1) { return r ?? R { b: n } }\n")),
        (COMPONENT, String::from("component C(string? a = null) {\n  <p title=\"a ? b : c\">Ready? One: @{a ?? \"b\"} ? c : d</p>\n}\n")),
        (COMPONENT, String::from("component C() {\n  <p class:open=@{maybe?.age == 1} style=\"--a: 1\">@{maybe?.name}: a?</p>\n}\n")),
    ]);
    assert_all(|wrong| {
        for (path, file) in files {
            let (text, _) = program(&file, "");
            wrong.check_shown((path, &text), &[]);
        }
    });
}
