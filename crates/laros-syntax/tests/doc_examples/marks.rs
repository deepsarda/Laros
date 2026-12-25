//! Tests of reading an example's marks, and of comparing its syntax errors with them.

use laros_docs::Entry;
use laros_syntax::parse_body_snippet;

use crate::check::{
    ExampleCheck, SyntaxFinding, check_example, compare_with_marks, example_file, syntax_findings,
};
use crate::comment_marks::{Marks, read_marks};
use crate::tests::{clean, example, example_under};

fn on_line(code: &'static str, line: usize) -> SyntaxFinding {
    SyntaxFinding {
        code,
        range: Some((0, 1)),
        line: Some(line),
        message: format!("{code} on line {line}"),
    }
}

#[test]
fn a_finding_on_a_marked_line_is_expected_and_meets_the_mark() {
    let findings = [on_line("S017", 2)];
    assert_eq!(compare_with_marks(&[2], &findings), (vec![], vec![]));
}

#[test]
fn a_finding_off_the_marked_lines_is_unexpected_and_leaves_its_mark_unmet() {
    let findings = [on_line("S017", 3)];
    assert_eq!(
        compare_with_marks(&[2], &findings),
        (vec![on_line("S017", 3)], vec![2])
    );
}

#[test]
fn a_mark_stands_for_one_finding_so_the_others_on_its_line_are_unexpected() {
    let findings = [
        on_line("S001", 1),
        on_line("S017", 2),
        on_line("S077", 2),
        on_line("S021", 4),
    ];
    assert_eq!(
        compare_with_marks(&[2, 4], &findings),
        (vec![on_line("S001", 1), on_line("S077", 2)], vec![])
    );
}

#[test]
fn a_finding_with_no_line_is_never_on_a_marked_one() {
    let unplaced = SyntaxFinding {
        code: "S068",
        range: None,
        line: None,
        message: String::from("no range"),
    };
    assert_eq!(
        compare_with_marks(&[1], std::slice::from_ref(&unplaced)),
        (vec![unplaced], vec![1])
    );
}

#[test]
fn unmet_marks_are_listed_once_each_in_line_order() {
    assert_eq!(compare_with_marks(&[5, 2, 5], &[]), (vec![], vec![2, 5]));
}

#[test]
fn no_marks_and_no_findings_pass() {
    assert_eq!(compare_with_marks(&[], &[]), (vec![], vec![]));
}

#[test]
fn the_specs_marked_minus_line_meets_its_mark() {
    // Language specification -> Lexical structure -> Statements and line breaks: a line that
    // starts with `-` after a complete statement.
    let ex = example(concat!(
        "number change = paid\n",
        "  - discount                   <!-- syntax error: this could subtract, or start a new value -->",
    ));
    assert_eq!(
        check_example(&ex),
        ExampleCheck {
            expected: 1,
            ..clean(Entry::Body)
        }
    );
}

#[test]
fn the_same_line_unmarked_is_an_unexpected_syntax_error_with_its_place_and_message() {
    let ex = example("number change = paid\n  - discount");
    assert_eq!(
        check_example(&ex),
        ExampleCheck {
            unexpected: vec![s017(23, 2)],
            ..clean(Entry::Body)
        }
    );
}

/// `S017`'s message, from the code table.
const S017_MESSAGE: &str =
    "this line starts with `-`, which could subtract from the line above or start a new value";

/// The `S017` that a `-` at `start`, on example line `line`, gives.
fn s017(start: usize, line: usize) -> SyntaxFinding {
    SyntaxFinding {
        code: "S017",
        range: Some((start, start + 1)),
        line: Some(line),
        message: String::from(S017_MESSAGE),
    }
}

#[test]
fn a_line_marked_error_is_valid_syntax_so_a_syntax_error_on_it_is_unexpected() {
    let ex = example("number change = paid\n  - discount <!-- error: not a syntax error -->");
    assert_eq!(
        check_example(&ex),
        ExampleCheck {
            unexpected: vec![s017(23, 2)],
            unchecked_marks: 1,
            ..clean(Entry::Body)
        }
    );
}

#[test]
fn a_mark_is_a_comment_that_starts_with_its_words_whole() {
    let code = "\
string s = \"<!-- error: inside string -->\" <!-- errors are ignored -->
string img = \"...\" <!-- warning_flag -->
number x = <!-- note --> bad <!-- error: real error -->
number y = 1 <!-- error 1: numbered -->
number z = 2 <!--
  <!-- nested -->
  error: inside outer comment body
-->
match (v) { Done => … }";
    let parse = parse_body_snippet(&example_file(), code);
    assert_eq!(syntax_findings(Entry::Body, code), vec![]);
    assert_eq!(
        read_marks(&parse.syntax(), code, &[]),
        Marks {
            syntax_errors: vec![],
            errors: vec![3, 4],
            warnings: vec![],
        }
    );
}

#[test]
fn a_marked_line_that_parses_is_an_unmet_mark() {
    let ex = example("number change = paid <!-- syntax error: but it parses -->\nnumber left = 1");
    assert_eq!(
        check_example(&ex),
        ExampleCheck {
            unmet_marks: vec![1],
            ..clean(Entry::Body)
        }
    );
}

#[test]
fn a_files_placeholders_are_code_left_out_and_its_other_errors_stay() {
    // In a real file each `...` is an error, `S068`; in an example's it stands for code.
    let file = laros_base::FilePath::new("doc_example.lr").expect("valid path");
    let code = "page Invoice(number id) { ... }\nfunction number f() { return … }";
    let raw: Vec<&str> = laros_syntax::parse_file(&file, code)
        .errors()
        .iter()
        .map(|diagnostic| diagnostic.code().as_str())
        .collect();
    assert_eq!(raw, ["S068", "S068"]);
    assert_eq!(syntax_findings(Entry::File, code), vec![]);

    // Here the `-` line after a constant.
    let broken = "function number f() { ... }\nnumber change = paid\n  - discount";
    assert_eq!(
        syntax_findings(Entry::File, broken),
        vec![SyntaxFinding {
            code: "S017",
            range: Some((51, 52)),
            line: Some(3),
            message: String::from(
                "this line starts with `-`, which could subtract from the line above or start a new value"
            ),
        }]
    );
}

#[test]
fn a_fragments_placeholders_are_read_as_placeholders_by_its_entry() {
    assert_eq!(syntax_findings(Entry::Body, "if (x) { ... }\n…"), vec![]);
    assert_eq!(
        syntax_findings(Entry::MatchArms, "Done(v) => ...\n_ => …"),
        vec![]
    );
}

/// A file that writes a `messages` block, which ships later, with `rest` after it.
fn messages_then(rest: &str) -> String {
    format!("messages {{\n  signOut() = \"Sign out\"\n}}\n{rest}")
}

/// The `S035` that `messages`, a file's first word, gives.
fn s035() -> SyntaxFinding {
    SyntaxFinding {
        code: "S035",
        range: Some((0, 8)),
        line: Some(1),
        message: String::from("`messages` ships later, so it isn't available in this version"),
    }
}

#[test]
fn an_example_under_a_later_heading_or_in_a_subsection_of_one_may_say_it_ships_later() {
    for headings in [
        "# Guide\n## Translations *(later)*",
        "# Guide\n#### Translations *(later)*",
        "# Guide *(later)*\n## Translations\n### Files",
    ] {
        assert_eq!(
            check_example(&example_under(headings, &messages_then(""))),
            ExampleCheck {
                later: 1,
                ..clean(Entry::File)
            },
            "{headings}"
        );
    }
}

#[test]
fn an_example_under_no_later_heading_must_not_say_it_ships_later() {
    for headings in ["", "# Fonts *(later)*\n# What comes later"] {
        assert_eq!(
            check_example(&example_under(headings, &messages_then(""))),
            ExampleCheck {
                unexpected: vec![s035()],
                ..clean(Entry::File)
            },
            "{headings}"
        );
    }
}

#[test]
fn an_example_under_a_later_heading_may_give_no_other_syntax_error() {
    let ex = example_under(
        "# Translations *(later)*",
        &messages_then("number change = paid\n  - discount"),
    );
    let at = ex.code.find("- discount").expect("the `-` line");
    assert_eq!(
        check_example(&ex),
        ExampleCheck {
            unexpected: vec![SyntaxFinding {
                code: "S017",
                range: Some((at, at + 1)),
                line: Some(5),
                message: String::from(
                    "this line starts with `-`, which could subtract from the line above or start a new value"
                ),
            }],
            later: 1,
            ..clean(Entry::File)
        }
    );
}

#[test]
fn saying_that_a_feature_ships_later_never_meets_a_syntax_error_mark() {
    let ex = example_under(
        "# Translations *(later)*",
        "messages { <!-- syntax error: a mistake of its own -->\n  signOut() = \"Sign out\"\n}",
    );
    assert_eq!(
        check_example(&ex),
        ExampleCheck {
            unmet_marks: vec![1],
            later: 1,
            ..clean(Entry::File)
        }
    );
}
