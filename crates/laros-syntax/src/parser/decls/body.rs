//! What each declaration's braces hold, and reading it with its `{` or without one.

use laros_base::TextRange;
use laros_diagnostics::{Code, NoteId};

use crate::SyntaxKind;
use crate::parser::decls::{config, interface, items, lists, members, store, tokens};
use crate::parser::stmt::StmtList;
use crate::parser::{Nest, Parser, note, stmt};

/// What a declaration's braces hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Body {
    /// A function's statements.
    Code,
    /// The body of this: a component, a page or a layout.
    Ui(NoteId),
    /// A test's statements.
    Test,
    /// A `store`'s values and functions.
    Store,
    /// The fields of a record or a collection.
    Fields,
    /// The signatures that the `interface` with this name lists.
    Signatures(Option<TextRange>),
    /// The fields of an `interface` that's meant for a record.
    FieldsOfInterface,
    /// The functions of an `impl`.
    Functions,
    /// The settings of `config`.
    Config,
    /// The variables of an `env` block.
    Env,
    /// The groups of `tokens` or a `theme`.
    TokenGroups,
    /// The entries of one group.
    TokenEntries,
}

impl Body {
    /// What its braces are: a `config`'s hold `name: value`, as a record literal's do.
    pub(super) const fn nest(self) -> Nest {
        match self {
            Self::Config => Nest::Fields,
            _ => Nest::Block,
        }
    }

    /// Whether the braces are a type's, or an `impl`'s for one.
    pub(super) const fn is_of_a_type(self) -> bool {
        matches!(
            self,
            Self::Fields | Self::Signatures(_) | Self::FieldsOfInterface | Self::Functions
        )
    }

    /// Whether the braces hold code that gives a value: what a function returns, or markup.
    pub(super) const fn gives_a_value(self) -> bool {
        matches!(self, Self::Code | Self::Ui(_))
    }

    /// Reads the braces at the cursor.
    pub(super) fn in_braces(self, p: &mut Parser<'_>) {
        match self {
            Self::Code => stmt::parse_block(p),
            Self::Ui(what) => stmt::parse_body_of(p, what),
            Self::Test => stmt::parse_test_body(p),
            Self::Store => {
                p.nested_node(Nest::Block, |p| {
                    let block = p.start();
                    let open = p.current_range();
                    p.bump(); // `{`
                    self.items(p);
                    if p.at(SyntaxKind::R_BRACE) {
                        p.expect_close();
                    } else {
                        let opener = p.quote(open);
                        p.report_unclosed(open, Code::S021, [opener, note(NoteId::CloseBlock)]);
                    }
                    block.complete(p, SyntaxKind::BLOCK)
                });
            }
            _ => {
                let _ = p.nested(self.nest(), |p| {
                    p.bump(); // `{`
                    self.items(p);
                    p.expect_close();
                });
            }
        }
    }

    /// Reads the body at the cursor, whose `{` is missing, and the `}` after it when
    /// `at_own_close` says it's the body's.
    pub(super) fn without_brace(
        self,
        p: &mut Parser<'_>,
        at_own_close: impl FnOnce(&mut Parser<'_>) -> bool,
    ) {
        let node = match self {
            Self::Code | Self::Ui(_) | Self::Test | Self::Store => Some(p.start()),
            _ => None,
        };
        self.items(p);
        if at_own_close(p) {
            p.bump();
        }
        if let Some(block) = node {
            block.complete_unless_empty(p, SyntaxKind::BLOCK);
        }
    }

    /// Reads what the braces hold, up to the `}`, which it leaves.
    fn items(self, p: &mut Parser<'_>) {
        p.last_token_can_end_stmt = false;
        match self {
            Self::Code => stmt::in_function(p, |p| {
                stmt::parse_stmt_list(p, SyntaxKind::R_BRACE, StmtList::Code);
            }),
            Self::Ui(what) => stmt::parse_stmts_of_body(p, what),
            Self::Test => {
                let ctx = p.ctx().test_stmts();
                p.with_ctx(ctx, |p| {
                    stmt::parse_stmt_list(p, SyntaxKind::R_BRACE, StmtList::Code);
                });
            }
            Self::Store => store::parse_members(p),
            Self::Fields => {
                lists::parse_fields(p, SyntaxKind::R_BRACE, NoteId::AField, items::parse_field);
            }
            Self::FieldsOfInterface => {
                lists::parse_fields(
                    p,
                    SyntaxKind::R_BRACE,
                    NoteId::AField,
                    interface::parse_field,
                );
            }
            Self::Signatures(_) | Self::Functions => members::parse_functions(p, self),
            Self::Config => config::parse_config_entries(p, SyntaxKind::R_BRACE),
            Self::Env => config::parse_env_vars(p),
            Self::TokenGroups => tokens::parse_groups(p),
            Self::TokenEntries => tokens::parse_entries(p),
        }
    }

    /// Whether what stands at the cursor, on the line of a header whose `{` is missing, reads as
    /// the first item of this body, so the body starts there: `a: "#fff"` after `color`. Words
    /// that don't, like the `extends B` of a record, belong to neither.
    pub(super) fn starts_at_cursor(self, p: &mut Parser<'_>) -> bool {
        match self {
            Self::Code | Self::Ui(_) | Self::Test => at_statement(p),
            Self::Store => p.at(SyntaxKind::KW_MUT) || p.is_type_then_value_ident(),
            Self::Fields | Self::FieldsOfInterface => {
                p.at(SyntaxKind::AT) || p.is_type_then_value_ident() || at_key(p)
            }
            Self::Signatures(_) | Self::Functions => {
                matches!(p.current(), SyntaxKind::AT | SyntaxKind::KW_FUNCTION)
            }
            Self::Config => at_key(p),
            Self::Env => {
                p.at(SyntaxKind::AT) || p.at_contextual_kw("public") || p.is_type_then_value_ident()
            }
            Self::TokenGroups => p.at(SyntaxKind::NAME) && p.nth(1) == SyntaxKind::L_BRACE,
            Self::TokenEntries => at_key(p),
        }
    }
}

/// Whether `name:` stands at the cursor.
fn at_key(p: &mut Parser<'_>) -> bool {
    p.at(SyntaxKind::NAME) && p.nth(1) == SyntaxKind::COLON
}

/// Whether what stands at the cursor can only be a statement, never a word some other language
/// writes after a function's parameters (`throws Error`).
fn at_statement(p: &mut Parser<'_>) -> bool {
    match p.current() {
        SyntaxKind::KW_RETURN
        | SyntaxKind::KW_IF
        | SyntaxKind::KW_FOR
        | SyntaxKind::KW_WHILE
        | SyntaxKind::KW_MATCH
        | SyntaxKind::KW_MUT => true,
        SyntaxKind::LT => p.at_tag_start(),
        _ if p.is_type_then_value_ident() => true,
        SyntaxKind::NAME => matches!(
            p.nth(1),
            SyntaxKind::DOT | SyntaxKind::L_PAREN | SyntaxKind::EQ
        ),
        _ => false,
    }
}
