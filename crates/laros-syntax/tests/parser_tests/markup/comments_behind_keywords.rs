//! A comment behind `@if`, `@for`, `@match`, `@catch` or an `else`. `@` switches to code where the
//! construct follows it, "with spaces and line breaks allowed before the `(` or `{`" (Language
//! specification → Markup → Modes → Back to code with @, rule 3), and "a comment counts as a space,
//! or as a line break when it spans lines, so it can stand anywhere a space can". In text, "it leaves
//! nothing" (Lexical structure → Comments, rule 1), so there a keyword is what it is without the
//! comment.

use laros_diagnostics::{messages::S075, words::Place};
use laros_syntax::SyntaxKind;

use super::incomplete;
use crate::around::assert_none;
use crate::reads_as::without_trivia;
use crate::{Checked, Diag, Entry, at, check, diag, of_word};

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

/// After an `@if`'s block, `@else` is read as `else`, with one error at it.
#[test]
fn a_comment_behind_an_at_else_reads_as_a_space() {
    let constructs = [
        "@if (a) { <b>x</b> } @else¶{ <b>y</b> }",
        "@if (a) { <b>x</b> } @else if¶(c) { <b>y</b> }",
    ];
    assert_reads_as_a_space(&PLACES, &constructs, |input| {
        let word = if input.contains("@else if") {
            "@else if"
        } else {
            "@else"
        };
        vec![of_word(word, Place::MarkupWord, at(input, word, 0))]
    });
}

/// "Anywhere else there's nothing for it to continue" (rule 2).
#[test]
fn a_comment_behind_an_at_else_with_no_if_before_it_reads_as_a_space() {
    assert_reads_as_a_space(&PLACES, &["@else¶{ <b>y</b> }"], |input| {
        vec![diag(S075::WithAnAtSign {}, at(input, "@else", 0), "@else")]
    });
}

const KEYWORDS: [&str; 4] = ["@if", "@for", "@match", "@catch"];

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
    for keyword in KEYWORDS {
        for comment in comments {
            let input = format!("<p>use {keyword}{comment}when needed</p>\n<i>z</i>\n");
            let checked = check(Entry::Content, &input);
            let between: String = comment.split("<!--").map(after_its_end).collect();
            let shown = format!("{keyword}{between}when needed");
            let told = checked.diags == [incomplete(&input, keyword)];
            let text = format!("use {shown}\nz\n");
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
    for keyword in KEYWORDS {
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
