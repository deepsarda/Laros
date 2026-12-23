//! The fence of messages after an example: "**those messages, word for word**, as the terminal
//! prints them with each code and path left out … A `…` in a printed message stands for text the
//! document cut short, and matches any" (Compiler → 19. The tools built on the compiler → The
//! compiler's own tests → The document, as tests).

use laros_docs::Entry;

use crate::check::{ExampleCheck, check_example};
use crate::messages::MessageCheck;
use crate::tests::{clean, example_with_messages};

/// Two lines with one syntax error each, both marked.
const TWO_ERRORS: &str = "\
string s = 'one' <!-- syntax error: single quotes -->
string t = 'two' <!-- syntax error: single quotes -->";

/// What the compiler prints for each of them, on one line.
const ONE: &str = "error: strings use double quotes, and 'one' uses single ones. Write \"one\". laros fix writes it.";
const TWO: &str = "error: strings use double quotes, and 'two' uses single ones. Write \"two\". laros fix writes it.";

/// How `messages`, printed after [`TWO_ERRORS`], compare with the compiler's: its marks are met
/// whatever they say.
fn compared(messages: &str) -> MessageCheck {
    let check = check_example(&example_with_messages(TWO_ERRORS, messages));
    assert_eq!(
        check,
        ExampleCheck {
            messages: check.messages.clone(),
            expected: 2,
            ..clean(Entry::Body)
        }
    );
    let differ = matches!(check.messages, MessageCheck::Differ { .. });
    assert_eq!(check.passed(), !differ, "{messages}");
    check.messages
}

/// The messages differ, the document's read as `document`.
fn differ(document: &[&str]) -> MessageCheck {
    MessageCheck::Differ {
        document: document.iter().map(|text| String::from(*text)).collect(),
        compiler: vec![String::from(ONE), String::from(TWO)],
    }
}

#[test]
fn the_compilers_messages_word_for_word_are_the_same() {
    let as_the_document_prints_them = "\
error: strings use double quotes, and 'one' uses single ones.
       Write \"one\". laros fix writes it.

error: strings use double quotes, and 'two' uses single ones.
       Write \"two\". laros fix writes it.";
    assert_eq!(compared(as_the_document_prints_them), MessageCheck::Same);
    // How the lines are broken isn't compared.
    assert_eq!(compared(&format!("{ONE}\n{TWO}")), MessageCheck::Same);
}

#[test]
fn a_code_a_path_and_the_count_line_are_left_out_of_the_comparison() {
    for (code, place, count) in [
        ("[S006]", " (routes/todos/page.lr:1)", "2 errors"),
        ("[S006]", "", ""),
        (
            "",
            " (routes/(app)/todos/[id].lr:12)",
            "2 errors, 1 warning",
        ),
        // About a whole file, with no line.
        ("", " (page.lr)", "1 error"),
        ("", "", "0 errors, 12 warnings"),
    ] {
        let messages = format!(
            "error{code}: strings use double quotes, and 'one' uses single ones{place}.\n\
             \x20            Write \"one\". laros fix writes it.\n\
             error{code}: strings use double quotes, and 'two' uses single ones{place}.\n\
             \x20            Write \"two\". laros fix writes it.\n\
             {count}"
        );
        assert_eq!(
            compared(messages.trim_end()),
            MessageCheck::Same,
            "{messages}"
        );
    }
}

/// Only a place that ends the first line is one: other words in parentheses are the message's own,
/// and so is a line that only starts like the count.
#[test]
fn words_that_only_look_like_a_path_or_a_count_are_compared() {
    let with_words = "error: strings use double quotes, and 'one' uses single ones (see Strings).";
    assert_eq!(
        compared(&format!("{with_words}\n{TWO}")),
        differ(&[with_words, TWO])
    );
    let file_inside = "error: strings use double quotes (page.lr:1), and 'one' uses single ones.";
    assert_eq!(
        compared(&format!("{file_inside}\n{TWO}")),
        differ(&[file_inside, TWO])
    );
    assert_eq!(
        compared(&format!("{ONE}\n{TWO}\n2 errors in all")),
        differ(&[ONE, &format!("{TWO} 2 errors in all")])
    );
}

#[test]
fn a_message_with_another_word_another_severity_or_no_fix_differs() {
    let other_word = ONE.replace("uses", "has");
    assert_eq!(
        compared(&format!("{other_word}\n{TWO}")),
        differ(&[&other_word, TWO])
    );
    let warning = TWO.replace("error:", "warning:");
    assert_eq!(
        compared(&format!("{ONE}\n{warning}")),
        differ(&[ONE, &warning])
    );
    let no_fix = "error: strings use double quotes, and 'two' uses single ones.";
    assert_eq!(
        compared(&format!("{ONE}\n{no_fix}")),
        differ(&[ONE, no_fix])
    );
}

#[test]
fn messages_in_another_order_differ() {
    assert_eq!(compared(&format!("{TWO}\n{ONE}")), differ(&[TWO, ONE]));
}

#[test]
fn a_missing_message_and_an_extra_one_differ() {
    assert_eq!(compared(ONE), differ(&[ONE]));
    assert_eq!(compared(TWO), differ(&[TWO]));
    assert_eq!(
        compared(&format!("{ONE}\n{TWO}\n{TWO}")),
        differ(&[ONE, TWO, TWO])
    );
}

#[test]
fn an_ellipsis_stands_for_any_text_where_it_stands_and_for_nothing_around_it() {
    for cut in [
        "error: strings use double quotes, …",
        "error: … Write \"one\". laros fix writes it.",
        "error: strings use …, and 'one' … Write \"one\". …",
        "error: strings use double quotes, and 'one' uses single ones. Write \"one\".… laros fix writes it.",
    ] {
        assert_eq!(
            compared(&format!("{cut}\n{TWO}")),
            MessageCheck::Same,
            "{cut}"
        );
    }
    for wrong in [
        // The text before it, between two of them, and after it.
        "error: a string uses double quotes, …",
        "error: strings … 'two' … writes it.",
        "error: strings use double quotes, … laros fix writes them.",
        // The parts between are found one after the other, never the same words twice.
        "error: strings use double quotes, … uses … uses … writes it.",
    ] {
        assert_eq!(
            compared(&format!("{wrong}\n{TWO}")),
            differ(&[wrong, TWO]),
            "{wrong}"
        );
    }
}

/// One marked line this test can check, and one it can't, since a name is unknown.
const MIXED: &str = "\
string s = 'one' <!-- syntax error: single quotes -->
number n = wrong <!-- error: no such name -->";

const NO_SUCH_NAME: &str =
    "error: `wrong` isn't declared. Check the spelling, or declare or import it.";

fn compared_mixed(messages: &str) -> MessageCheck {
    let check = check_example(&example_with_messages(MIXED, messages));
    assert_eq!(
        check,
        ExampleCheck {
            messages: check.messages.clone(),
            expected: 1,
            unchecked_marks: 1,
            ..clean(Entry::Body)
        }
    );
    check.messages
}

/// The message it can give must be there, and the others are for the checks that need names.
#[test]
fn beside_a_mark_that_cant_be_checked_the_messages_that_can_must_be_there() {
    for messages in [
        format!("{ONE}\n{NO_SUCH_NAME}"),
        format!("{NO_SUCH_NAME}\n{ONE}"),
        String::from(ONE),
    ] {
        assert_eq!(
            compared_mixed(&messages),
            MessageCheck::Unchecked,
            "{messages}"
        );
    }
    let misquoted = ONE.replace("one", "won");
    for document in [vec![NO_SUCH_NAME], vec![&misquoted, NO_SUCH_NAME]] {
        assert_eq!(
            compared_mixed(&document.join("\n")),
            MessageCheck::Differ {
                document: document.iter().map(|text| String::from(*text)).collect(),
                compiler: vec![String::from(ONE)],
            }
        );
    }
}

/// Two messages it can give stand in the fence in their own order, whatever is between them.
#[test]
fn beside_a_mark_that_cant_be_checked_the_messages_that_can_keep_their_order() {
    let code = format!("{TWO_ERRORS}\nnumber n = wrong <!-- error: no such name -->");
    let of = |messages: &[&str]| {
        check_example(&example_with_messages(&code, &messages.join("\n"))).messages
    };
    assert_eq!(of(&[ONE, NO_SUCH_NAME, TWO]), MessageCheck::Unchecked);
    assert_eq!(
        of(&[TWO, NO_SUCH_NAME, ONE]),
        differ(&[TWO, NO_SUCH_NAME, ONE])
    );
}

/// An example with no error that this test can find says nothing about the messages after it.
#[test]
fn the_messages_after_an_example_with_no_error_are_unchecked() {
    for (code, unchecked_marks) in [
        ("number n = wrong <!-- error: no such name -->", 1),
        ("number n = wrong", 0),
    ] {
        let check = check_example(&example_with_messages(code, NO_SUCH_NAME));
        assert_eq!(
            check,
            ExampleCheck {
                messages: MessageCheck::Unchecked,
                unchecked_marks,
                ..clean(Entry::Body)
            }
        );
        assert!(check.passed());
    }
}

/// The messages of an error no mark stands for are compared too, and the example still fails.
#[test]
fn an_unmarked_error_is_unexpected_even_when_its_message_is_printed() {
    let code = "string s = 'one'";
    let check = check_example(&example_with_messages(code, ONE));
    assert_eq!(
        check,
        ExampleCheck {
            unexpected: vec![crate::tests::single_quotes(code, "'one'")],
            messages: MessageCheck::Same,
            ..clean(Entry::Body)
        }
    );
    assert!(!check.passed());
}
