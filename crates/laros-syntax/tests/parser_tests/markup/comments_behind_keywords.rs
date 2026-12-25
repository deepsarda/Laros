//! A comment behind `@if`, `@for`, `@match`, `@catch` or an `else`. `@` switches to code where the
//! construct follows it, "with spaces and line breaks allowed before the `(` or `{`" (Language
//! specification → Markup → Modes → Back to code with @, rule 3), and "a comment counts as a space,
//! or as a line break when it spans lines, so it can stand anywhere a space can". In text, "it leaves
//! nothing" (Lexical structure → Comments, rule 1), so there a keyword is what it is without the
//! comment.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::around::assert_none;
use crate::reads_as::without_trivia;
use crate::{Checked, Diag, Entry, at, check, diag};

/// Constructs with `¶` for each place of a comment.
const CONSTRUCTS: [&str; 9] = [
    "@if¶(a) { <b>x</b> }",
    "@if¶(a) { <b>x</b> } else if (c) { <b>y</b> } else { <b>w</b> }",
    "@for¶(Todo t of todos; key t.id) { <b>x</b> }",
    "@match¶(a) { 1 => <b>x</b>; _ => <b>y</b> }",
    "@if (a)¶{ <b>x</b> }",
    "@for (Todo t of todos; key t.id)¶{ <b>x</b> }",
    "@match (a)¶{ 1 => <b>x</b>; _ => <b>y</b> }",
    "@if (a) { <b>x</b> } else¶{ <b>y</b> }",
    "@if (a) { <b>x</b> } else¶if¶(c)¶{ <b>y</b> }",
];

const COMMENTS: [&str; 8] = [
    "<!-- c -->",
    " <!-- c -->",
    "<!-- c --> ",
    " <!-- c --> ",
    "\n  <!-- c -->\n  ",
    " <!--\n  c\n--> ",
    " <!-- a --> <!-- b --> ",
    // What a comment holds is no construct's.
    " <!-- (d) { 5\" --> ",
];

/// Markup with `§` for a construct.
const PLACES: [(Entry, &str); 4] = [
    (Entry::Content, "<p>§</p>\n<i>z</i>\n"),
    (Entry::Content, "<p>a § b</p>\n<i>z</i>\n"),
    (Entry::Content, "<div>\n  §\n</div>\n<i>z</i>\n"),
    (
        Entry::File,
        "component C() {\n  <div>§</div>\n  <i>z</i>\n}\nrecord R { string s }\n",
    ),
];

/// `construct` in the `§` of `text`, with `between` for each `¶`.
fn written(text: &str, construct: &str, between: &str) -> String {
    text.replace('§', &construct.replace('¶', between))
}

/// Asserts that each construct reads in each place with every comment as it does with a space, whose
/// errors are those that `expected` gives for the text with the space.
#[track_caller]
fn assert_reads_as_a_space(
    places: &[(Entry, &str)],
    constructs: &[&str],
    expected: impl Fn(&str) -> Vec<Diag>,
) {
    let mut wrong = Vec::new();
    for &(entry, text) in places {
        for construct in constructs {
            let input = written(text, construct, " ");
            let spaced = check(entry, &input);
            assert_eq!(spaced.diags, expected(&input), "{input:?}");
            let meant = without_trivia(&spaced.root());
            for comment in COMMENTS {
                let input = written(text, construct, comment);
                let checked = check(entry, &input);
                let same = without_trivia(&checked.root()) == meant;
                if checked.diags != expected(&input) || !same {
                    wrong.push(format!(
                        "{input:?}, same tree: {same}\n  {:?}",
                        checked.diags
                    ));
                }
            }
        }
    }
    assert_none(&wrong, places.len() * constructs.len() * COMMENTS.len());
}

#[test]
fn a_comment_between_the_parts_of_a_construct_reads_as_a_space() {
    assert_reads_as_a_space(&PLACES, &CONSTRUCTS, |_| Vec::new());
}

/// It stands only at the end of a `<Boundary>`.
#[test]
fn a_comment_between_the_parts_of_a_catch_reads_as_a_space() {
    let places = [
        (Entry::Content, "<Boundary><p>x</p>§</Boundary>\n<i>z</i>\n"),
        (
            Entry::Content,
            "<Boundary>\n  text\n  §\n</Boundary>\n<i>z</i>\n",
        ),
        (
            Entry::File,
            "component C() {\n  <Boundary><p>x</p>§</Boundary>\n  <i>z</i>\n}\nrecord R { string s }\n",
        ),
    ];
    let constructs = [
        "@catch¶(err, ctx) { <b>x</b> }",
        "@catch (err, ctx)¶{ <b>x</b> }",
    ];
    assert_reads_as_a_space(&places, &constructs, |_| Vec::new());
}

/// After an `@if`'s block, `@else` is read as `else`, with one error at its `@`.
#[test]
fn a_comment_behind_an_at_else_reads_as_a_space() {
    let constructs = [
        "@if (a) { <b>x</b> } @else¶{ <b>y</b> }",
        "@if (a) { <b>x</b> } @else¶if (c) { <b>y</b> }",
        "@if (a) { <b>x</b> } @else if¶(c) { <b>y</b> }",
    ];
    assert_reads_as_a_space(&PLACES, &constructs, |input| {
        let start = at(input, "@else", 0).start;
        let error = diag(
            Code::S034,
            start..start + 1,
            "@",
            "@ only switches to code inside markup, and here you're in code already",
            "Write `else` without the `@`.",
        );
        vec![error.safe("")]
    });
}

/// "Anywhere else there's nothing for it to continue" (rule 2).
#[test]
fn a_comment_behind_an_at_else_with_no_if_before_it_reads_as_a_space() {
    assert_reads_as_a_space(&PLACES, &["@else¶{ <b>y</b> }"], |input| {
        vec![diag(
            Code::S026,
            at(input, "@else", 0),
            "@else",
            "this @else doesn't follow an @if block, so there's nothing for it to continue",
            "Write `else` after the closing } of an @if, with no text between them. To show the text \"@else\", write `\\@else`.",
        )]
    });
}

/// The keywords, with what each lacks in a sentence and the construct in full.
const KEYWORDS: [(&str, &str, &str); 4] = [
    (
        "@if",
        "an @if without the parentheses around its condition",
        "@if (x) {",
    ),
    (
        "@for",
        "a @for without the parentheses around its header",
        "@for (T x of xs; key x.id) {",
    ),
    (
        "@match",
        "a @match without the parentheses around its value",
        "@match (x) {",
    ),
    (
        "@catch",
        "a @catch without the parentheses around its parameters",
        "@catch (err, ctx) {",
    ),
];

/// The text on the page, which a comment is no part of.
fn text_of(checked: &Checked) -> String {
    checked
        .root()
        .descendants_with_tokens()
        .filter_map(|element| element.into_token())
        .filter(|token| token.kind() == SyntaxKind::MARKUP_TEXT)
        .map(|token| token.text().to_owned())
        .collect()
}

/// Whether `checked` holds a construct of markup.
fn has_a_construct(checked: &Checked) -> bool {
    [
        SyntaxKind::MARKUP_IF,
        SyntaxKind::MARKUP_FOR,
        SyntaxKind::MARKUP_MATCH,
        SyntaxKind::MARKUP_CATCH,
    ]
    .iter()
    .any(|&kind| checked.count(kind) != 0)
}

/// "A keyword … followed by whitespace and then something that isn't its construct" is an error
/// (rule 3), and its words stay text. The comment neither hides the words nor is one: its `(` and `{`
/// are no construct.
#[test]
fn a_keyword_before_a_comment_and_words_is_the_one_error_of_a_sentence() {
    let comments = [
        " <!-- c --> ",
        " <!-- c -->",
        "<!-- c --> ",
        " <!-- a --> <!-- b --> ",
        " <!-- (d) { 5 --> ",
    ];
    let mut wrong = Vec::new();
    for (keyword, lacks, construct) in KEYWORDS {
        for comment in comments {
            let input = format!("<p>use {keyword}{comment}when needed</p>\n<i>z</i>\n");
            let checked = check(Entry::Content, &input);
            let fix = format!(
                "Write `{construct}`. To show the text \"{keyword}\", write `\\{keyword}`."
            );
            // Whether the message quotes the comment too is its wording's to say.
            let told = matches!(&checked.diags[..], [error]
                if error.code == Code::S025
                    && error.at == at(&input, keyword, 0)
                    && error.message.starts_with(&format!("`{keyword}"))
                    && error.message.ends_with(&format!("when needed` looks like {lacks}"))
                    && error.fix == fix);
            let between: String = comment.split("<!--").map(after_its_end).collect();
            let text = format!("use {keyword}{between}when needed\nz\n");
            if !told || has_a_construct(&checked) || text_of(&checked) != text {
                wrong.push(format!(
                    "{input:?}\n  {:?}\n  {:?}",
                    text_of(&checked),
                    checked.diags
                ));
            }
        }
    }
    assert_none(&wrong, KEYWORDS.len() * comments.len());
}

/// What of `piece` stands after a comment's `-->`, or all of it.
fn after_its_end(piece: &str) -> &str {
    piece.split_once("-->").map_or(piece, |(_, after)| after)
}

/// With no space beside the comment, the keyword is part of a word, as in `@iffy`.
#[test]
fn a_keyword_with_a_comment_and_a_word_right_behind_it_stays_text() {
    let mut wrong = Vec::new();
    let behind = [
        ("<!-- c -->x", "x"),
        ("<!-- c -->when needed", "when needed"),
        ("<!-- a --><!-- b -->x y", "x y"),
        ("<!--\n  c\n-->x", "x"),
        ("<!-- (a) { b } -->.", "."),
        ("<!-- c -->", ""),
    ];
    for (keyword, ..) in KEYWORDS {
        for (written, shown) in behind {
            let input = format!("<p>a {keyword}{written}</p>\n<i>z</i>\n");
            let checked = check(Entry::Content, &input);
            let text = format!("a {keyword}{shown}\nz\n");
            if !checked.diags.is_empty() || has_a_construct(&checked) || text_of(&checked) != text {
                wrong.push(format!(
                    "{input:?}\n  {:?}\n  {:?}",
                    text_of(&checked),
                    checked.diags
                ));
            }
        }
    }
    assert_none(&wrong, KEYWORDS.len() * behind.len());
}

/// `@if x {` is the typo of rule 3, read as its construct, and so it is with a comment before the `x`.
#[test]
fn a_comment_before_a_header_with_no_parentheses_changes_neither_the_error_nor_the_tree() {
    let mut wrong = Vec::new();
    let headers = [
        ("@if", "x", "{ <b>y</b> }", "@if (x) {"),
        (
            "@for",
            "Todo t of todos; key t.id",
            "{ <b>y</b> }",
            "@for (Todo t of todos; key t.id) {",
        ),
        ("@match", "x", "{ _ => <b>y</b> }", "@match (x) {"),
    ];
    let comments = [" <!-- c --> ", " <!-- c -->", "<!-- c --> "];
    for (keyword, header, block, construct) in headers {
        let spaced = check(
            Entry::Content,
            &format!("<p>use {keyword} {header} {block}</p>\n<i>z</i>\n"),
        );
        let meant = without_trivia(&spaced.root());
        for comment in comments {
            let input = format!("<p>use {keyword}{comment}{header} {block}</p>\n<i>z</i>\n");
            let checked = check(Entry::Content, &input);
            let fix = format!(
                "Write `{construct}`. To show the text \"{keyword}\", write `\\{keyword}`."
            );
            let told = matches!(&checked.diags[..], [error]
                if error.code == Code::S025
                    && error.at == at(&input, keyword, 0)
                    && error.fix == fix);
            if !told || without_trivia(&checked.root()) != meant {
                wrong.push(format!("{input:?}\n  {:?}", checked.diags));
            }
        }
    }
    assert_none(&wrong, headers.len() * comments.len());
}

/// It runs to the end of the file, so what it hides is no mistake: its own error is the only one (see
/// `recovery::unclosed_comments`).
#[test]
fn a_comment_never_closed_behind_a_keyword_is_the_one_error() {
    let mut wrong = Vec::new();
    let mut all = 0;
    let headers = [
        "@if",
        "@for",
        "@match",
        "@catch",
        "@if (a)",
        "@for (Todo t of todos; key t.id)",
        "@match (a)",
        "@catch (err, ctx)",
        "@if (a) { x } else",
        "@if (a) { x } else if",
        "@if (a) { x } else if (c)",
        "@if (a) { x } else if (c) { y } else",
        "@if (a) { x } else if (c) { y } else if",
    ];
    for header in headers {
        for between in ["", " ", "\n  "] {
            for (before, after) in [
                ("<Boundary>", "</Boundary>\n<i>z</i>\n"),
                ("<Boundary>a ", "</Boundary>\n"),
            ] {
                all += 1;
                let input = format!("{before}{header}{between}<!-- c (a) {{ <b>x</b> }}{after}");
                let expected = diag(
                    Code::S004,
                    at(&input, "<!--", 0),
                    "<!--",
                    "this <!-- is never closed, so the comment runs to the end of the file",
                    "Close it with -->. A <!-- inside a comment opens another one, which needs its own -->.",
                );
                let checked = check(Entry::Content, &input);
                if checked.diags != [expected] {
                    wrong.push(format!("{input:?}\n  {:?}", checked.diags));
                }
            }
        }
    }
    assert_none(&wrong, all);
}
