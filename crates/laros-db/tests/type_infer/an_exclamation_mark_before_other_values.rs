//! `!name` asks in JavaScript whether there's a name, whether it's empty, or whether a count is 0. In Laros `!` takes a
//! `boolean` alone, and each of these questions is written out (Language specification → Expressions → Logic).

use laros_diagnostics::Arg;
use laros_diagnostics::messages::T011;

use crate::rows_in_a_project::InProject;

const IN_SHOW: InProject<'static> = InProject {
    path: "lib/a.lr",
    item: "show",
    before: "\
record User { string name }
function void show(string name, string? nickname, User? user, List<string> names, number count, PlainDate? day, boolean open) {",
    after: "}\n",
    beside: &[],
    without_a_type: &[],
};

#[test]
fn a_question_about_no_boolean_is_written_out() {
    let mistakes = [
        ("if (!«name») {}", "string", "if (name.isEmpty) {}"),
        ("if (!«name») {}", "string", "if (name == \"\") {}"),
        ("if (!«nickname») {}", "string?", "if (nickname == null) {}"),
        ("if (!«user») {}", "User?", "if (user == null) {}"),
        ("if (!«day») {}", "PlainDate?", "if (day == null) {}"),
        ("if (!«names») {}", "List<string>", "if (names.isEmpty) {}"),
        (
            "if (!«names.length») {}",
            "number",
            "if (names.length == 0) {}",
        ),
        ("if (!«count») {}", "number", "if (count == 0) {}"),
        // Beside another test, and as a value.
        (
            "if (open || !«name») {}",
            "string",
            "if (open || name.isEmpty) {}",
        ),
        (
            "boolean isMissing = !«user»",
            "User?",
            "boolean isMissing = user == null",
        ),
    ];
    let mistakes = mistakes.map(|(mistake, found, right)| {
        let found = Arg::Ty(found.into());
        (mistake, T011::NotOfNoBool { found }.into(), right)
    });
    IN_SHOW.assert_mistakes(mistakes.into());
}

#[test]
fn a_boolean_is_turned_around() {
    IN_SHOW.assert_types(&[
        ("if (!open) {}", &["open: boolean", "!open: boolean"]),
        (
            "boolean isNamed = !name.isEmpty",
            &[
                "name: string",
                "name.isEmpty: boolean",
                "!name.isEmpty: boolean",
            ],
        ),
    ]);
}
