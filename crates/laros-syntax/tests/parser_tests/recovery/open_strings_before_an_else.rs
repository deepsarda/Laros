//! A string left open in a block that closes on its line, before the `else` of its `if`:
//! `if (a) { log.info("x) } else {`. "What a broken string swallowed ends at that line too, with no
//! error of its own" (Compiler → 10. The front end → The parser → Recovery, rule 3). So the lines
//! below are the block of that `else`, up to its `}`, in each of the three `if`s: a statement, a
//! value and markup's.

use crate::Entry::{Body, Content, File};
use crate::reads_as::{assert_reads_as_without, lose};
use crate::recovery::open_strings_in_brackets::left_open;
use crate::{Entry, assert_parse, check};

/// Each text with a string left open at the `§` has that one error, and the tree of the text with
/// its quote there, but for the words that the string swallowed: the `else`, and its `if`.
fn assert_goes_on(entry: Entry, texts: &[&str]) {
    for text in texts {
        let broken = text.replace('§', "");
        let before = &text[..text.find('§').expect("a string left open")];
        let [quotes, elses] = ["\"", "else"].map(|word| before.matches(word).count());
        assert_reads_as_without(
            |lines| lose_else(lines, elses),
            entry,
            &broken,
            &text.replace('§', "\""),
            &[],
            &[left_open(&broken, quotes - 1)],
        );
    }
}

/// Takes the `nth` `else` out of an outline, with the `if` and the condition that go on after it.
fn lose_else(lines: &mut Vec<String>, nth: usize) {
    let at = lose(lines, nth, "ELSE_BRANCH else", "else") + 1;
    if lines[at].ends_with(" if") {
        let node = lines[at].trim_start().to_owned();
        lose(&mut lines[at..], 0, &node, "if");
        let depth = |line: &String| line.len() - line.trim_start().len();
        let condition = depth(&lines[at + 1]);
        assert_eq!(lines[at + 1].trim(), "CONDITION");
        let inside = lines[at + 2..]
            .iter()
            .take_while(|line| depth(line) > condition);
        let end = at + 2 + inside.count();
        lines.drain(at + 1..end);
    }
}

#[test]
fn the_block_below_belongs_to_the_else_of_a_statement() {
    assert_goes_on(
        Body,
        &[
            "if (a) { log.info(\"x§) } else {\n  b()\n}\nc()\n",
            "if (a) { log.info(\"x§)} else{\n  b()\n}\nc()\n",
            "if (a) { log.info(\"x§) }  else  {\n  b()\n  d()\n}\nc()\n",
            "if (a) { s = \"x§ } else {\n  b()\n}\nc()\n",
            "if (a) { f([g(\"x§)]) } else {\n  b()\n}\nc()\n",
            "if (a) {\n  d()\n} else if (e) { log.info(\"x§) } else {\n  b()\n}\nc()\n",
            "for (T t of l) {\n  if (a) { log.info(\"x§) } else {\n    b()\n  }\n}\nc()\n",
            "run(() => {\n  if (a) { log.info(\"x§) } else {\n    b()\n  }\n})\nc()\n",
        ],
    );
}

#[test]
fn an_else_with_an_if_of_its_own_goes_on_with_its_block() {
    assert_goes_on(
        Body,
        &[
            "if (a) { log.info(\"x§) } else if (d) {\n  b()\n}\nc()\n",
            "if (a) { log.info(\"x§) } else if (d) {\n  b()\n} else {\n  e()\n}\nc()\n",
            "if (a) { log.info(\"x§) } else if (d) {\n  b()\n} else if (e) { f() }\nc()\n",
        ],
    );
}

#[test]
fn the_block_below_belongs_to_the_else_of_a_value() {
    assert_goes_on(
        Body,
        &[
            "string s = if (a) { g(\"x§) } else {\n  \"y\"\n}\nc()\n",
            "string s = if (a) { \"x§ } else {\n  \"y\"\n}\nc()\n",
            "return if (a) { g(\"x§) } else {\n  \"y\"\n}\n",
            "f(if (a) { g(\"x§) } else {\n  \"y\"\n}, d)\nc()\n",
            "string s = if (a) { g(\"x§) } else if (d) {\n  \"y\"\n} else { \"z\" }\nc()\n",
        ],
    );
}

#[test]
fn the_block_below_belongs_to_the_else_of_markup() {
    assert_goes_on(
        Content,
        &[
            "@if (a) { g(\"x§) } else {\n  <p>b</p>\n}\n<i>c</i>\n",
            "@if (a) { g(\"x§) } else if (d) {\n  <p>b</p>\n}\n<i>c</i>\n",
            "@if (a) { g(\"x§) } else if (d) {\n  <p>b</p>\n} else {\n  <p>e</p>\n}\n<i>c</i>\n",
            "<div>\n  @if (a) { g(\"x§) } else {\n    <p>b</p>\n  }\n</div>\n<i>c</i>\n",
        ],
    );
}

#[test]
fn the_trees_of_an_else_on_the_line_of_a_string_left_open() {
    let input = concat!(
        "component A(boolean a) {\n",
        "  function void f() {\n",
        "    if (a) { log.info(\"x) } else {\n",
        "      b()\n",
        "    }\n",
        "    string s = if (a) { g(\"y) } else {\n",
        "      \"z\"\n",
        "    }\n",
        "  }\n",
        "  <div>\n",
        "    @if (a) { g(\"w) } else {\n",
        "      <p>b</p>\n",
        "    }\n",
        "  </div>\n",
        "  <i>c</i>\n",
        "}\n",
        "record Below { string s }\n",
    );
    assert_parse(
        "strings_left_open_before_an_else",
        File,
        input,
        &[0, 1, 4].map(|nth| left_open(input, nth)),
    );
}

/// With its block whole on the string's line, the `else` is swallowed with it.
#[test]
fn an_else_whose_block_ends_on_the_strings_line_takes_no_line_below() {
    for input in [
        "if (a) { log.info(\"x) } else { b() }\nc()\n",
        "if (a) { log.info(\"x) }\nc()\n",
    ] {
        let checked = check(Body, input);
        assert_eq!(checked.diags, [left_open(input, 0)], "{input:?}");
        let last = checked.root().children().last();
        assert_eq!(
            last.map(|node| node.text().to_string()).as_deref(),
            Some("c()"),
            "{input:?}"
        );
    }
}
