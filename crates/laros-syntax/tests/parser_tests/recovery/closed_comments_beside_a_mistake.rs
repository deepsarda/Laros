//! A `/* */` or a `//` in a text that has another mistake. The comment's own error is about the comment
//! alone, whose end is known, so the parser reads the text as with a `<!-- -->` in its place (Language
//! specification → Lexical structure → Comments, rule 4), and "one mistake gives one message" (Compiler
//! → 12. Diagnostics) for each of the two: the comment hides none of the other's errors, and brings
//! none.

use laros_diagnostics::{
    Code, NoteId,
    messages::{S020, S021},
};
use laros_syntax::{SyntaxElement, SyntaxKind, SyntaxNode, SyntaxToken};

use super::comments_before_an_element_in_skipped_code::moved;
use super::comments_open_in_a_hole::{IN_AN_INSERTION, ONE_LINE, OVER_LINES, WITH_A_SECOND_HOLE};
use super::holes_open_above_a_bracket::CODE;
use super::holes_over_a_line;
use super::open_strings_in_brackets::left_open;
use super::{mistakes, one_for_each_line};
use crate::around::assert_none;
use crate::reads_as::without_trivia;
use crate::{Diag, Entry, assert_errors, at, check, check_as_written, diag, mended_comment};

const RIGHT: &str = "<!-- c -->";

/// Whether a comment's own error is there: always, or unless the comment is part of another mistake.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Own {
    Shown,
    MaybePart,
}

/// What's wrong with `text`, which has `comment` for its `§`, if anything: the errors found in it aren't
/// the ones with [`RIGHT`] there and the comment's `own`, its lines don't show the first of those, or
/// its tree is another one.
fn differs_from_right(entry: Entry, text: &str, comment: &str, own: Own) -> Option<String> {
    let start = text.find('§').expect("a place for the comment");
    let input = text.replace('§', comment);
    let checked = check_as_written(entry, &input);
    let meant = check_as_written(entry, &text.replace('§', RIGHT));
    let refused = refused(start, comment, RIGHT);
    let mut others = mistakes(&checked);
    let own_error = others.iter().position(|error| *error == refused);
    if let Some(own_error) = own_error {
        others.remove(own_error);
    }
    let others = without_the_quote(others);
    let expected = moved(mistakes(&meant), start, (RIGHT, comment), &input);
    let expected = without_the_quote(expected);
    let mut to_show = moved(meant.diags.clone(), start, (RIGHT, comment), &input);
    if own_error.is_some() {
        to_show.push(refused);
    }
    let to_show = without_the_quote(one_for_each_line(&input, to_show));
    let shown = without_the_quote(checked.diags.clone());

    let root = checked.root();
    let same = read(&root) == read(&meant.root());
    // Behind the code of a hole that's never closed, it may be the page's text, or a value's.
    let token = token_at(&root, start);
    let is_text = own == Own::MaybePart && token.kind() != SyntaxKind::COMMENT;
    let in_error = || {
        let mut nodes = token.parent_ancestors();
        nodes.any(|node| node.kind() == SyntaxKind::ERROR)
    };
    // The error over the header of a loop that isn't Laros's own says it all, also of a comment in it.
    let in_a_header = || {
        let mut headers = others.iter().filter(|error| error.code == Code::S195);
        headers.any(|header| header.at.contains(&start))
    };
    let may_be_part = own == Own::MaybePart && (is_text || in_error() || in_a_header());
    let own_is_right = own_error.is_some() || may_be_part;
    // An edit may take out the code up to the comment, or up to the end of the line.
    let bare = |errors: &[Diag]| -> Vec<Diag> {
        let errors = errors.iter().cloned();
        errors.map(Diag::without_its_edit).collect()
    };
    let errors_are_right = bare(&others) == bare(&expected) && bare(&shown) == bare(&to_show);
    let is_right = errors_are_right && own_is_right && (same || is_text);
    (!is_right).then(|| {
        format!(
            "{input:?}, same tree: {same}\n  found {:?}\n  meant {expected:?}\n  shown {:?}\n  meant \
             {to_show:?}",
            mistakes(&checked), shown
        )
    })
}

/// `errors`, but for the quick fix of a string left open: it writes the `"` in front of a `<!--`, and behind any
/// other comment, which may be the string's text.
fn without_the_quote(mut errors: Vec<Diag>) -> Vec<Diag> {
    for error in errors.iter_mut().filter(|error| error.code == Code::S007) {
        (error.not_safe, error.over) = (None, None);
    }
    errors
}

/// Every node and token, but for a space beside a comment, which may be the page's text or none.
fn read(root: &SyntaxNode) -> Vec<String> {
    let mut read = without_trivia(root);
    read.retain(|line| !line.ends_with("MARKUP_TEXT \" \""));
    read
}

/// The token that byte `at` is in.
fn token_at(root: &SyntaxNode, at: usize) -> SyntaxToken {
    let mut tokens = root
        .descendants_with_tokens()
        .filter_map(SyntaxElement::into_token);
    let token = tokens.find(|token| usize::from(token.text_range().end()) > at);
    token.expect("a token")
}

/// The error over `comment` at byte `start`, whose edit writes `right`.
fn refused(start: usize, comment: &str, right: &str) -> Diag {
    mended_comment(start, comment, right)
}

/// Before the code of a hole and after it, whatever that code lacks. Where the hole's own mistake is
/// over the text that the comment is in, nothing more is said of the comment.
#[test]
fn a_closed_comment_in_a_hole_hides_no_other_error_and_brings_none() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for line in [ONE_LINE, WITH_A_SECOND_HOLE, IN_AN_INSERTION, OVER_LINES].concat() {
        for code in CODE {
            for place in [format!("§ {code}"), format!("{code} §")] {
                all += 1;
                let text = format!("{}\ny = 1\n", line.replacen('§', &place, 1));
                wrong.extend(differs_from_right(
                    Entry::Body,
                    &text,
                    "/* c */",
                    Own::MaybePart,
                ));
            }
        }
    }
    assert_none(&wrong, all);
}

/// Texts with one mistake or more, none of them over the text that a space stands in: the comment would
/// be part of that one.
const BROKEN: [(Entry, &str); 44] = [
    (Entry::Body, "x = f(1 2)\ny = 1\n"),
    (Entry::Body, "x = [1 2, 3]\ny = 1\n"),
    (Entry::Body, "x = a +\ny = 1\n"),
    (Entry::Body, "x =\ny = 1\n"),
    (Entry::Body, "x = { \"a\": 1 \"b\": 2 }\ny = 1\n"),
    (Entry::Body, "string s = 'a' + b\ny = 1\n"),
    (Entry::Body, "if (a { b() }\ny = 1\n"),
    (Entry::Body, "if (a) { b()\ny = 1\n"),
    (Entry::Body, "if (a) b() else c()\ny = 1\n"),
    (Entry::Body, "x = a ? b : c\ny = 1\n"),
    (Entry::Body, "x = a === b\ny = 1\n"),
    (Entry::Body, "const x = 1\ny = 1\n"),
    (Entry::Body, "let x: number = 1\ny = 1\n"),
    (Entry::Body, "x = match (a) { 1 => 2 3 => 4 }\ny = 1\n"),
    (Entry::Body, "f(() => { b( }\ny = 1\n"),
    (Entry::Body, "f(a, , b)\ny = 1\n"),
    (Entry::Body, "f(a, [b, c)\ny = 1\n"),
    (Entry::Body, "x = new Set(xs)\ny = 1\n"),
    (Entry::Body, "x = typeof a\ny = 1\n"),
    (Entry::Body, "throw new Error(\"a\")\ny = 1\n"),
    (Entry::Body, "f(a) b\ny = 1\n"),
    (Entry::Body, "x = <p a={b}>c</p>\ny = 1\n"),
    (Entry::File, "function number f(a, number b) { return a }\n"),
    (Entry::File, "function f(a: number): number { return a }\n"),
    (Entry::File, "function number f(number a { return a }\n"),
    (Entry::File, "record R { string }\nrecord S { }\n"),
    (Entry::File, "record R { name: string }\nrecord S { }\n"),
    (Entry::File, "record R { string s\nrecord S { }\n"),
    (
        Entry::File,
        "import { A from \"./a\"\nrecord R { string s }\n",
    ),
    (Entry::File, "import A of \"./a\"\nrecord R { string s }\n"),
    (Entry::File, "union U = A | | B\nrecord R { string s }\n"),
    (Entry::File, "class A {}\nrecord R { string s }\n"),
    (Entry::File, "type A = B | C\nrecord R { string s }\n"),
    (
        Entry::File,
        "component C( { <p>x</p> }\nrecord R { string s }\n",
    ),
    (
        Entry::File,
        "component C() {\n  <p class={a}>x</p>\n  g(a b)\n}\n",
    ),
    (Entry::Content, "<p class=a id=\"b\">x</p>\n<i>w</i>\n"),
    (Entry::Content, "<p class=\"a\" {b}>x</p>\n<i>w</i>\n"),
    (Entry::Content, "<p class=\"a\" id=>x</p>\n<i>w</i>\n"),
    (Entry::Content, "<p id=\"a\">x\n<i id=\"b\">w</i>\n"),
    (Entry::Content, "<p on:click=@{f(a b)} id=\"b\">x</p>\n"),
    (Entry::Content, "<p title=\"a @{b\" id=\"c\">x</p>\n"),
    (Entry::Content, "<p>@{a b}</p>\n<i>w</i>\n"),
    (Entry::Content, "<Card a=@{b c=\"d\" />\n<i>w</i>\n"),
    (Entry::Content, "@if (a b) { <p>x</p> }\n"),
];

/// The bytes of `text` behind each of its spaces and line breaks that isn't text of the page, and before
/// each of those line breaks.
fn places(entry: Entry, text: &str) -> (Vec<usize>, Vec<usize>) {
    let (mut behind, mut before) = (Vec::new(), Vec::new());
    let root = check(entry, text).root();
    let tokens = root.descendants_with_tokens().filter_map(|element| {
        let token = element.into_token()?;
        let place = token.parent()?.kind();
        let is_code = !matches!(place, SyntaxKind::CONTENT);
        is_code.then_some(token)
    });
    for token in tokens {
        let range = token.text_range();
        let is_line_break = token.kind() == SyntaxKind::NEWLINE;
        if is_line_break || token.kind() == SyntaxKind::WHITESPACE {
            behind.push(range.end().into());
        }
        if is_line_break {
            before.push(range.start().into());
        }
    }
    (behind, before)
}

/// "A comment counts as a space … so it can stand anywhere a space can" (rule 1).
#[test]
fn a_closed_comment_at_any_space_of_a_broken_text_leaves_its_errors_as_they_are() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (entry, text) in BROKEN {
        assert_ne!(check(entry, text).diags, [], "{text:?}");
        let (behind, before) = places(entry, text);
        let in_the_line = behind.iter().map(|&at| (at, "§ ", "/* c */"));
        let at_the_lines_end = before.iter().map(|&at| (at, " §", "// c"));
        for (at, place, comment) in in_the_line.chain(at_the_lines_end) {
            // There, the parentheses aren't found yet.
            if text[..at].ends_with("@if ") || text[..at].ends_with("@for ") {
                continue;
            }
            all += 1;
            let text = format!("{}{place}{}", &text[..at], &text[at..]);
            wrong.extend(differs_from_right(entry, &text, comment, Own::Shown));
        }
    }
    assert_none(&wrong, all);
}

/// The hole's own error stays beside the comment's, whether another comment left it open or its `}` is
/// missing. Each line shows the hole's, which comes first.
#[test]
fn the_errors_of_closed_comments_in_holes_left_open() {
    let input = concat!(
        "string s = \"a @{<p /* c */ /* b\"\n",
        "string t = \"a @{<p /* d */>x</p>\"\n",
        "y = 1\n",
    );
    let comment = |written: &str, right: &str| refused(at(input, written, 0).start, written, right);
    let hole = |nth| holes_over_a_line::left_open(input, nth);
    let tag = diag(
        S021::Tag {},
        at(input, "<p", 0).start..at(input, "<p", 0).start + 1,
        "<",
    );
    // The hole isn't closed before it, so it may start a string.
    let quote = left_open(input, 3);
    let found = NoteId::ThisText;
    let checked = assert_errors(Entry::Body, input, &[hole(0), hole(1)]);
    let all = [
        hole(0),
        tag,
        comment("/* c */", "<!-- c -->"),
        hole(1),
        comment("/* d */", "<!-- d -->"),
        diag(S020::Leftover { found }, quote.at.clone(), "\""),
        quote,
    ];
    assert_eq!(mistakes(&checked), all, "{input}");
}
