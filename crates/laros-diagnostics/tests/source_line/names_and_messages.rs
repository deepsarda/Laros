//! The other lines of an error hold text of the project too: a file's path, and the code, strings and
//! names that a message quotes. In them, an invisible character is named by its code point, as the
//! language's own errors name it (Language specification → Lexical structure → Source text), so
//! none acts on the terminal. What a tool gets is the text as it is.

use laros_base::FilePath;
use laros_diagnostics::{PlacedDiagnostic, PlacedLink, render_json, render_terminal};

use crate::Mistake;
use crate::dangerous_characters::{controls, invisible, other_spaces};

/// A file's name may hold any character but a NUL on Linux and macOS, and it's printed too: in the
/// first line, and in each line of a chain. An invisible character in it is named by its code
/// point, as in a path inside a message. The `--json` holds the path itself, so a tool finds the
/// file.
#[test]
fn a_dangerous_character_in_a_files_name_is_named_by_its_code_point() {
    let diagnostic = |name: &str| {
        let mut placed = Mistake::read("a\n  «elif»\n").unwrap().placed();
        placed.file = Some(FilePath::new(name).unwrap());
        placed.chain = vec![
            PlacedLink {
                text: String::from("first"),
                note: String::from("calls later"),
                file: FilePath::new("lib/a.lr").unwrap(),
                line: 7,
                column: 1,
            },
            PlacedLink {
                text: String::from("later()"),
                note: String::from("reads rate"),
                file: FilePath::new(name).unwrap(),
                line: 9,
                column: 1,
            },
        ];
        placed
    };
    for (name, shown) in [
        ("lib/\u{1b}[2J.lr", "lib/U+001B[2J.lr"),
        ("lib/\u{9b}31m/a.lr", "lib/U+009B31m/a.lr"),
        ("lib/a\nb.lr", "lib/aU+000Ab.lr"),
        ("lib/a\u{202e}rl.b.lr", "lib/aU+202Erl.b.lr"),
        ("lib/a\u{61c}.lr", "lib/aU+061C.lr"),
        ("lib/a\u{200b}.lr", "lib/aU+200B.lr"),
        // One that anybody can read stays.
        ("lib/größe 字典 (1).lr", "lib/größe 字典 (1).lr"),
    ] {
        let on_a_line = diagnostic(name);
        assert_eq!(
            render_terminal(std::slice::from_ref(&on_a_line)),
            format!(
                concat!(
                    "error[S159]: Laros has no `elif` ({shown}:2).\n",
                    "           2 |   elif\n",
                    "             |   ^^^^\n",
                    "               first         calls later (lib/a.lr:7)\n",
                    "                 → later()   reads rate ({shown}:9)\n",
                    "             Write `else if`.\n",
                    "1 error\n",
                    "Read more: laros explain S159\n",
                ),
                shown = shown
            )
        );
        let json: serde_json::Value =
            serde_json::from_str(&render_json(std::slice::from_ref(&on_a_line))).unwrap();
        assert_eq!(json["diagnostics"][0]["file"], name);
        assert_eq!(json["diagnostics"][0]["chain"][1]["file"], name);

        let of_the_file = PlacedDiagnostic {
            range: None,
            source_line: None,
            chain: vec![],
            ..on_a_line
        };
        assert_eq!(
            render_terminal(&[of_the_file]),
            format!(
                concat!(
                    "error[S159]: Laros has no `elif` ({shown}).\n",
                    "             Write `else if`.\n",
                    "1 error\n",
                    "Read more: laros explain S159\n",
                ),
                shown = shown
            )
        );
    }
}

/// Every one of them, in the message, the fix and both columns of a chain. In the fix, a line break ends
/// one of its lines, so what puts it together has named one of a path by then, and left the code's out.
#[test]
fn a_dangerous_character_in_a_message_is_named_by_its_code_point() {
    let characters = controls()
        .chain(['\t', '\n'])
        .chain(other_spaces())
        .chain(invisible());
    for ch in characters {
        let mut placed = Mistake::read("«elif»\n").unwrap().placed();
        placed.message = format!("`a{ch}b` is wrong");
        placed.fix = match ch {
            '\n' => "Write `cU+000A`.".to_owned(),
            _ => format!("Write `c{ch}`."),
        };
        placed.chain = vec![PlacedLink {
            text: format!("d{ch}()"),
            note: format!("reads {ch}e"),
            file: FilePath::new("lib/a.lr").unwrap(),
            line: 7,
            column: 1,
        }];
        let json: serde_json::Value =
            serde_json::from_str(&render_json(std::slice::from_ref(&placed))).unwrap();
        assert_eq!(
            json["diagnostics"][0]["message"],
            format!("`a{ch}b` is wrong")
        );

        let name = format!("U+{:04X}", u32::from(ch));
        assert_eq!(
            render_terminal(&[placed]),
            format!(
                concat!(
                    "error[S159]: `a{name}b` is wrong (routes/cart/page.lr:1).\n",
                    "           1 | elif\n",
                    "             | ^^^^\n",
                    "               d{name}()   reads {name}e (lib/a.lr:7)\n",
                    "             Write `c{name}`.\n",
                    "1 error\n",
                    "Read more: laros explain S159\n",
                ),
                name = name
            ),
            "{ch:?}"
        );
    }
}

/// A message that quotes Hindi, Persian or an emoji is as readable as the source line.
#[test]
fn what_people_write_prints_as_it_is_in_a_message() {
    for text in [
        "क\u{94d}\u{200d}ष नमस्ते",
        "می\u{200c}خواهم",
        "👨\u{200d}👩\u{200d}👧 ❤\u{fe0f}",
        "größe “字典” cafe\u{301}",
    ] {
        let mut placed = Mistake::read("«elif»\n").unwrap().placed();
        placed.message = format!("`{text}` is wrong");
        placed.fix = format!("Write `{text}`.");
        assert_eq!(
            render_terminal(&[placed]),
            format!(
                concat!(
                    "error[S159]: `{text}` is wrong (routes/cart/page.lr:1).\n",
                    "           1 | elif\n",
                    "             | ^^^^\n",
                    "             Write `{text}`.\n",
                    "1 error\n",
                    "Read more: laros explain S159\n",
                ),
                text = text
            )
        );
    }
}
