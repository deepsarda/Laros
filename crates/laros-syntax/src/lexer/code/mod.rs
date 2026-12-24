//! Code-mode token table and simple token mapping powered by `logos 0.16.2`.

mod backticks;
mod joined_names;
mod js_string;
mod python_code;
mod python_string;
mod scan;
mod tagging_value;

use laros_diagnostics::{Arg, Code, Diagnostic, NoteId};
use logos::Logos;

use crate::SyntaxKind;
use crate::lexer::Src;

pub(crate) use js_string::{closes_refused_string, from_its_quote};
pub(crate) use scan::lex_code;
pub(crate) use tagging_value::type_args_start;

#[derive(Logos, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum CodeToken {
    // --- Trivia ---
    #[regex(r"[ \t]+")]
    Whitespace,
    #[regex(r"\r\n|\n")]
    Newline,
    #[token("<!--")]
    CommentStart,
    #[token("-->")]
    StrayCommentEnd,
    #[token("//")]
    RefusedLineComment,
    #[token("/*")]
    RefusedBlockComment,

    // --- Strings & placeholders ---
    #[token("\"\"\"")]
    MultilineQuote,
    #[token("\"")]
    Quote,
    #[token("'")]
    SingleQuote,
    #[token("`")]
    Backtick,
    #[token("...")]
    DotDotDot,
    #[token("…")]
    Ellipsis,

    // --- Operators (multi-char before single-char) ---
    #[token("**=")]
    #[token("&=")]
    #[token("|=")]
    #[token("^=")]
    #[token("~=")]
    #[token("??=")]
    #[token("&&=")]
    #[token("||=")]
    RefusedAssign,
    #[token("===")]
    RefusedEqEqEq,
    #[token("!==")]
    RefusedBangEqEq,
    #[token("**")]
    RefusedStarStar,
    #[token("++")]
    RefusedPlusPlus,
    #[token("--")]
    RefusedMinusMinus,
    #[token("==")]
    EqEq,
    #[token("!=")]
    BangEq,
    #[token("<=")]
    LtEq,
    #[token("&&")]
    AmpAmp,
    #[token("||")]
    PipePipe,
    #[token("??")]
    QuestionQuestion,
    #[token("?.")]
    QuestionDot,
    #[token("+=")]
    PlusEq,
    #[token("-=")]
    MinusEq,
    #[token("*=")]
    StarEq,
    #[token("/=")]
    SlashEq,
    #[token("%=")]
    PercentEq,
    #[token("=>")]
    FatArrow,
    #[token("@{")]
    AtBrace,

    // Single-char operators & punctuation
    #[token("+")]
    Plus,
    #[token("-")]
    Minus,
    #[token("*")]
    Star,
    #[token("/")]
    Slash,
    #[token("%")]
    Percent,
    #[token("<")]
    Lt,
    #[token(">")]
    Gt,
    #[token("!")]
    Bang,
    #[token("?")]
    Question,
    #[token("=")]
    Eq,
    #[token(".")]
    Dot,
    #[token(",")]
    Comma,
    #[token(":")]
    Colon,
    #[token(";")]
    Semi,
    #[token("(")]
    LParen,
    #[token(")")]
    RParen,
    #[token("[")]
    LBracket,
    #[token("]")]
    RBracket,
    #[token("{")]
    LBrace,
    #[token("}")]
    RBrace,
    #[token("@")]
    At,
    #[token("|")]
    Pipe,

    // Refused single-char JS bitwise operators
    #[token("&")]
    RefusedBitAnd,
    #[token("^")]
    RefusedBitXor,
    #[token("~")]
    RefusedBitNot,

    // --- Numbers & Identifiers ---
    #[regex(r"0[xXbBoO][0-9a-zA-Z_]*|[0-9][0-9_]*(\.[0-9_]*)?([eE][+-]?[0-9_]*[0-9][0-9_]*)?[a-zA-Z0-9_]*")]
    NumberLike,
    #[regex(r"\.[0-9][0-9a-zA-Z_]*")]
    DotDigit,
    #[regex(r"[a-zA-Z_][a-zA-Z0-9_]*")]
    Name,
}

/// The kind of a token that needs no scanning of its own, with its error if it's a
/// refused JavaScript operator; `None` for the tokens `lex_code` scans itself (trivia,
/// strings, numbers and names).
pub(super) fn map_simple_code_token(
    src: Src<'_>,
    tok: CodeToken,
    offset: usize,
    len: usize,
) -> Option<(SyntaxKind, Option<Diagnostic>)> {
    let end = offset + len;
    let op = || src.quote(offset, end);
    let note = |id| Arg::Note(id, [].into());
    let write_x = |op: &str| Arg::Note(NoteId::WriteXAndOne, [Arg::Text(op.into())].into());
    let kind = match tok {
        CodeToken::MultilineQuote => SyntaxKind::MULTILINE_STRING_OPEN,
        CodeToken::Quote => SyntaxKind::STRING_OPEN,
        CodeToken::DotDotDot | CodeToken::Ellipsis => SyntaxKind::PLACEHOLDER,
        CodeToken::EqEq => SyntaxKind::EQ_EQ,
        CodeToken::BangEq => SyntaxKind::BANG_EQ,
        CodeToken::LtEq => SyntaxKind::LT_EQ,
        CodeToken::AmpAmp => SyntaxKind::AMP_AMP,
        CodeToken::PipePipe => SyntaxKind::PIPE_PIPE,
        CodeToken::QuestionQuestion => SyntaxKind::QUESTION_QUESTION,
        CodeToken::QuestionDot => SyntaxKind::QUESTION_DOT,
        CodeToken::PlusEq => SyntaxKind::PLUS_EQ,
        CodeToken::MinusEq => SyntaxKind::MINUS_EQ,
        CodeToken::StarEq => SyntaxKind::STAR_EQ,
        CodeToken::SlashEq => SyntaxKind::SLASH_EQ,
        CodeToken::PercentEq => SyntaxKind::PERCENT_EQ,
        CodeToken::FatArrow => SyntaxKind::FAT_ARROW,
        CodeToken::AtBrace => SyntaxKind::AT_BRACE,
        CodeToken::Plus => SyntaxKind::PLUS,
        CodeToken::Minus => SyntaxKind::MINUS,
        CodeToken::Star => SyntaxKind::STAR,
        CodeToken::Slash => SyntaxKind::SLASH,
        CodeToken::Percent => SyntaxKind::PERCENT,
        CodeToken::Lt => SyntaxKind::LT,
        CodeToken::Gt => SyntaxKind::GT,
        CodeToken::Bang => SyntaxKind::BANG,
        CodeToken::Question => SyntaxKind::QUESTION,
        CodeToken::Eq => SyntaxKind::EQ,
        CodeToken::Dot => SyntaxKind::DOT,
        CodeToken::Comma => SyntaxKind::COMMA,
        CodeToken::Colon => SyntaxKind::COLON,
        CodeToken::Semi => SyntaxKind::SEMI,
        CodeToken::LParen => SyntaxKind::L_PAREN,
        CodeToken::RParen => SyntaxKind::R_PAREN,
        CodeToken::LBracket => SyntaxKind::L_BRACKET,
        CodeToken::RBracket => SyntaxKind::R_BRACKET,
        CodeToken::LBrace => SyntaxKind::L_BRACE,
        CodeToken::RBrace => SyntaxKind::R_BRACE,
        CodeToken::At => SyntaxKind::AT,
        CodeToken::Pipe => SyntaxKind::PIPE,
        // Reported where it assigns, as `<<=` is, which only the parser can tell from a `<`.
        CodeToken::RefusedAssign => SyntaxKind::REFUSED_ASSIGN,

        // The refused JavaScript operators (Language specification → Lexical structure → Operators
        // and punctuation): one error each, whose fix is the table's right column.
        CodeToken::RefusedEqEqEq => {
            let args = [op(), Arg::Text("==".into())];
            let err = src.fixable_error(Code::S014, (offset, end), args, "==");
            return Some((SyntaxKind::REFUSED_EQ_EQ_EQ, Some(err)));
        }
        CodeToken::RefusedBangEqEq => {
            let args = [op(), Arg::Text("!=".into())];
            let err = src.fixable_error(Code::S014, (offset, end), args, "!=");
            return Some((SyntaxKind::REFUSED_BANG_EQ_EQ, Some(err)));
        }
        CodeToken::RefusedStarStar => {
            return Some((
                SyntaxKind::REFUSED_STAR_STAR,
                Some(src.error(Code::S056, offset, end, [])),
            ));
        }
        CodeToken::RefusedPlusPlus => {
            let args = [op(), note(NoteId::Increment), write_x("+=")];
            return Some((
                SyntaxKind::REFUSED_PLUS_PLUS,
                Some(src.error(Code::S055, offset, end, args)),
            ));
        }
        CodeToken::RefusedMinusMinus => {
            let args = [op(), note(NoteId::Decrement), write_x("-=")];
            return Some((
                SyntaxKind::REFUSED_MINUS_MINUS,
                Some(src.error(Code::S055, offset, end, args)),
            ));
        }
        CodeToken::RefusedBitAnd => {
            let args = [op(), note(NoteId::And)];
            return Some((
                SyntaxKind::REFUSED_BIT_AND,
                Some(src.error(Code::S058, offset, end, args)),
            ));
        }
        CodeToken::RefusedBitXor => {
            let args = [op(), note(NoteId::BitwiseXor)];
            return Some((
                SyntaxKind::REFUSED_BIT_XOR,
                Some(src.error(Code::S057, offset, end, args)),
            ));
        }
        CodeToken::RefusedBitNot => {
            let args = [op(), note(NoteId::BitwiseNot)];
            return Some((
                SyntaxKind::REFUSED_BIT_NOT,
                Some(src.error(Code::S057, offset, end, args)),
            ));
        }

        CodeToken::Whitespace
        | CodeToken::Newline
        | CodeToken::CommentStart
        | CodeToken::StrayCommentEnd
        | CodeToken::RefusedLineComment
        | CodeToken::RefusedBlockComment
        | CodeToken::SingleQuote
        | CodeToken::Backtick
        | CodeToken::NumberLike
        | CodeToken::DotDigit
        | CodeToken::Name => return None,
    };
    Some((kind, None))
}
