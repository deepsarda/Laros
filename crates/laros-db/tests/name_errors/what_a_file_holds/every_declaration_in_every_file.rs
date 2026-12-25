//! The table as a whole: every kind of file with every kind of declaration, alone in the file but for
//! the one the file must have.

use laros_base::ItemKind;
use laros_diagnostics::Code;
use laros_hir::FileKind;

use super::errors::{not_taken, outside_the_block};
use super::{CODE, DECLARATIONS, Declaration, FILES, File, TYPES, TYPES_FILE};
use crate::{Expected, compare, error};

/// The error at a declaration of `kind` in a file of the kind `file`, if it's one, and the declaration with
/// the error's place marked.
pub(super) fn error_in(
    file: FileKind,
    kind: ItemKind,
    declaration: &Declaration,
) -> (String, Option<Expected>) {
    let row = File::of(file);
    let whole = || format!("«{}»\n", declaration.written.trim_end());
    if row.takes(kind) {
        return (String::from(declaration.written), None);
    }
    if file == FileKind::Config || (file == FileKind::Tokens && kind == ItemKind::Setup) {
        // "Anything else at the top gets one error, once for the file, whatever it is".
        let marked = with_the_first_word_marked(declaration.written);
        return (marked, Some(outside_the_block(file)));
    }
    if kind == ItemKind::Setup {
        let refused = error(
            Code::F041,
            &format!("{} takes no setup statements", row.called),
            "Write it in the function that needs it.",
        );
        return (whole(), Some(refused));
    }
    let marked = if kind == ItemKind::Impl {
        // It has no name of its own.
        whole()
    } else if CODE.contains(&kind) || TYPES.contains(&kind) {
        // Only `tokens.lr` doesn't take them, and what's wrong with one there isn't its word.
        declaration.marking(declaration.name)
    } else {
        declaration.marking(declaration.word)
    };
    let error = not_taken(&row, kind, declaration.name, declaration.own_file);
    (marked, Some(error))
}

/// `text`, with its first word marked, or the `@` of its first attribute.
pub(super) fn with_the_first_word_marked(text: &str) -> String {
    let end = match text.strip_prefix('@') {
        Some(_) => 1,
        None => text
            .find(|c: char| !c.is_alphanumeric())
            .expect("something behind the first word"),
    };
    let (first, behind) = text.split_at(end);
    format!("«{first}»{behind}")
}

/// "Anything else there is a compile error at the declaration", above or below the one the file must have.
#[test]
fn a_declaration_is_an_error_in_every_kind_of_file_that_does_not_take_it_and_in_no_other() {
    let (mut wrong, mut refused) = (Vec::new(), 0);
    for kind_of_file in FILES {
        let file = File::of(kind_of_file);
        for kind in DECLARATIONS {
            let declaration = Declaration::of(kind);
            let (written, expected) = error_in(kind_of_file, kind, &declaration);
            refused += usize::from(expected.is_some());
            // Alone where it's the one the file must have.
            let whole = if file.must == Some(kind) {
                ""
            } else {
                file.whole()
            };
            for text in [
                format!("{}{written}{whole}", declaration.import),
                format!("{}{whole}{written}", declaration.import),
            ] {
                let files = [TYPES_FILE, (file.path, text.as_str())];
                let (found, expected) = compare(&files, expected.as_slice());
                if found != expected {
                    wrong.push(format!(
                        "{}:\n{text}  found    {found:?}\n  expected {expected:?}",
                        file.path
                    ));
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} of {} files:\n\n{}",
        wrong.len(),
        FILES.len() * DECLARATIONS.len() * 2,
        wrong.join("\n\n")
    );
    // Every kind of file has some that it takes, and every one but a test's place has some it doesn't.
    assert!(refused > 100, "{refused} of them refused");
}
