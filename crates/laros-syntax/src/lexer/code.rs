//! Code-mode lexer powered by `logos 0.16.2`.

use laros_diagnostics::{Arg, Code};
use logos::Logos;
use smallvec::SmallVec;

use crate::SyntaxKind;
use crate::lexer::{
    LexError, Lexed, Piece, Token, number, range_usize, scan_nested_comment,
    scan_refused_block_comment, scan_refused_line_comment, ts, unexpected_char_error,
};

#[derive(Logos, Debug, Clone, Copy, PartialEq, Eq)]
enum CodeToken {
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

pub(crate) fn lex_code(text: &str, mut offset: usize) -> Lexed {
    let mut trivia: SmallVec<[Piece; 2]> = SmallVec::new();
    let mut errors: SmallVec<[LexError; 1]> = SmallVec::new();
    let mut break_before = false;

    // Leading UTF-8 BOM at byte 0 is trivia (`BOM`). Anywhere else it's `ERROR_CHAR`.
    if offset == 0 && text.starts_with('\u{feff}') {
        trivia.push(Piece {
            kind: SyntaxKind::BOM,
            len: ts(3),
        });
        offset = 3;
    }

    loop {
        if offset >= text.len() {
            return Lexed {
                trivia,
                token: Token {
                    kind: SyntaxKind::EOF,
                    len: ts(0),
                    break_before,
                },
                errors,
            };
        }

        let slice = &text[offset..];
        let mut lexer = CodeToken::lexer(slice);
        let Some(next) = lexer.next() else {
            return Lexed {
                trivia,
                token: Token {
                    kind: SyntaxKind::EOF,
                    len: ts(0),
                    break_before,
                },
                errors,
            };
        };

        let raw_len = lexer.span().end;
        let raw_str = &slice[..raw_len];

        match next {
            Ok(CodeToken::Whitespace) => {
                trivia.push(Piece {
                    kind: SyntaxKind::WHITESPACE,
                    len: ts(raw_len),
                });
                offset += raw_len;
            }
            Ok(CodeToken::Newline) => {
                trivia.push(Piece {
                    kind: SyntaxKind::NEWLINE,
                    len: ts(raw_len),
                });
                break_before = true;
                offset += raw_len;
            }
            Ok(CodeToken::CommentStart) => {
                let (len, has_nl, err) = scan_nested_comment(text, offset);
                trivia.push(Piece {
                    kind: SyntaxKind::COMMENT,
                    len: ts(len),
                });
                if has_nl {
                    break_before = true;
                }
                if let Some(e) = err {
                    errors.push(e);
                }
                offset += len;
            }
            Ok(CodeToken::StrayCommentEnd) => {
                trivia.push(Piece {
                    kind: SyntaxKind::COMMENT,
                    len: ts(raw_len),
                });
                errors.push(LexError {
                    code: Code::S005,
                    range: range_usize(offset, offset + raw_len),
                    args: Box::new([]),
                    safe_replacement: None,
                });
                offset += raw_len;
            }
            Ok(CodeToken::RefusedLineComment) => {
                let (len, err) = scan_refused_line_comment(text, offset);
                trivia.push(Piece {
                    kind: SyntaxKind::COMMENT,
                    len: ts(len),
                });
                errors.push(err);
                offset += len;
            }
            Ok(CodeToken::RefusedBlockComment) => {
                let (len, has_nl, err) = scan_refused_block_comment(text, offset);
                trivia.push(Piece {
                    kind: SyntaxKind::COMMENT,
                    len: ts(len),
                });
                if has_nl {
                    break_before = true;
                }
                errors.push(err);
                offset += len;
            }

            // --- Non-trivia tokens ---
            Ok(CodeToken::Name) => {
                // Check if non-ASCII letters immediately follow an ASCII name prefix (e.g. `gr` + `öße`).
                let full_len = extend_non_ascii_ident(text, offset, raw_len);
                if full_len > raw_len {
                    let full_name = &text[offset..offset + full_len];
                    errors.push(LexError {
                        code: Code::S013,
                        range: range_usize(offset, offset + full_len),
                        args: Box::new([Arg::Text(full_name.into())]),
                        safe_replacement: None,
                    });
                    return Lexed {
                        trivia,
                        token: Token {
                            kind: SyntaxKind::NAME,
                            len: ts(full_len),
                            break_before,
                        },
                        errors,
                    };
                }

                if raw_str == "_" {
                    return Lexed {
                        trivia,
                        token: Token {
                            kind: SyntaxKind::UNDERSCORE,
                            len: ts(1),
                            break_before,
                        },
                        errors,
                    };
                }

                let kw = SyntaxKind::from_keyword(raw_str);
                // Tagged string: identifier directly followed by `"` or `"""` with no whitespace.
                if kw == SyntaxKind::NAME && text.as_bytes().get(offset + raw_len) == Some(&b'"') {
                    return Lexed {
                        trivia,
                        token: Token {
                            kind: SyntaxKind::TAGGED_STRING_NAME,
                            len: ts(raw_len),
                            break_before,
                        },
                        errors,
                    };
                }

                return Lexed {
                    trivia,
                    token: Token {
                        kind: kw,
                        len: ts(raw_len),
                        break_before,
                    },
                    errors,
                };
            }
            Ok(CodeToken::NumberLike) => {
                let res = number::classify_number(raw_str, offset);
                if let Some(e) = res.error {
                    errors.push(e);
                }
                return Lexed {
                    trivia,
                    token: Token {
                        kind: res.kind,
                        len: ts(res.len),
                        break_before,
                    },
                    errors,
                };
            }
            Ok(CodeToken::DotDigit) => {
                let res = number::classify_dot_digit(raw_str, offset);
                if let Some(e) = res.error {
                    errors.push(e);
                }
                return Lexed {
                    trivia,
                    token: Token {
                        kind: res.kind,
                        len: ts(res.len),
                        break_before,
                    },
                    errors,
                };
            }
            Ok(CodeToken::SingleQuote) => {
                let (len, err) = scan_bad_string(text, offset, b'\'', "single ones");
                errors.push(err);
                return Lexed {
                    trivia,
                    token: Token {
                        kind: SyntaxKind::BAD_STRING,
                        len: ts(len),
                        break_before,
                    },
                    errors,
                };
            }
            Ok(CodeToken::Backtick) => {
                let (len, err) = scan_bad_string(text, offset, b'`', "backticks");
                errors.push(err);
                return Lexed {
                    trivia,
                    token: Token {
                        kind: SyntaxKind::BAD_STRING,
                        len: ts(len),
                        break_before,
                    },
                    errors,
                };
            }
            Ok(tok) => {
                let (kind, maybe_err) = map_simple_code_token(tok, offset, raw_len);
                if let Some(e) = maybe_err {
                    errors.push(e);
                }
                return Lexed {
                    trivia,
                    token: Token {
                        kind,
                        len: ts(raw_len),
                        break_before,
                    },
                    errors,
                };
            }
            Err(()) => {
                // Non-ASCII letter starting an identifier (e.g. `größe`, `über`): read whole word as NAME with S013!
                let first_ch = slice.chars().next().expect("non-empty slice");
                if first_ch.is_alphabetic() {
                    let full_len = extend_non_ascii_ident(text, offset, first_ch.len_utf8());
                    let full_name = &text[offset..offset + full_len];
                    errors.push(LexError {
                        code: Code::S013,
                        range: range_usize(offset, offset + full_len),
                        args: Box::new([Arg::Text(full_name.into())]),
                        safe_replacement: None,
                    });
                    return Lexed {
                        trivia,
                        token: Token {
                            kind: SyntaxKind::NAME,
                            len: ts(full_len),
                            break_before,
                        },
                        errors,
                    };
                }

                // Unexpected character skipped as `ERROR_CHAR` trivia.
                let ch_len = first_ch.len_utf8();
                trivia.push(Piece {
                    kind: SyntaxKind::ERROR_CHAR,
                    len: ts(ch_len),
                });
                errors.push(unexpected_char_error(first_ch, offset, offset + ch_len));
                offset += ch_len;
            }
        }
    }
}

fn extend_non_ascii_ident(text: &str, start: usize, initial_len: usize) -> usize {
    let mut len = initial_len;
    for ch in text[start + initial_len..].chars() {
        if ch.is_alphanumeric() || ch == '_' {
            len += ch.len_utf8();
        } else {
            break;
        }
    }
    len
}

fn scan_bad_string(text: &str, start: usize, delim: u8, kind_desc: &str) -> (usize, LexError) {
    let bytes = text.as_bytes();
    let mut i = start + 1;
    let mut closed = false;
    while i < bytes.len() && bytes[i] != b'\n' && bytes[i] != b'\r' {
        if bytes[i] == b'\\'
            && i + 1 < bytes.len()
            && bytes[i + 1] != b'\n'
            && bytes[i + 1] != b'\r'
        {
            i += 2;
        } else if bytes[i] == delim {
            i += 1;
            closed = true;
            break;
        } else {
            i += 1;
        }
    }
    let raw = &text[start..i];
    let inner_end = if closed { i - 1 } else { i };
    let inner = &text[start + 1..inner_end];
    let fixed = format!("\"{}\"", inner.replace('"', "\\\""));

    let err = LexError {
        code: Code::S006,
        range: range_usize(start, i),
        args: Box::new([
            Arg::Text(raw.into()),
            Arg::Text(kind_desc.into()),
            Arg::Text(fixed.clone().into()),
        ]),
        safe_replacement: Some(fixed),
    };
    (i - start, err)
}

fn map_simple_code_token(
    tok: CodeToken,
    offset: usize,
    len: usize,
) -> (SyntaxKind, Option<LexError>) {
    let range = range_usize(offset, offset + len);
    match tok {
        CodeToken::MultilineQuote => (SyntaxKind::MULTILINE_STRING_OPEN, None),
        CodeToken::Quote => (SyntaxKind::STRING_OPEN, None),
        CodeToken::DotDotDot | CodeToken::Ellipsis => (SyntaxKind::PLACEHOLDER, None),
        CodeToken::EqEq => (SyntaxKind::EQ_EQ, None),
        CodeToken::BangEq => (SyntaxKind::BANG_EQ, None),
        CodeToken::LtEq => (SyntaxKind::LT_EQ, None),
        CodeToken::AmpAmp => (SyntaxKind::AMP_AMP, None),
        CodeToken::PipePipe => (SyntaxKind::PIPE_PIPE, None),
        CodeToken::QuestionQuestion => (SyntaxKind::QUESTION_QUESTION, None),
        CodeToken::QuestionDot => (SyntaxKind::QUESTION_DOT, None),
        CodeToken::PlusEq => (SyntaxKind::PLUS_EQ, None),
        CodeToken::MinusEq => (SyntaxKind::MINUS_EQ, None),
        CodeToken::StarEq => (SyntaxKind::STAR_EQ, None),
        CodeToken::SlashEq => (SyntaxKind::SLASH_EQ, None),
        CodeToken::PercentEq => (SyntaxKind::PERCENT_EQ, None),
        CodeToken::FatArrow => (SyntaxKind::FAT_ARROW, None),
        CodeToken::AtBrace => (SyntaxKind::AT_BRACE, None),
        CodeToken::Plus => (SyntaxKind::PLUS, None),
        CodeToken::Minus => (SyntaxKind::MINUS, None),
        CodeToken::Star => (SyntaxKind::STAR, None),
        CodeToken::Slash => (SyntaxKind::SLASH, None),
        CodeToken::Percent => (SyntaxKind::PERCENT, None),
        CodeToken::Lt => (SyntaxKind::LT, None),
        CodeToken::Gt => (SyntaxKind::GT, None),
        CodeToken::Bang => (SyntaxKind::BANG, None),
        CodeToken::Question => (SyntaxKind::QUESTION, None),
        CodeToken::Eq => (SyntaxKind::EQ, None),
        CodeToken::Dot => (SyntaxKind::DOT, None),
        CodeToken::Comma => (SyntaxKind::COMMA, None),
        CodeToken::Colon => (SyntaxKind::COLON, None),
        CodeToken::Semi => (SyntaxKind::SEMI, None),
        CodeToken::LParen => (SyntaxKind::L_PAREN, None),
        CodeToken::RParen => (SyntaxKind::R_PAREN, None),
        CodeToken::LBracket => (SyntaxKind::L_BRACKET, None),
        CodeToken::RBracket => (SyntaxKind::R_BRACKET, None),
        CodeToken::LBrace => (SyntaxKind::L_BRACE, None),
        CodeToken::RBrace => (SyntaxKind::R_BRACE, None),
        CodeToken::At => (SyntaxKind::AT, None),
        CodeToken::Pipe => (SyntaxKind::PIPE, None),

        CodeToken::RefusedEqEqEq => (
            SyntaxKind::REFUSED_EQ_EQ_EQ,
            Some(LexError {
                code: Code::S014,
                range,
                args: Box::new([
                    Arg::Text("`===` is JavaScript's. Laros's `==` always compares values".into()),
                    Arg::Text("Write `==` instead of `===`.".into()),
                ]),
                safe_replacement: Some(String::from("==")),
            }),
        ),
        CodeToken::RefusedBangEqEq => (
            SyntaxKind::REFUSED_BANG_EQ_EQ,
            Some(LexError {
                code: Code::S014,
                range,
                args: Box::new([
                    Arg::Text("`!==` is JavaScript's. Laros's `!=` always compares values".into()),
                    Arg::Text("Write `!=` instead of `!==`.".into()),
                ]),
                safe_replacement: Some(String::from("!=")),
            }),
        ),
        CodeToken::RefusedStarStar => (
            SyntaxKind::REFUSED_STAR_STAR,
            Some(LexError {
                code: Code::S014,
                range,
                args: Box::new([
                    Arg::Text("`**` is JavaScript's, and Laros has no exponent operator".into()),
                    Arg::Text("Write `math.pow(a, b)`.".into()),
                ]),
                safe_replacement: None,
            }),
        ),
        CodeToken::RefusedPlusPlus => (
            SyntaxKind::REFUSED_PLUS_PLUS,
            Some(LexError {
                code: Code::S014,
                range,
                args: Box::new([
                    Arg::Text("`++` is JavaScript's, and Laros has no increment".into()),
                    Arg::Text("Write `x += 1`.".into()),
                ]),
                safe_replacement: None,
            }),
        ),
        CodeToken::RefusedMinusMinus => (
            SyntaxKind::REFUSED_MINUS_MINUS,
            Some(LexError {
                code: Code::S014,
                range,
                args: Box::new([
                    Arg::Text("`--` is JavaScript's, and Laros has no decrement".into()),
                    Arg::Text("Write `x -= 1`.".into()),
                ]),
                safe_replacement: None,
            }),
        ),
        CodeToken::RefusedBitAnd => (
            SyntaxKind::REFUSED_BIT_AND,
            Some(LexError {
                code: Code::S014,
                range,
                args: Box::new([
                    Arg::Text(
                        "`&` is JavaScript's bitwise operator, which Laros doesn't have".into(),
                    ),
                    Arg::Text(
                        "Use functions in `math` for bitwise operations, or `&&` for boolean and."
                            .into(),
                    ),
                ]),
                safe_replacement: None,
            }),
        ),
        CodeToken::RefusedBitXor => (
            SyntaxKind::REFUSED_BIT_XOR,
            Some(LexError {
                code: Code::S014,
                range,
                args: Box::new([
                    Arg::Text(
                        "`^` is JavaScript's bitwise XOR operator, which Laros doesn't have".into(),
                    ),
                    Arg::Text("Use functions in `math` for bitwise operations.".into()),
                ]),
                safe_replacement: None,
            }),
        ),
        CodeToken::RefusedBitNot => (
            SyntaxKind::REFUSED_BIT_NOT,
            Some(LexError {
                code: Code::S014,
                range,
                args: Box::new([
                    Arg::Text(
                        "`~` is JavaScript's bitwise NOT operator, which Laros doesn't have".into(),
                    ),
                    Arg::Text("Use functions in `math` for bitwise operations.".into()),
                ]),
                safe_replacement: None,
            }),
        ),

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
        | CodeToken::Name => unreachable!("handled explicitly in lex_code"),
    }
}
