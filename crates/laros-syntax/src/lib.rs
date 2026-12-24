//! Lossless syntax front end for Laros: the lexers (one per mode), the resilient parser, the
//! lossless syntax tree, typed AST views, and structural validation.

pub mod ast;
pub mod lexer;
mod name_case;
mod parser;
mod quote;
mod replaced_globals;
mod syntax_kind;
mod tree;
mod validate;

pub use lexer::{Lexed, Mode, Piece, Token, lex};
pub use name_case::right_name;
pub use parser::{
    MAX_NESTING_DEPTH, Parse, TypeInLaros, TypeTokens, WrittenOut, foreign_type, parse_file,
    starting_value_example, type_in_laros,
};
pub use quote::{TextSource, TokenList};
pub use replaced_globals::{Replacement, replaced_js_global};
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
pub use validate::validate;
