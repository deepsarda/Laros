//! The untagged fences of the document that aren't Laros.

/// An untagged fence that isn't Laros, named by its first line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NonLarosEntry {
    /// The fence's first line with text, whole, without the spaces around it: a start alone
    /// would also skip a Laros example that happens to begin so.
    pub first_line: &'static str,
}

/// The untagged fences of `docs/design.md` that aren't Laros: the short list the document asks to
/// be kept beside the program (a shell session, a tree, a data layout written untagged).
///
/// Nothing is guessed from a fence's text: a fence in another language is tagged with its
/// language, and one that is neither tagged nor listed is a Laros example, which must parse. An
/// entry that matches no fence any more fails this crate's tests, so the list can't grow stale.
pub const NON_LAROS_FENCES: &[NonLarosEntry] = &[
    NonLarosEntry {
        first_line: "npx laros new todos",
    },
    NonLarosEntry {
        first_line: "npx laros fix",
    },
    NonLarosEntry {
        first_line: "todos/",
    },
    NonLarosEntry {
        first_line: "npx laros add fuse.js",
    },
    NonLarosEntry {
        first_line: "routes/",
    },
    NonLarosEntry {
        first_line: "npx drizzle-kit generate",
    },
    NonLarosEntry { first_line: "---" },
    NonLarosEntry {
        first_line: "npx laros check --target Static",
    },
    NonLarosEntry {
        first_line: "$ laros inspect",
    },
    NonLarosEntry {
        first_line: "ANALYSIS: never fails · the language server, laros check, hover and laros inspect stop here",
    },
    NonLarosEntry {
        first_line: "npx laros lsp",
    },
    NonLarosEntry {
        first_line: "POST /_laros/call",
    },
    NonLarosEntry {
        first_line: r#"{"hole":"a3f:me","patch":"<p>Hi, Asha</p>","meta":{"build":"b91","idv":"9c2e@1763632931","session":{"id":"7Yq2…","left":540},"tags":[]}}"#,
    },
    NonLarosEntry {
        first_line: "{ hole, patch, meta }",
    },
    NonLarosEntry {
        first_line: r#"{"hole":"e42:order","patch":"<p>That didn't go through. <button>Try again</button></p>","meta":{"build":"b91","idv":"9c2e@1763632931","session":{"id":"7Yq2…","left":540},"tags":[]}}"#,
    },
    NonLarosEntry {
        first_line: "npx laros check --write-manifest --acknowledge V006",
    },
];
