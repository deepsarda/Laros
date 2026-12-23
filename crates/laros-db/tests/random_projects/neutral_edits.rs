//! Edits that change no meaning: a comment or a blank line put on a line of its own, where a
//! line of code, of a tag, of CSS or of design tokens starts. Everything that holds no position
//! must come out of one as it was.
//!
//! Which places those are is read from the syntax tree of the text before the edit. White space
//! between tokens, and a comment, are where a line may be added. White space in markup text and
//! in a string is part of what the file says, a token of its own kind, so a line added there
//! isn't neutral. A comment directly above a declaration is its documentation, so
//! documentation, and nothing else, may change.

use laros_base::{TextRange, TextSize};
use laros_syntax::{SyntaxNode, parse_file};
use laros_test_support::fuzz::Rng;

use crate::pipeline::ProjectFile;

/// The lines an edit adds: a comment, a blank line, and a comment over two lines.
const LINES: [&str; 3] = ["<!-- an edit -->\n", "\n", "  <!-- an\n  edit -->\n"];

/// `text` with one of [`LINES`] put where a random line starts, whether or not that's neutral.
pub(crate) fn add_a_line(rng: &mut Rng, text: &str) -> String {
    let starts = line_starts(text);
    let at = starts[rng.below(starts.len())];
    let line = rng.pick(&LINES);
    format!("{}{line}{}", &text[..at], &text[at..])
}

/// Whether `after` is `before`, a file with no syntax errors, with one of [`LINES`] added where
/// it changes no meaning. Read from the two texts alone, so it's as true of an input the
/// harness has minimized as of the one it drew.
pub(crate) fn is_neutral(before: &ProjectFile, after: &str) -> bool {
    let text = before.text.as_str();
    let mut starts = line_starts(text);
    starts.retain(|&at| after.get(..at) == Some(&text[..at]));
    let added_at = |at: &usize| {
        LINES
            .iter()
            .any(|line| after[*at..].strip_prefix(line) == Some(&text[*at..]))
    };
    starts.retain(added_at);
    // Lines added at different places can make the same text: one neutral place is enough.
    !starts.is_empty() && {
        let root = parse_file(&before.path, text).syntax();
        starts
            .into_iter()
            .any(|at| is_between_tokens(&root, text, at))
    }
}

fn line_starts(text: &str) -> Vec<usize> {
    let after_breaks = text.match_indices('\n').map(|(at, _)| at + 1);
    std::iter::once(0).chain(after_breaks).collect()
}

/// Whether the line starting at `at` starts in the white space between two tokens or inside a
/// comment. The first line does too, unless a byte order mark, which must stay first, is on it.
fn is_between_tokens(root: &SyntaxNode, text: &str, at: usize) -> bool {
    if at == 0 {
        return !text.starts_with('\u{feff}');
    }
    let at = TextSize::try_from(at).expect("a short text");
    // The token that holds the line break before the line: the comment the line is in, or
    // white space.
    let line_break = TextRange::new(at - TextSize::from(1), at);
    root.covering_element(line_break).kind().is_trivia()
}

#[test]
fn a_line_is_neutral_between_tokens_and_in_a_comment_never_in_text() {
    let file = |text: &str| ProjectFile {
        path: laros_base::FilePath::new("a.component.lr").expect("a path"),
        text: text.to_owned(),
        bytes: None,
    };
    // Each line, and whether one added before it is neutral.
    let lines = [
        ("<!-- a card,\n", true),
        ("     shown twice -->\n", true),
        ("component Card(string s) {\n", true),
        ("  mut string t = \"\"\"\n", true),
        ("    one\n", false),
        ("    \"\"\"\n", false),
        ("  <p\n", true),
        ("    title=\"a\"\n", true),
        ("    id=\"b\">\n", true),
        ("    text\n", false),
        ("    @{s\n", false),
        ("      .trim()}\n", true),
        ("  </p>\n", false),
        ("  style {\n", true),
        ("    .a {\n", true),
        ("      color: red;\n", true),
        ("    }\n", true),
        ("  }\n", true),
        ("}\n", true),
    ];
    let text: String = lines.iter().map(|(line, _)| *line).collect();
    assert_eq!(parse_file(&file("").path, &text).errors(), []);
    let mut at = 0;
    for (line, neutral) in lines {
        for added in LINES {
            let after = format!("{}{added}{}", &text[..at], &text[at..]);
            assert_eq!(
                is_neutral(&file(&text), &after),
                neutral,
                "{added:?} before {line:?}"
            );
        }
        at += line.len();
    }
    assert!(!is_neutral(&file("a"), "a"), "no line is added");
    assert!(!is_neutral(&file("\u{feff}a"), "\n\u{feff}a"));
    assert!(!is_neutral(&file("f(x)\n"), "f(x)\ny\n"));
}
