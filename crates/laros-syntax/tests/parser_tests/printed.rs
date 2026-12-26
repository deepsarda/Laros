//! Errors as a failing test and a snapshot print them.

use laros_diagnostics::{Arg, Message, MessageLine};
use laros_syntax::Parse;

use crate::{Checked, Diag};

/// One line per diagnostic, with its fix and its replacement on the lines below.
pub(crate) fn format_diags(diags: &[Diag]) -> Vec<String> {
    let format = |d: &Diag| {
        let (code, at, edit) = (d.code.as_str(), d.place(), d.edit());
        format!("{code}@{at}: {}\n    fix: {}{edit}", d.message, d.fix)
    };
    diags.iter().map(format).collect()
}

/// [`format_diags`] for a snapshot, which has no sentence of a message: only its name, then each word
/// that fills it in.
pub(crate) fn name_diags(checked: &Checked) -> Vec<String> {
    let of_one = |(diag, message): (&Diag, &Message)| {
        let mut out = format!("{}@{}", message.name(), diag.place());
        for (hole, word) in message.holes() {
            let word = name_word(word, &checked.parse);
            out.push_str(format!("\n    {hole}: {word}").trim_end());
        }
        out + &diag.edit()
    };
    checked
        .diags
        .iter()
        .zip(&checked.messages)
        .map(of_one)
        .collect()
}

/// A word of a message: a note by its name and its own words, anything else as a line of help prints it.
fn name_word(word: &Arg, parse: &Parse) -> String {
    let Arg::Note(note, words) = word else {
        return word.print(parse, MessageLine::Fix);
    };
    let words: Vec<String> = words.iter().map(|word| name_word(word, parse)).collect();
    if words.is_empty() {
        format!("{note:?}")
    } else {
        format!("{note:?}({})", words.join(", "))
    }
}
