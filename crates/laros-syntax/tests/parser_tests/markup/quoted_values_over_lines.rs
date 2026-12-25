//! "A value in quotes may span lines, as an SVG path or a long `class` does, and its line breaks are
//! part of it" (Language specification → Markup → Attributes). So such a value is one text, line
//! breaks and all, and its tag reads as it does on one line. The `"` that closes it may be followed
//! by white space, `/>`, `>` or the end of the file. One that's never closed is
//! `quoted_values_left_open`'s.

use laros_diagnostics::{NoteId, messages::S021};

use super::SKIPPED_TAGS;
use super::braces_in_text::{bare, unmark};
use crate::around::assert_none;
use crate::reads_as::without_trivia;
use crate::recovery::{mistakes, one_for_each_line};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// What a value holds, with `¶` for each line break.
const VALUES: [&str; 42] = [
    "M12 2¶      L2 7¶      l10 5",
    "¶    flex items-center¶    gap-2¶  ",
    "a.png 1x,¶    b.png 2x",
    "a¶b",
    "¶",
    "a ¶",
    // Holes, and the quotes their code holds, before and after a break.
    "a @{b}¶ c",
    "a¶@{b}¶@{c}",
    "a @{f(\"d\", \" e\")}¶ c",
    "a¶ @{if (b) \"c\" else \"\"} d",
    // A hole's code is no part of the text, so its strings don't close the value.
    "a¶ @{f(\" b\")} c",
    // An element's text is no code: what opens or closes something there does nothing here.
    "a¶@{<i class=\"c\">c // b</i>}",
    "a¶@{<i>http://x</i>} d",
    "a¶@{<i>5\" b</i>} d",
    "a¶@{<i>\\} b</i>} d",
    "a¶@{<i>\\{ b</i>} d",
    "a¶@{<i>/* b</i>} d",
    "a¶@{<i title=\"} // b\">c</i>} d",
    "a¶@{<i>b\" @{f(\"}\")} \\} // c</i>} d",
    "a¶@{<i>b<br>5\" <img alt=\"}\" /> \\} c</i>} d",
    "a¶@{if (b) { <i>c // d</i> } else { <b>5\"</b> }} d",
    "a¶@{<i>@if (b) { <b>c \\}</b> } else { <u>5\"</u> } \\} d</i>} e",
    "@{<i>c // b</i>}¶@{<i>5\" b</i>}",
    // So is that of one after a header's `)`, an `else` or a `=>`, and in an argument.
    "a¶@{if (b) <i>c // d\"</i> else <b>5\"</b>} d",
    "a¶@{if (b) <i>\\} c // d\"</i> else \"e\"} f",
    "a¶@{if (b) \"c\" else <i>\\} d // e\"</i>} f",
    "a¶@{if (b) <i>c // \"</i> else if (d) <i>\\} e // \"</i> else <b>\\} \"</b>} f",
    "a¶@{if (f(b)) <i>\\} c // d\"</i> else \"e\"} f",
    "a¶@{f(() => <i>\\} c // d\"</i>)} e",
    "a¶@{f((T b) => <i>\\} c // d\"</i>, \"g\")} e",
    "a¶@{match (b) { 1 => <i>\\} c // d\"</i>; _ => \"e\" }} f",
    "a¶@{f(<i>\\} c // d\"</i>, \"b\")} e",
    "a¶@{f(\"b\", <i>\\} c // d\"</i>)} e",
    "a¶@{f(b: <i>\\} c // d\"</i>)} e",
    "a¶@{[<i>\\} c // d\"</i>, \"b\"]} e",
    "a¶@{b ?? <i>\\} c // d\"</i>} e",
    // After a value's `)`, a `<` compares.
    "a¶@{if ((b) <c) \"d\" else \"e\"} f",
    "a¶@{f((b) <c, \"d\")} e",
    // What would end a tag or open a comment in code is text here.
    "a > b¶ </p> <i> /> c // d",
    "a\\@{b¶} c¶{ d, e }\\\\¶\\",
    "/search?q=¶",
    "a¶b=",
];

const LINE_BREAKS: [&str; 5] = ["\n", "\r\n", "\n\n", "\r\n  \r\n", " \n\t"];

/// Texts with `§` for the value, which is followed by each character that may follow one.
const TAGS: [(Entry, &str); 9] = [
    (Entry::Content, "<p class=\"§\">x</p>\n<i>z</i>\n"),
    (Entry::Content, "<p class=\"§\" id=\"c\">x</p>\n<i>z</i>\n"),
    (
        Entry::Content,
        "<p class=\"§\"\n  id=\"c\"\n>x</p>\n<i>z</i>\n",
    ),
    (Entry::Content, "<p class=\"§\"\tid=\"§\">x</p>\n<i>z</i>\n"),
    (Entry::Content, "<path d=\"§\" />\n<i>z</i>\n"),
    (Entry::Content, "<path d=\"§\"/>\n<i>z</i>\n"),
    (Entry::Content, "<img alt=\"§\">\n<i>z</i>\n"),
    (
        Entry::File,
        "component C() {\n  <Card label=\"§\" open />\n  string s = \"b\"\n}\nrecord Below { string s }\n",
    ),
    (Entry::Body, "x = f(<b title=\"§\">y</b>, \"c\")\nz = 1\n"),
];

/// The tree of a text whose value holds `¶` as a character, as it's printed with a line break there.
/// Every other line break of the text stays as it is.
fn with_breaks(tree: &[String], line_break: &str) -> Vec<String> {
    let printed = format!("{line_break:?}");
    let printed = printed.trim_matches('"');
    tree.iter().map(|line| line.replace('¶', printed)).collect()
}

#[test]
fn a_value_over_lines_reads_as_it_does_on_one_line() {
    let mut wrong = Vec::new();
    for (entry, tag) in TAGS {
        for value in VALUES {
            let on_one_line = check(entry, &tag.replace('§', value));
            assert_eq!(on_one_line.diags, [], "{value:?} in {tag:?}");
            let on_one_line = without_trivia(&on_one_line.root());
            for line_break in LINE_BREAKS {
                let input = tag.replace('§', &value.replace('¶', line_break));
                let checked = check(entry, &input);
                let meant = with_breaks(&on_one_line, line_break);
                if !checked.diags.is_empty() || without_trivia(&checked.root()) != meant {
                    wrong.push(format!("{input:?}\n  {:?}", checked.diags));
                }
            }
        }
    }
    let all = TAGS.len() * VALUES.len() * LINE_BREAKS.len();
    assert!(
        wrong.is_empty(),
        "{} of {all}:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// A bare brace in an element's text is a mistake of its own (Markup → Text, rule 1), and closes nothing
/// of the value around it. Where two such values share a line, it shows the brace of the first.
#[test]
fn a_bare_brace_in_an_element_in_a_value_over_lines_is_its_only_mistake() {
    let values = [
        "a¶@{<i>«}» b</i>} d",
        "a¶@{<i>«{» b</i>} d",
        "a¶@{<i>b\" @{f(\"}\")} «}» // c</i>} d",
        "a¶@{<i>@if (b) { <b>c «}»</b> } else { <u>5\"</u> } d</i>} e",
        "a¶@{if (b) <i>«}» c // d\"</i> else \"e\"} f",
        "a¶@{if (b) \"c\" else <i>«}» d // e\"</i>} f",
        "a¶@{f(() => <i>«}» c // d\"</i>)} e",
        "a¶@{match (b) { 1 => <i>«}» c // d\"</i>; _ => \"e\" }} f",
        "a¶@{[<i>«}» c // d\"</i>, \"b\"]} e",
    ];
    let mut wrong = Vec::new();
    for (entry, tag) in TAGS {
        for value in values {
            let read = |line_break: &str| {
                let value = value.replace('¶', line_break);
                let (input, marks) = unmark(&tag.replace('§', &value));
                let expected: Vec<Diag> = marks.into_iter().map(|at| bare(&input, at)).collect();
                let checked = check(entry, &input);
                assert_eq!(mistakes(&checked), expected, "{input:?}");
                let shown = one_for_each_line(&input, expected);
                assert_eq!(checked.diags, shown, "{input:?}");
                without_trivia(&checked.root())
            };
            let on_one_line = read("¶");
            for line_break in LINE_BREAKS {
                if read(line_break) != with_breaks(&on_one_line, line_break) {
                    wrong.push(format!("{value:?} with {line_break:?} in {tag:?}"));
                }
            }
        }
    }
    assert_none(&wrong, TAGS.len() * values.len() * LINE_BREAKS.len());
}

/// So does one in a tag that broken code skips, whose brackets are text on every line of it.
#[test]
fn a_value_over_lines_in_skipped_code_is_skipped_as_on_one_line() {
    for (entry, text) in SKIPPED_TAGS {
        for value in VALUES {
            let read = |line_break: &str| {
                let value = format!("{value}) ] }}{line_break}x").replace('¶', line_break);
                let tag = format!("<b title=\"{value}\">c</b>");
                let input = text.replace('§', &tag);
                let checked = check(entry, &input);
                let [error] = &checked.diags[..] else {
                    panic!("{input:?}: {:?}", checked.diags);
                };
                (
                    error.code,
                    error.text.clone(),
                    without_trivia(&checked.root()),
                )
            };
            let (code, reported, tree) = read("¶");
            for line_break in LINE_BREAKS {
                let meant = (
                    code,
                    reported.replace('¶', line_break),
                    with_breaks(&tree, line_break),
                );
                assert_eq!(read(line_break), meant, "{value:?} over lines in {text:?}");
            }
        }
    }
}

#[test]
fn an_svg_path_a_class_and_a_srcset_over_lines_are_one_text_each() {
    let svg = concat!(
        "component Logo() {\n",
        "  <svg viewBox=\"0 0 24 24\">\n",
        "    <path d=\"M12 2\n",
        "      L2 7\n",
        "      l10 5\" />\n",
        "  </svg>\n",
        "}\n",
    );
    assert_parse("an_svg_path_over_lines", Entry::File, svg, &[]);

    let card = concat!(
        "component Card() {\n",
        "  <div\n",
        "    class=\"\n",
        "      flex items-center\n",
        "\n",
        "      gap-2\n",
        "    \"\n",
        "    id=\"x\"\n",
        "  >\n",
        "    <p>a</p>\n",
        "  </div>\n",
        "}\n",
    );
    assert_parse("a_class_over_lines", Entry::File, card, &[]);

    let image = "<img srcset=\"a.png 1x,\r\n    b.png 2x\" alt=\"x\">\r\n<p>a</p>\r\n";
    assert_parse("a_srcset_over_crlf_lines", Entry::Content, image, &[]);
}

#[test]
fn a_value_over_lines_holds_its_insertions_and_their_quotes() {
    let input = concat!(
        "<p class=\"a @{b}\n",
        "  @{if (c) \"d\" else \"\"} e\n",
        "  @{f(\" g\")}\" id=\"h\">x</p>\n",
        "<i>y</i>\n",
    );
    assert_parse(
        "insertions_in_a_value_over_lines",
        Entry::Content,
        input,
        &[],
    );
}

/// "Text inside a tag is plain text" (Language specification → Markup → Text), in an insertion too.
#[test]
fn the_text_of_an_element_in_an_insertion_ends_nothing_of_the_value_over_lines() {
    for (name, element) in [
        ("two_slashes", "<i class=\"c\">c // b</i>"),
        ("a_url", "<i class=\"c\">http://x</i>"),
        ("a_quote", "<i class=\"c\">5\" b</i>"),
        ("a_brace", "<i class=\"c\">c \\} b</i>"),
    ] {
        let input = format!("<p title=\"a\n@{{{element}}}\">b</p>\n");
        let snapshot = format!("{name}_in_an_element_in_a_value_over_lines");
        assert_parse(&snapshot, Entry::Content, &input, &[]);
    }
}

/// The value is whole, so what's missing is the end of its tag.
#[test]
fn a_value_over_lines_closed_at_the_end_of_the_file_leaves_only_its_tag_open() {
    let input = "<p class=\"a\n  b\"";
    assert_parse(
        "a_value_over_lines_at_the_end_of_the_file",
        Entry::Content,
        input,
        &[diag(
            S021 {
                open: "<p",
                close: NoteId::CloseStartTag,
            },
            at(input, "<", 0),
            "<",
        )],
    );
}

/// "On the value's own line, it closes the value: `class="a"id="b"` is two attributes", and "in
/// `href="/search?q="` it closes", since white space, `/>` or `>` comes after it.
#[test]
fn the_next_quote_on_the_values_own_line_closes_it() {
    let input = concat!(
        "<p class=\"a\"id=\"b\">y</p>\n",
        "<p title=\"a=b\"id=\"@{c}\"class=\"d\">y</p>\n",
        "<a href=\"/search?q=\">x</a>\n",
        "<a href=\"/search?q=\" id=\"b\">x</a>\n",
        "<a href=\"/search?q=\"/>\n",
        "<a href=\"/search?q=@{b}&c=\"\n  id=\"\">x</a>\n",
        "<Card label=\"\"open title=\"\"/>\n",
    );
    assert_parse(
        "values_closed_on_their_own_line",
        Entry::Content,
        input,
        &[],
    );
}
