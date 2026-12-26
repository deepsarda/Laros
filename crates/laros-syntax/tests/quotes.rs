//! A quote of a file's code, as a message prints it: "from the tree with its trivia left out, so a
//! comment or a line break inside the quoted code never reaches the message" (Compiler → 12.
//! Diagnostics → From one diagnostic to the terminal, the editor and --json, step 1). A parse
//! quotes one range by walking its tree, and a [`TokenList`] many by looking each up, so the two
//! are compared over every range of texts with something of each kind in them.

use std::sync::Arc;

use laros_base::{FilePath, TextRange, TextSize};
use laros_diagnostics::{Anchor, Arg, MessageLine, ShownCode, Source};
use laros_syntax::{Parse, TextSource, TokenList, parse_file};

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

fn anchor(range: TextRange) -> Anchor {
    Anchor::Syntax {
        file: file(),
        range,
    }
}

fn quoted_by_parse(parse: &Parse, range: TextRange) -> Option<ShownCode> {
    parse.quote(&anchor(range), MessageLine::First)
}

fn quoted_by_list(list: &TokenList, range: TextRange) -> Option<ShownCode> {
    list.quote(range, MessageLine::First)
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
        "string s = \"名é😀 @{n + 1} b\"\n",
        "x = \"left open)\nf()\n",
        "x = \"a @{b +\nc()\n",
        "<p a=\"b @{c}\">d é  e</p>\n",
        "x 名 = `a` ))\n",
        "\t \r\n<!-- a -->\n",
    ] {
        let (parse, list) = parse_and_list(text);
        for start in 0..=text.len() + 4 {
            for end in start..=text.len() + 4 {
                let at = range(start, end);
                let quote = quoted_by_list(&list, at);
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
        let quote = quoted_by_list(&list, at);
        assert_eq!(quote, quoted_by_parse(&parse, at), "{at:?}");
        quote.expect("in the text")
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
    assert_eq!(up_to(end, end), "");
    assert_eq!(quoted_by_list(&list, range(end, end + 1)), None);
    assert_eq!(quoted_by_list(&list, range(end + 1, end + 1)), None);
}

/// Characters of one to four bytes, spaces and line breaks of both kinds, comments, and escapes,
/// so that a quote can stop at each.
fn longer_than_a_quote() -> String {
    let line = "x = f(名é😀 a, <!-- one\n two --> \"b\\u{1F600} c\",\r\n    1)\n";
    line.repeat(4)
}

/// Both stop at the same place, and there are two reasons for a `…` at the end. "Any other quote stops after
/// 100 characters and ends with `…`". And a `…` stands for a line break in the code, "from its first line break
/// to its last" (steps 1 and 4), so a quote ends with one where nothing but blanks follows that break. Only a
/// range inside one comment or between two tokens has a break to show: from any other it's left out.
#[test]
fn a_token_list_cuts_every_long_quote_as_the_parse_does() {
    let text = longer_than_a_quote();
    let (parse, list) = parse_and_list(&text);
    let (mut after_100, mut at_a_break) = (0, 0);
    for start in 0..text.len() {
        for end in start..=text.len() {
            let at = range(start, end);
            let quote = quoted_by_list(&list, at);
            assert_eq!(quote, quoted_by_parse(&parse, at), "{at:?}");
            let quote = Arg::Quote(anchor(at)).print(&parse, MessageLine::First);
            let Some(shown) = quote.strip_suffix('…') else {
                assert!(quote.chars().count() <= 100, "{at:?}: {quote:?}");
                continue;
            };
            if shown.chars().count() == 100 {
                after_100 += 1;
                continue;
            }
            let (first_line, below) = text[start..end]
                .split_once(['\r', '\n'])
                .unwrap_or_else(|| panic!("{at:?} has no line break: {quote:?}"));
            assert_eq!(shown, first_line, "{at:?}");
            assert_eq!(below.trim_start(), "", "{at:?}: {quote:?}");
            at_a_break += 1;
        }
    }
    // Both are counted, so that neither kind can disappear unseen. Each of the text's four lines has 22 of
    // the second: 18 inside its comment, 3 at the `\r\n` and 1 at the `\n`.
    assert_eq!((after_100, at_a_break), (896, 4 * 22));
}

/// A quote is the code as it's written, up to the end of its range or the 100th character. (The
/// code here has no space between two tokens, so none is left out at a range's end.)
#[test]
fn a_cut_quote_is_the_start_of_the_whole_code() {
    let code = format!("f({},\"{}\")", "名".repeat(60), "é b ".repeat(20));
    let text = format!("x = {code}\n");
    let (parse, list) = parse_and_list(&text);
    let start = "x = ".len();
    let ends = code.char_indices().map(|(at, ch)| at + ch.len_utf8());
    for (chars, end) in (1..).zip(ends) {
        let at = range(start, start + end);
        let expected = match code.char_indices().nth(100) {
            Some((cut, _)) if chars > 100 => format!("{}…", &code[..cut]),
            _ => code[..end].to_owned(),
        };
        let quote = quoted_by_list(&list, at);
        assert_eq!(quote, quoted_by_parse(&parse, at), "{chars}");
        assert_eq!(quote.expect("in the text"), expected.as_str(), "{chars}");
    }
}

/// White space and comments after the 100th character are no code, so nothing is cut.
#[test]
fn only_code_is_left_out_of_a_quote_never_what_stands_after_it() {
    let name = "a".repeat(100);
    let text = format!("{name}   <!-- {name} -->\n  b\n");
    let (parse, list) = parse_and_list(&text);
    let code_end = text.find('b').expect("in the text");
    for end in name.len()..=code_end {
        // Inside the comment too, the range holds more than one token's text.
        let at = range(0, end);
        let quote = quoted_by_list(&list, at);
        assert_eq!(quote, quoted_by_parse(&parse, at), "{at:?}");
        assert_eq!(quote.expect("in the text"), name.as_str(), "{at:?}");
    }
    let at = range(0, code_end + 1);
    let quote = quoted_by_list(&list, at);
    assert_eq!(quote, quoted_by_parse(&parse, at));
    assert_eq!(quote.expect("in the text"), format!("{name}…").as_str());
}

/// A text with no tree, like a content file's, is quoted as it's written, line breaks and all, and
/// stops at the same place.
#[test]
fn a_text_with_no_tree_is_cut_after_100_characters_as_written() {
    let file = file();
    for piece in ["a", "名", "😀", "a \r\n\t<!-- b -->"] {
        let text = piece.repeat(150);
        let source = TextSource::new(&file, &text);
        let ends = text.char_indices().map(|(at, ch)| at + ch.len_utf8());
        for (chars, end) in (1..).zip(ends) {
            let expected = match text.char_indices().nth(100) {
                Some((cut, _)) if chars > 100 => format!("{}…", &text[..cut]),
                _ => text[..end].to_owned(),
            };
            let range = range(0, end);
            for anchor in [
                Anchor::Text {
                    file: file.clone(),
                    range,
                },
                Anchor::Syntax {
                    file: file.clone(),
                    range,
                },
            ] {
                let quote = source.quote(&anchor, MessageLine::First);
                assert_eq!(quote.expect("in the text"), expected.as_str(), "{chars}");
            }
        }
    }
}
