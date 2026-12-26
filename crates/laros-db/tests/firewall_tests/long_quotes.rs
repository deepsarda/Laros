//! A very long piece of code in an error, on its way out of the compiler: the message shows 100
//! characters of it, in the terminal and in `--json`, while the place covers all of it and the
//! edit writes all of it (Compiler → 12. Diagnostics → How a message's text is put together,
//! steps 1 and 4). The database quotes through a list of the file's tokens, not through its tree.

use laros_base::{TextRange, TextSize};
use laros_db::{LarosDb, front_end_diagnostics, placed_diagnostics};
use laros_diagnostics::{
    Anchor, Change, CommandKind, Edit, JsonRange, Message, NoSource, Place, SettledSeverity,
    messages::S031, render_json, render_terminal,
};

use crate::fp;

#[test]
fn the_terminal_and_json_show_100_characters_and_the_place_is_all_the_code() {
    let word = "abcdefghij".repeat(40);
    let sum = "1 + ".repeat(30);
    // A number with a word right behind it, and a list over several lines whose value nobody takes.
    let text = [
        &format!("number a = 5{word}"),
        "page Home() {",
        "  <p>@{",
        "    [",
        &format!("      \"naïve\", {sum}1, <!-- the first -->"),
        "      2,",
        "    ]",
        "    3",
        "  }</p>",
        "}",
        "",
    ]
    .join("\n");
    let mut db = LarosDb::new();
    db.set_file(fp("routes/page.lr"), text);
    let message_of_number = format!(
        "`5{}…` isn't a number, because letters follow the last digit",
        &word[..99]
    );
    // A line of the help shows 300 of each piece of code, with what the message writes around the reader's.
    let fix_of_number = [
        "To write a number, leave the letters out.",
        "To multiply two things, put a `*` between them:",
        &format!("`5 * {}…`.", &word[..296]),
        "To write a text, or a unit that Laros doesn't have, put it in quotes:",
        &format!("`\"5{}…`.", &word[..298]),
        "To use it as a name, start it with a letter, for example: `item2`.",
    ];
    let [leave, multiply, product, quote, string, rename] = fix_of_number;
    let fix_of_number = format!("{leave}\n{multiply} {product}\n{quote} {string}\n{rename}");
    let list = Message::from(S031::Other {});
    let [message_of_list, fix_of_list] = [list.text(&NoSource), list.help(&NoSource)];

    let placed = placed_diagnostics(&db, CommandKind::Check);
    let printed: Vec<_> = placed
        .iter()
        .map(|d| (d.code.as_str(), d.severity, &*d.message, &*d.fix, d.range))
        .collect();
    let number_at = JsonRange {
        line: 1,
        column: 12,
        end_line: 1,
        end_column: 413,
    };
    let list_at = JsonRange {
        line: 4,
        column: 5,
        end_line: 7,
        end_column: 6,
    };
    assert_eq!(
        printed,
        [
            (
                "S010",
                SettledSeverity::Error,
                &*message_of_number,
                &*fix_of_number,
                Some(number_at)
            ),
            (
                "S031",
                SettledSeverity::Error,
                &*message_of_list,
                &*fix_of_list,
                Some(list_at)
            ),
        ]
    );
    let blank = " ".repeat("error[S010]: ".len());
    // The terminal's lines are no longer than this.
    let shown_fix_of_list = fix_of_list.replace("for example", &format!("for\n{blank}example"));
    let marks_of_number = format!(" {}", "^".repeat(100));
    assert_eq!(
        render_terminal(&placed),
        format!(
            "error[S010]: {message_of_number} (routes/page.lr:1).\n\
             \x20          1 | …5{}…\n{blank}| {marks_of_number}\n\
             {blank}- {leave}\n\
             {blank}- {multiply}\n{blank}  {product}\n\
             {blank}- {quote}\n{blank}  {string}\n\
             {blank}- {rename}\n\
             error[S031]: {message_of_list} (routes/page.lr:4).\n\
             \x20          4 |     [\n{blank}|     ^\n{blank}{shown_fix_of_list}\n\
             2 errors\nRead more: laros explain S010\n",
            &word[..99]
        )
    );
    let in_json = |text: &str| text.replace('"', "\\\"").replace('\n', "\\n");
    let [message_of_list, fix_of_number] =
        [&message_of_list, &fix_of_number].map(|text| in_json(text));
    assert_eq!(
        render_json(&placed),
        format!(
            r#"{{
  "diagnostics": [
    {{
      "severity": "error",
      "code": "S010",
      "lint": null,
      "message": "{message_of_number}",
      "fix": "{fix_of_number}",
      "file": "routes/page.lr",
      "line": 1,
      "column": 12,
      "endLine": 1,
      "endColumn": 413,
      "chain": [],
      "more": 0
    }},
    {{
      "severity": "error",
      "code": "S031",
      "lint": null,
      "message": "{message_of_list}",
      "fix": "{fix_of_list}",
      "file": "routes/page.lr",
      "line": 4,
      "column": 5,
      "endLine": 7,
      "endColumn": 6,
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
