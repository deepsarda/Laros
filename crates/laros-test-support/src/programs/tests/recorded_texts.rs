//! Reading the recorded texts, and comparing them with the errors they have.

use std::collections::BTreeMap;
use std::fs;

use super::super::folder;
use super::super::recorded::{Compared, Recorded, compare, recorded_in, with_lines};
use super::{assert_fails, at, blocks};

const TEXT: &str = "\
Texts.

=== One
--- body
1 | a\\nb
- | c | d
--- file
12 | e

=== Two
--- body
2 | f(§)\\n
--- for each §
x
y \\\\
";

fn line(line: usize, entry: &str, texts: &[&str], first_error: Option<usize>) -> Recorded {
    Recorded {
        at: at(line),
        entry: entry.to_owned(),
        texts: texts.iter().map(|&text| text.to_owned()).collect(),
        first_error,
    }
}

#[test]
fn each_line_is_a_text_or_one_for_each_part_that_fills_it() {
    let expected = [
        line(5, "body", &["a\nb"], Some(1)),
        line(6, "body", &["c | d"], None),
        line(8, "file", &["e"], Some(12)),
        line(12, "body", &["f(x)\n", "f(y \\)\n"], Some(2)),
    ];
    assert_eq!(recorded_in(&blocks(TEXT)), expected);
}

#[test]
fn a_line_that_cant_be_read_is_found() {
    for (text, message) in [
        (
            "=== One\n--- body\na\n",
            "a.txt:3: a recorded text stands behind its line's number, or a `-`, and a ` | `",
        ),
        (
            "=== One\n--- body\n1 | a\n0 | a\n",
            "a.txt:4: \"0\" is no number of a line",
        ),
        (
            "=== One\n--- body\nx | a\n",
            "a.txt:3: \"x\" is no number of a line",
        ),
        (
            "=== One\n--- body\n1 | §\n",
            "a.txt:3: its block has nothing for the `§`",
        ),
    ] {
        assert_fails(|| recorded_in(&blocks(text)), message);
    }
}

/// How the texts of [`TEXT`] differ from `found`: a text, and the line of its first error.
fn compared(found: &[(&str, Option<usize>)]) -> Compared {
    let found: BTreeMap<&str, Option<usize>> = found.iter().copied().collect();
    compare(&recorded_in(&blocks(TEXT)), |_, text| found[text])
}

#[test]
fn an_error_that_moved_is_no_error_that_is_gone() {
    let as_recorded = [
        ("a\nb", Some(1)),
        ("c | d", None),
        ("e", Some(12)),
        ("f(x)\n", Some(2)),
        ("f(y \\)\n", Some(2)),
    ];
    assert_eq!(compared(&as_recorded), Compared::default());

    let mut moved = as_recorded;
    moved[0].1 = Some(2);
    moved[3].1 = Some(1);
    moved[4].1 = Some(1);
    let lines = vec![(5, 2), (12, 1)];
    let expected = Compared {
        moved: BTreeMap::from([(String::from("a.txt"), lines.clone())]),
        wrong: Vec::new(),
    };
    assert_eq!(compared(&moved), expected);
    let written = TEXT.replace("1 | a", "2 | a").replace("2 | f", "1 | f");
    assert_eq!(with_lines(TEXT, &lines), written);

    let mut wrong = as_recorded;
    wrong[0].1 = None;
    wrong[1].1 = Some(1);
    wrong[4].1 = Some(1);
    let messages = [
        "a.txt:5: the error is gone: \"a\\nb\"",
        "a.txt:6: a correct text has an error: \"c | d\"",
        "a.txt:12: its texts have their first errors on several lines: [1, 2]",
    ];
    let expected = Compared {
        moved: BTreeMap::new(),
        wrong: messages.map(str::to_owned).to_vec(),
    };
    assert_eq!(compared(&wrong), expected);

    // One of the texts that a line stands for is enough.
    wrong = as_recorded;
    wrong[3].1 = None;
    let expected = Compared {
        moved: BTreeMap::new(),
        wrong: vec![String::from("a.txt:12: the error is gone: \"f(x)\\n\"")],
    };
    assert_eq!(compared(&wrong), expected);
}

#[test]
fn writing_the_lines_changes_nothing_else_in_the_files() {
    for file in fs::read_dir(folder().join("recorded")).expect("the recorded texts") {
        let path = file.expect("a file").path();
        let text = fs::read_to_string(&path).expect("its text");
        assert_eq!(with_lines(&text, &[]), text, "{}", path.display());
    }
}
