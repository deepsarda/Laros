//! A very long piece of code in an error, on its way out of the compiler: the message shows 100
//! characters of it, in the terminal and in `--json`, while the place covers all of it and the
//! edit writes all of it (Compiler → 12. Diagnostics → How a message's text is put together,
//! steps 1 and 4). The database quotes through a list of the file's tokens, not through its tree.

use laros_base::{TextRange, TextSize};
use laros_db::{LarosDb, front_end_diagnostics, placed_diagnostics};
use laros_diagnostics::{
    Anchor, Change, CommandKind, Edit, JsonRange, Place, SettledSeverity, render_json,
    render_terminal,
};

use crate::fp;

#[test]
fn the_terminal_and_json_show_100_characters_and_the_place_is_all_the_code() {
    let words = "naïve words ".repeat(20);
    let sum = "1 + ".repeat(30);
    // A string in single quotes, and a list over several lines that is assigned to.
    let text = [
        &format!("string a = '{words}'"),
        "",
        "function void f() {",
        "  [",
        &format!("    {sum}1, <!-- the first -->"),
        "    2,",
        "  ] = 1",
        "}",
        "",
    ]
    .join("\n");
    let mut db = LarosDb::new();
    db.set_file(fp("lib/a.lr"), text);
    let string_shown = format!("'{}naï…", "naïve words ".repeat(8));
    let list_shown = format!("[ {}1 …", "1 + ".repeat(24));
    let message_of_string =
        format!("strings use double quotes, and {string_shown} uses single ones");
    let fix_of_string = format!("Write \"{words}\". laros fix writes it.");
    let message_of_list = format!("`{list_shown}` can't be assigned to");
    let fix_of_list =
        "Assign to a variable, or to a field or an item of one, like `todos[0].done = true`.";

    let placed = placed_diagnostics(&db, CommandKind::Check);
    let printed: Vec<_> = placed
        .iter()
        .map(|d| (d.code.as_str(), d.severity, &*d.message, &*d.fix, d.range))
        .collect();
    let string_at = JsonRange {
        line: 1,
        column: 12,
        end_line: 1,
        end_column: 254,
    };
    let list_at = JsonRange {
        line: 4,
        column: 3,
        end_line: 7,
        end_column: 4,
    };
    assert_eq!(
        printed,
        [
            (
                "S006",
                SettledSeverity::Error,
                &*message_of_string,
                &*fix_of_string,
                Some(string_at)
            ),
            (
                "S154",
                SettledSeverity::Error,
                &*message_of_list,
                fix_of_list,
                Some(list_at)
            ),
        ]
    );
    let blank = " ".repeat("error[S006]: ".len());
    let line_of_string: String = format!("'{words}'").chars().take(100).collect();
    let marks_of_string = format!(" {}", "^".repeat(100));
    let lines_of_fix = [
        "Write \"naïve words naïve words naïve words naïve words naïve words naïve words naïve",
        "words naïve words naïve words naïve words naïve words naïve words naïve words naïve",
        "words naïve words naïve words naïve words naïve words naïve words naïve words \". laros",
        "fix writes it.",
    ]
    .join(&format!("\n{blank}"));
    assert_eq!(
        render_terminal(&placed),
        format!(
            "error[S006]: {message_of_string} (lib/a.lr:1).\n\
             \x20          1 | …{line_of_string}…\n{blank}| {marks_of_string}\n{blank}{lines_of_fix}\n\
             error[S154]: {message_of_list} (lib/a.lr:4).\n\
             \x20          4 |   [\n{blank}|   ^\n{blank}{fix_of_list}\n\
             2 errors\nRead more: laros explain S006\n"
        )
    );
    assert_eq!(
        render_json(&placed),
        format!(
            r#"{{
  "diagnostics": [
    {{
      "severity": "error",
      "code": "S006",
      "lint": null,
      "message": "{message_of_string}",
      "fix": "Write \"{words}\". laros fix writes it.",
      "file": "lib/a.lr",
      "line": 1,
      "column": 12,
      "endLine": 1,
      "endColumn": 254,
      "chain": [],
      "more": 0
    }},
    {{
      "severity": "error",
      "code": "S154",
      "lint": null,
      "message": "{message_of_list}",
      "fix": "{fix_of_list}",
      "file": "lib/a.lr",
      "line": 4,
      "column": 3,
      "endLine": 7,
      "endColumn": 4,
      "chain": [],
      "more": 0
    }}
  ]
}}"#
        )
    );
}

#[test]
fn the_edit_of_a_very_long_string_writes_all_of_it() {
    let words = "naïve words ".repeat(500);
    let text = format!("string a = '{words}'\n");
    let mut db = LarosDb::new();
    let file = db.set_file(fp("lib/a.lr"), text.as_str());
    let laros = file.laros(&db).expect("a Laros file");
    let edits: Vec<Option<Edit>> = front_end_diagnostics(&db, laros)
        .iter()
        .map(|diagnostic| diagnostic.edit.clone())
        .collect();
    let start = "string a = ".len();
    let at = Anchor::Syntax {
        file: fp("lib/a.lr"),
        range: TextRange::at(
            TextSize::try_from(start).expect("a short text"),
            TextSize::try_from(words.len() + 2).expect("a short text"),
        ),
    };
    let whole = format!("\"{words}\"");
    let change = Change::Text {
        at,
        place: Place::Replace,
        text: whole.clone(),
    };
    let expected = Edit {
        changes: Box::new([change]),
        safe: true,
    };
    assert_eq!(edits, [Some(expected)]);

    db.set_file(fp("lib/a.lr"), format!("string a = {whole}\n"));
    assert_eq!(placed_diagnostics(&db, CommandKind::Check), []);
}
