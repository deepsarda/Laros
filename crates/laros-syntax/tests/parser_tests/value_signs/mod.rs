//! A string's sign for a value, `${`, in the quotes of an attribute, which take markup's `@{` (Language
//! specification → Markup → Attributes). It's one error, at the sign, "and the rest is read as if an `@{`
//! stood there".

mod behind_a_backslash;
mod in_attributes;
mod messages;

use laros_diagnostics::{Arg, Code, NoteId};
use laros_syntax::SyntaxNode;

use crate::{Diag, Entry, check, diag};

/// The two messages of `S193`. Their texts are in [`messages`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Sentence {
    DollarSignInAnAttribute,
    /// JavaScript's `\${`, which writes the text `${` there.
    DollarSignBehindABackslash,
}

impl Sentence {
    /// The error of the sign at byte `start`, and what `laros fix` writes for it. That isn't safe, since
    /// the sign may be meant as text too. Behind a `\` it writes nothing: "`\@{name}` is a text here too".
    pub(crate) fn at(self, start: usize) -> Diag {
        let help = match self {
            Self::DollarSignInAnAttribute => {
                [NoteId::InsertInAnAttribute, NoteId::DollarAndBraceAsText]
            }
            Self::DollarSignBehindABackslash => {
                [NoteId::DollarAndBraceAsText, NoteId::InsertBehindABackslash]
            }
        };
        let args = help.map(|line| Arg::Note(line, [].into()));
        let (message, fix) = (Code::S193.message(&args), Code::S193.fix(&args));
        let error = diag(Code::S193, start..start + "${".len(), "${", &message, &fix);
        match self {
            Self::DollarSignInAnAttribute => error.not_safe("@{"),
            Self::DollarSignBehindABackslash => error,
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
/// right signs, or its errors aren't one for each wrong sign and those of the text with the right signs,
/// but for the ones at a sign itself. There are `at_signs` of these: the holes left open.
fn differs(entry: Entry, marked: &str, sentence: Sentence, at_signs: usize) -> Option<String> {
    let (input, signs, right) = unmarked(marked, sentence);
    let found = check(entry, &input);
    let meant = check(entry, &right);
    let same = shape(&found.root()) == shape(&meant.root());
    let (hidden, others): (Vec<Diag>, Vec<Diag>) = meant
        .diags
        .iter()
        .cloned()
        .partition(|error| signs.iter().any(|sign| sign.at == error.at));
    let in_order = |mut diags: Vec<Diag>| {
        diags.sort_by_key(|diag| (diag.at.start, diag.at.end));
        diags
    };
    let expected = in_order([signs, others].concat());
    if in_order(found.diags.clone()) == expected && same && hidden.len() == at_signs {
        return None;
    }
    let tree = if same { "" } else { "\n  another tree" };
    let (found, meant) = (short(&found.diags), short(&meant.diags));
    Some(format!(
        "{input:?}{tree}\n  {found:?}\n  with the right signs: {meant:?}"
    ))
}

/// The code, the start and the text of each error, for a failure that lists many texts.
fn short(diags: &[Diag]) -> Vec<(Code, usize, &str)> {
    diags
        .iter()
        .map(|diag| (diag.code, diag.at.start, diag.text.as_str()))
        .collect()
}
