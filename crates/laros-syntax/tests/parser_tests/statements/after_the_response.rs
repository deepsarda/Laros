//! `after response { … }` holds work that runs once the answer has gone (API reference → 10.5 `after
//! response { … }`): two words and a block, with no parentheses. Where it may stand is a question of
//! the body around it, so the parser takes it in any.

use laros_diagnostics::{
    NoteId,
    messages::{S020, S159},
};
use laros_syntax::SyntaxKind;

use crate::{Entry, assert_parse, at, diag};

#[test]
fn a_block_after_the_response_is_one_statement_on_one_line_or_several() {
    let input = concat!(
        "exposed()\n",
        "after response { mail(a) }\n",
        "after response {\n",
        "  mail(b)\n",
        "  log.info(\"sent\")\n",
        "}\n",
        "x = 1\n",
    );
    let checked = assert_parse("after_response_blocks", Entry::Body, input, &[]);
    assert_eq!(checked.count(SyntaxKind::AFTER_RESPONSE_STMT), 2);
}

#[test]
fn a_block_after_the_response_in_a_function_and_in_a_component_reads_the_same() {
    let input = concat!(
        "expose function void save(string a) {\n",
        "  after response { mail(a) }\n",
        "}\n",
        "component C() {\n",
        "  after response { mail(\"b\") }\n",
        "  <p>c</p>\n",
        "}\n",
    );
    let checked = assert_parse("after_response_in_two_bodies", Entry::File, input, &[]);
    assert_eq!(checked.count(SyntaxKind::AFTER_RESPONSE_STMT), 2);
}

/// Parentheses, as a timer's `after(5s)` has them, are one error, and the block is read.
#[test]
fn parentheses_before_its_block_are_one_error_and_the_block_stays() {
    for (name, input, parens) in [
        (
            "after_response_with_empty_parentheses",
            "after response() { a() }\ny = 2\n",
            "()",
        ),
        (
            "after_response_with_a_name_in_parentheses",
            "after response (order) {\n  a()\n}\ny = 2\n",
            "(order)",
        ),
    ] {
        let expected = [diag(
            S020 {
                expected: NoteId::Quoted.with(["{"]),
                found: NoteId::Quoted.with([parens]),
                fix: NoteId::RemoveOrWriteInItsPlace
                    .with([NoteId::Quoted.with([parens]), NoteId::Quoted.with(["{"])]),
            },
            at(input, parens, 0),
            parens,
        )];
        let checked = assert_parse(name, Entry::Body, input, &expected);
        assert_eq!(checked.count(SyntaxKind::AFTER_RESPONSE_STMT), 1, "{input}");
    }
}

/// "There's no `mount { … }`: code that runs once in the browser and keeps nothing is an `effect`"
/// (Language specification → Declarations → Values).
#[test]
fn a_mount_with_a_block_alone_is_one_error_that_writes_an_effect() {
    for (name, input) in [
        ("mount_with_a_block", "mount { a() }\ny = 2\n"),
        (
            "mount_with_a_block_over_lines",
            "mount {\n  a()\n  b()\n}\ny = 2\n",
        ),
    ] {
        let expected = [diag(
            S159 {
                word: "mount { … }",
                fix: NoteId::WriteInstead.with(["effect { … }"]),
            },
            at(input, "mount", 0),
            "mount",
        )];
        assert_parse(name, Entry::Body, input, &expected);
    }
}
