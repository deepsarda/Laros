//! `port := 3000` in the config, `{ "a" := 1 }`, `User { name := "Ada" }` and `save(name := "Ada")`. Behind
//! a setting's name, a key, a field's name or an argument's name, nobody makes a variable, so the error
//! there is the one that a `=` has, and says to write a `:`.

use super::{COMPONENT, File, Found, LR, Wrong, assert_all, program};
use crate::{Fixed, shown_in, unmarked};

/// `text` with `sign` in place of each `=` that's marked, its errors, and where the marks are.
fn errors_with(sign: &str, (path, marked): File<'_>) -> (String, Vec<Found>) {
    let (text, _) = unmarked(&marked.replace("«=»", &format!("«{sign}»")));
    let found = shown_in(&[(path, &text)]);
    (text, found)
}

/// Checks that `file` has one error at its marked `=`, and that a `:=` there has the same: its code, what it
/// says and what its quick fix leaves.
#[track_caller]
fn check_same(wrong: &mut Wrong, file: File<'_>) {
    let (equals, with_equals) = errors_with("=", file);
    let (colon_equals, with_colon_equals) = errors_with(":=", file);
    let at = file.1.find('«').expect("a mark");
    let [error] = &with_equals[..] else {
        wrong.0.push(format!("{equals}  has {with_equals:?}"));
        return;
    };
    assert_eq!(error.range, Some(at..at + 1), "{equals}");
    let expected = Found {
        range: Some(at..at + 2),
        ..error.clone()
    };
    if with_colon_equals != [expected] {
        wrong.0.push(format!(
            "{colon_equals}  has {with_colon_equals:?}\n  and with a `=`\n  {with_equals:?}"
        ));
    }
    if let Some(Fixed { text, .. }) = &error.fixed {
        wrong.check_shown((file.0, text), &[]);
    }
}

#[test]
fn colon_equals_behind_a_setting_is_the_error_of_an_equals_sign_there() {
    let settings = [
        // A text, a number, a time, a boolean and a case.
        "publicUrl «=» \"https://todos.example\"",
        "auth { login «=» \"/login\" }",
        "locales {\n    default «=» \"en\"\n  }",
        "navigation { keptPages «=» 3 }",
        "navigation {\n    keptPages «=» 3\n  }",
        "target: Node(port «=» 3000)",
        "target «=» Node(port: 3000)",
        "idempotency { retention «=» 24h }",
        "observability { reactionMetrics «=» true; logLevel: Debug }",
        "observability { logLevel «=» Debug }",
        // A block.
        "auth «=» { login: \"/login\" }",
        "navigation «=» {\n    keptPages: 3\n  }",
    ];
    assert_all(|wrong| {
        for setting in settings {
            for around in [
                "config {\n  §\n}\n",
                "config {\n  runtimeText { failed: \"No.\" }\n  §\n}\n",
                "config { § }\n",
            ] {
                let file = around.replace('§', setting);
                check_same(wrong, ("app.config.lr", &file));
            }
        }
    });
}

#[test]
fn colon_equals_behind_a_key_a_field_or_an_argument_is_the_error_of_an_equals_sign_there() {
    let codes = [
        "log.info(\"a\", b «=» 5)",
        "log.info(\"a\", b «=» \"c\", d: 1)",
        "User a = user.with(age «=» 5)",
        "User a = User { name «=» \"Bo\", age: 5 }",
        "User a = User { name: \"Bo\", age «=» 5 }",
        "User a = User {\n    name «=» \"Bo\"\n    age: 5\n  }",
        "Map<string, number> a = { \"b\" «=» 5 }",
        "Map<string, number> a = { \"b\": 5, \"c\" «=» 6 }",
    ];
    assert_all(|wrong| {
        for code in codes {
            let (text, marks) = program("function void go() {\n  §\n}\n", code);
            let mark = marks[0].clone();
            let marked = format!("{}«=»{}", &text[..mark.start], &text[mark.end..]);
            check_same(wrong, (LR, &marked));
        }
        for tag in ["<p title=@{f(a «=» 1)}>a</p>", "<p>@{f(a «=» 1)}</p>"] {
            let file =
                format!("component C() {{ {tag} }}\nfunction number f(number a) {{ return a }}\n");
            check_same(wrong, (COMPONENT, &file));
        }
    });
}
