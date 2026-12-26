//! "In a quoted attribute value only a name in braces is an error, or a path like `{user.name}`, each on
//! its own and wherever it stands" (Language specification → Markup → Text, rule 1). Any other brace is
//! right there ([`correct`]), as in JSON or in a pattern.

use std::ops::Range;

use laros_diagnostics::messages::{S120, S191};

use super::unmark;
use crate::around::around;
use crate::recovery::{mistakes, one_for_each_line};
use crate::{Diag, Entry, check, diag};

mod correct;
mod names;

/// Tags with `§` for the value of an attribute, its quotes included.
pub(super) const TAGS: [(Entry, &str); 8] = [
    (Entry::Content, "<input value=§ />\n<b>z</b>\n"),
    (Entry::Content, "<a class=\"a\" href=§>words</a>\n"),
    (Entry::Content, "<a href=§ class=\"a\">words</a>\n"),
    (
        Entry::Content,
        "<div>\n  <p\n    title=§\n  >\\{</p>\n</div>\n",
    ),
    (Entry::Content, "<Card title=§ />\n<b>z</b>\n"),
    (Entry::Content, "<div>@if (a) { <p title=§>b</p> }</div>\n"),
    (
        Entry::File,
        "component C() {\n  <img alt=§ src=\"a.png\" />\n}\nrecord Below { string s }\n",
    ),
    (Entry::Body, "Markup m = <p title=§>a</p>\nnumber n = 1\n"),
];

/// Each value that's nothing but a name in braces, these braces, and the value that's right instead.
pub(super) const VALUES: [(&str, &str, &str); 7] = [
    ("\"{count}\"", "{count}", "@{count}"),
    ("\"{x}\"", "{x}", "@{x}"),
    ("\"{user.name}\"", "{user.name}", "@{user.name}"),
    ("\"{ count }\"", "{ count }", "@{count}"),
    ("\"{ user.name }\"", "{ user.name }", "@{user.name}"),
    ("\"{{ count }}\"", "{{ count }}", "@{count}"),
    ("\"{{count}}\"", "{{count}}", "@{count}"),
];

/// The name of the attribute that has the `§` of `tag` for its value.
pub(super) fn name_in(tag: &str) -> &str {
    let (before, _) = tag.split_once("=§").expect("an attribute with a value");
    before.rsplit(' ').next().unwrap_or(before)
}

/// The errors of an attribute whose value is `marked`, quotes included, with `«»` around each name's braces,
/// where that value starts at byte `start`. The braces are marked alone. When they're all of the value, the
/// quick fix takes the quotes out too.
fn errors(start: usize, marked: &str) -> Vec<Diag> {
    let (value, marks) = unmark(marked);
    assert_ne!(marks, [], "no name is marked in {marked:?}");
    marks
        .iter()
        .map(|mark| {
            let braces = &value[mark.clone()];
            let name = braces.trim_matches(['{', '}', ' ', '\t']);
            let place = start + mark.start..start + mark.end;
            let right = format!("@{{{name}}}");
            if format!("\"{braces}\"") == value {
                diag(S191::WholeValue { name }, place, braces)
                    .not_safe_over(start..start + value.len(), &right)
            } else {
                diag(S191::Name { name }, place, braces).not_safe(&right)
            }
        })
        .collect()
}

/// The one error over `value`, in double quotes, of the attribute `name`, which takes only code.
fn code_in_quotes(name: &str, value: Range<usize>, written: &str) -> Diag {
    let words = "double quotes";
    diag(S120::CodeInQuotes { name, words }, value, written)
}

/// The value `marked` with a `\` in front of each brace in its marks, which keeps them as text.
fn kept(marked: &str) -> String {
    let escaped = |(nth, piece): (usize, &str)| {
        if nth % 2 == 1 {
            piece.replace('{', "\\{").replace('}', "\\}")
        } else {
            piece.to_owned()
        }
    };
    marked.split(['«', '»']).enumerate().map(escaped).collect()
}

/// What's wrong with the value `marked` in the `§` of `tag`, if anything: its mistakes aren't [`errors`], a
/// line doesn't show the first of its own, what their quick fixes write together isn't `right`, one of
/// `right` and the [`kept`] text has an error, or the tree around the value isn't the one around `right`.
fn differs((entry, tag): (Entry, &str), marked: &str, right: &str) -> Option<String> {
    let start = tag.find('§').expect("a place for the value");
    let (value, _) = unmark(marked);
    let input = tag.replace('§', &value);
    let checked = check(entry, &input);
    let expected = errors(start, marked);
    let mut fixed = input.clone();
    for error in expected.iter().rev() {
        let over = error.over.clone().unwrap_or(error.at.clone());
        fixed.replace_range(over, error.written().expect("a quick fix"));
    }
    let meant = tag.replace('§', right);
    assert_eq!(fixed, meant, "the quick fixes of {input:?}");
    let meant = check(entry, &meant);
    let as_text = check(entry, &tag.replace('§', &kept(marked)));
    let same = around(&checked.root(), &(start..start + value.len()))
        == around(&meant.root(), &(start..start + right.len()));
    let shown = one_for_each_line(&input, expected.clone());
    let are_right = mistakes(&checked) == expected && checked.diags == shown;
    if are_right && meant.diags.is_empty() && as_text.diags.is_empty() && same {
        return None;
    }
    let tree = if same {
        ""
    } else {
        "\n  another tree around it"
    };
    Some(format!(
        "{input:?}{tree}\n  found {:?}\n  not {expected:?}\n  shown {:?}\n  with {right:?} instead: {:?}\n  \
         and as text: {:?}",
        mistakes(&checked),
        checked.diags,
        meant.diags,
        as_text.diags
    ))
}
