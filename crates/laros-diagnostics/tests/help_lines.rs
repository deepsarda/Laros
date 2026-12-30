//! What an error tells the reader to do, as the terminal shows it: a line for each thing that they could
//! have meant, "each behind `- `", and a long one "goes on below" (API reference → 20.3 Diagnostics, One
//! message shape). A line takes 100 columns at most, and the space in front of it counts.

use laros_base::{FilePath, Name};
use laros_diagnostics::{
    Anchor, Arg, Code, LineMap, Message, MessageLine, NoSource, PlacedDiagnostic, PlacedLink,
    SettledSeverity, ShownCode, Source,
    messages::{F007, S020, S051},
    render_json, render_terminal,
};

/// The space in front of the help of an error, as wide as `error[S159]: `.
const INDENT: &str = "             ";

/// The columns that are left for the help of an error, of the 100.
const ROOM: usize = 100 - INDENT.len();

fn placed(fix: &str) -> PlacedDiagnostic {
    PlacedDiagnostic {
        code: Code::S159,
        severity: SettledSeverity::Error,
        lint: None,
        message: String::from("Laros has no `elif`"),
        fix: fix.to_owned(),
        file: Some(FilePath::new("lib/a.lr").expect("a valid path")),
        range: None,
        source_line: None,
        chain: vec![],
        more: 0,
        count_in_text: false,
    }
}

/// The lines of the help `fix` as they're printed, without the space in front.
#[track_caller]
fn printed(fix: &str) -> Vec<String> {
    let all = render_terminal(&[placed(fix)]);
    let help = all
        .strip_prefix("error[S159]: Laros has no `elif` (lib/a.lr).\n")
        .and_then(|rest| rest.strip_suffix("\n1 error\nRead more: laros explain S159\n"))
        .unwrap_or_else(|| panic!("the help between the first line and the count: {all}"));
    help.split('\n')
        .map(|line| {
            let text = line.strip_prefix(INDENT);
            text.unwrap_or_else(|| panic!("a line lined up with the message: {all}"))
                .to_owned()
        })
        .collect()
}

/// A word of `len` letters.
fn word(len: usize) -> String {
    "x".repeat(len)
}

#[test]
fn one_line_has_no_dash_and_each_of_several_has_one() {
    assert_eq!(printed("Write `else if`."), ["Write `else if`."]);
    assert_eq!(
        printed(
            "To insert a value, write `@{name}`.\nTo show the text `@{name}`, write `\\@{name}`.\nOr remove it."
        ),
        [
            "- To insert a value, write `@{name}`.",
            "- To show the text `@{name}`, write `\\@{name}`.",
            "- Or remove it.",
        ]
    );
}

#[test]
fn a_line_of_100_columns_stays_whole_and_the_word_after_that_goes_below() {
    // One letter fewer than the 87 that are left, then exactly those, then one more.
    for last in [79, 80] {
        let help = format!("Remove {}", word(last));
        assert_eq!(printed(&help), [help]);
    }
    let help = format!("Remove {}", word(81));
    assert_eq!(printed(&help), ["Remove".to_owned(), word(81)]);
    let whole = format!("Remove {}", word(80));
    assert_eq!(printed(&format!("{whole} a b")), [whole.as_str(), "a b"]);

    // The dash takes two columns, and what goes on below stands under the text.
    let whole = format!("Remove {}", word(78));
    assert_eq!(
        printed(&format!("{whole}\n{whole} a b\nRemove {}", word(79))),
        [
            format!("- {whole}"),
            format!("- {whole}"),
            "  a b".to_owned(),
            "- Remove".to_owned(),
            format!("  {}", word(79)),
        ]
    );
}

/// "Where there's nothing to say but the first line again, there's none" (`docs/errors.md`), and no empty line either.
#[test]
fn an_error_without_help_has_no_line_for_it() {
    assert_eq!(
        render_terminal(&[placed(""), placed("Write `else if`."), placed("")]),
        concat!(
            "error[S159]: Laros has no `elif` (lib/a.lr).\n",
            "error[S159]: Laros has no `elif` (lib/a.lr).\n",
            "             Write `else if`.\n",
            "error[S159]: Laros has no `elif` (lib/a.lr).\n",
            "3 errors\n",
            "Read more: laros explain S159\n",
        )
    );
}

/// `warning[H002]: ` is two columns wider than an error's.
#[test]
fn the_help_of_a_warning_has_100_columns_too() {
    let whole = format!("Remove {}", word(78));
    let warning = |fix: &str| PlacedDiagnostic {
        severity: SettledSeverity::Warning,
        ..placed(fix)
    };
    assert_eq!(
        render_terminal(&[warning(&whole), warning(&format!("{whole}x"))]),
        format!(
            concat!(
                "warning[S159]: Laros has no `elif` (lib/a.lr).\n",
                "               {}\n",
                "warning[S159]: Laros has no `elif` (lib/a.lr).\n",
                "               Remove\n",
                "               {}\n",
                "2 warnings\n",
                "Read more: laros explain S159\n",
            ),
            whole,
            word(79)
        )
    );
}

/// People copy the code, so it isn't broken, and what touches it stays with it.
#[test]
fn code_that_reaches_over_the_end_goes_below_whole() {
    for code in [
        "`else if (a)`",
        "`else if (a)`.",
        "(`else if (a)`),",
        "`a b`/`c d`",
        "`if (a) { b } else { c }`;",
    ] {
        let before = word(ROOM - 1 - code.len());
        let fits = format!("{before} {code}");
        assert_eq!(printed(&fits), [fits.as_str()]);
        assert_eq!(
            printed(&format!("{before}x {code} or remove it.")),
            [format!("{before}x"), format!("{code} or remove it.")]
        );
    }
}

#[test]
fn what_is_longer_than_a_line_has_one_of_its_own() {
    let code = format!("`function void f(number a) {{ {} }}`", word(ROOM));
    let address = format!("https://laros.example/{}", word(ROOM));
    for long in [code, address] {
        assert_eq!(
            printed(&format!("Write {long} instead of it.")),
            ["Write", long.as_str(), "instead of it."]
        );
        // Nothing stands before it, so no line is left empty.
        assert_eq!(
            printed(&format!("{long}, or remove it.")),
            [format!("{long},"), "or remove it.".to_owned()]
        );
        assert_eq!(
            printed(&format!("{long}\nOr write {long}")),
            [
                format!("- {long}"),
                "- Or write".to_owned(),
                format!("  {long}"),
            ]
        );
    }
}

#[test]
fn a_wide_character_takes_two_columns_and_an_accent_of_its_own_takes_none() {
    // 41 of them take 82 of the 87 columns, and a word of four letters and a space the others.
    for wide in ["字", "가", "あ", "👋"] {
        let wide = wide.repeat(41);
        for fits in [format!("abcd {wide}"), format!("{wide} abcd")] {
            assert_eq!(printed(&fits), [fits.as_str()]);
        }
        assert_eq!(
            printed(&format!("abcde {wide}")),
            ["abcde".to_owned(), wide.clone()]
        );
        assert_eq!(
            printed(&format!("Write `{wide} b`")),
            ["Write".to_owned(), format!("`{wide} b`")]
        );
    }
    let accented = "e\u{301}".repeat(80);
    let fits = format!("Remove {accented}");
    assert_eq!(printed(&fits), [fits.as_str()]);
    assert_eq!(
        printed(&format!("Remove {accented}x")),
        ["Remove".to_owned(), format!("{accented}x")]
    );
}

/// A space more, as between two arms on one line, is part of the text. At a break none is left over.
#[test]
fn spaces_in_a_row_stay_within_a_line_and_none_starts_one() {
    let arms = "like null => 0  _ => 1";
    assert_eq!(printed(arms), [arms]);
    let whole = word(ROOM);
    assert_eq!(printed(&format!("{whole}  b  c")), [&whole, "b  c"]);
}

/// Such a backtick opens no code, so the words behind it are words like others.
#[test]
fn behind_a_backtick_with_no_other_the_line_breaks_between_words() {
    let before = format!("End it with a ` at the {}", word(ROOM - 27));
    assert_eq!(
        printed(&format!("{before} end of the line.")),
        [format!("{before} end"), "of the line.".to_owned()]
    );
}

/// An error's other lines are as they were: the source line, the chain, and what comes after the help.
#[test]
fn help_of_several_lines_stands_where_that_of_one_line_does() {
    let text = "mail(o.email)\n";
    let map = LineMap::new(text);
    let range = laros_base::TextRange::new(5.into(), 12.into());
    let link = |text: &str, note: &str, line| PlacedLink {
        text: text.to_owned(),
        note: note.to_owned(),
        file: FilePath::new("lib/b.lr").expect("a valid path"),
        line,
        column: 1,
    };
    let with_everything = PlacedDiagnostic {
        range: Some(map.to_json_range(range)),
        source_line: Some(map.source_line(range)),
        chain: vec![
            link("o.email", "Pii<string>", 3),
            link("mail()", "sends it", 7),
        ],
        more: 2,
        ..placed(concat!(
            "To send it on purpose, say why with a reason that whoever reads the code later can follow, like `reveal(o.email, \"the receipt\")`.\n",
            "To keep it here, remove it.",
        ))
    };
    assert_eq!(
        render_terminal(&[with_everything, placed("Write `else if`.")]),
        concat!(
            "error[S159]: Laros has no `elif` (lib/a.lr:1).\n",
            "           1 | mail(o.email)\n",
            "             |      ^^^^^^^\n",
            "               o.email      Pii<string> (lib/b.lr:3)\n",
            "                 → mail()   sends it (lib/b.lr:7)\n",
            "               and 2 more\n",
            "             - To send it on purpose, say why with a reason that whoever reads the code later can\n",
            "               follow, like `reveal(o.email, \"the receipt\")`.\n",
            "             - To keep it here, remove it.\n",
            "error[S159]: Laros has no `elif` (lib/a.lr).\n",
            "             Write `else if`.\n",
            "2 errors\n",
            "Read more: laros explain S159\n",
        )
    );
}

/// "`fix` holds each of its lines whole, with a line break between two."
#[test]
fn json_has_the_help_whole_without_dashes() {
    let help = format!("Write {} b `c d`.\nOr remove it.", word(200));
    let json: serde_json::Value =
        serde_json::from_str(&render_json(&[placed(&help)])).expect("valid JSON");
    assert_eq!(json["diagnostics"][0]["fix"], help);
}

/// A source where every anchor quotes `code` and names `place`.
struct Reads<'a> {
    code: &'a str,
    place: &'a str,
}

impl Source for Reads<'_> {
    fn quote(&self, _: &Anchor, line: MessageLine) -> Option<ShownCode> {
        Some(ShownCode::of(self.code, line))
    }

    fn place(&self, _: &Anchor) -> Option<String> {
        Some(self.place.to_owned())
    }
}

fn anchor() -> Anchor {
    Anchor::File(FilePath::new("lib/a.lr").expect("a valid path"))
}

/// Asserts that `code` shows as `shown` in the help, whichever argument holds it, and that nothing behind
/// it starts a line of the help.
#[track_caller]
fn assert_shown_in_the_help(code: &str, shown: &str) {
    let source = Reads {
        code,
        place: "lib/a.lr:1",
    };
    for arg in [
        Arg::Name(Name::new(code)),
        Arg::Ty(code.into()),
        Arg::Text(code.into()),
        Arg::Quote(anchor()),
    ] {
        assert_eq!(arg.print(&source, MessageLine::Fix), shown, "{arg:?}");
        // The same in the sentence of a help.
        let help = Message::from(S020::Instead {
            right: arg.clone(),
            wrong: "",
        })
        .help(&source);
        assert_eq!(help, format!("Write `{shown}` instead."), "{arg:?}");
        if help.len() < ROOM {
            assert_eq!(printed(&help), [help.as_str()], "{arg:?}");
        }
    }
}

/// Else a string over two lines could tell the reader what to do. What stands between two breaks is left
/// out with them, since the reader sees their own lines above.
#[test]
fn code_over_several_lines_shows_its_first_and_last_one_in_the_help() {
    for (code, shown) in [
        ("a\n- b", "a…- b"),
        ("a\nb\nc", "a…c"),
        ("a\n\n\nb", "a…b"),
        ("a\nb\nc\nd", "a…d"),
        ("a == \"\"\"\n{b}\n\"\"\"", "a == \"\"\"…\"\"\""),
        ("a == \"\"\"\n    {b}\n    \"\"\"", "a == \"\"\"…\"\"\""),
        // On Windows, a line ends with two characters.
        ("a\r\nb", "a…b"),
        ("a\r\nb\r\nc", "a…c"),
        ("a\nb\r\nc", "a…c"),
        ("a\r\nb\nc", "a…c"),
        // At the very start, at the very end, and nothing else.
        ("\na", "…a"),
        ("a\n", "a…"),
        ("\r\na\r\n", "…"),
        ("\na\nb", "…b"),
        ("a\nb\n", "a…"),
        ("\n", "…"),
        ("\r\n", "…"),
        // No indent is left over, nor another blank beside a break. Any other is part of the code.
        ("a \n  b", "a…b"),
        ("a\t\r\n\t\tb", "a…b"),
        ("open && (\n      <p>", "open && (…<p>"),
        ("  \n  ", "…"),
        ("a  b\n  c  d", "a  b…c  d"),
        (" a b ", " a b "),
    ] {
        assert_shown_in_the_help(code, shown);
    }
}

#[test]
fn a_line_break_beside_dots_that_are_there_already_adds_no_others() {
    for (code, shown) in [
        ("a…\nb", "a…b"),
        ("a\n…b", "a…b"),
        ("a…\n…b", "a…b"),
        ("a…\r\nb", "a…b"),
        ("a…\nb\n…c", "a…c"),
        ("…\n", "…"),
        ("\n…", "…"),
        // One that doesn't touch the break is another one.
        ("a … b\nc", "a … b…c"),
        ("a\nb … c", "a…b … c"),
        ("{ … }\n{ … }", "{ … }…{ … }"),
        ("a … \n b", "a …b"),
        ("a …  \n  … b", "a … b"),
    ] {
        assert_shown_in_the_help(code, shown);
    }
}

/// The help shows 300 characters of a piece of code. Which line is the last one isn't known then, so the
/// dots end it, and no piece from its middle looks like its end.
#[test]
fn long_code_with_a_line_break_ends_at_the_break() {
    let most = MessageLine::Fix.most_chars();
    // The longest line before each break that's still shown. Of a `\r\n`, half of it is enough.
    for (line_break, longest) in [("\n", most - 1), ("\r\n", most - 1), ("  \n  ", most - 3)] {
        for before in [1, 100, longest] {
            let before = word(before);
            for below in [word(most + 1), format!("b\n{}", word(most + 1))] {
                let code = format!("{before}{line_break}{below}");
                assert_shown_in_the_help(&code, &format!("{before}…"));
            }
        }
        // As long as it may be, it's whole.
        let below = word(most - 1 - line_break.len());
        let code = format!("a{line_break}{below}");
        assert_shown_in_the_help(&code, &format!("a…{below}"));
    }
    // The break is behind what's shown.
    let before = word(most + 1);
    assert_shown_in_the_help(&format!("{before}\nb"), &format!("{}…", word(most)));
}

/// What stands between them is the message's own.
#[test]
fn each_piece_of_code_in_the_help_is_shortened_by_itself() {
    let two = S051 {
        found: "a\nb",
        right: "c\n\nd",
    };
    assert_eq!(
        printed(&Message::from(two).help(&NoSource))[..2],
        [
            "- To write a number, leave the `0` out: `c…d`.",
            "- To write a phone number, a postcode or an id, put it in quotes: `\"a…b\"`. A number",
        ]
    );
    let near = F007::Near {
        name: Name::new("x"),
        near: Name::new("a\nb\n- c"),
    };
    assert_eq!(
        printed(&Message::from(near).help(&NoSource)),
        ["Did you mean `a…- c`?"]
    );
}

/// With a part of it left out, it would be the path of another file.
#[test]
fn a_line_break_in_a_files_name_is_named_in_the_help_too() {
    let source = Reads {
        code: "",
        place: "lib/a\n- b.lr:1",
    };
    let help = Message::from(S020::Instead {
        right: Arg::At(anchor()),
        wrong: "",
    })
    .help(&source);
    assert_eq!(printed(&help), ["Write `lib/aU+000A- b.lr:1` instead."]);
}

/// Nothing of the reader's code may look like a line of the message, in its first line either.
#[test]
fn code_over_several_lines_is_on_one_in_the_first_line_of_a_message_too() {
    for (name, on_one_line) in [("a\nb\n- c", "a…- c"), ("a\rb", "a…b")] {
        let message = F007::Unknown {
            name: Name::new(name),
        };
        let message = Message::from(message).text(&NoSource);
        let shown = render_terminal(&[PlacedDiagnostic {
            message,
            ..placed("Remove it.")
        }]);
        let first = format!("error[S159]: There's nothing called `{on_one_line}` here (lib/a.lr).");
        assert_eq!(shown.lines().next(), Some(&*first), "{name:?}");
    }
}

/// `code` as a message shows it, by the rule itself: all from the first break to the last is one `…`, and
/// the blanks beside it go too.
fn first_and_last_line(code: &str) -> String {
    let code = code.replace("\r\n", "\n");
    let Some((first, below)) = code.split_once('\n') else {
        return code;
    };
    let last = below.rsplit_once('\n').map_or(below, |(_, last)| last);
    let (first, last) = (first.trim_end(), last.trim_start());
    let first = first.strip_suffix('…').unwrap_or(first);
    let last = last.strip_prefix('…').unwrap_or(last);
    format!("{first}…{last}")
}

/// Every text of up to five of these pieces. None of them starts a line of the message, and no part of a
/// break is left.
#[test]
fn every_mixture_of_code_and_line_breaks_is_on_one_line_of_the_message() {
    let pieces = ["a", "- b", " ", "…", "\n", "\r\n"];
    let mut texts = vec![String::new()];
    let mut with_a_break = 0;
    for _ in 0..5 {
        texts = texts
            .iter()
            .flat_map(|text| pieces.map(|piece| format!("{text}{piece}")))
            .collect();
        for text in texts.iter().filter(|text| !text.contains("……")) {
            let shown = first_and_last_line(text);
            assert!(!shown.contains(['\n', '\r']), "{text:?}: {shown:?}");
            with_a_break += u32::from(text.contains('\n'));
            for arg in [Arg::Text(text.as_str().into()), Arg::Quote(anchor())] {
                let source = Reads {
                    code: text,
                    place: "",
                };
                for line in [MessageLine::First, MessageLine::Fix] {
                    let printed = arg.print(&source, line);
                    assert_eq!(printed, shown, "{text:?} as {arg:?} in {line:?}");
                }
            }
        }
    }
    assert!(with_a_break > 5_000, "{with_a_break}");
}

/// How many columns `text` takes, which holds only what the test below puts together.
fn columns(text: &str) -> usize {
    text.chars()
        .map(|ch| match ch {
            '字' | '👋' => 2,
            '\u{301}' => 0,
            _ => 1,
        })
        .sum()
}

/// Asserts that `rows` are `pieces` with a space between two, and that each row holds as many as fit in
/// `room` columns: always one, and no other that would reach beyond.
#[track_caller]
fn assert_filled(rows: &[String], pieces: &[&str], room: usize) {
    let mut left = pieces;
    for row in rows {
        let whole = (1..=left.len()).find(|&n| left[..n].join(" ") == *row);
        let n = whole.unwrap_or_else(|| panic!("whole pieces in {row:?} of {rows:?}"));
        assert!(n == 1 || columns(row) <= room, "{row:?} in {room} columns");
        if let Some(next) = left.get(n) {
            assert!(
                columns(row) + 1 + columns(next) > room,
                "{next:?} fits behind {row:?}"
            );
        }
        left = &left[n..];
    }
    assert_eq!(left, [""; 0], "all of {pieces:?} in {rows:?}");
}

/// Words, code and wide characters behind a first word of every length that brings the end of the line
/// near: nothing is lost, broken or put below without need.
#[test]
fn every_mixture_of_words_and_code_fills_its_lines() {
    let long = format!("`{}`", "a b ".repeat(30));
    let pieces = [
        "a",
        "remove",
        "`x = y + 1`.",
        "(`a b`/`c d`)",
        "字字字",
        "`\"👋 👋\"`",
        "cafe\u{301}",
        long.as_str(),
    ];
    let mut broken = 0_u32;
    for len in 55..=ROOM + 1 {
        let first = word(len);
        for one in pieces {
            for two in pieces {
                for three in pieces {
                    let all = [first.as_str(), one, two, three];
                    let text = all.join(" ");
                    let rows = printed(&text);
                    assert_filled(&rows, &all, ROOM);
                    broken += u32::from(rows.len() > 1);

                    let rows = printed(&format!("Remove it.\n{text}"));
                    assert_eq!(rows[0], "- Remove it.");
                    let under_the_dash: Vec<String> = rows[1..]
                        .iter()
                        .enumerate()
                        .map(|(n, row)| {
                            let mark = if n == 0 { "- " } else { "  " };
                            row.strip_prefix(mark).expect("its mark").to_owned()
                        })
                        .collect();
                    assert_filled(&under_the_dash, &all, ROOM - 2);
                }
            }
        }
    }
    assert!(broken > 10_000, "{broken}");
}
