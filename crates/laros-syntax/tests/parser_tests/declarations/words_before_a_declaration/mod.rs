//! The words that other languages write before a declaration: "`private function void save()`,
//! `public static function …`, `pub`, `internal`, `default` and other such words, before any
//! declaration" are "The declaration without them. It's one error over the words, and the declaration
//! counts as declared" (Language specification → Declarations → The order of parts).

mod kinds;
mod places;
mod with_another_mistake;

use laros_diagnostics::{Arg, NoteId, messages::S156};

use crate::{Diag, diag};

/// Words in the number that may stand before a declaration, as TypeScript, Java and C# have them.
const WORDS: [&str; 4] = [
    "private",
    "public static",
    "protected static final",
    "private static final async",
];

/// The one error over `words`, which start at `start`, before a declaration written `like`.
fn no_words(start: usize, words: &str, like: &str) -> Diag {
    diag(
        S156 {
            word: words,
            fix: NoteId::WriteOneLike
                .with([Arg::from(NoteId::TheDeclarationWithoutIt), Arg::from(like)]),
        },
        start..start + words.len(),
        words,
    )
}
