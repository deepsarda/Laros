//! A `"""` string that is a pattern, or part of one. It's laid out as any `"""` string is
//! (Language specification → Lexical structure → Literals → Multi-line strings, rules 1 to 4): the
//! opening `"""` ends its line, the closing one starts its line, and the lines share their
//! indentation, all tabs or all spaces. A mistake there is one error at the string, and a string
//! laid out well is the text its lines hold.

use std::ops::Range;

use laros_diagnostics::Code;
use laros_hir::{BodyOwner, Literal, Pat, lower_body, lower_item_tree};
use laros_syntax::parse_file;

use crate::{fp, render_diag_fix, render_diag_message};

/// One error: its code, its place and the text there, its message and its fix.
#[derive(Debug, PartialEq)]
struct LayoutError {
    code: Code,
    at: Range<usize>,
    text: String,
    message: String,
    fix: String,
}

/// The errors of lowering a function whose one statement is a `match` with `arms`, in the order
/// lowering gives them, and the function's whole pattern arena. The file has no syntax error.
fn lowered(arms: &str) -> (String, Vec<LayoutError>, Vec<Pat>) {
    let src = format!("function number f(string? a) {{\n  match (a) {{\n{arms}  }}\n}}\n");
    let path = fp("lib/a.lr");
    let parsed = parse_file(&path, src.as_str());
    assert_eq!(parsed.errors(), &[], "{src}");
    let root = parsed.syntax();
    let (tree, map) = lower_item_tree(&path, &root);
    let decl = map.item_ptr(&tree.items[0].key).unwrap().to_node(&root);
    let (body, places) = lower_body(&BodyOwner::cast(decl).expect("a declaration"));
    let errors = body.diagnostics.iter().map(|error| {
        let range = places.node_range(&root, error.node).expect("a place");
        LayoutError {
            code: error.code,
            at: usize::from(range.start())..usize::from(range.end()),
            text: src[range].to_owned(),
            message: render_diag_message(error.code, &error.args),
            fix: render_diag_fix(error.code, &error.args),
        }
    });
    let errors = errors.collect();
    let pats = body.pats.iter().map(|(_, pat)| pat.clone()).collect();
    (src, errors, pats)
}

/// The error at `string`, which stands once in `src`.
fn at_string(src: &str, string: &str, code: Code, message: &str, fix: &str) -> LayoutError {
    let mut places = src.match_indices(string).map(|(at, _)| at);
    let start = places.next().expect("the string is in the source");
    assert_eq!(places.next(), None, "{string} stands twice in {src}");
    LayoutError {
        code,
        at: start..start + string.len(),
        text: string.to_owned(),
        message: message.to_owned(),
        fix: fix.to_owned(),
    }
}

fn text_after_the_opening(src: &str, string: &str) -> LayoutError {
    at_string(
        src,
        string,
        Code::S030,
        "text follows the opening \"\"\" on its line, and a \"\"\" string starts on the next line",
        "Move the text to the line below the \"\"\".",
    )
}

fn text_before_the_closing(src: &str, string: &str) -> LayoutError {
    at_string(
        src,
        string,
        Code::S063,
        "text precedes the closing \"\"\" on its line, and a \"\"\" closing delimiter starts its line",
        "Put the closing \"\"\" on its own line.",
    )
}

fn indented_both_ways(src: &str, string: &str, message: &str) -> LayoutError {
    at_string(
        src,
        string,
        Code::S064,
        message,
        "Indent every line of the string the same way: all tabs, or all spaces.",
    )
}

#[test]
fn text_beside_either_delimiter_of_a_pattern_is_one_error_at_the_string() {
    let (src, errors, _) = lowered(concat!(
        "    \"\"\"x\"\"\" => 1\n",
        "    \"\"\"y\n    z\n    \"\"\" => 2\n",
        "    \"\"\"\n    w\"\"\" => 3\n",
        "    _ => 4\n",
    ));
    assert_eq!(
        errors,
        [
            text_after_the_opening(&src, "\"\"\"x\"\"\""),
            text_after_the_opening(&src, "\"\"\"y\n    z\n    \"\"\""),
            text_before_the_closing(&src, "\"\"\"\n    w\"\"\""),
        ]
    );
}

/// "If one line starts with a tab where another starts with spaces, that's a compile error" (rule
/// 4). The closing line counts too (rule 2), and the message counts the string's own lines.
#[test]
fn a_pattern_indented_with_tabs_and_spaces_is_one_error_at_the_string() {
    let (src, errors, _) = lowered(concat!(
        "    \"\"\"\n\t\tx\n    y\n\t\t\"\"\" => 1\n",
        "    \"\"\"\n    z\n\t\t\"\"\" => 2\n",
        "    _ => 3\n",
    ));
    assert_eq!(
        errors,
        [
            indented_both_ways(
                &src,
                "\"\"\"\n\t\tx\n    y\n\t\t\"\"\"",
                "line 3 of this string is indented with spaces, and line 2 with a tab, so they share no indentation",
            ),
            indented_both_ways(
                &src,
                "\"\"\"\n    z\n\t\t\"\"\"",
                "line 3 of this string is indented with a tab, and line 2 with spaces, so they share no indentation",
            ),
        ]
    );
}

/// Each string has the error, wherever in the pattern it stands: alternatives, and a case's
/// value.
#[test]
fn each_string_of_a_pattern_has_an_error_of_its_own() {
    let (src, errors, _) = lowered(concat!(
        "    \"\"\"a\"\"\" | Some(\"\"\"b\"\"\") | \"c\" => 1\n",
        "    Some(\"\"\"\n    d\"\"\" | \"\"\"\n\t\te\n    \"\"\") => 2\n",
        "    _ => 3\n",
    ));
    assert_eq!(
        errors,
        [
            text_after_the_opening(&src, "\"\"\"a\"\"\""),
            text_after_the_opening(&src, "\"\"\"b\"\"\""),
            text_before_the_closing(&src, "\"\"\"\n    d\"\"\""),
            indented_both_ways(
                &src,
                "\"\"\"\n\t\te\n    \"\"\"",
                "line 3 of this string is indented with spaces, and line 2 with a tab, so they share no indentation",
            ),
        ]
    );
}

#[test]
fn a_pattern_laid_out_well_is_its_text_with_no_error() {
    let (_, errors, pats) = lowered(concat!(
        // Spaces and tabs may come after the opening `"""`, and a blank line has no indentation.
        "    \"\"\" \t\n      - milk\n\n      - eggs\\t2 \n    \"\"\" => 1\n",
        "\t\t\"\"\"\n\t\ttabs\n\t\t\"\"\" => 2\n",
        "    \"\"\"\n    \"\"\" => 3\n",
        "    _ => 4\n",
    ));
    assert_eq!(errors, []);
    let text = |text: &str| Pat::Lit(Literal::String(text.to_owned()));
    assert_eq!(
        pats,
        [
            text("  - milk\n\n  - eggs\t2 "),
            text("tabs"),
            text(""),
            Pat::Wildcard,
        ]
    );
}
