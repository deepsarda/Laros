//! JavaScript's sign for a value, `${`, in a string, in page text and in the quotes of an attribute, which
//! all take `@{` (Language specification → Markup → Attributes). It's one error, at the sign, "and the rest
//! is read as if an `@{` stood there".

mod behind_a_backslash;
mod in_attributes;
mod in_other_quotes;
mod in_strings;
mod messages;
mod on_a_page;
mod values_in_braces_of_their_own;

use laros_diagnostics::{Code, messages::S193};
use laros_syntax::SyntaxNode;

use crate::around::assert_none;
use crate::recovery::{mistakes, one_for_each_line};
use crate::{Diag, Entry, check, diag};

/// The two messages of `S193`. Their texts are in [`messages`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Sentence {
    /// In a string, in page text and in the quotes of an attribute.
    DollarSign,
    /// JavaScript's `\${`, which writes the text `${` there. In a string it's an unknown escape.
    DollarSignBehindABackslash,
}

impl Sentence {
    /// The error of the sign at byte `start`, and what `laros fix` writes for it. That isn't safe, since
    /// the sign may be meant as text too. Behind a `\` it writes nothing: "`\@{name}` is a text here too".
    pub(crate) fn at(self, start: usize) -> Diag {
        let at = start..start + "${".len();
        match self {
            Self::DollarSign => diag(S193::DollarSign {}, at, "${").not_safe("@{"),
            Self::DollarSignBehindABackslash => diag(S193::BehindABackslash {}, at, "${"),
        }
    }
}

/// The kind and the bytes of every node and token of the tree.
fn shape(root: &SyntaxNode) -> Vec<String> {
    root.descendants_with_tokens()
        .map(|element| format!("{:?}@{:?}", element.kind(), element.text_range()))
        .collect()
}

/// `marked`, a text with a `§` for the `$` of each wrong sign, which `sentence` is about: the text itself,
/// its errors, and the same text with the right signs.
fn unmarked(marked: &str, sentence: Sentence) -> (String, Vec<Diag>, String) {
    let shorter = '§'.len_utf8() - "$".len();
    let expected: Vec<Diag> = marked
        .match_indices('§')
        .enumerate()
        .map(|(nth, (at, _))| sentence.at(at - nth * shorter))
        .collect();
    assert_ne!(expected, [], "no sign is marked in {marked:?}");
    (marked.replace('§', "$"), expected, marked.replace('§', "@"))
}

/// What's wrong with the text `marked` (see [`unmarked`]), if anything: its tree isn't the one with the
/// right signs, its mistakes aren't one for each wrong sign and those of the text with the right signs, or
/// a line doesn't show the first of its own. There are `left_open` holes whose sign has both.
fn differs(entry: Entry, marked: &str, sentence: Sentence, left_open: usize) -> Option<String> {
    let (input, signs, right) = unmarked(marked, sentence);
    let found = check(entry, &input);
    let meant = check(entry, &right);
    let same = shape(&found.root()) == shape(&meant.root());
    let is_at_a_sign = |error: &Diag| signs.iter().any(|sign| sign.at == error.at);
    let others = mistakes(&meant);
    let open = others.iter().filter(|error| is_at_a_sign(error)).count();
    let in_order = |mut diags: Vec<Diag>| {
        diags.sort_by_key(|diag| (diag.at.start, diag.at.end));
        diags
    };
    let expected = in_order([signs.clone(), others].concat());
    let all = in_order(mistakes(&found));
    // The line shows the sign's own error. The one of a hole left open is hidden behind it, so its code
    // and its place are enough.
    let known = |errors: &[Diag]| -> Vec<Diag> {
        let mut errors = errors.to_vec();
        let hidden = |error: &&mut Diag| is_at_a_sign(error) && error.code != Code::S193;
        for error in errors.iter_mut().filter(hidden) {
            *error = Diag {
                text: String::new(),
                message: String::new(),
                fix: String::new(),
                ..error.clone().without_its_edit()
            };
        }
        errors
    };
    let shown = one_for_each_line(&input, expected.clone());
    if known(&all) == known(&expected) && found.diags == shown && same && open == left_open {
        return None;
    }
    let tree = if same { "" } else { "\n  another tree" };
    let (all, shown, meant) = (short(&all), short(&found.diags), short(&meant.diags));
    Some(format!(
        "{input:?}{tree}\n  {all:?}\n  shown: {shown:?}\n  with the right signs: {meant:?}"
    ))
}

/// Asserts that each of the `marked` texts reads as with the right signs (see [`differs`]).
#[track_caller]
fn assert_read_as_with_the_right_signs(
    marked: &[(Entry, String)],
    sentence: Sentence,
    left_open: usize,
) {
    let wrong: Vec<String> = marked
        .iter()
        .filter_map(|(entry, marked)| differs(*entry, marked, sentence, left_open))
        .collect();
    assert_none(&wrong, marked.len());
}

/// The code, the start and the text of each error, for a failure that lists many texts.
fn short(diags: &[Diag]) -> Vec<(Code, usize, &str)> {
    diags
        .iter()
        .map(|diag| (diag.code, diag.at.start, diag.text.as_str()))
        .collect()
}
