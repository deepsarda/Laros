//! Reading the recorded texts, and comparing them with the errors they have.

use super::super::recorded::{Recorded, not_as_recorded, recorded_in};
use super::{assert_fails, at, blocks};

const TEXT: &str = "\
Texts.

=== One
--- body
! | a\\nb
- | c | d
--- file
! | e

=== Two
--- body
! | f(§)\\n
--- for each §
x
y \\\\
";

fn line(line: usize, entry: &str, texts: &[&str], is_correct: bool) -> Recorded {
    Recorded {
        at: at(line),
        entry: entry.to_owned(),
        texts: texts.iter().map(|&text| text.to_owned()).collect(),
        is_correct,
    }
}

#[test]
fn each_line_is_a_text_or_one_for_each_part_that_fills_it() {
    let expected = [
        line(5, "body", &["a\nb"], false),
        line(6, "body", &["c | d"], true),
        line(8, "file", &["e"], false),
        line(12, "body", &["f(x)\n", "f(y \\)\n"], false),
    ];
    assert_eq!(recorded_in(&blocks(TEXT)), expected);
}

#[test]
fn a_line_that_cant_be_read_is_found() {
    let no_mark = "a recorded text stands behind a `- | `, or a `! | ` if it's wrong";
    for (text, message) in [
        ("=== One\n--- body\na\n", format!("a.txt:3: {no_mark}")),
        (
            "=== One\n--- body\n! | a\n1 | a\n",
            format!("a.txt:4: {no_mark}"),
        ),
        (
            "=== One\n--- body\n! | §\n",
            String::from("a.txt:3: its block has nothing for the `§`"),
        ),
    ] {
        assert_fails(|| recorded_in(&blocks(text)), &message);
    }
}

#[test]
fn a_wrong_text_with_no_error_and_a_correct_one_with_an_error_are_found() {
    let others = |with_errors: &[&str]| {
        not_as_recorded(&recorded_in(&blocks(TEXT)), |_, text| {
            with_errors.contains(&text)
        })
    };
    let wrong = ["a\nb", "e", "f(x)\n", "f(y \\)\n"];
    assert_eq!(others(&wrong), [""; 0]);
    // One of the texts that a line stands for is enough.
    assert_eq!(
        others(&["c | d", "e", "f(y \\)\n"]),
        [
            "a.txt:5: a wrong text has no error: \"a\\nb\"",
            "a.txt:6: a correct text has an error: \"c | d\"",
            "a.txt:12: a wrong text has no error: \"f(x)\\n\"",
        ]
    );
}
