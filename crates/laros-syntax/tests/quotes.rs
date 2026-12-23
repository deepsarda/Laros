//! A quote of a file's code, as a message prints it: "from the tree with its trivia left out, so a
//! comment or a line break inside the quoted code never reaches the message" (Compiler → 12.
//! Diagnostics → From one diagnostic to the terminal, the editor and --json, step 1). A parse
//! quotes one range by walking its tree, and a [`TokenList`] many by looking each up, so the two
//! are compared over every range of texts with something of each kind in them.

use std::sync::Arc;

use laros_base::{FilePath, TextRange, TextSize};
use laros_diagnostics::{Anchor, Source};
use laros_syntax::{Parse, TokenList, parse_file};

fn file() -> FilePath {
    FilePath::new("lib/a.lr").expect("a valid path")
}

fn parse_and_list(text: &str) -> (Parse, TokenList) {
    let parse = parse_file(&file(), text);
    let list = TokenList::new(&parse, Arc::from(text));
    (parse, list)
}

fn range(start: usize, end: usize) -> TextRange {
    let size = |at: usize| TextSize::try_from(at).expect("a short text");
    TextRange::new(size(start), size(end))
}

fn quoted_by_parse(parse: &Parse, range: TextRange) -> Option<String> {
    parse.quote(&Anchor::Syntax {
        file: file(),
        range,
    })
}

/// Every range up to four bytes past the end, the empty ones and those that cut a character in
/// two included.
#[test]
fn a_token_list_quotes_every_range_as_the_parse_does_and_none_past_the_end() {
    for text in [
        "",
        " ",
        "\n",
        "\u{feff}",
        "\u{feff}number n = 1\n",
        "f(a,\r\n  b)\r\n",
        "x = a + <!-- one\n two --> b\n",
        "x = a // js\ny = b\n",
        "x = a <!-- left open\ny = b\n",
        "string s = \"名é😀 ${n + 1} b\"\n",
        "x = \"left open)\nf()\n",
        "x = \"a ${b +\nc()\n",
        "<p a=\"b @{c}\">d é  e</p>\n",
        "x 名 = `a` ))\n",
        "\t \r\n<!-- a -->\n",
    ] {
        let (parse, list) = parse_and_list(text);
        for start in 0..=text.len() + 4 {
            for end in start..=text.len() + 4 {
                let at = range(start, end);
                let quote = list.quote(at);
                assert_eq!(quote, quoted_by_parse(&parse, at), "{at:?} of {text:?}");
                assert_eq!(quote.is_some(), end <= text.len(), "{at:?} of {text:?}");
            }
        }
    }
}

/// What both print: the code from the first token to the last, with one space where any white
/// space stands between two, and nothing for a comment.
#[test]
fn both_print_code_with_its_trivia_left_out() {
    let text = concat!(
        "\u{feff}x = f(<!-- one -->a,\r\n",
        "    \"名 b\" <!-- two --> , // three\n",
        "    <!-- four\n",
        "    five --> c)\n",
    );
    let (parse, list) = parse_and_list(text);
    let find = |needle: &str| text.find(needle).expect("in the text");
    let up_to = |from: usize, to: usize| {
        let at = range(from, to);
        assert_eq!(list.quote(at), quoted_by_parse(&parse, at), "{at:?}");
        list.quote(at).expect("in the text")
    };
    let end = text.len();
    let call = find("f(");
    assert_eq!(up_to(call, end - 1), "f(a, \"名 b\" , c)");
    // White space and comments around the code are no part of it.
    assert_eq!(up_to(0, end), "x = f(a, \"名 b\" , c)");
    assert_eq!(up_to(find("a,"), find("    \"")), "a,");
    // Inside one token, or one piece of trivia, it's that text.
    assert_eq!(up_to(find("名"), find("b\"")), "名 ");
    assert_eq!(up_to(find("four"), find("four") + 4), "four");
    assert_eq!(up_to(find("four"), find("five")), "four\n    ");
    // Part of a character is no text.
    assert_eq!(up_to(find("名") + 1, find("名") + 2), "");
    assert_eq!(up_to(call, call), "");
    assert_eq!(list.quote(range(end, end)), Some(String::new()));
    assert_eq!(list.quote(range(end, end + 1)), None);
    assert_eq!(list.quote(range(end + 1, end + 1)), None);
}
