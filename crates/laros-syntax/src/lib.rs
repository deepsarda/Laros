//! Lossless syntax front-end for Laros: 7-mode lexers, resilient parser,
//! `rowan` lossless CST, typed AST views, and structural validation.

pub mod ast;
pub mod lexer;
mod parser;
mod syntax_kind;
mod validate;

pub use lexer::{LexError, Lexed, Mode, Piece, Token, decode_utf8_source, lex};
pub use parser::{
    MAX_NESTING_DEPTH, Parse, SyntaxError, parse_body_snippet, parse_config_snippet,
    parse_content_snippet, parse_file, parse_match_arms_snippet,
};
pub use syntax_kind::{
    LarosLanguage, SyntaxElement, SyntaxKind, SyntaxNode, SyntaxNodePtr, SyntaxToken,
};
pub use validate::validate;
