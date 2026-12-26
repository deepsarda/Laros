//! Complete token and composite CST node kinds for Laros, plus the `rowan`
//! [`LarosLanguage`] implementation (100% safe Rust, zero `unsafe`).

use rowan::Language;

/// Helper macro defining `SyntaxKind` with safe, exhaustive `u16` round-trip
/// conversion (no `unsafe` transmute needed).
macro_rules! define_syntax_kind {
    (
        tokens: [ $($tok:ident),* $(,)? ],
        nodes: [ $($node:ident),* $(,)? ]
    ) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        #[allow(non_camel_case_types)]
        #[repr(u16)]
        pub enum SyntaxKind {
            $($tok,)*
            $($node,)*
        }

        impl SyntaxKind {
            /// All composite CST node kinds (used by `xtask` / parity tests against
            /// `laros.ungram`).
            pub const ALL_NODE_KINDS: &'static [Self] = &[
                $(Self::$node,)*
            ];

            /// Every kind, in declaration order: a kind's discriminant is its index.
            const ALL: &'static [Self] = &[
                $(Self::$tok,)*
                $(Self::$node,)*
            ];

            /// Converts a raw `u16` back into [`SyntaxKind`]: one table lookup.
            ///
            /// # Panics
            /// Panics if `raw` is not a valid `SyntaxKind` discriminant.
            #[must_use]
            pub const fn from_u16(raw: u16) -> Self {
                assert!(
                    (raw as usize) < Self::ALL.len(),
                    "invalid SyntaxKind raw discriminant"
                );
                Self::ALL[raw as usize]
            }

            /// Returns `true` if this kind represents a composite CST node (not a leaf token).
            #[must_use]
            pub const fn is_node(self) -> bool {
                matches!(self, $(Self::$node)|*)
            }
        }

        // `from_u16` indexes `ALL` by discriminant, so each kind must sit at its own.
        const _: () = {
            let mut i = 0;
            while i < SyntaxKind::ALL.len() {
                assert!(SyntaxKind::ALL[i] as usize == i, "SyntaxKind::ALL is out of order");
                i += 1;
            }
        };
    };
}

define_syntax_kind! {
    tokens: [
        // --- Trivia ---
        WHITESPACE,
        NEWLINE,
        COMMENT,
        BOM,
        ERROR_CHAR,

        // --- Reserved keywords (exact 30 from Language specification → Lexical structure →
        // Keywords → Reserved keywords) ---
        KW_ASYNC,
        KW_AWAIT,
        KW_BOOLEAN,
        KW_BREAK,
        KW_CONTINUE,
        KW_ELSE,
        KW_EXPORT,
        KW_EXPOSE,
        KW_FALSE,
        KW_FOR,
        KW_FUNCTION,
        KW_IF,
        KW_IMPORT,
        KW_IS,
        KW_MATCH,
        KW_MUT,
        KW_NEVER,
        KW_NOT_FOUND,
        KW_NOTHING,
        KW_NULL,
        KW_NUMBER,
        KW_RAISE,
        KW_RETURN,
        KW_SELF_TYPE,
        KW_SELF,
        KW_STRING,
        KW_SWITCH,
        KW_TRUE,
        KW_VOID,
        KW_WHILE,

        // --- Identifiers & literals ---
        NAME,
        UNDERSCORE,
        NUMBER,
        DURATION_LIT,
        SIZE_LIT,
        PERCENT_LIT,
        STRING_OPEN,
        MULTILINE_STRING_OPEN,
        STRING_CLOSE,
        MULTILINE_STRING_CLOSE,
        STRING_TEXT,
        STRING_ESCAPE,
        BAD_STRING,
        TAGGED_STRING_NAME,
        PLACEHOLDER,

        // --- Operators & punctuation ---
        PLUS,
        MINUS,
        STAR,
        SLASH,
        PERCENT,
        EQ_EQ,
        BANG_EQ,
        LT,
        LT_EQ,
        GT,
        // `>=`: lexed as `>` and `=`, since a `>` may close type arguments, and joined into
        // one token by the parser where an expression uses it.
        GT_EQ,
        AMP_AMP,
        PIPE_PIPE,
        BANG,
        QUESTION_QUESTION,
        QUESTION_DOT,
        QUESTION,
        EQ,
        PLUS_EQ,
        MINUS_EQ,
        STAR_EQ,
        SLASH_EQ,
        PERCENT_EQ,
        FAT_ARROW,
        DOT,
        COMMA,
        COLON,
        SEMI,
        L_PAREN,
        R_PAREN,
        L_BRACKET,
        R_BRACKET,
        L_BRACE,
        R_BRACE,
        AT,
        PIPE,

        // --- Contextual keywords where they act as keywords (lexed as NAME, remapped by the
        // parser) ---
        URL_KW,
        LOCAL_KW,
        DERIVED_KW,
        SOURCE_KW,
        PUBLIC_KW,

        // --- Refused JavaScript operators (lexed as single error tokens) ---
        REFUSED_EQ_EQ_EQ,
        // `!==`, and the `~=` of Lua.
        REFUSED_BANG_EQ_EQ,
        REFUSED_STAR_STAR,
        REFUSED_PLUS_PLUS,
        REFUSED_MINUS_MINUS,
        REFUSED_BIT_AND,
        REFUSED_BIT_XOR,
        REFUSED_BIT_NOT,
        // Lexed as `<` `<` or `>` `>` (`>`), joined into one token by the parser in an
        // expression, like `>=`.
        REFUSED_SHL,
        REFUSED_SHR,
        REFUSED_USHR,
        // An assignment with an operator Laros has none of: `^=`, `??=`. `<<=`, `>>=` and `>>>=`
        // are joined by the parser, which reports each where it assigns.
        REFUSED_ASSIGN,

        // --- Markup & tag tokens ---
        LT_SLASH,
        SLASH_GT,
        TAG_NAME,
        ATTR_NAME,
        AT_BRACE,
        AT_IF,
        AT_FOR,
        AT_MATCH,
        AT_CATCH,
        MARKUP_TEXT,
        ATTR_TEXT,

        // --- CSS & design-token mode tokens ---
        CSS_TEXT,
        CSS_STRING,
        CSS_URL,
        // A closed unquoted `url(…)` holding a space, a quote or a `(` (`S060`), or an address with
        // neither quotes nor a `url(…)` (`S183`).
        CSS_BAD_URL,
        // An unquoted `url(` with no `)` before its line's end, where it ends (`S021`).
        CSS_UNCLOSED_URL,
        CSS_L_BRACE,
        CSS_R_BRACE,
        DESIGN_TOKEN_VALUE,

        // --- Sentinel (never inserted into rowan green tree) ---
        EOF,
    ],
    nodes: [
        // Transparent error recovery node
        ERROR,

        // Root & top-level declarations
        SOURCE_FILE,
        IMPORT_DECL,
        IMPORT_LIST,
        IMPORT_SPEC,
        IMPORT_ALIAS,
        SETUP_STMT,
        ATTRIBUTE,
        ATTR_ARG_LIST,
        TYPE_PARAM_LIST,
        TYPE_PARAM,
        PARAM_LIST,
        PARAM,
        CLAUSE,
        FUNCTION_DECL,
        COMPONENT_DECL,
        PAGE_DECL,
        LAYOUT_DECL,
        STORE_DECL,
        RECORD_DECL,
        FIELD_DECL,
        UNION_DECL,
        UNION_MEMBER,
        NEWTYPE_DECL,
        INTERFACE_DECL,
        IMPL_DECL,
        COLLECTION_DECL,
        TAG_DECL,
        SESSION_DECL,
        COOKIE_DECL,
        METRIC_DECL,
        CONFIG_DECL,
        CONFIG_ENTRY,
        CONFIG_KEY,
        ENV_BLOCK,
        ENV_DECL,
        TOKENS_DECL,
        THEME_DECL,
        TOKEN_GROUP,
        TOKEN_ENTRY,
        TEST_DECL,

        // Names
        NAME_DEF,
        NAME_REF,

        // Types
        NAME_TYPE,
        NULLABLE_TYPE,
        FUNCTION_TYPE,
        TYPE_ARG_LIST,
        PAREN_TYPE,

        // Statements
        BLOCK,
        VALUE_DECL,
        REF_DECL,
        MOUNT_DECL,
        EFFECT_DECL,
        CLEANUP_CLAUSE,
        ASSIGN_STMT,
        EXPR_STMT,
        IF_STMT,
        CONDITION,
        ELSE_BRANCH,
        FOR_STMT,
        FOR_KEY,
        WHILE_STMT,
        RETURN_STMT,
        BREAK_STMT,
        CONTINUE_STMT,
        AFTER_RESPONSE_STMT,
        HEAD_BLOCK,
        HEAD_ENTRY,
        STYLE_BLOCK,
        ASSERT_STMT,
        MOCK_STMT,
        PROVIDE_STMT,

        // Expressions
        PATH_EXPR,
        LITERAL_EXPR,
        STRING_EXPR,
        STRING_INTERP,
        TAGGED_STRING_EXPR,
        RATE_EXPR,
        PAREN_EXPR,
        CALL_EXPR,
        ARG_LIST,
        ARG,
        FIELD_EXPR,
        INDEX_EXPR,
        PREFIX_EXPR,
        BIN_EXPR,
        IS_EXPR,
        TRY_EXPR,
        IF_EXPR,
        MATCH_EXPR,
        MATCH_ARM,
        LAMBDA_EXPR,
        LIST_EXPR,
        MAP_EXPR,
        MAP_ENTRY,
        EMPTY_BRACES_EXPR,
        RECORD_EXPR,
        RECORD_FIELD,
        BRACES_EXPR,
        TIMER_EXPR,
        RAISE_EXPR,
        NOT_FOUND_EXPR,
        NOTHING_EXPR,
        NULL_EXPR,
        SELF_EXPR,
        INSERTION_EXPR,

        // Patterns
        WILDCARD_PAT,
        BIND_PAT,
        TYPED_PAT,
        CASE_PAT,
        LITERAL_PAT,
        NULL_PAT,
        OR_PAT,

        // Markup
        ELEMENT,
        START_TAG,
        END_TAG,
        TAG_ATTRIBUTE,
        ATTR_VALUE_STR,
        ATTR_VALUE_HOLE,
        CONTENT,
        MARKUP_IF,
        MARKUP_FOR,
        MARKUP_MATCH,
        MARKUP_CATCH,
    ]
}

impl SyntaxKind {
    /// Returns `true` for trivia tokens skipped by the parser but retained in the CST.
    #[must_use]
    pub const fn is_trivia(self) -> bool {
        matches!(
            self,
            Self::WHITESPACE | Self::NEWLINE | Self::COMMENT | Self::BOM | Self::ERROR_CHAR
        )
    }

    /// Returns `true` if this token is one of Laros's 30 reserved keywords.
    #[must_use]
    pub const fn is_reserved_keyword(self) -> bool {
        matches!(
            self,
            Self::KW_ASYNC
                | Self::KW_AWAIT
                | Self::KW_BOOLEAN
                | Self::KW_BREAK
                | Self::KW_CONTINUE
                | Self::KW_ELSE
                | Self::KW_EXPORT
                | Self::KW_EXPOSE
                | Self::KW_FALSE
                | Self::KW_FOR
                | Self::KW_FUNCTION
                | Self::KW_IF
                | Self::KW_IMPORT
                | Self::KW_IS
                | Self::KW_MATCH
                | Self::KW_MUT
                | Self::KW_NEVER
                | Self::KW_NOT_FOUND
                | Self::KW_NOTHING
                | Self::KW_NULL
                | Self::KW_NUMBER
                | Self::KW_RAISE
                | Self::KW_RETURN
                | Self::KW_SELF_TYPE
                | Self::KW_SELF
                | Self::KW_STRING
                | Self::KW_SWITCH
                | Self::KW_TRUE
                | Self::KW_VOID
                | Self::KW_WHILE
        )
    }

    /// Whether a token of this kind assigns: `=`, `+=` and the like, or one that Laros has none of, as
    /// `??=`.
    pub(crate) const fn is_assign_op(self) -> bool {
        matches!(
            self,
            Self::EQ
                | Self::PLUS_EQ
                | Self::MINUS_EQ
                | Self::STAR_EQ
                | Self::SLASH_EQ
                | Self::PERCENT_EQ
                | Self::REFUSED_ASSIGN
        )
    }

    /// Whether a token of this kind ends what holds a value, or parts the value from the next.
    pub(crate) const fn ends_value(self) -> bool {
        matches!(
            self,
            Self::COMMA | Self::SEMI | Self::R_PAREN | Self::R_BRACKET | Self::R_BRACE | Self::EOF
        )
    }

    /// Whether this is a keyword that starts a statement and nothing else. An `if` and a `match` give
    /// a value too.
    pub(crate) const fn is_statement_word(self) -> bool {
        matches!(
            self,
            Self::KW_FOR
                | Self::KW_WHILE
                | Self::KW_RETURN
                | Self::KW_BREAK
                | Self::KW_CONTINUE
                | Self::KW_MUT
        )
    }

    /// Whether this is one of the language's own types: `string`, `number` or `boolean`.
    pub(crate) const fn is_builtin_type(self) -> bool {
        matches!(self, Self::KW_STRING | Self::KW_NUMBER | Self::KW_BOOLEAN)
    }

    /// Whether this is a keyword that is a type by itself, wherever a value's can stand.
    pub(crate) const fn is_type_word(self) -> bool {
        self.is_builtin_type() || matches!(self, Self::KW_NEVER | Self::KW_SELF_TYPE)
    }

    /// The close of the bracket that a token of this kind opens, if it opens one.
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "four kinds open a bracket; no other does"
    )]
    pub(crate) const fn closing_bracket(self) -> Option<Self> {
        match self {
            Self::L_PAREN => Some(Self::R_PAREN),
            Self::L_BRACKET => Some(Self::R_BRACKET),
            Self::L_BRACE | Self::AT_BRACE => Some(Self::R_BRACE),
            _ => None,
        }
    }

    /// Maps an identifier slice to its reserved keyword [`SyntaxKind`], or [`SyntaxKind::NAME`].
    #[must_use]
    pub fn from_keyword(text: &str) -> Self {
        match text {
            "async" => Self::KW_ASYNC,
            "await" => Self::KW_AWAIT,
            "boolean" => Self::KW_BOOLEAN,
            "break" => Self::KW_BREAK,
            "continue" => Self::KW_CONTINUE,
            "else" => Self::KW_ELSE,
            "export" => Self::KW_EXPORT,
            "expose" => Self::KW_EXPOSE,
            "false" => Self::KW_FALSE,
            "for" => Self::KW_FOR,
            "function" => Self::KW_FUNCTION,
            "if" => Self::KW_IF,
            "import" => Self::KW_IMPORT,
            "is" => Self::KW_IS,
            "match" => Self::KW_MATCH,
            "mut" => Self::KW_MUT,
            "never" => Self::KW_NEVER,
            "notFound" => Self::KW_NOT_FOUND,
            "nothing" => Self::KW_NOTHING,
            "null" => Self::KW_NULL,
            "number" => Self::KW_NUMBER,
            "raise" => Self::KW_RAISE,
            "return" => Self::KW_RETURN,
            "Self" => Self::KW_SELF_TYPE,
            "self" => Self::KW_SELF,
            "string" => Self::KW_STRING,
            "switch" => Self::KW_SWITCH,
            "true" => Self::KW_TRUE,
            "void" => Self::KW_VOID,
            "while" => Self::KW_WHILE,
            _ => Self::NAME,
        }
    }

    /// Returns `true` if a token of this kind can end a statement at a line break
    /// (Language specification → Lexical structure → Statements and line breaks).
    ///
    /// Note: `>` counts only when it closed type arguments or a tag (tracked by the parser),
    /// and a reserved keyword directly after `.` or `?.` counts as a member name.
    #[must_use]
    pub const fn can_end_statement(self) -> bool {
        matches!(
            self,
            Self::NAME
                | Self::NUMBER
                | Self::DURATION_LIT
                | Self::SIZE_LIT
                | Self::PERCENT_LIT
                | Self::STRING_CLOSE
                | Self::MULTILINE_STRING_CLOSE
                | Self::BAD_STRING
                | Self::PLACEHOLDER
                | Self::KW_RETURN
                | Self::KW_BREAK
                | Self::KW_CONTINUE
                | Self::KW_RAISE
                | Self::KW_TRUE
                | Self::KW_FALSE
                | Self::KW_NULL
                | Self::KW_NOTHING
                | Self::KW_NOT_FOUND
                | Self::KW_SELF
                | Self::KW_SELF_TYPE
                | Self::KW_STRING
                | Self::KW_NUMBER
                | Self::KW_BOOLEAN
                | Self::KW_NEVER
                | Self::KW_VOID
                | Self::R_PAREN
                | Self::R_BRACKET
                | Self::R_BRACE
                | Self::QUESTION
                | Self::SLASH_GT
        )
    }
}

/// `rowan` language marker type for Laros: rowan stays inside this crate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum LarosLanguage {}

impl Language for LarosLanguage {
    type Kind = SyntaxKind;

    fn kind_from_raw(raw: rowan::SyntaxKind) -> SyntaxKind {
        SyntaxKind::from_u16(raw.0)
    }

    fn kind_to_raw(kind: SyntaxKind) -> rowan::SyntaxKind {
        rowan::SyntaxKind(kind as u16)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rowan_kind_round_trip_covers_all_variants() {
        for &node in SyntaxKind::ALL_NODE_KINDS {
            let raw = LarosLanguage::kind_to_raw(node);
            assert_eq!(LarosLanguage::kind_from_raw(raw), node);
            assert!(node.is_node());
            assert!(!node.is_trivia());
        }
        assert_eq!(
            LarosLanguage::kind_from_raw(LarosLanguage::kind_to_raw(SyntaxKind::EOF)),
            SyntaxKind::EOF
        );
        assert!(!SyntaxKind::EOF.is_node());
    }

    #[test]
    fn exact_30_reserved_keywords_recognized() {
        let keywords = [
            "async", "await", "boolean", "break", "continue", "else", "export", "expose", "false",
            "for", "function", "if", "import", "is", "match", "mut", "never", "notFound",
            "nothing", "null", "number", "raise", "return", "Self", "self", "string", "switch",
            "true", "void", "while",
        ];
        assert_eq!(keywords.len(), 30);
        for kw in keywords {
            let kind = SyntaxKind::from_keyword(kw);
            assert!(kind.is_reserved_keyword(), "`{kw}` must be reserved");
            assert_ne!(kind, SyntaxKind::NAME);
        }

        // Contextual keywords must lex as NAME.
        for ctx in [
            "page",
            "component",
            "layout",
            "store",
            "record",
            "union",
            "newtype",
            "interface",
            "impl",
            "requires",
            "uses",
            "reports",
            "where",
            "derived",
            "source",
            "url",
            "local",
            "after",
            "every",
            "everyFrame",
            "response",
            "cleanup",
            "head",
            "style",
            "from",
            "as",
            "of",
            "key",
            "per",
            "type",
            "config",
            "env",
            "public",
            "tokens",
            "theme",
            "test",
            "assert",
            "mock",
            "provide",
            "collection",
            "tag",
            "session",
            "cookie",
            "metric",
        ] {
            assert_eq!(
                SyntaxKind::from_keyword(ctx),
                SyntaxKind::NAME,
                "contextual keyword `{ctx}` must lex as NAME"
            );
        }
    }
}
