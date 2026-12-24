//! The lines of the text that start a declaration, for what's cut off above one and never closed.
//!
//! A line is told by its own words, as Laros or another language declares with them:
//! `component Card(`, `export …`, `const x`, `number y = 2`. The text is looked through once, when
//! one is asked for first, and never from the cursor: what's cut off may stand far from it.

use crate::parser::Parser;
use crate::parser::decls::is_declaration_word;
use crate::parser::foreign::is_word_before_a_types;

/// The starts of the lines that start a declaration, past their blanks, in order.
#[derive(Debug, Default)]
pub(super) struct DeclaringLines(Option<Vec<usize>>);

impl DeclaringLines {
    fn of(&mut self, text: &str) -> &[usize] {
        self.0.get_or_insert_with(|| {
            let mut lines = Vec::new();
            let mut start = 0;
            for line in text.split_inclusive('\n') {
                let words = line.trim_start();
                if declares(words) {
                    lines.push(start + line.len() - words.len());
                }
                start += line.len();
            }
            lines
        })
    }
}

/// Whether the token at byte `at`, the first of its line, starts a declaration.
pub(super) fn starts_declaration(p: &mut Parser<'_>, at: usize) -> bool {
    let text = p.text();
    let lines = p.bracket_scans.declaring_lines.of(text);
    lines.binary_search(&at).is_ok()
}

/// Where the first line below byte `at` starts that starts a declaration.
pub(super) fn next_declaring_line(p: &mut Parser<'_>, at: usize) -> Option<usize> {
    let text = p.text();
    let lines = p.bracket_scans.declaring_lines.of(text);
    let below = lines.partition_point(|&line| line <= at);
    lines.get(below).copied()
}

/// Whether `line`, which starts with its first word, starts a declaration.
fn declares(line: &str) -> bool {
    let word_end = |text: &str| {
        text.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .unwrap_or(text.len())
    };
    let (word, rest) = line.split_at(word_end(line));
    let after = rest.trim_start_matches([' ', '\t']);
    let names = after.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_');
    match word {
        "" => line.starts_with('@') && names_after_at(line),
        "export" | "expose" | "function" => names || after.starts_with(['{', '*']),
        "import" => names || after.starts_with(['{', '*', '"', '\'']),
        "const" | "let" | "var" => names || after.starts_with(['{', '[']),
        "async" | "class" | "declare" | "enum" | "mut" | "struct" | "type" => names,
        // And no type, `abstract new () => A`.
        word if is_word_before_a_types(word) => {
            let mut words = after.split_ascii_whitespace();
            words
                .find(|word| !is_word_before_a_types(word))
                .is_some_and(|word| matches!(word, "class" | "enum" | "interface" | "struct"))
        }
        word if is_declaration_word(word) => names || after.starts_with(['{', '"']),
        _ => is_constant(line),
    }
}

/// Whether an attribute, like `@maxAge(1h)`, stands at the start of `line`.
fn names_after_at(line: &str) -> bool {
    line[1..].starts_with(|c: char| c.is_ascii_alphabetic())
}

/// Whether `line` declares a value as Laros does: a type, a name and an `=`, as in
/// `List<string> names = …`. The words of a type have a `,` or a `|` between them, so a type
/// parameter's `T extends string = …` is none.
fn is_constant(line: &str) -> bool {
    let Some((declared, value)) = line.split_once('=') else {
        return false;
    };
    let is_operator = value.starts_with(['=', '>'])
        || declared.ends_with(['!', '<', '>', '=', '+', '-', '*', '/', '%', '|', '&', '?']);
    let Some((ty, name)) = declared.trim_end().rsplit_once([' ', '\t']) else {
        return false;
    };
    let is_name = name.starts_with(|c: char| c.is_ascii_lowercase() || c == '_')
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    let is_type = ty.chars().all(|c| {
        c.is_ascii_alphanumeric()
            || matches!(c, '_' | '.' | ',' | ' ' | '<' | '>' | '[' | ']' | '|' | '?')
    }) && !ty.trim_end().ends_with(['.', ',', '<', '|'])
        && ty
            .split_whitespace()
            .zip(ty.split_whitespace().skip(1))
            .all(|(word, next)| word.ends_with([',', '|']) || next.starts_with('|'));
    !is_operator && is_name && is_type
}
