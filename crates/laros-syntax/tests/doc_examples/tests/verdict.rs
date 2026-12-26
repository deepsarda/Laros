//! What fails an example, and what a list of them reports. Each way to fail stands alone here, so
//! a verdict that forgets one passes nothing it should refuse.

use laros_docs::{DocLine, Entry};

use crate::check::{ExampleCheck, check_example};
use crate::messages::MessageCheck;
use crate::report::check_all;
use crate::tests::{clean, example_with_messages, extracted, only_example, single_quotes};

/// An example that fails in one way, and what's said of it.
struct Failing {
    /// Its fence, and the fence of messages after it, if any.
    markdown: String,
    check: ExampleCheck,
    /// The report's lines on it when its fence opens at the line given.
    report: fn(usize) -> String,
}

/// One example for each way to fail, right in every other.
fn each_way_to_fail() -> [Failing; 4] {
    let unexpected = "number a = 1\nstring s = 'one'";
    let unmet = "number a = 1\nnumber b = 2 <!-- syntax error: but it parses -->";
    let loose = "@if (saved) {\n  <p>Hi</p>\n}\nnumber a = 1";
    let differs = "string s = 'one' <!-- syntax error: single quotes -->";
    let messages = "error: Text goes in double quotes.";
    [
        Failing {
            markdown: format!("```\n{unexpected}\n```\n"),
            check: ExampleCheck {
                unexpected: vec![single_quotes(unexpected, "'one'")],
                ..clean(Entry::Body)
            },
            report: |line| {
                format!(
                    "{} (body entry, section \"Guide\")\n  \
                     unexpected S006 at {} (example line 2, bytes 24..29): Text goes in double \
                     quotes in Laros, not in single quotes",
                    DocLine(line),
                    DocLine(line + 2)
                )
            },
        },
        Failing {
            markdown: format!("```\n{unmet}\n```\n"),
            check: ExampleCheck {
                unmet_marks: vec![2],
                ..clean(Entry::Body)
            },
            report: |line| {
                format!(
                    "{} (body entry, section \"Guide\")\n  \
                     marked `<!-- syntax error` at {} (example line 2), but no syntax error starts \
                     on it",
                    DocLine(line),
                    DocLine(line + 2)
                )
            },
        },
        Failing {
            markdown: format!("```\n{loose}\n```\n"),
            check: ExampleCheck {
                loose_text: vec![4],
                ..clean(Entry::Content)
            },
            report: |line| {
                format!(
                    "{} (content entry, section \"Guide\")\n  \
                     text beside the markup at {} (example line 4): a fence that starts with an `@` \
                     statement is a tag's content, where code is read as text; put code in a fence \
                     of its own, and text in a tag",
                    DocLine(line),
                    DocLine(line + 4)
                )
            },
        },
        Failing {
            markdown: format!("```\n{differs}\n```\n```\n{messages}\n```\n"),
            check: ExampleCheck {
                messages: MessageCheck::Differ {
                    document: vec![String::from(messages)],
                    compiler: vec![String::from(
                        "error: Text goes in double quotes in Laros, not in single quotes. Write a \
                         `\"` at both ends instead. You can use `@{ }` inside.",
                    )],
                },
                expected: 1,
                ..clean(Entry::Body)
            },
            report: |line| {
                format!(
                    "{} (body entry, section \"Guide\")\n  \
                     the messages after it aren't the compiler's:\n    \
                     the document: error: Text goes in double quotes.\n    \
                     the compiler: error: Text goes in double quotes in Laros, not in single quotes. \
                     Write a `\"` at both ends instead. You can use `@{{ }}` inside.",
                    DocLine(line)
                )
            },
        },
    ]
}

/// The report of a list of `total` examples in which the ones reported by `reports` fail.
fn refused(total: usize, reports: &[String]) -> Result<String, String> {
    Err(format!(
        "{} of {total} Laros examples in docs/design.md don't parse as the document marks them (a \
         line marked `<!-- syntax error` has exactly one syntax error, a line marked `<!-- error` \
         may have one of the validation pass, and no other line has either, but for S035 in a \
         section marked *(later)*):\n\n{}",
        reports.len(),
        reports.join("\n\n")
    ))
}

#[test]
fn each_way_to_fail_fails_an_example_on_its_own() {
    for failing in each_way_to_fail() {
        let check = check_example(&only_example(&failing.markdown));
        assert_eq!(check, failing.check);
        assert!(!check.passed(), "{check:?}");
    }
}

/// The document holds hundreds of examples: the list here is longer, and only its last one fails.
#[test]
fn one_failing_example_at_the_end_of_a_long_list_fails_it() {
    let passing = 1_500;
    // Each passing example takes three lines, after the heading's one.
    let last_line = 1 + 3 * passing + 1;
    for failing in each_way_to_fail() {
        let markdown = format!(
            "# Guide\n{}{}",
            "```\nnumber a = 1\n```\n".repeat(passing),
            failing.markdown
        );
        assert_eq!(
            check_all(&extracted(&markdown)),
            refused(passing + 1, &[(failing.report)(last_line)])
        );
    }
}

#[test]
fn every_failing_example_of_a_list_is_reported_in_the_documents_order() {
    let mut markdown = String::from("# Guide\n");
    let mut reports = Vec::new();
    for failing in each_way_to_fail() {
        reports.push((failing.report)(markdown.lines().count() + 1));
        markdown.push_str(&failing.markdown);
        markdown.push_str("```\nnumber a = 1\n```\n");
    }
    assert_eq!(check_all(&extracted(&markdown)), refused(8, &reports));
}

/// What stands beside the markup of a content fragment is text to the language, so code there
/// would pass whatever it says. Each line it starts on is named, once.
#[test]
fn text_and_code_beside_a_content_fragments_markup_are_refused_by_their_lines() {
    let code = "\
@if (saved) {
  <p>Hi</p>
}

string s = 'one' <b>Hi</b> and
<!-- a comment is none -->
@{count} left";
    let check = check_example(&only_example(&format!("```\n{code}\n```\n")));
    assert_eq!(
        check,
        ExampleCheck {
            loose_text: vec![5, 7],
            ..clean(Entry::Content)
        }
    );
    assert!(!check.passed());
}

/// A mark or a message this test can't check fails nothing: the summary counts it instead.
#[test]
fn what_cant_be_checked_yet_fails_no_example() {
    let check = check_example(&example_with_messages(
        "number n = wrong <!-- error: no such name -->\nnumber m = 1 <!-- warning: never read -->",
        "error: There's nothing called `wrong` here.",
    ));
    assert_eq!(
        check,
        ExampleCheck {
            messages: MessageCheck::Unchecked,
            unchecked_marks: 2,
            ..clean(Entry::Body)
        }
    );
    assert!(check.passed());
}

/// Every count of the summary is another number here, so none stands in for another.
#[test]
fn a_passing_lists_summary_says_what_was_checked_and_what_wasnt() {
    let quotes = "string s = 'one' <!-- syntax error: single quotes -->";
    let quotes_message = "error: Text goes in double quotes in Laros, not in single quotes.\n       Write a `\"` at both ends instead. You can use `@{ }` inside.";
    let misplaced = "style { p { color: red } } <!-- error: not last -->\n<p>Hi</p>";
    let unknown = "number n = wrong <!-- error: no such name -->";
    let repeated = |count: usize, fence: String| fence.repeat(count);
    let markdown = [
        repeated(
            2,
            format!("```\n{quotes}\n```\n```\n{quotes_message}\n```\n"),
        ),
        repeated(1, format!("```\n{quotes}\n{quotes}\n```\n")),
        repeated(3, format!("```\n{misplaced}\n```\n")),
        repeated(5, format!("```\n{unknown}\n```\n```\nerror: a\n```\n")),
        repeated(1, format!("```\n{unknown}\n```\n")),
        repeated(7, String::from("Some prose.\n```\nwarning: b\n```\n")),
        repeated(8, String::from("```\npage Shop() { ... }\n```\n")),
        repeated(9, String::from("```\nDone => 1\n```\n")),
        repeated(10, String::from("```\n@{count}\n```\n")),
        repeated(13, String::from("```\ntarget: Node\n```\n")),
        String::from("# Translations *(later)*\n"),
        repeated(
            14,
            String::from("```\nmessages {\n  signOut() = \"Sign out\"\n}\n```\n"),
        ),
    ]
    .concat();
    assert_eq!(
        check_all(&extracted(&markdown)),
        Ok(String::from(
            "66 Laros examples parsed from docs/design.md (file 22, body 12, match arms 9, \
             content 10, config entries 13)\n  \
             checked: 4 `syntax error` marks, each met by one syntax error; 3 `error` marks met by \
             the validation pass; 2 message fences, word for word\n  \
             NOT checked, since types and names aren't yet: 6 `error` and `warning` marks; 5 message \
             fences after an example; 7 message fences after none\n  \
             NOT checked, since the parser skips a feature that ships later: what 14 refused blocks \
             hold"
        ))
    );
}
