//! The words that start a declaration at a file's top level: the one list of them, which
//! both the file's item parser and its recovery set read.

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::decls::params::ParamSite;
use crate::parser::decls::strings::at_string;
use crate::parser::decls::{
    config, interface, items, nameless, newtype, parse_function_decl_body, tokens, union,
};

/// A declaration that a contextual word starts (Language specification → Lexical
/// structure → Keywords → Contextual keywords).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum DeclWord {
    Component,
    Page,
    Layout,
    Store,
    Record,
    Union,
    Newtype,
    Interface,
    Impl,
    Collection,
    Tag,
    Session,
    Cookie,
    Metric,
    Config,
    Tokens,
    Theme,
    Test,
    Messages,
}

impl DeclWord {
    const ALL: [(&'static str, Self); 19] = [
        ("component", Self::Component),
        ("page", Self::Page),
        ("layout", Self::Layout),
        ("store", Self::Store),
        ("record", Self::Record),
        ("union", Self::Union),
        ("newtype", Self::Newtype),
        ("interface", Self::Interface),
        ("impl", Self::Impl),
        ("collection", Self::Collection),
        ("tag", Self::Tag),
        ("session", Self::Session),
        ("cookie", Self::Cookie),
        ("metric", Self::Metric),
        ("config", Self::Config),
        ("tokens", Self::Tokens),
        ("theme", Self::Theme),
        ("test", Self::Test),
        ("messages", Self::Messages),
    ];

    fn of(word: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .find(|(text, _)| *text == word)
            .map(|&(_, decl)| decl)
    }

    /// Whether it's written before a name and then parameters or a body, so that both can stand
    /// there without the name.
    pub(super) const fn takes_name_then_more(self) -> bool {
        matches!(
            self,
            Self::Component
                | Self::Page
                | Self::Layout
                | Self::Store
                | Self::Record
                | Self::Union
                | Self::Interface
                | Self::Tag
        )
    }
}

/// Whether `word` starts a declaration at a file's top level, for text read without the cursor.
pub(in crate::parser) fn is_declaration_word(word: &str) -> bool {
    DeclWord::of(word).is_some()
}

/// The declaration word at the cursor, when it starts its declaration.
fn at_decl_word(p: &mut Parser<'_>) -> Option<DeclWord> {
    if p.at(SyntaxKind::NAME) {
        decl_word_at(p, 0)
    } else {
        None
    }
}

/// The declaration word that is lookahead token `n`, when it starts its declaration. A word
/// followed by what continues a setup statement's target or value (`page.title = "x"`,
/// `config(…)`, `test = 1`) is that statement's name instead: no declaration continues that way,
/// and a file's top level holds both (Language specification → Declarations → The order of parts).
/// A `.` or an `=` continues it from the next line too, and a `(` or a `[` there starts another
/// (Language specification → Lexical structure → Statements and line breaks, rule 2). One that only
/// lacks its name still is one: `component (string title) { … }`. The text itself is read, past a
/// line the second parse ends a suspect at.
pub(super) fn decl_word_at(p: &mut Parser<'_>, n: usize) -> Option<DeclWord> {
    if p.raw_token(n).0 != SyntaxKind::NAME {
        return None;
    }
    let word = DeclWord::of(p.nth_text(n))?;
    let (next, _, next_on_new_line) = p.raw_token(n + 1);
    let continues_setup = match next {
        SyntaxKind::DOT
        | SyntaxKind::QUESTION_DOT
        | SyntaxKind::EQ
        | SyntaxKind::PLUS_EQ
        | SyntaxKind::MINUS_EQ
        | SyntaxKind::STAR_EQ
        | SyntaxKind::SLASH_EQ
        | SyntaxKind::PERCENT_EQ => true,
        SyntaxKind::L_PAREN | SyntaxKind::L_BRACKET => !next_on_new_line,
        _ => false,
    };
    if !continues_setup {
        return Some(word);
    }
    let declares_still = match next {
        // `cookie (string | null)[] a`
        SyntaxKind::L_PAREN if matches!(word, DeclWord::Cookie | DeclWord::Metric) => {
            nameless::parens_of_type_at(p, n + 1)
        }
        SyntaxKind::L_PAREN => word.takes_name_then_more() && nameless::params_at(p, n + 1),
        SyntaxKind::EQ => word == DeclWord::Union && nameless::members_at(p, n + 2),
        _ => false,
    };
    declares_still.then_some(word)
}

/// Whether the word at the cursor starts the line below an item that broke off, and another item
/// with it, which stays one (Recovery, rule 3): a declaration, a constant or a setup statement. A
/// word alone on its line, or with one of `goes_on` after it, is more of the broken item.
pub(super) fn at_item_below(p: &mut Parser<'_>, goes_on: &[SyntaxKind]) -> bool {
    let next = p.nth(1);
    p.at(SyntaxKind::NAME)
        && p.current_break_before()
        && !p.nth_break_before(1)
        && next != SyntaxKind::EOF
        && !goes_on.contains(&next)
}

/// Whether a declaration only a file's top level holds starts at the cursor: `record Item { … }`.
/// It asks for what follows the word too, since inside a body the word alone can be a name.
pub(crate) fn at_declaration(p: &mut Parser<'_>) -> bool {
    is_declaration_at(p, 0)
}

/// [`at_declaration`] for lookahead token `n`.
pub(crate) fn is_declaration_at(p: &mut Parser<'_>, n: usize) -> bool {
    let Some(word) = decl_word_at(p, n) else {
        return false;
    };
    !p.nth_break_before(n + 1)
        && match p.nth(n + 1) {
            SyntaxKind::NAME
            | SyntaxKind::L_BRACE
            | SyntaxKind::STRING_OPEN
            | SyntaxKind::L_PAREN // its name is missing
            | SyntaxKind::EQ => true,
            // `cookie string theme { … }`
            SyntaxKind::KW_STRING | SyntaxKind::KW_NUMBER | SyntaxKind::KW_BOOLEAN => {
                matches!(word, DeclWord::Cookie | DeclWord::Metric)
            }
            _ => false,
        }
}

/// Whether a declaration's type is missing, and the declaration on the line below starts at the
/// cursor: `cookie` above `record R { … }` or `number n = 1`. Its own word is no type, since no
/// type Laros can name starts with a lowercase letter, and a type that's meant has no value.
pub(super) fn at_declaration_for_type(p: &mut Parser<'_>) -> bool {
    p.current_break_before() && (at_declaration(p) || is_constant_at(p, 0))
}

/// Whether a declaration of any kind stands at lookahead token `n`, up to where its value or its body
/// starts: `function`, `record Item {`, `string title =`.
pub(super) fn is_any_declaration_at(p: &mut Parser<'_>, n: usize) -> bool {
    p.nth(n) == SyntaxKind::KW_FUNCTION || is_declaration_at(p, n) || is_constant_at(p, n)
}

/// [`at_declaration_for_type`] for a declaration's name, which can be any word: `store` above
/// `config { … }`, `page` above `test() { … }` and `collection` above `record from "…"` have one.
pub(super) fn at_declaration_for_name(p: &mut Parser<'_>) -> bool {
    at_declaration_for_type(p)
        && !matches!(
            p.nth(1),
            SyntaxKind::L_BRACE | SyntaxKind::L_PAREN | SyntaxKind::EQ
        )
        && !(p.nth_is_contextual_kw(1, "from") && at_string(p, 2))
}

/// Whether a type, a name and an `=` stand at lookahead token `n` on one line.
fn is_constant_at(p: &mut Parser<'_>, n: usize) -> bool {
    let Some(name) = p.scan_type_lookahead(n) else {
        return false;
    };
    p.nth(name) == SyntaxKind::NAME
        && p.nth(name + 1) == SyntaxKind::EQ
        && !p.nth_break_before(name)
        && !p.nth_break_before(name + 1)
}

/// Whether the cursor stands at a token that starts a file's next item: a top level's
/// recovery set (Compiler → The front end → The parser → Recovery, rule 1).
pub(super) fn at_top_level_recovery(p: &mut Parser<'_>) -> bool {
    matches!(
        p.current(),
        SyntaxKind::KW_IMPORT
            | SyntaxKind::AT
            | SyntaxKind::KW_EXPORT
            | SyntaxKind::KW_EXPOSE
            | SyntaxKind::KW_FUNCTION
    ) || at_decl_word(p).is_some()
}

/// Whether the file ends at lookahead token `n`, or an item only its top level holds, or a
/// constant, starts there, in the text itself.
pub(super) fn ends_or_starts_item(p: &mut Parser<'_>, n: usize) -> bool {
    matches!(
        p.raw_token(n).0,
        SyntaxKind::EOF
            | SyntaxKind::KW_IMPORT
            | SyntaxKind::AT
            | SyntaxKind::KW_EXPORT
            | SyntaxKind::KW_EXPOSE
            | SyntaxKind::KW_FUNCTION
            | SyntaxKind::KW_STRING
            | SyntaxKind::KW_NUMBER
            | SyntaxKind::KW_BOOLEAN
    ) || decl_word_at(p, n).is_some()
}

/// Parses the declaration a `function` or a declaration word at the cursor starts, after
/// its attributes and visibility, and returns its kind; `None` when none starts here.
pub(super) fn parse_declaration_after_prefix(p: &mut Parser<'_>) -> Option<SyntaxKind> {
    if p.at(SyntaxKind::KW_FUNCTION) {
        parse_function_decl_body(p);
        return Some(SyntaxKind::FUNCTION_DECL);
    }
    Some(match at_decl_word(p)? {
        DeclWord::Component => items::parse_ui_decl(p, ParamSite::Component),
        DeclWord::Page => items::parse_ui_decl(p, ParamSite::Page),
        DeclWord::Layout => items::parse_ui_decl(p, ParamSite::Layout),
        DeclWord::Store => items::parse_store_decl(p),
        DeclWord::Record => items::parse_record_decl(p),
        DeclWord::Union => union::parse_union_decl(p),
        DeclWord::Newtype => newtype::parse_newtype_decl(p),
        DeclWord::Interface => interface::parse_interface_decl(p),
        DeclWord::Impl => items::parse_impl_decl(p),
        DeclWord::Collection => items::parse_collection_decl(p),
        DeclWord::Tag => items::parse_tag_decl(p),
        DeclWord::Session => items::parse_session_decl(p),
        DeclWord::Cookie => items::parse_named_value_decl(p, SyntaxKind::COOKIE_DECL),
        DeclWord::Metric => items::parse_named_value_decl(p, SyntaxKind::METRIC_DECL),
        DeclWord::Config => config::parse_config_decl(p),
        DeclWord::Tokens => tokens::parse_tokens_decl(p, SyntaxKind::TOKENS_DECL),
        DeclWord::Theme => tokens::parse_tokens_decl(p, SyntaxKind::THEME_DECL),
        DeclWord::Test => items::parse_test_decl(p),
        DeclWord::Messages => items::parse_later_messages(p),
    })
}
