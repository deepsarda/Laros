//! The compiler messages the document prints after an example, against the ones the compiler
//! prints for it.
//!
//! The document prints a message as the terminal does, with its code and its path left out, and
//! writes `…` for text it cuts short (Compiler → 19. The tools built on the compiler → The
//! compiler's own tests → The document, as tests). So both sides are read as words: how a
//! message's lines are broken and indented isn't compared, and every word is.

use laros_diagnostics::{
    CommandKind, Diagnostic, PlacedDiagnostic, SettledSeverity, render_terminal,
};
use laros_syntax::Parse;

use crate::check::Reported;

/// How the fence of messages after an example compares with the example's errors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum MessageCheck {
    /// No fence of messages follows the example.
    NoFence,
    /// Every message of the fence is the compiler's, word for word.
    Same,
    /// The fence holds a message this test can't give, since what finds the error needs names
    /// and types. The ones it can give are there, word for word.
    Unchecked,
    /// The fence's messages aren't the compiler's.
    Differ {
        /// Each message the fence holds, on one line.
        document: Vec<String>,
        /// Each message the compiler prints for the example, on one line.
        compiler: Vec<String>,
    },
}

/// Compares `fence`, the messages printed after an example, with the messages of `errors`, the
/// ones this test gives the example, in text order. `more_expected` says that the example marks
/// an error this test can't give: then the fence holds others too.
pub(crate) fn compare_with_fence(
    fence: Option<&str>,
    errors: &[Reported],
    more_expected: bool,
) -> MessageCheck {
    let Some(fence) = fence else {
        return MessageCheck::NoFence;
    };
    if errors.is_empty() {
        return MessageCheck::Unchecked;
    }
    let document = fence_messages(fence);
    let compiler: Vec<String> = errors.iter().map(|error| error.printed.clone()).collect();
    let same = if more_expected {
        let mut rest = document.iter();
        compiler
            .iter()
            .all(|printed| rest.any(|written| says(written, printed)))
    } else {
        document.len() == compiler.len()
            && document
                .iter()
                .zip(&compiler)
                .all(|(written, printed)| says(written, printed))
    };
    match (same, more_expected) {
        (true, false) => MessageCheck::Same,
        (true, true) => MessageCheck::Unchecked,
        (false, _) => MessageCheck::Differ { document, compiler },
    }
}

/// The message the terminal prints for `diagnostic`, an error of `parse`, without its code and
/// its path, on one line. The terminal's own printer writes it, so its shape is checked too.
pub(crate) fn printed_message(diagnostic: &Diagnostic, parse: &Parse) -> String {
    let row = diagnostic.code.row();
    let printed = render_terminal(&[PlacedDiagnostic {
        code: diagnostic.code,
        severity: row.severity.settle(CommandKind::Check),
        lint: row.lint,
        message: diagnostic.code.message_in(&diagnostic.args, parse),
        fix: diagnostic.code.fix_in(&diagnostic.args, parse),
        file: None,
        range: None,
        source_line: None,
        chain: Vec::new(),
        more: diagnostic.more,
        count_in_text: row.count_in_text,
    }]);
    fence_messages(&printed).concat()
}

/// The messages `text` holds, as the terminal prints a list of them: each one's words, with one
/// space between them, its code and its path left out. The line that counts them ends the list.
fn fence_messages(text: &str) -> Vec<String> {
    let mut messages: Vec<String> = Vec::new();
    for line in text.lines().take_while(|line| !is_count(line)) {
        let words = line.split_whitespace().collect::<Vec<_>>().join(" ");
        if let Some((severity, rest)) = split_severity(&words) {
            messages.push(format!("{severity}: {}", without_place(rest)));
        } else if !words.is_empty() {
            match messages.last_mut() {
                Some(message) => {
                    message.push(' ');
                    message.push_str(&words);
                }
                None => messages.push(words),
            }
        }
    }
    messages
}

/// `line`, a message's first line, as its severity and its text, the code after the severity
/// left out; `None` for any other line.
fn split_severity(line: &str) -> Option<(&'static str, &str)> {
    [SettledSeverity::Error, SettledSeverity::Warning]
        .into_iter()
        .find_map(|severity| {
            let rest = line.strip_prefix(severity.as_str())?;
            let rest = match rest.strip_prefix('[') {
                Some(coded) => coded.split_once(']')?.1,
                None => rest,
            };
            Some((severity.as_str(), rest.strip_prefix(": ")?))
        })
}

/// `first_line`, a message's, without the place that ends it: a path in parentheses, with its
/// line or without, like ` (hero.component.lr:5).`.
fn without_place(first_line: &str) -> String {
    let place = first_line
        .strip_suffix(").")
        .and_then(|text| text.rsplit_once(" ("))
        .filter(|(_, place)| is_place(place));
    match place {
        Some((message, _)) => format!("{message}."),
        None => first_line.to_owned(),
    }
}

/// Whether `text` is a file's path, then a colon and a line, or a Laros file's path alone.
fn is_place(text: &str) -> bool {
    if text.contains(' ') {
        return false;
    }
    match text.rsplit_once(':') {
        Some((path, line)) => {
            path.contains('.') && !line.is_empty() && line.bytes().all(|b| b.is_ascii_digit())
        }
        None => text.ends_with(".lr"),
    }
}

/// Whether `line` is the one the terminal ends a list with, like `1 error, 2 warnings`.
fn is_count(line: &str) -> bool {
    line.trim().split(", ").all(|part| {
        part.split_once(' ').is_some_and(|(count, what)| {
            count.bytes().all(|b| b.is_ascii_digit())
                && matches!(what, "error" | "errors" | "warning" | "warnings")
        })
    })
}

/// Whether `written`, a message of the document, says what `printed`, the compiler's, does:
/// word for word, with each `…` standing for any text.
fn says(written: &str, printed: &str) -> bool {
    let mut parts = written.split('…');
    let Some(mut rest) = parts.next().and_then(|start| printed.strip_prefix(start)) else {
        return false;
    };
    let mut parts = parts.peekable();
    if parts.peek().is_none() {
        return rest.is_empty();
    }
    while let Some(part) = parts.next() {
        if parts.peek().is_none() {
            return rest.ends_with(part);
        }
        let Some(at) = rest.find(part) else {
            return false;
        };
        rest = &rest[at + part.len()..];
    }
    true
}
