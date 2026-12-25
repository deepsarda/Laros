//! "The more precise row wins" (`docs/errors.md`, What a row holds): of `JSON.stringify` and `JSON`, the
//! longer name says more, so it's asked for first. The error is over as much as it's about.

use laros_diagnostics::words::{Place, row};

use super::{File, Fixed, assert_all, error_of_row, errors_of, undeclared, unmarked, words_at};

const LR: &str = "lib/a.lr";

/// Each word is the one whose row the error has, over just the text between the marks.
#[test]
fn a_member_with_a_row_of_its_own_says_what_to_write_for_it() {
    assert_all(|wrong| {
        for (code, word) in [
            ("«JSON.parse»(x)", "JSON.parse"),
            ("«JSON».other(x)", "JSON"),
            ("«process.env».PORT", "process.env"),
            ("«Math.round»(x)", "Math.round"),
            ("«Math».floor(x)", "Math"),
            ("«Date.now»()", "Date.now"),
            ("«Date».parse(\"a\")", "Date"),
            ("«Promise.all»([x, x])", "Promise.all"),
        ] {
            let (text, mark) = in_a_function(code);
            let id = row(word, Place::Name).unwrap_or_else(|| panic!("`{word}` has no row"));
            wrong.check(&[(LR, &text)], &[error_of_row(id, word, &text, mark)]);
        }
    });
}

/// `React.useState` has the row of `useState`, and its error shows the name as it's written.
#[test]
fn a_name_behind_react_has_the_row_of_the_name_alone() {
    let (text, mark) = in_a_function("«React.useState»(0)");
    let id = row("useState", Place::Name).expect("a row");
    let expected = error_of_row(id, "React.useState", &text, mark);
    assert!(expected.said[0].contains("`React.useState`"), "{expected}");
    assert_eq!(errors_of(&[(LR, &text)]), [expected]);
}

/// By itself, `process` may well be a function of the program's own that an import is missing for.
#[test]
fn the_first_part_alone_has_no_error_of_the_longer_name() {
    assert_all(|wrong| {
        for (code, name) in [
            ("«process»", "process"),
            ("«process».other", "process"),
            ("«process»(x)", "process"),
            ("«module».other", "module"),
        ] {
            let (text, mark) = in_a_function(code);
            wrong.check(&[(LR, &text)], &[undeclared(name, mark)]);
        }
    });
}

/// Each word with a dot in it, in every way its value is used: the error is its own row's, over the whole
/// name and no more. With any other member the first part's row is asked, where there's one.
#[test]
fn a_dotted_word_has_its_own_row_and_another_member_the_first_parts() {
    assert_all(|wrong| {
        for (id, _, word) in words_at(Place::Name).filter(|(.., word)| word.contains('.')) {
            if id.row().quick_fix == laros_diagnostics::words::QuickFix::Own {
                continue;
            }
            for code in [
                "«§»",
                "«§»(1)",
                "«§»(1, 2).size",
                "«§».size.width",
                "[«§»]",
                "«§» + 1",
            ] {
                let (text, marks) = in_a_function(&code.replace('§', word));
                let expected = error_of_row(id, word, &text, marks);
                wrong.check(&[(LR, &text)], &[expected]);
            }
            let (first, _) = word.split_once('.').expect("a dot");
            let Some(first_row) = row(first, Place::Name) else {
                continue;
            };
            for member in ["otherwise", "otherwise(1)", "Otherwise.size"] {
                let (text, mark) = in_a_function(&format!("«{first}».{member}"));
                let expected = error_of_row(first_row, first, &text, mark);
                wrong.check(&[(LR, &text)], &[expected]);
            }
        }
    });
}

fn in_a_function(code: &str) -> (String, std::ops::Range<usize>) {
    let (text, marks) = unmarked(&format!(
        "function void go(number x) {{ log.info({code}) }}\n"
    ));
    (text, marks[0].clone())
}

/// A path over two lines, and one with spaces, is the same path, and its quick fix takes all of it.
#[test]
fn a_dotted_word_may_go_over_two_lines() {
    let files: [File<'_>; 2] = [
        (
            LR,
            "function void go(number x) {\n  log.info(«JSON\n    .stringify»(x))\n}\n",
        ),
        (
            LR,
            "function void go(number x) { log.info(«JSON . stringify»(x)) }\n",
        ),
    ];
    assert_all(|wrong| {
        for (path, marked) in files {
            let (text, marks) = unmarked(marked);
            let id = row("JSON.stringify", Place::Name).expect("a row");
            let mut expected = error_of_row(id, "JSON.stringify", &text, marks[0].clone());
            let mut fixed = text.clone();
            fixed.replace_range(marks[0].clone(), "json.stringify");
            expected.fixed = Some(Fixed {
                text: fixed,
                safe: true,
            });
            wrong.check(&[(path, &text)], &[expected]);
        }
    });
}
