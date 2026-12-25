//! A file the parser finds something wrong in has an error in the project's list too: no stage
//! after the parser may drop one. With the parser's own property, that a file with anything
//! wrong in its tree has an error (laros-syntax's `random_inputs`), no file of a project is wrong
//! in silence. The layout of a `"""` string is the one mistake of the text alone that a later stage
//! finds, so it's looked for here.

use laros_base::FilePath;
use laros_diagnostics::{Diagnostic, PlacedDiagnostic, SettledSeverity};
use laros_syntax::{SyntaxKind, SyntaxNode, parse_file, validate};
use laros_test_support::fuzz::Failure;

const PROPERTY: &str = "a syntax error reaches the project's list";

/// The syntax errors of the file at `path`, from its `text` alone and through no database: the
/// parser's, then those of its structure.
fn syntax_errors(path: &FilePath, text: &str) -> Vec<Diagnostic> {
    let parsed = parse_file(path, text);
    let mut errors = parsed.errors().to_vec();
    errors.extend(validate(path, &parsed.syntax()));
    errors
}

/// Every syntax error of the file at `path` is in `list`, the file's diagnostics, as often as the
/// parser found it. A later stage may find that one [repeats](Diagnostic::repeats) its own.
pub(crate) fn check_in_file_list(
    path: &FilePath,
    text: &str,
    list: &[Diagnostic],
) -> Result<(), Failure> {
    let mut left = list.to_vec();
    for error in syntax_errors(path, text) {
        let is_same = |diagnostic: &Diagnostic| {
            let repeats = diagnostic.repeats;
            *diagnostic
                == Diagnostic {
                    repeats,
                    ..error.clone()
                }
        };
        let Some(at) = left.iter().position(is_same) else {
            return Err(Failure::new(
                PROPERTY,
                format!("{:?} isn't among its file's diagnostics", error.code()),
                format!("{path}: {error:?}"),
            ));
        };
        left.swap_remove(at);
    }
    Ok(())
}

/// Of the errors `found` in the file at `path`, people see at least one: they're the `shown` ones.
pub(crate) fn check_one_is_shown(
    path: &FilePath,
    found: &[Diagnostic],
    shown: &[Diagnostic],
) -> Result<(), Failure> {
    if found.is_empty() == shown.is_empty() {
        return Ok(());
    }
    Err(Failure::new(
        "a file with an error shows one",
        format!("{} found, {} shown", found.len(), shown.len()),
        format!("{path}: {found:?}"),
    ))
}

/// `placed`, the project's list as `command` prints it, has an error in the file at `path` when
/// that has a syntax error or a `"""` string laid out wrong.
pub(crate) fn check_in_placed_list(
    path: &FilePath,
    text: &str,
    command: &str,
    placed: &[PlacedDiagnostic],
) -> Result<(), Failure> {
    let has_error = placed.iter().any(|diagnostic| {
        diagnostic.file.as_ref() == Some(path) && diagnostic.severity == SettledSeverity::Error
    });
    if has_error {
        return Ok(());
    }
    let errors = syntax_errors(path, text);
    if !errors.is_empty() {
        return Err(Failure::new(
            PROPERTY,
            format!("`{command}` prints no error for a file with a syntax error"),
            format!("{path}: {errors:?}"),
        ));
    }
    if let Some(at) = string_laid_out_wrong(&parse_file(path, text).syntax(), text) {
        return Err(Failure::new(
            PROPERTY,
            format!("`{command}` prints no error for a \"\"\" string laid out wrong"),
            format!("{path}: the \"\"\" at byte {at}"),
        ));
    }
    Ok(())
}

/// Where a `"""` stands that doesn't end its line, if it opens a string, or doesn't start it, if it
/// closes one (Language specification → Lexical structure → Literals → Strings → Multi-line
/// strings).
fn string_laid_out_wrong(root: &SyntaxNode, text: &str) -> Option<usize> {
    let is_blank = |part: &str| part.chars().all(|c| matches!(c, ' ' | '\t'));
    root.descendants_with_tokens().find_map(|element| {
        let range = element.text_range();
        let rest_of_line = if element.kind() == SyntaxKind::MULTILINE_STRING_OPEN {
            text[range.end().into()..].split(['\n', '\r']).next()
        } else if element.kind() == SyntaxKind::MULTILINE_STRING_CLOSE {
            text[..range.start().into()].rsplit(['\n', '\r']).next()
        } else {
            None
        };
        rest_of_line
            .is_some_and(|rest| !is_blank(rest))
            .then(|| range.start().into())
    })
}
