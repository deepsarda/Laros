//! "In a quoted attribute value only a name in braces is an error, or a path like `{user.name}`, each on
//! its own and wherever it stands" (Language specification → Markup → Text, rule 1). Any other brace is
//! right there ([`correct`]), as in JSON or in a pattern.

use laros_diagnostics::{Arg, Code, NoteId};

use super::unmark;
use crate::around::around;
use crate::recovery::{mistakes, one_for_each_line};
use crate::{Diag, Entry, check, diag};

mod correct;
mod messages;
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

/// The lines of help, in their order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Help {
    /// How to use the value, and then how to keep the braces.
    ValueFirst,
    /// The same the other way around, where the braces are most likely text.
    TextFirst,
    /// No text can stand there, so there's nothing to keep.
    ValueAlone,
}

/// The errors of the attribute `attribute` whose value is `marked`, quotes included, with `«»` around each
/// name's braces, where that value starts at byte `start`.
fn errors(attribute: &str, start: usize, marked: &str, help: Help) -> Vec<Diag> {
    let (value, marks) = unmark(marked);
    assert_ne!(marks, [], "no name is marked in {marked:?}");
    let line = |id: NoteId, text: &str| Arg::Note(id, [Arg::Text(text.into())].into());
    let keep = line(
        NoteId::KeepBracesAsText,
        &format!("{attribute}={}", kept(marked)),
    );
    marks
        .iter()
        .map(|mark| {
            let braces = &value[mark.clone()];
            let name = braces.trim_matches(['{', '}', ' ', '\t']);
            let is_whole = format!("\"{braces}\"") == value;
            let (said, insert) = if is_whole {
                (NoteId::AValueNeedsAnAtSign, NoteId::UseWithoutQuotes)
            } else {
                (NoteId::BracesAreJustText, NoteId::InsertAValue)
            };
            let (insert, keep) = (line(insert, name), keep.clone());
            let help = match help {
                Help::ValueFirst => Arg::Note(NoteId::TwoLines, [insert, keep].into()),
                Help::TextFirst => Arg::Note(NoteId::TwoLines, [keep, insert].into()),
                Help::ValueAlone => insert,
            };
            let args = [Arg::Note(said, [].into()), help];
            let (message, fix) = (Code::S191.message(&args), Code::S191.fix(&args));
            let at = start + mark.start..start + mark.end;
            let error = diag(Code::S191, at, braces, &message, &fix);
            let right = format!("@{{{name}}}");
            if is_whole {
                error.not_safe_over(start..start + value.len(), &right)
            } else {
                error.not_safe(&right)
            }
        })
        .collect()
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
fn differs((entry, tag): (Entry, &str), marked: &str, right: &str, help: Help) -> Option<String> {
    let start = tag.find('§').expect("a place for the value");
    let (value, _) = unmark(marked);
    let input = tag.replace('§', &value);
    let checked = check(entry, &input);
    let expected = errors(name_in(tag), start, marked, help);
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
