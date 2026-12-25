//! A call of a function named like a statement of another language, `catch(<p>") \{</p>)`, or a letter away
//! from a keyword, `evry("a) {")`. "These words aren't keywords, so a function of yours may have one as its
//! name. Where one starts a statement in its own language's form, it's one compile error" (Language
//! specification → Statements → Statements of other languages), and that form has a block behind the
//! parentheses. **The text of a string, of an element and of a comment is no code**: a `)`, a `{` or a quote
//! in it closes and opens nothing, so such a call has no error and is read as a call of any other name.
//!
//! The same words with a block behind such parentheses are in `headers_that_hold_elements.rs`.

use laros_syntax::SyntaxKind;

use crate::around::assert_none;
use crate::reads_as::shape;
use crate::{Entry, assert_parse, check};

/// Words that start a statement elsewhere, words a letter or two away from those and from Laros's own, and
/// words that start one in Laros with a block straight behind them.
#[rustfmt::skip]
const WORDS: [&str; 36] = [
    "catch", "switch", "try", "unless", "until", "foreach", "loop", "do", "throw", "elif", "elsif", "elseif",
    "swich", "catc", "unles", "untl", "forech", "elsef", "lop", "whlie", "mathc", "iff", "fro", "evry", "aftr",
    "esle", "retrun", "batch", "watch", "retry", "effect", "mount", "head", "style", "key", "test",
];

/// Arguments that hold text with quotes, a `)` and a `{` in it, or a part of them.
pub(super) const TEXTS: [&str; 20] = [
    // Strings.
    r#""a) { \"b\" {""#,
    r#""\" ) {""#,
    r#""@{g(")")} {""#,
    "\"\"\"\n  a \"b) {\n  \"\"\"",
    // The attributes of a tag.
    r#"<p title="a) {">b</p>"#,
    r#"<a href="/a?b=c&d=(e">(</a>"#,
    r#"<p on:click=@{() => g("x) {")}>b</p>"#,
    "<p title=\"a @{if (b) { \"x) {\" } else { 2 }}\n) \\{ @{c}\">d</p>",
    "<p title=\"a @{if (\"\") { 1 } else { 2 }}\n@{l}\" href=\"/b/@{l}\">\n</p>",
    // The text of a page.
    r#"<p>b) it's " ok</p>"#,
    r#"<p>") \{ "</p>"#,
    r#"<p>a \} b) \{</p>"#,
    r#"<p>@{"a) {"} b) \{</p>"#,
    r#"<p>") \{ <b>("</b> \}</p>"#,
    // Comments.
    r#"<!-- it's " ) { --> a"#,
    "a <!-- it's \") {\n -->\n",
    // In other brackets, and beside other arguments.
    r#"a, "b) {", <i>") \{</i>"#,
    r#"value: <p>") \{</p>"#,
    r#"[{ "a) {": <p>") \{</p> }]"#,
    r#"() => { g(") {"); g(<p>") \{</p>) }"#,
];

/// Texts with `§` for a call, one for each place where a value may stand. The first five are enough for most
/// words: the start of a statement, the same above a map, a value, a hole and an arm.
#[rustfmt::skip]
const PLACES: [(Entry, &str); 28] = [
    (Entry::Body, "§"),
    (Entry::Body, "a = 1\n§\n{ \"a\": 1 }\n"),
    (Entry::Body, "x = §\ny = 2\n"),
    (Entry::Content, "@{§}"),
    (Entry::Body, "match (a) { 1 => §; 2 => 3 }\n"),
    (Entry::Body, "§.b(1)\ny = 2\n"),
    (Entry::Body, "x = §\n{ \"a\": 1 }\n"),
    (Entry::Body, "x = a ?? §\ny = 2\n"),
    (Entry::Body, "return §\n"),
    (Entry::Body, "g(§, 1)\n"),
    (Entry::Body, "if (a) { g() }\n§\ny = 2\n"),
    (Entry::Body, "if (§) { g() }\n"),
    (Entry::Body, "for (T t of §) { g() }\n"),
    (Entry::Body, "x = if (a) § else §\n"),
    (Entry::Body, "x = if (a) 1\n  else §\n"),
    (Entry::Body, "match (§) {\n  1 => §\n  2 => 3\n}\n"),
    (Entry::Body, "x = () => §\ny = 2\n"),
    (Entry::Body, "x = () => { § }\ny = 2\n"),
    (Entry::Content, "<a b=@{§}>c</a>"),
    (Entry::Content, "<a b=\"c @{d}\" on:click=@{() => §}>c</a>"),
    (Entry::Content, "@if (§) { <b>c</b> }"),
    (Entry::Content, "@for (T t of §; key t.id) { <b>c</b> }"),
    (Entry::File, "component C() {\n  T x = §\n  <p>a</p>\n}\nrecord R { string s }\n"),
    (Entry::File, "component C() {\n  effect { § }\n  <p>a</p>\n}\nrecord R { string s }\n"),
    (Entry::File, "function T f() {\n  return §\n}\nrecord R { string s }\n"),
    (Entry::File, "function void f(number list) {\n  §\n}\nrecord R { string s }\n"),
    (Entry::File, "function void f() {\n  if (a) { § }\n}\nrecord R { string s }\n"),
    (Entry::File, "test \"a\" {\n  §\n}\nrecord R { string s }\n"),
];

/// The tree of `value`, as it is behind an `=`. It has no error there.
#[track_caller]
pub(super) fn tree_of(value: &str) -> String {
    let checked = check(Entry::Body, &format!("x = {value}"));
    assert_eq!(checked.found, [], "{value:?}");
    let root = checked.root();
    let assignment = root.first_child().expect("a statement");
    assert_eq!(assignment.kind(), SyntaxKind::ASSIGN_STMT, "{value:?}");
    shape(&assignment.last_child().expect("a value"))
}

/// What's wrong with each of `places`, if anything, where its `§` is a `value`: it has an error, or its tree
/// isn't the one that it has around a name, with the tree of the value in the name's place.
pub(super) fn wrong_in(places: &[Place], value: &str, tree: &str) -> Vec<String> {
    let wrong = |place: &Place| {
        let input = place.text.replace('§', value);
        let checked = check(place.entry, &input);
        if !checked.found.is_empty() {
            return Some(format!("{input:?}\n  {:?}", checked.found));
        }
        let read = shape(&checked.root());
        let meant = place.around.replace("PATH_EXPR[v]", tree);
        (read != meant).then(|| format!("{input:?}\n  read  {read}\n  meant {meant}"))
    };
    places.iter().filter_map(wrong).collect()
}

/// A text with `§` for a value, and its tree with the name `v` there.
pub(super) struct Place {
    entry: Entry,
    text: &'static str,
    around: String,
}

/// Each of `texts` with its tree. None has an error around a name.
#[track_caller]
pub(super) fn places(texts: &[(Entry, &'static str)]) -> Vec<Place> {
    let place = |&(entry, text): &(Entry, &'static str)| {
        let checked = check(entry, &text.replace('§', "v"));
        assert_eq!(checked.found, [], "{text:?}");
        let around = shape(&checked.root());
        Place {
            entry,
            text,
            around,
        }
    };
    texts.iter().map(place).collect()
}

/// The tree of a call of `word`, from the one of `zz`.
fn named(word: &str, tree: &str) -> String {
    tree.replace("PATH_EXPR[zz]", &format!("PATH_EXPR[{word}]"))
}

#[test]
fn a_call_named_like_a_statement_has_no_error_whatever_text_it_holds() {
    let places = places(&PLACES);
    let mut wrong = Vec::new();
    let mut all = 0;
    for text in TEXTS {
        let tree = tree_of(&format!("zz({text})"));
        for word in WORDS {
            // One for each way in which the parser tells a statement's word there.
            let is_in_every_place = ["catch", "switch", "unless", "evry", "effect"].contains(&word);
            let places = if is_in_every_place {
                &places[..]
            } else {
                &places[..5]
            };
            all += places.len();
            wrong.extend(wrong_in(
                places,
                &format!("{word}({text})"),
                &named(word, &tree),
            ));
        }
    }
    assert_none(&wrong, all);
}

/// However long the text is, and however many arguments stand before the `)`.
#[test]
fn a_call_named_like_a_statement_has_no_error_however_much_text_it_holds() {
    let long = [
        format!("\"{}\"", ") { it's ".repeat(300)),
        format!("<p>{}</p>", "\") \\{ it's ".repeat(300)),
        format!("<p title=\"{}\">a</p>", ") { it's ".repeat(300)),
        format!("[{}]", "<p>\") \\{</p>, ".repeat(100)),
        format!("{}1", "\") {\", ".repeat(100)),
        format!("{}1", "\"@{g(\")\")} {\", <b>\") \\{</b>, ".repeat(100)),
    ];
    let places = places(&PLACES[..5]);
    let words = ["catch", "switch", "unless", "evry", "effect", "retry"];
    let mut wrong = Vec::new();
    for text in &long {
        let tree = tree_of(&format!("zz({text})"));
        for word in words {
            wrong.extend(wrong_in(
                &places,
                &format!("{word}({text})"),
                &named(word, &tree),
            ));
        }
    }
    let cut = |text: String| text.chars().take(600).collect();
    let wrong: Vec<String> = wrong.into_iter().map(cut).collect();
    assert_none(&wrong, long.len() * words.len() * places.len());
}

/// One tree for each kind of text.
#[test]
fn the_trees_of_calls_that_hold_text() {
    for (name, input) in [
        (
            "call_named_catch_with_a_string",
            "catch(\"a) { \\\"b\\\" @{g(\")\")} {\")\ny = 2\n",
        ),
        (
            "call_named_switch_with_a_string_over_lines",
            "switch(\"\"\"\n  a \"b) {\n  \"\"\")\ny = 2\n",
        ),
        (
            "call_named_try_with_a_tag",
            "try(<p title=\"a) {\" on:click=@{() => g(\"x) {\")}>b</p>)\ny = 2\n",
        ),
        (
            "call_named_unless_with_a_tag_with_holes_over_two_lines",
            "unless(<p title=\"a @{if (\"\") { 1 } else { 2 }}\n@{l}\" href=\"/b/@{l}\" type=\"text\">\n</p>)\ny = 2\n",
        ),
        (
            "call_named_foreach_with_escaped_braces",
            "foreach(<p>\") \\{ <b>(\"</b> \\}</p>)\ny = 2\n",
        ),
        (
            "call_named_swich_with_comments",
            "swich(<!-- it's \" ) { --> a <!-- it's \") {\n -->)\ny = 2\n",
        ),
    ] {
        assert_parse(name, Entry::Body, input, &[]);
    }
}
