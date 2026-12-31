//! Reading the blocks of words and of mistakes.

use std::collections::BTreeSet;

use super::super::mistakes::mistakes_of;
use super::super::words::words_of;
use super::super::{
    Message, Mistake, Project, Wanted, WordPrograms, Wrong, mistakes, texts, words,
};
use super::{assert_fails, blocks};

fn project(files: &[(&str, &str)]) -> Project {
    let file = |&(path, text): &(&str, &str)| (path.to_owned(), text.to_owned());
    Project {
        files: files.iter().map(file).collect(),
    }
}

#[test]
fn a_block_has_its_programs_for_each_of_its_words() {
    let text = "\
=== type: int, integer
A note.
--- wrong
«§» a = 1
--- after the quick fix
number a = 1
--- wrong, lib/b.lr
f(«List<§>»)
--- left by the quick fix
f(§)
--- corrected
number b = 1

--- lookalike
number § = 1
";
    let word = |word: &str| WordPrograms {
        place: String::from("type"),
        word: word.to_owned(),
        mistakes: vec![
            Wrong {
                project: project(&[("lib/a.lr", &format!("{word} a = 1\n"))]),
                mark: 0..word.len(),
                fixed: Some(project(&[("lib/a.lr", "number a = 1\n")])),
            },
            Wrong {
                project: project(&[("lib/b.lr", &format!("f(List<{word}>)\n"))]),
                mark: 2..8 + word.len(),
                fixed: Some(project(&[("lib/a.lr", &format!("f({word})\n"))])),
            },
        ],
        corrected: ["number a = 1\n", "number b = 1\n"]
            .map(|text| project(&[("lib/a.lr", text)]))
            .into(),
        lookalikes: vec![project(&[("lib/a.lr", &format!("number {word} = 1\n"))])],
    };
    let words = words_of(&blocks(text));
    assert_eq!(words, [word("int"), word("integer")]);
    assert_eq!(words[1].key(), "type: integer");
    assert_eq!(words[1].message().to_string(), "type: integer");
}

#[test]
fn a_program_stands_where_the_first_one_does_unless_it_says_another_place() {
    let text = "\
=== import: from
--- wrong, ui/a.component.lr
«x»
--- with lib/b.lr
b
--- after the quick fix
y
--- corrected
z
--- with lib/c.lr
c
--- with lib/d.lr
d
--- lookalike, lib/e.lr
e
";
    let words = words_of(&blocks(text));
    let [word] = &words[..] else {
        panic!("one word: {words:?}");
    };
    let own = ("ui/a.component.lr", "y\n");
    let fixed = project(&[own, ("lib/b.lr", "b\n")]);
    assert_eq!(word.mistakes[0].fixed.as_ref(), Some(&fixed));
    let own = ("ui/a.component.lr", "z\n");
    let corrected = project(&[own, ("lib/c.lr", "c\n"), ("lib/d.lr", "d\n")]);
    assert_eq!(word.corrected, [fixed, corrected]);
    assert_eq!(word.lookalikes, [project(&[("lib/e.lr", "e\n")])]);
}

#[test]
fn a_frame_stands_around_a_program_and_indents_it() {
    let text = "\
=== name: x
--- wrong, in a component
<p>
  «x»

</p>
--- lookalike
<p></p>
";
    let words = words_of(&blocks(text));
    let Wrong { project, mark, .. } = &words[0].mistakes[0];
    let (before, after) = project
        .text()
        .split_once("  <p>\n    x\n\n  </p>\n")
        .expect("its lines");
    assert_eq!(project.path(), "ui/a.component.lr");
    assert!(before.ends_with(") {\n"), "{before:?}");
    assert_eq!(after, "}\n");
    assert_eq!(&project.text()[mark.clone()], "x");
    assert_eq!(mark.start, before.len() + "  <p>\n    ".len());
    let lookalike = project.with_text(format!("{before}  <p></p>\n{after}"));
    assert_eq!(words[0].lookalikes, [lookalike]);
}

#[test]
fn a_mistake_in_a_word_s_block_is_found_with_its_line() {
    for (text, message) in [
        (
            "=== int\n",
            "a.txt:1: a block starts with a place and its words: `=== statement: elif`",
        ),
        (
            "=== type: int\n--- wrong\n«x»\n",
            "a.txt:1: a word has a wrong program and a lookalike at least",
        ),
        (
            "=== type: int\n--- wrong\nx\n",
            "a.txt:2: a wrong program has one `«…»`",
        ),
        (
            "=== type: int\n--- wrong\n«x» «y»\n",
            "a.txt:2: a wrong program has one `«…»`",
        ),
        (
            "=== type: int\n--- worng\n«x»\n",
            "a.txt:2: a word has no program \"worng\"",
        ),
        (
            "=== type: int\n--- wrong, in a fnction\n«x»\n",
            "a.txt:2: \"in a fnction\" is no file and no frame",
        ),
        (
            "=== type: int\n--- after the quick fix\nx\n",
            "a.txt:2: this stands below no wrong program",
        ),
        (
            "=== type: int\n--- with lib/b.lr\nx\n",
            "a.txt:2: this file stands with no program",
        ),
        (
            "=== type: int, int\n--- wrong\n«x»\n--- lookalike\ny\n",
            "a.txt:1: `type: int` has a block already",
        ),
    ] {
        assert_fails(|| words_of(&blocks(text)), message);
    }
}

#[test]
fn a_mistake_has_each_error_below_its_line() {
    let text = "\
=== Two slips
From: all.
Row: E1.
Row: E13.
--- wrong, routes/page.lr
!! F014  file: page.lr, kind: page
a
!! statement: do … while
b

c
!! S024
!! G002.one-home  name: a, home: b
!!   example: b { a: 1, c: [2, 3] }
!!   more: d, e
--- with lib/b.lr
b
--- corrected
d
";
    let wanted = |line, name: &str, filled: &[(&str, &str)]| {
        let filled = filled
            .iter()
            .map(|&(gap, value)| (gap.to_owned(), value.to_owned()));
        let message = Message {
            name: name.to_owned(),
            filled: filled.collect(),
        };
        Wanted {
            line,
            mark: None,
            message,
        }
    };
    let expected = Mistake {
        title: String::from("Two slips"),
        rows: vec![String::from("E1"), String::from("E13")],
        project: project(&[("routes/page.lr", "a\nb\n\nc\n"), ("lib/b.lr", "b\n")]),
        wanted: vec![
            wanted(None, "F014", &[("file", "page.lr"), ("kind", "page")]),
            wanted(Some(1), "statement: do … while", &[]),
            wanted(Some(4), "S024", &[]),
            wanted(
                Some(4),
                "G002.one-home",
                &[
                    ("name", "a"),
                    ("home", "b"),
                    ("example", "b { a: 1, c: [2, 3] }"),
                    ("more", "d, e"),
                ],
            ),
        ],
        fixed: None,
        corrected: vec![project(&[("routes/page.lr", "d\n"), ("lib/b.lr", "b\n")])],
        lookalikes: Vec::new(),
    };
    let found = mistakes_of(&blocks(text));
    assert_eq!(found, [expected]);
    let shown: Vec<String> = found[0]
        .wanted
        .iter()
        .map(|wanted| wanted.message.to_string())
        .collect();
    assert_eq!(
        shown,
        [
            "F014  file: page.lr, kind: page",
            "statement: do … while",
            "S024",
            "G002.one-home  example: b { a: 1, c: [2, 3] }, home: b, more: d, e, name: a",
        ]
    );
}

#[test]
fn a_character_that_nobody_can_see_is_written_with_its_number() {
    let text = "\
=== A slip
--- wrong
a«‹U+A0›»b‹U+000D›c
!! S024
--- corrected
a b
--- lookalike
‹U+FEFF›a
";
    let found = mistakes_of(&blocks(text));
    let [mistake] = &found[..] else {
        panic!("one mistake: {found:?}");
    };
    assert_eq!(mistake.project.text(), "a\u{A0}b\rc\n");
    assert_eq!(mistake.wanted[0].mark, Some(1..3));
    assert_eq!(mistake.lookalikes[0].text(), "\u{FEFF}a\n");
    let unknown = text.replace("U+A0", "U+D800");
    assert_fails(
        || mistakes_of(&blocks(&unknown)),
        "a `‹U+…›` names no character: \"a«‹U+D800›»b‹U+000D›c\"",
    );
}

#[test]
fn a_mistake_has_the_marks_of_its_errors_and_its_lookalikes() {
    let text = "\
=== Two slips
--- wrong, in a function
!! F014
«a»
!! S024

if (b«» {
!! S019
}
--- corrected
c
--- lookalike
d
--- lookalike, lib/e.lr
e
";
    let found = mistakes_of(&blocks(text));
    let [mistake] = &found[..] else {
        panic!("one mistake: {found:?}");
    };
    let whole = mistake.project.text();
    let (before, after) = whole
        .split_once("  a\n\n  if (b {\n  }\n")
        .expect("its lines");
    let line = before.lines().count() + 1;
    let a = before.len() + "  ".len();
    let b = before.len() + "  a\n\n  if (b".len();
    let places: Vec<_> = mistake
        .wanted
        .iter()
        .map(|wanted| (wanted.line, wanted.mark.clone()))
        .collect();
    assert_eq!(
        places,
        [
            (None, None),
            (Some(line), Some(a..a + 1)),
            (Some(line + 2), Some(b..b)),
        ]
    );
    let in_frame = |code: &str| mistake.project.with_text(format!("{before}{code}{after}"));
    assert_eq!(mistake.corrected, [in_frame("  c\n")]);
    let of_its_own = project(&[("lib/e.lr", "e\n")]);
    assert_eq!(mistake.lookalikes, [in_frame("  d\n"), of_its_own]);
}

#[test]
fn a_mark_that_belongs_to_no_error_is_found() {
    let own_line = "a.txt:2: a mistake has no `«…»`, or one for each error, on its line";
    let pairs = "a.txt:2: each `«` has its `»`";
    for (code, message) in [
        ("«a»\nb\n!! S024\n", own_line),
        ("«a» «b»\n!! S024\n", own_line),
        ("«a»\n!! S024\nb\n!! S024\n", own_line),
        ("!! F014\n«a»\n", own_line),
        ("«a\n!! S024\n", pairs),
        ("a»\n!! S024\n", pairs),
        ("«a «b»\n!! S024\n", pairs),
    ] {
        let text = format!("=== A slip\n--- wrong\n{code}--- corrected\nc\n");
        assert_fails(|| mistakes_of(&blocks(&text)), message);
    }
}

#[test]
fn what_a_quick_fix_leaves_is_a_corrected_program_unless_errors_are_left() {
    let code = |code: &str| project(&[("lib/a.lr", code)]);
    for (section, corrected) in [
        ("after the quick fix", vec![code("b\n"), code("c\n")]),
        ("left by the quick fix", vec![code("c\n")]),
    ] {
        let text =
            format!("=== A slip\n--- wrong\na\n!! S024\n--- {section}\nb\n--- corrected\nc\n");
        let found = mistakes_of(&blocks(&text));
        assert_eq!(found[0].fixed, Some(code("b\n")), "{section}");
        assert_eq!(found[0].corrected, corrected, "{section}");
    }
}

#[test]
fn a_mistake_in_a_mistake_s_block_is_found_with_its_line() {
    let both = "a.txt:1: a mistake has a program that's wrong, and the same one corrected";
    for (text, message) in [
        ("=== A slip\n", "a.txt:1: a mistake has a program"),
        (
            "=== A slip\n--- wrong\na\n",
            "a.txt:2: a mistake has an error at least",
        ),
        ("=== A slip\n--- wrong\na\n!! S024\n", both),
        (
            "=== A slip\n--- wrong\na\n!! S024\n--- worng\nd\n",
            "a.txt:5: a mistake has no program \"worng\"",
        ),
        (
            "=== A slip\n--- wrong\na\n!! S024\n--- lookalike\nd\n",
            both,
        ),
        (
            "=== A slip\n--- wrong\na\n!! S024\n--- corrected\nd\n=== A slip\n",
            "a.txt:7: another mistake has this title already",
        ),
        (
            "=== A slip\n--- wrong\na\n!! S024\n--- left by the quick fix\nd\n",
            both,
        ),
        (
            "=== A slip\n--- wrong\na\n!! S024\n--- after the quick fix\nd\n\
             --- left by the quick fix\ne\n",
            "a.txt:7: a mistake has no program \"left by the quick fix\"",
        ),
        (
            "=== A slip\nRow: E1, E2.\n--- wrong\na\n!! S024\n--- corrected\nd\n",
            "a.txt:1: a row stands on a line of its own, like `Row: E1.`",
        ),
        // The name of a filled-in word stands below an error of the same line.
        (
            "=== A slip\n--- wrong\na\n!!   name: b\n",
            "a.txt:2: \"  name: b\" stands below no error of its line",
        ),
        (
            "=== A slip\n--- wrong\na\n!! S024\nb\n!!   name: b\n",
            "a.txt:2: \"  name: b\" stands below no error of its line",
        ),
    ] {
        assert_fails(|| mistakes_of(&blocks(text)), message);
    }
}

#[test]
fn an_error_that_names_no_message_is_found() {
    let no_word = "is no filled-in word, like `name: elif`. A value with a `, ` stands on a line of \
                   its own";
    for (error, problem) in [
        // A sentence, as they once stood here, and names that no message can have.
        (
            "Write `else if`.",
            String::from("\"Write `else if`.\" is no message and no row"),
        ),
        ("S24", String::from("\"S24\" is no message and no row")),
        ("s024", String::from("\"s024\" is no message and no row")),
        ("S0245", String::from("\"S0245\" is no message and no row")),
        ("S024.", String::from("\"S024.\" is no message and no row")),
        (
            "S024.Near",
            String::from("\"S024.Near\" is no message and no row"),
        ),
        (
            "S024 name: a",
            String::from("\"S024 name: a\" is no message and no row"),
        ),
        ("S024  name", format!("\"name\" {no_word}")),
        ("S024  name: a, b", format!("\"b\" {no_word}")),
        (
            "S024  name: a, name: b",
            String::from("`name` is filled in twice"),
        ),
        (
            "S024  name: a\n!!   name: b",
            String::from("`name` is filled in twice"),
        ),
    ] {
        let text = format!("=== A slip\n--- wrong\na\n!! {error}\n--- corrected\nb\n");
        assert_fails(
            || mistakes_of(&blocks(&text)),
            &format!("a.txt:2: {problem}"),
        );
    }
}

#[test]
fn each_row_that_a_mistake_names_has_a_block_of_its_own() {
    let rows: BTreeSet<String> = words().iter().map(WordPrograms::key).collect();
    let mut unknown = Vec::new();
    for mistake in mistakes() {
        for wanted in mistake.wanted {
            let message = wanted.message;
            if message.is_row() && !(message.filled.is_empty() && rows.contains(&message.name)) {
                unknown.push(format!("{}: {message}", mistake.title));
            }
        }
    }
    assert_eq!(unknown, Vec::<String>::new());
}

#[test]
fn the_random_tests_get_each_program_with_no_marks_and_no_errors() {
    let texts = texts::code_of_programs();
    for code in [
        // A word among several of its block, its quick fix, a mistake, and its other file.
        "function void f(i32 a) { }\n",
        "function void f(number a) { }\n",
        "function number twice(number a) {\n  return a * 2\n}\n}\n",
        "component Panel(string title) {\n  <h2>@{title}</h2>\n}\n",
    ] {
        assert!(texts.iter().any(|text| text.starts_with(code)), "{code:?}");
    }
    let is_plain = |text: &&String| !text.contains(['«', '»', '§']) && !text.contains("!! ");
    let marked: Vec<&String> = texts.iter().filter(|text| !is_plain(text)).collect();
    assert_eq!(marked, Vec::<&String>::new());
}
