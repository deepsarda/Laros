//! An `else if` without its parentheses, and on its line nothing that's code: a `/* */` or a `//` of
//! other languages, or a character that no code holds. It's the one error of rule 2, "an `if` whose
//! condition has no parentheses" (Language specification → Markup → Modes → Back to code with @), whose
//! advice takes nothing from the lines below. The parser once stopped on these.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::around::assert_none;
use crate::reads_as::assert_reads_as;
use crate::{Diag, Entry, at, check, diag};

/// The error at the `keyword`, an `else` or an `@else`. `line` is what stands behind its `if` there.
fn no_parentheses(input: &str, keyword: &str, line: &str) -> Diag {
    let shown = if keyword == "else" {
        "@{\"else\"}"
    } else {
        "\\@else"
    };
    diag(
        Code::S025,
        at(input, keyword, 0),
        keyword,
        &format!(
            "`{keyword} if{line}` looks like an {keyword} if without the parentheses around its condition"
        ),
        &format!("Write `else if (x) {{`. To show the text \"{keyword}\", write `{shown}`."),
    )
}

#[test]
fn an_else_if_with_no_code_on_its_line_is_one_error_and_what_follows_is_content() {
    let places = [
        (
            Entry::Content,
            "<div>@if (a) { <b>x</b> } §</div>\n<i>z</i>\n",
        ),
        (
            Entry::Content,
            "<div>@if (a) { <b>x</b> }§</div>\n<i>z</i>\n",
        ),
        (
            Entry::File,
            "component C() {\n  <div>\n    @if (a) {\n      <b>x</b>\n    }\n    §\n  </div>\n}\nfunction void f() { }\n",
        ),
    ];
    let lines = [
        "/* late */",
        " /* late */",
        " // late",
        " // late when",
        "/*",
        " /* late",
        " //",
        " /* a */ /* b */",
        " #",
    ];
    // A word or a tag below isn't the condition.
    let below = ["", "\n", "\n  when", "\n  <s>y</s>", "\n\n  <s>y</s> when"];
    let mut wrong = Vec::new();
    for (entry, place) in places {
        for keyword in ["else", "@else"] {
            for line in lines {
                for below in below {
                    let input = place.replace('§', &format!("{keyword} if{line}{below}"));
                    let checked = check(entry, &input);
                    let elements = checked.count(SyntaxKind::ELEMENT);
                    if checked.diags != [no_parentheses(&input, keyword, line)]
                        || elements != input.matches("</").count()
                    {
                        wrong.push(format!(
                            "{input:?}, {elements} elements\n  {:?}",
                            checked.diags
                        ));
                    }
                }
            }
        }
    }
    assert_none(&wrong, places.len() * 2 * lines.len() * below.len());
}

/// With the file ending there, the element and the component around it are open too.
#[test]
fn an_else_if_and_a_comment_at_the_end_of_the_file_have_the_error_beside_those_of_what_is_open() {
    for line in ["/*", " // late", " /* late */"] {
        let input = format!("component C() {{\n  <div>\n    @if (a) {{ <b>x</b> }} else if{line}");
        let expected = [
            diag(
                Code::S021,
                at(&input, "{", 0),
                "{",
                "this `{` is never closed",
                "Close it with `}` where its block ends.",
            ),
            diag(
                Code::S082,
                at(&input, "<div", 0),
                "<div",
                "<div> is never closed",
                "Close it with `</div>`.",
            ),
            no_parentheses(&input, "else", line),
        ];
        assert_eq!(check(Entry::File, &input).diags, expected, "{input:?}");
    }
}

/// The comment is the mistake where the parentheses stand behind it.
#[test]
fn a_comment_between_an_else_if_and_its_parentheses_is_the_one_error() {
    let input = "<div>@if (a) { <b>x</b> } else if /* late */ (c) { <b>y</b> }</div>\n";
    let meant = "<div>@if (a) { <b>x</b> } else if (c) { <b>y</b> }</div>\n";
    let expected = diag(
        Code::S003,
        at(input, "/* late */", 0),
        "/* late */",
        "`/*` doesn't start a comment. A comment is written <!-- -->, in code, markup and styles alike",
        "Put the text between <!-- and -->. `laros fix` does this.",
    )
    .safe("<!-- late -->");
    assert_reads_as(Entry::Content, input, meant, &[], &[expected]);
}
