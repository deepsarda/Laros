//! Lossless syntax front end for Laros: the lexers (one per mode), the resilient parser, the
//! lossless syntax tree, typed AST views, and structural validation.

pub mod ast;
mod filled_text;
pub mod lexer;
mod name_case;
mod parser;
mod quote;
mod syntax_kind;
mod tree;
mod validate;

pub use filled_text::{values_of_check, values_of_runtime_text};
pub use lexer::{Lexed, Mode, Piece, Token, lex};
pub use name_case::{file_name_for, right_name};
pub use parser::{
    MAX_NESTING_DEPTH, Parse, file_takes_export, is_void_element, parse_file, runs_on_a_server,
};
pub use quote::{TextSource, TokenList};
// Entry points for examples, a whole file or a fragment of one, with `...` placeholders: for
// tests only.
#[doc(hidden)]
pub use parser::{
    parse_body_snippet, parse_config_snippet, parse_content_snippet, parse_example_file,
    parse_match_arms_snippet,
};
pub(crate) use syntax_kind::LarosLanguage;
pub use syntax_kind::SyntaxKind;
pub use tree::{
    SyntaxElement, SyntaxElementChildren, SyntaxNode, SyntaxNodeChildren, SyntaxNodePtr,
    SyntaxText, SyntaxToken,
};
pub use validate::{validate, validate_layouts, validate_words};
