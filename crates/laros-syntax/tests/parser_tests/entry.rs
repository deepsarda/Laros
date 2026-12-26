//! What a test's text is read as, and the file that it is.

use laros_base::FilePath;
use laros_syntax::{
    Parse, parse_body_snippet, parse_config_snippet, parse_content_snippet, parse_example_file,
    parse_file, parse_match_arms_snippet,
};

/// Which parser entry point a test input goes through.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Entry {
    File,
    /// A whole file whose name ends in `.server.lr`, so its declarations may have an `export`.
    ServerFile,
    /// A whole file of the design document, where `...` and `…` stand for code left out.
    Example,
    Body,
    Content,
    Config,
    MatchArms,
}

impl Entry {
    pub(crate) fn parse(self, file: &FilePath, input: &str) -> Parse {
        match self {
            Self::File | Self::ServerFile => parse_file(file, input),
            Self::Example => parse_example_file(file, input),
            Self::Body => parse_body_snippet(file, input),
            Self::Content => parse_content_snippet(file, input),
            Self::Config => parse_config_snippet(file, input),
            Self::MatchArms => parse_match_arms_snippet(file, input),
        }
    }

    /// The file that a text of this kind is, where its errors are anchored.
    pub(crate) fn path(self) -> FilePath {
        if self == Self::ServerFile {
            FilePath::new("test.server.lr").expect("a valid path")
        } else {
            test_file()
        }
    }
}

/// An ordinary file and a server file, with what the advice of each writes before a declaration that
/// TypeScript exports: "only server, client and worker files take `export`" (Language specification →
/// Modules → What a module shares, rule 2).
pub(crate) const EXPORTS: [(Entry, &str); 2] = [(Entry::File, ""), (Entry::ServerFile, "export ")];

/// The file a parser test's text is where its [`Entry`] asks for no other.
pub(crate) fn test_file() -> FilePath {
    FilePath::new("test.lr").expect("a valid path")
}
