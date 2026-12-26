//! "One error for a line" (`docs/errors.md`): several signs on a line give the first one's error, and
//! signs on lines of their own one each. A `!` gives way to a word of another language beside it, whose
//! error says more: `println!("saved")` is about `println`.

use laros_diagnostics::words::Place::{self, Before, Behind, Between, Lambda, Name};

use super::{Found, LR, Wrong, assert_all, program, row_of};
use crate::{error_of_row, shown_in};

const IN_A_FUNCTION: &str = "function void go() {\n  mut number count = 0\n  §\n  save()\n}\n";

/// Checks that `code` has the errors of `rows`, one at each of its marks.
#[track_caller]
fn check_each(wrong: &mut Wrong, code: &str, rows: &[(Place, &str)]) {
    let (text, marks) = program(IN_A_FUNCTION, code);
    assert_eq!(marks.len(), rows.len(), "{code}");
    let errors = rows.iter().zip(marks).map(|(&(place, word), mark)| {
        let row = row_of((place, word, code));
        error_of_row(row, word, &text, mark)
    });
    wrong.check_shown((LR, &text), &errors.collect::<Vec<Found>>());
}

#[test]
fn of_two_signs_on_a_line_the_first_has_the_error() {
    assert_all(|wrong| {
        for (place, word, code) in [
            (
                Between,
                "=!",
                "if (width «=!» 1 && maybe!.name === \"Ada\") { save() }",
            ),
            (Between, "===", "boolean a = width «===» 1 && height !== 2"),
            (
                Between,
                "->",
                "log.info(\"a\", b: user«->»name, c: maybe!.name)",
            ),
            (
                Behind,
                "!",
                "log.info(\"a\", b: maybe«!».name, c: user->name)",
            ),
            (
                Behind,
                "!",
                "log.info(\"a\", b: maybe«!».name.length + some![0])",
            ),
            (
                Lambda,
                "->",
                "log.info(\"a\", b: counts.map((number n) «->» n ** 2))",
            ),
            (Between, "**=", "count «**=» height << 2"),
            (Between, ":=", "total «:=» width & 4"),
            (Between, "&", "number a = width «&» 4 | height"),
            (Before, "~", "number a = «~»width & 4"),
            (
                Behind,
                "vec!",
                "log.info(\"a\", b: «vec!»[1, 2], c: some![0])",
            ),
        ] {
            check_each(wrong, code, &[(place, word)]);
        }
    });
}

/// The quick fix changes its own sign, and then the next one has its error.
#[test]
fn the_next_sign_of_a_line_has_its_error_once_the_first_is_right() {
    let lines = [
        "boolean a = width === 1 && height !== 2",
        "boolean a = width == 1 && height !== 2",
        "boolean a = width == 1 && height != 2",
    ]
    .map(|line| program(IN_A_FUNCTION, line).0);
    for (now, next) in lines.iter().zip(&lines[1..]) {
        let found = shown_in(&[(LR, now)]);
        let [error] = &found[..] else {
            panic!("one error is wanted, not {found:?}: {now}");
        };
        let fixed = error.fixed.as_ref().map(|fixed| &fixed.text);
        assert_eq!(fixed, Some(next), "{now}");
    }
    assert_eq!(shown_in(&[(LR, &lines[2])]), [], "{}", lines[2]);
}

#[test]
fn each_line_with_a_sign_has_one_error() {
    let lines = [
        (Between, ":=", "total «:=» 5"),
        (Between, "**=", "count «**=» 2"),
        (Between, "&=", "count «&=» total"),
        (Between, "=!", "if (total «=!» 5) {"),
        (Between, "->", "  log.info(\"a\", b: user«->»name)"),
        (Behind, "!", "  log.info(\"a\", b: maybe«!».name)"),
        (Behind, "![", "  log.info(\"a\", b: some«!»[0])"),
        (Behind, "!(", "  save«!»()"),
        (Behind, "?.[", "  log.info(\"a\", b: some«?.»[0])"),
        (Between, "?->", "  log.info(\"a\", b: maybe«?->»name)"),
        (Between, "&", "}\n  number bits = width «&» 4"),
        (Between, "|", "number more = bits «|» 1"),
        (Between, "===", "boolean same = more «===» bits"),
        (Before, "~", "number other = «~»more"),
        (Behind, "vec!", "List<number> all = «vec!»[1, 2]"),
        (
            Lambda,
            "->",
            "log.info(\"a\", b: all.map((number n) «->» n), c: same, d: other)",
        ),
    ];
    let code: Vec<&str> = lines.iter().map(|(.., line)| *line).collect();
    let rows = lines.map(|(place, word, _)| (place, word));
    assert_all(|wrong| check_each(wrong, &code.join("\n  "), &rows));
}

/// Rust's macros: `println` has a row of its own, which says what prints in Laros. That's more help than
/// what any `!` on its line says.
#[test]
fn a_macro_called_like_a_word_of_the_table_has_the_error_of_that_word() {
    assert_all(|wrong| {
        for (word, code) in [
            ("println", "«println»!(\"saved\")"),
            ("println", "«println»!()"),
            ("print", "«print»!(\"saved\")"),
            ("println", "«println»!(\"{}\", user.name)"),
            ("println", "«println»!(\"{}\", maybe!.name)"),
            ("println", "«println»![\"saved\"]"),
        ] {
            check_each(wrong, code, &[(Name, word)]);
        }
        // TypeScript's `!` on the line between two of them.
        check_each(
            wrong,
            "«println»!(\"saved\")\n  log.info(\"a\", b: maybe«!».name)\n  «println»!(\"{}\", width)",
            &[(Name, "println"), (Behind, "!"), (Name, "println")],
        );
    });
}

/// A function of the reader's own is no macro of Rust's, whatever it's called.
#[test]
fn a_bang_behind_a_function_that_the_file_declares_has_its_own_error() {
    let file = "function void println(string text) { log.info(text) }\nfunction void go() { § }\n";
    let code = "println«!»(\"saved\")";
    let (text, marks) = program(file, code);
    let expected = error_of_row(row_of((Behind, "!(", code)), "!(", &text, marks[0].clone());
    assert_eq!(shown_in(&[(LR, &text)]), [expected], "{text}");
}

#[test]
fn a_bang_gives_way_to_a_word_of_another_language_on_its_line() {
    assert_all(|wrong| {
        for code in [
            "log.info(\"a\", b: «parseInt»(nick!))",
            "log.info(\"a\", b: maybe!.name, c: «parseInt»(user.name))",
            "log.info(\"a\", b: some![0], c: «parseInt»(user.name))",
            "log.info(\"a\", b: find!(), c: «parseInt»(user.name))",
        ] {
            check_each(wrong, code, &[(Name, "parseInt")]);
        }
        // Any other sign stays, and the first of the line has the error.
        check_each(
            wrong,
            "log.info(\"a\", b: user«->»name, c: parseInt(user.name))",
            &[(Between, "->")],
        );
        check_each(
            wrong,
            "log.info(\"a\", b: «parseInt»(user->name))",
            &[(Name, "parseInt")],
        );
        // A name that nobody declared is no word of the table.
        check_each(
            wrong,
            "log.info(\"a\", b: unknown, c: maybe«!».name)",
            &[(Behind, "!")],
        );
        check_each(wrong, "unknown«!»(\"saved\")", &[(Behind, "!(")]);
    });
}
