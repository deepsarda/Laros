//! The second parse: an element or block left open, whose content dedents back to its
//! opener's column, is closed there, with one error (Compiler → 10. The front end → The
//! parser → Recovery, rule 4: indentation, as a hint, on a second parse).

use laros_diagnostics::{
    Arg, NoteId,
    messages::{S021, S082},
};

use crate::{Diag, Entry, assert_parse, at, diag};

fn div_never_closed(input: &str, nth: usize) -> Diag {
    diag(S082 { name: "div" }, at(input, "<div", nth), "<div")
}

#[test]
fn an_inner_element_left_open_closes_where_its_sibling_dedents() {
    let input = concat!(
        "component App() {\n",
        "  <div>\n",
        "    <div>\n",
        "      hello\n",
        "    <p>world</p>\n",
        "  </div>\n",
        "}\n",
    );
    assert_parse(
        "indent_inner_div_left_open",
        Entry::File,
        input,
        &[div_never_closed(input, 1)],
    );
}

#[test]
fn an_element_left_open_before_a_crlf_dedent_closes_at_its_line_end() {
    let input = "component C() {\r\n  <div>hi\r\n}\r\n";
    let end = at(input, "hi", 0).end;
    assert_parse(
        "indent_left_open_crlf",
        Entry::File,
        input,
        &[div_never_closed(input, 0).not_safe_over(end..end, "</div>")],
    );
}

#[test]
fn an_element_left_open_with_nothing_after_its_tag_closes_at_its_line_end() {
    let input = "component C() {\n  <div>\n}\n";
    assert_parse(
        "indent_left_open_empty",
        Entry::File,
        input,
        &[div_never_closed(input, 0)],
    );
}

#[test]
fn a_matching_close_tag_at_the_same_indent_needs_no_second_parse() {
    let input = "component C() {\n  <div>\n    hi\n  </div>\n}\n";
    assert_parse("indent_matching_close", Entry::File, input, &[]);
}

#[test]
fn an_element_left_open_before_a_blank_line_closes_before_it() {
    let input = "component C() {\n  <div>\n    hi\n\n}\n";
    assert_parse(
        "indent_left_open_blank_line",
        Entry::File,
        input,
        &[div_never_closed(input, 0)],
    );
}

#[test]
fn an_element_left_open_after_a_comment_keeps_the_comment_inside() {
    let input = "component C() {\n  <div><!-- note -->hi\n}\n";
    let end = at(input, "hi", 0).end;
    assert_parse(
        "indent_left_open_after_comment",
        Entry::File,
        input,
        &[div_never_closed(input, 0).not_safe_over(end..end, "</div>")],
    );
}

fn brace_never_closed(input: &str, nth: usize, fix: impl Into<Arg>) -> Diag {
    diag(
        S021 {
            open: "{",
            close: fix,
        },
        at(input, "{", nth),
        "{",
    )
}

/// The spec's own case, with its indentation written in tabs: a tab counts as one step, so the
/// `<button>` line stands at the `if`'s step and ends it, with one error at the `if`'s `{`.
#[test]
fn an_if_left_open_closes_where_a_tab_indented_sibling_dedents() {
    let input =
        "component C(boolean open) {\n\tif (open) {\n\t\t<p>a</p>\n\t<button>Buy</button>\n}\n";
    let checked = assert_parse(
        "indent_if_left_open_tabs",
        Entry::File,
        input,
        &[brace_never_closed(input, 1, NoteId::CloseBlock)],
    );
    assert_eq!(checked.count(laros_syntax::SyntaxKind::IF_STMT), 1);
}

/// The same with four-space steps, as wide as the file's first indented line.
#[test]
fn an_if_left_open_closes_where_a_four_space_indented_sibling_dedents() {
    let input = concat!(
        "component C(boolean open) {\n",
        "    if (open) {\n",
        "        <p>a</p>\n",
        "    <button>Buy</button>\n",
        "}\n",
    );
    assert_parse(
        "indent_if_left_open_four_spaces",
        Entry::File,
        input,
        &[brace_never_closed(input, 1, NoteId::CloseBlock)],
    );
}

/// A `match`'s `{` is an opening like any other. Its arms' list closes at the function's `}`,
/// at column 0, below an opening line at column 2, so it is a suspect; the second parse ends
/// it before `number z = 2`, the first line back at its column, with one error at its `{`.
/// The two lines below then read as the function's statements.
#[test]
fn a_match_left_open_closes_where_the_next_statement_dedents() {
    let input = concat!(
        "function number f(number n) {\n",
        "  number y = match (n) {\n",
        "    0 => 1\n",
        "  number z = 2\n",
        "  return y\n",
        "}\n",
    );
    assert_parse(
        "indent_match_left_open",
        Entry::File,
        input,
        &[brace_never_closed(input, 1, NoteId::Quoted.with(["}"]))],
    );
}

/// A record left open at the end of the file is a suspect; the second parse ends it before
/// the next line at its column, `record Post {`, which then parses as a record of its own.
#[test]
fn a_record_left_open_closes_before_the_next_declaration_at_its_column() {
    let input = "record User {\n  string name\nrecord Post {\n  string title\n}\n";
    let checked = assert_parse(
        "indent_record_left_open",
        Entry::File,
        input,
        &[brace_never_closed(input, 0, NoteId::Quoted.with(["}"]))],
    );
    assert_eq!(checked.count(laros_syntax::SyntaxKind::RECORD_DECL), 2);
}

/// A markup `@for`'s block is code, and its `}` left out lets the first parse read `</ul>` as
/// code and close the block with the component's `}`. The block is a suspect; the second parse
/// ends it before `</ul>`, the first line left of its column, and `</ul>` closes the list.
#[test]
fn a_markup_for_left_open_closes_before_the_closing_tag_of_its_element() {
    let input = concat!(
        "component C(List<number> xs) {\n",
        "  <ul>\n",
        "    @for (number x of xs; key x) {\n",
        "      <li>a</li>\n",
        "  </ul>\n",
        "}\n",
    );
    assert_parse(
        "indent_markup_for_left_open",
        Entry::File,
        input,
        &[brace_never_closed(input, 1, NoteId::CloseBlock)],
    );
}

/// A `}` further left than a suspect is its parent's, as its indentation shows: the `if` ends
/// before it, with the error at the `if`'s `{`, and the `}` closes the function (rule 4's own
/// case).
#[test]
fn a_brace_left_of_an_inner_block_closes_the_outer_one() {
    let input = "function void f() {\n  if (a) {\n    g()\n}\n";
    let checked = assert_parse(
        "indent_brace_left_of_an_inner_block",
        Entry::File,
        input,
        &[brace_never_closed(input, 1, NoteId::CloseBlock)],
    );
    assert_eq!(checked.count(laros_syntax::SyntaxKind::IF_STMT), 1);
    assert_eq!(checked.count(laros_syntax::SyntaxKind::ERROR), 0);
}

/// The same in a component, with markup in the `if`.
#[test]
fn a_brace_left_of_an_if_with_markup_closes_the_component() {
    let input = "component C(boolean open) {\n  if (open) {\n    <p>a</p>\n}\n";
    assert_parse(
        "indent_brace_left_of_an_if_with_markup",
        Entry::File,
        input,
        &[brace_never_closed(input, 1, NoteId::CloseBlock)],
    );
}

/// Each element of `checked`, by its tag's name, and whether an `if` holds it.
fn elements_in_an_if(checked: &crate::Checked) -> Vec<(String, bool)> {
    use laros_syntax::SyntaxKind;
    checked
        .root()
        .descendants()
        .filter(|node| node.kind() == SyntaxKind::ELEMENT)
        .map(|element| {
            let name = element
                .descendants_with_tokens()
                .filter_map(|e| e.into_token())
                .find(|token| token.kind() == SyntaxKind::TAG_NAME)
                .map(|token| token.text().to_owned())
                .unwrap_or_default();
            let in_if = element
                .ancestors()
                .any(|node| node.kind() == SyntaxKind::IF_STMT);
            (name, in_if)
        })
        .collect()
}

/// The spec's Price case (rule 4) in a file whose first indented line is an import's name, four
/// spaces in, while the component steps by two. The indentation is still only a hint about
/// where the person meant the `if` to end: the `<button>` line stands at the `if`'s own column,
/// so the `if` ends before it, with one error at its `{`, the `<p>` stays in the `if`, and the
/// button is the component's, which closes at its own `}`.
#[test]
fn the_price_case_after_an_import_indented_deeper_than_its_body() {
    let input = concat!(
        "import {\n",
        "    a\n",
        "} from \"./x\"\n",
        "\n",
        "component Price(Product p) {\n",
        "  if (open) {\n",
        "    <p>@{p.price}</p>\n",
        "  <button>Buy</button>\n",
        "}\n",
    );
    let checked = assert_parse(
        "indent_price_case_after_a_deep_import",
        Entry::File,
        input,
        &[brace_never_closed(input, 2, NoteId::CloseBlock)],
    );
    assert_eq!(
        elements_in_an_if(&checked),
        [(String::from("p"), true), (String::from("button"), false)]
    );
}

/// The Price case after a function whose parameters go on in a line set far in, under the
/// first: a continuation line, the file's first indented line, is no indentation step, so it
/// changes nothing about where the `if` ends.
#[test]
fn the_price_case_after_an_aligned_continuation_line() {
    let input = concat!(
        "function number t(number a,\n",
        "                      number b) {\n",
        "  return a + b\n",
        "}\n",
        "\n",
        "component Price(Product p) {\n",
        "  if (open) {\n",
        "    <p>@{p.price}</p>\n",
        "  <button>Buy</button>\n",
        "}\n",
    );
    let checked = assert_parse(
        "indent_price_case_after_an_aligned_line",
        Entry::File,
        input,
        &[brace_never_closed(input, 2, NoteId::CloseBlock)],
    );
    assert_eq!(
        elements_in_an_if(&checked),
        [(String::from("p"), true), (String::from("button"), false)]
    );
}
