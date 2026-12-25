//! `@if`, `@for`, `@match` and `@catch` in markup, and the headers they need. An `else` continues
//! the `@if` before it across whitespace and comments, never across text or markup (Language
//! specification → Markup → Modes → Back to code with @). Its own cases are in
//! `else_after_an_if`, and those of an `@for` with no parentheses in `for_without_parentheses`.

use laros_diagnostics::{
    NoteId,
    messages::{S003, S020, S025, S026, S041, S066},
};

use crate::reads_as::without_trivia;
use crate::recovery::behind_the_token_before;
use crate::{Diag, Entry, assert_parse, at, check, diag};

#[test]
fn a_comment_between_if_and_else_keeps_them_one_markup_if() {
    let input = concat!(
        "component C(boolean a) {\n",
        "  <div>\n",
        "    @if (a) {\n",
        "      <p>1</p>\n",
        "    }\n",
        "    <!-- fallback -->\n",
        "    else {\n",
        "      <p>2</p>\n",
        "    }\n",
        "  </div>\n",
        "}\n",
    );
    assert_parse("markup_if_else_across_comment", Entry::File, input, &[]);
}

#[test]
fn a_lone_if_followed_by_whitespace_a_comment_and_markup_leaves_the_markup_a_sibling() {
    let input = concat!(
        "component C(boolean a) {\n",
        "  <div>\n",
        "    @if (a) { <p>1</p> }  <!-- c -->  <span>x</span>\n",
        "  </div>\n",
        "}\n",
    );
    assert_parse("markup_lone_if_then_sibling", Entry::File, input, &[]);
}

#[test]
fn an_else_if_chain_nests_a_markup_if_in_each_else_branch() {
    let input = concat!(
        "component C(boolean a, boolean b) {\n",
        "  <div>\n",
        "    @if (a) { <p>1</p> } else if (b) { <p>2</p> } else { <p>3</p> }\n",
        "  </div>\n",
        "}\n",
    );
    assert_parse("markup_else_if_chain", Entry::File, input, &[]);
}

#[test]
fn an_at_else_after_text_has_no_if_to_continue() {
    let input = concat!(
        "component C(boolean a) {\n",
        "  <div>\n",
        "    @if (a) { <p>1</p> } text @else { <p>3</p> }\n",
        "  </div>\n",
        "}\n",
    );
    assert_parse(
        "markup_else_after_text",
        Entry::File,
        input,
        &[diag(S026 {}, at(input, "@else", 0), "@else")],
    );
}

#[test]
fn an_if_with_no_condition_is_one_missing_value() {
    let input = "<div>@if () { <p>a</p> }</div>";
    assert_parse(
        "markup_if_without_condition",
        Entry::Content,
        input,
        &[diag(
            S066 { word: "@if" },
            behind_the_token_before(input, ")", 0),
            "",
        )],
    );
}

#[test]
fn an_else_if_with_no_condition_is_one_missing_value() {
    // The `if` after `else` takes no `@`, so neither does the fix.
    let input = "<div>@if (a) { <p>a</p> } else if () { <p>b</p> }</div>";
    assert_parse(
        "markup_else_if_without_condition",
        Entry::Content,
        input,
        &[diag(
            S066 { word: "if" },
            behind_the_token_before(input, ")", 1),
            "",
        )],
    );
}

#[test]
fn an_if_without_parentheses_is_one_error_quoting_up_to_its_brace() {
    // Markup → Modes → Back to code with @, the first printed error, and Compiler → 10. The
    // front end → The parser → Where the grammar alone can't choose: `@if x {` is one error,
    // parsed as an @if missing its parentheses; the message quotes `@if x {`.
    let input = "<p>@if x { a }</p>";
    assert_parse(
        "markup_if_without_parentheses",
        Entry::Content,
        input,
        &[diag(
            S025 {
                found: "@if x {",
                word: "an @if",
                missing: NoteId::ParensAroundCondition,
                fix: NoteId::WriteIt.with(["@if (x) {"]),
                text: "@if",
                escaped: "\\@if",
            },
            at(input, "@if", 0),
            "@if",
        )],
    );
}

#[test]
fn at_signs_that_start_no_construct_are_text() {
    let input = "<p>deep@example.com bob@match.com \\@if (x) \\@\\{ me\\@example.com a@@b</p>";
    assert_parse("markup_at_signs_as_text", Entry::Content, input, &[]);
}

#[test]
fn an_else_if_without_parentheses_is_one_error_at_the_else() {
    let input = "<div>@if (a) { <p>a</p> } else if y { <p>b</p> }</div>";
    assert_parse(
        "markup_else_if_without_parentheses",
        Entry::Content,
        input,
        &[diag(
            S025 {
                found: "else if y {",
                word: "an else if",
                missing: NoteId::ParensAroundCondition,
                fix: NoteId::WriteIt.with(["else if (y) {"]),
                text: "else",
                escaped: "@{\"else\"}",
            },
            at(input, "else", 0),
            "else",
        )],
    );
}

#[test]
fn a_match_without_parentheses_is_one_error() {
    let input = "<div>@match x { _ => <p>a</p> }</div>";
    assert_parse(
        "markup_match_without_parentheses",
        Entry::Content,
        input,
        &[diag(
            S025 {
                found: "@match x {",
                word: "a @match",
                missing: NoteId::ParensAroundValue,
                fix: NoteId::WriteIt.with(["@match (x) {"]),
                text: "@match",
                escaped: "\\@match",
            },
            at(input, "@match", 0),
            "@match",
        )],
    );
}

#[test]
fn a_catch_without_parentheses_is_one_error() {
    let input = "<Boundary>@catch x { <p>a</p> }</Boundary>";
    assert_parse(
        "markup_catch_without_parentheses",
        Entry::Content,
        input,
        &[diag(
            S025 {
                found: "@catch x {",
                word: "a @catch",
                missing: NoteId::ParensAroundParameters,
                fix: NoteId::WriteIt.with(["@catch (x, ctx) {"]),
                text: "@catch",
                escaped: "\\@catch",
            },
            at(input, "@catch", 0),
            "@catch",
        )],
    );
}

/// The block is missing whatever stands in its place, and the error is at what does. A `/*` never
/// closed isn't a `<!--`, which would hide the `{`: here it's read as the text it is in markup.
#[test]
fn an_if_with_no_block_before_two_characters_that_open_no_comment_is_one_error() {
    let input = "component C(boolean a) {\n  <p>@if (a) /* b</p>\n}\n";
    assert_parse(
        "markup_if_without_block_before_a_slash_star",
        Entry::File,
        input,
        &[block_missing(input, "/*")],
    );
}

/// The same holds for each keyword that takes a block, and for the `//` of a JavaScript comment.
#[test]
fn a_keyword_with_no_block_before_a_javascript_comment_is_one_error_at_it() {
    for (name, input, found) in [
        (
            "markup_if_without_block_before_two_slashes",
            "component C(boolean a) {\n  <p>@if (a) // b</p>\n}\n",
            "//",
        ),
        (
            "markup_else_if_without_block_before_a_slash_star",
            "component C(boolean a) {\n  <p>@if (a) { x } else if (a) /* b</p>\n}\n",
            "/*",
        ),
        (
            "markup_for_without_block_before_a_slash_star",
            "component C() {\n  <p>@for (Row r of rows; key r.id) /* b</p>\n}\n",
            "/*",
        ),
        (
            "markup_match_without_block_before_a_slash_star",
            "component C(Row r) {\n  <p>@match (r) /* b</p>\n}\n",
            "/*",
        ),
    ] {
        assert_parse(name, Entry::File, input, &[block_missing(input, found)]);
    }
}

/// The error at the first `found` of `input`, which stands where a block's `{` should.
fn block_missing(input: &str, found: &str) -> Diag {
    diag(
        S020 {
            expected: NoteId::Quoted.with(["{"]),
            found: NoteId::Quoted.with([found]),
            fix: NoteId::AddHere.with([NoteId::Quoted.with(["{"])]),
        },
        at(input, found, 0),
        found,
    )
}

/// The errors of `<p>@if (`, the line comment `// {words}` and, below it, a `/* b` that the file
/// ends in. "In code and in a `style` block, each is a compile error" (Lexical structure → Comments,
/// rule 4).
fn both_comments(input: &str, words: &str) -> [Diag; 2] {
    let line = format!("// {words}");
    let of_line = S003 {
        sign: "//",
        fix: NoteId::PutInCommentMarks,
    };
    [
        diag(of_line, at(input, &line, 0), &line).safe(&format!("<!-- {words} -->")),
        diag(S041 { sign: "/*" }, at(input, "/* b", 0), "/* b"),
    ]
}

/// `/*` runs to the end of the file, so the `(` above it isn't one more mistake.
#[test]
fn javascript_comments_in_a_condition_the_file_ends_in_are_one_error_each() {
    let input = "<p>@if (// a\n/* b";
    assert_parse(
        "javascript_comments_in_a_condition_the_file_ends_in",
        Entry::Content,
        input,
        &both_comments(input, "a"),
    );
}

/// The words in a comment change nothing: neither the errors nor the tree.
#[test]
fn keywords_in_a_javascript_comment_in_a_condition_change_nothing() {
    let plain = check(Entry::Content, "<p>@if (// a\n/* b");
    for words in ["@catch (", "@catch", "@if (a) { b }", "else {", "</p>"] {
        let input = format!("<p>@if (// {words}\n/* b");
        let checked = check(Entry::Content, &input);
        assert_eq!(checked.diags, both_comments(&input, words), "{input:?}");
        assert_eq!(
            without_trivia(&checked.root()),
            without_trivia(&plain.root()),
            "{input:?}"
        );
    }
}
