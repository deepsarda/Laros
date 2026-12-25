//! "In JavaScript, a string in backticks may go on over several lines. When a backtick closes it
//! within 500 lines, the whole of it is **one** error, whose advice is a `"""` string" (Language
//! specification → Lexical structure → Literals → Strings, rule 1). So its text is never read as
//! code, and nothing around it changes.

mod advice;
mod backticks_that_close_nothing;
mod limit;
mod tagged;

use laros_diagnostics::{
    Arg, NoteId,
    messages::{S006, S186},
};
use laros_syntax::{SyntaxKind, SyntaxNode};

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The one error of `string`, which starts at byte `start`. Its advice goes on with each sentence of
/// `also`. It has no edit: "`laros fix` leaves that one alone".
fn over_lines(start: usize, string: &str, also: &[NoteId]) -> Diag {
    starts_with(NoteId::TripleQuotesForBackticks, start, string, also)
}

/// What it adds for a string with code in it.
const HOLES: NoteId = NoteId::AndTheCodeInHoles;

/// What the advice for `string` adds, if all it may hold beside its text is code.
fn about_code(string: &str) -> &'static [NoteId] {
    if string.contains("${") { &[HOLES] } else { &[] }
}

/// The same, with advice that starts by telling to write these `words`.
fn starts_with(words: NoteId, start: usize, string: &str, also: &[NoteId]) -> Diag {
    let if_told = |sentence: NoteId| match also.contains(&sentence) {
        true => Arg::from(sentence),
        false => Arg::from(""),
    };
    let message = S186 {
        words,
        code: if_told(NoteId::AndTheCodeInHoles),
        escapes: if_told(NoteId::AndItsEscapes),
        quotes: if_told(NoteId::AndItsTripleQuotes),
    };
    diag(message, start..start + string.len(), string)
}

/// The error of `string`, which stands in backticks on one line, and what `laros fix` writes for it.
fn on_one_line(start: usize, string: &str) -> Diag {
    let fixed = format!("\"{}\"", string.trim_matches('`').replace("${", "@{"));
    diag(
        S006 {
            found: string,
            words: NoteId::Backticks,
            right: &fixed,
        },
        start..start + string.len(),
        string,
    )
    .safe(&fixed)
}

/// Every token of the tree that touches `string`, which starts at byte `start`.
fn tokens_at(root: &SyntaxNode, start: usize, string: &str) -> Vec<(SyntaxKind, String)> {
    root.descendants_with_tokens()
        .filter_map(|element| element.into_token())
        .filter(|token| {
            let range = token.text_range();
            usize::from(range.start()) < start + string.len() && start < usize::from(range.end())
        })
        .map(|token| (token.kind(), token.text().to_owned()))
        .collect()
}

/// What's wrong with `string` in the `§` of a place, if anything: it isn't one error and one token, or
/// the tree around it isn't the one around a string that's right.
fn wrong_in(place: (Entry, &str), string: &str, also: &[NoteId]) -> Option<String> {
    let start = place.1.find('§').expect("a place for the string");
    let input = place.1.replace('§', string);
    let tokens = tokens_at(&check(place.0, &input).root(), start, string);
    let one = [(SyntaxKind::BAD_STRING, string.to_owned())];
    if tokens != one {
        return Some(format!("{input:?}\n  not one token: {tokens:?}"));
    }
    differs(place, string, "\"x\"", |start| {
        over_lines(start, string, also)
    })
}

/// Places with `§` where a string stands.
const PLACES: [(Entry, &str); 16] = [
    (Entry::File, "string a = §\nstring b = \"x\"\n"),
    (Entry::File, "string z = \"z\"\r\nstring a = §\r\n"),
    // The file ends with the string.
    (Entry::File, "string z = \"z\"\nstring a = §"),
    (Entry::File, "List<string> a = [\"x\", §, \"y\"]\n"),
    (Entry::File, "List<string> a = [\n  §,\n  \"y\",\n]\n"),
    (
        Entry::File,
        "Map<string, string> a = { \"one\": §, \"two\": \"y\" }\n",
    ),
    (
        Entry::File,
        "function string f(string a = §) { return a }\n",
    ),
    (Entry::Body, "log.info(§, id)\nlog.info(\"x\")\n"),
    (Entry::Body, "log.info(\n  §\n)\nlog.info(\"x\")\n"),
    (Entry::Body, "string a = §.trim()\nlog.info(a)\n"),
    (Entry::Body, "a = b ?? §\nlog.info(a)\n"),
    (Entry::Body, "if (a == §) { log.info(a) }\nlog.info(b)\n"),
    (Entry::Body, "return §\n"),
    (
        Entry::File,
        "component C() {\n  <p>a @{§} b</p>\n  <b>y</b>\n}\n",
    ),
    (
        Entry::File,
        "component C() {\n  <p title=@{§} id=\"a\">x</p>\n  <b>y</b>\n}\n",
    ),
    (
        Entry::File,
        "component C() {\n  <p>@{f(§, 1)}</p>\n  <b>y</b>\n}\n",
    ),
];

const STRINGS: [&str; 8] = [
    "`one\n  two`",
    "`\n  one\n  two\n`",
    "`\n\n`",
    "`one\r\n  two\r\n`",
    "`one ${id}\n  two ${user.name}`",
    // Text that would be errors, a closing bracket or another string if it were read as code.
    "`don't } ) ]\n  \"stop\" <b> // now\n  if else 1a`",
    // What stands before the last backtick looks like code that goes on.
    "`select a,\n  b,\n`",
    "`Dear all:\n  (`",
];

#[test]
fn a_string_over_several_lines_is_one_error_and_one_token_in_every_place() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for place in PLACES {
        for string in STRINGS {
            all += 1;
            wrong.extend(wrong_in(place, string, about_code(string)));
        }
    }
    assert_none(&wrong, all);
}

/// Each backtick below opens a string of its own or closes one, so none is taken by its neighbour.
#[test]
fn each_string_over_several_lines_in_a_list_is_one_error() {
    for (open, close) in [("`one", "  two`"), ("`one,", "  two,`"), ("`", "`")] {
        let string = format!("{open}\n{close}");
        for count in [2, 3, 8, 9, 20] {
            let list = |item: &str| format!("List<string> a = [\n{}]\n", item.repeat(count));
            let input = list(&format!("  {string},\n"));
            let expected: Vec<Diag> = (0..count)
                .map(|nth| {
                    over_lines(
                        at(&input, &format!("  {string},\n"), nth).start + 2,
                        &string,
                        &[],
                    )
                })
                .collect();
            assert_eq!(check(Entry::File, &input).diags, expected, "{input}");
        }
    }
}

#[test]
fn the_tree_of_a_file_with_strings_in_backticks_over_several_lines() {
    let input = concat!(
        "string a = `one ${id}\n",
        "  two`\n",
        "List<string> b = [\"x\", `\n",
        "  y\n",
        "`]\n",
        "component C() {\n",
        "  <p title=@{`one\r\n",
        "    two`}>@{f(`three\n",
        "    four`)}</p>\n",
        "}\n",
        "string c = `five\n",
        "six`",
    );
    let expected = [
        "`one ${id}\n  two`",
        "`\n  y\n`",
        "`one\r\n    two`",
        "`three\n    four`",
        "`five\nsix`",
    ]
    .map(|string| over_lines(at(input, string, 0).start, string, about_code(string)));
    assert_parse(
        "strings_in_backticks_over_several_lines",
        Entry::File,
        input,
        &expected,
    );
}
