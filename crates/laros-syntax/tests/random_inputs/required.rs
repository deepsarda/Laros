//! The parts each production of the Language specification requires, as its tree holds them.

use laros_syntax::{SyntaxKind as K, SyntaxNode};

use crate::wrong_parts::{is_type, is_value};

/// A part a construct has among its own children.
#[derive(Debug, Clone, Copy)]
enum Part {
    /// A node or a token of this kind.
    Of(K),
    /// This many expressions.
    Values(usize),
    /// A type.
    Type,
    /// A node of any kind.
    Any,
}

use Part::{Any, Of, Type, Values};

const NAME: Part = Of(K::NAME_DEF);
const PARAMS: Part = Of(K::PARAM_LIST);
const BLOCK: Part = Of(K::BLOCK);
const BRACE: Part = Of(K::L_BRACE);
const VALUE: Part = Values(1);

/// The first part missing in `node` that its production requires.
pub(crate) fn missing_part(node: &SyntaxNode) -> Option<String> {
    let has = |part: &Part| match *part {
        Of(kind) => node.children_with_tokens().any(|it| it.kind() == kind),
        Values(count) => node.children().filter(|it| is_value(it.kind())).count() >= count,
        Type => node.children().any(|it| is_type(it.kind())),
        Any => node.children().next().is_some(),
    };
    let missing = required(node).iter().find(|part| !has(part))?;
    Some(format!("{missing:?}"))
}

/// What the production of `node` requires, whatever it leaves out.
#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "every other construct may be written without any one part of it"
)]
fn required(node: &SyntaxNode) -> &'static [Part] {
    let has = |kind| node.children_with_tokens().any(|it| it.kind() == kind);
    let parent = node.parent().map(|parent| parent.kind());
    match node.kind() {
        // Declarations.
        K::FUNCTION_DECL if parent == Some(K::INTERFACE_DECL) => &[Type, NAME, PARAMS],
        K::FUNCTION_DECL => &[Type, NAME, PARAMS, BLOCK],
        K::COMPONENT_DECL | K::PAGE_DECL | K::LAYOUT_DECL => &[NAME, PARAMS, BLOCK],
        K::STORE_DECL => &[NAME, BLOCK],
        K::RECORD_DECL | K::INTERFACE_DECL | K::THEME_DECL | K::TOKEN_GROUP => &[NAME, BRACE],
        K::UNION_DECL => &[NAME, Of(K::EQ), Of(K::UNION_MEMBER)],
        K::NEWTYPE_DECL => &[NAME, Of(K::L_PAREN), Type],
        K::IMPL_DECL => &[Type, BRACE],
        K::COLLECTION_DECL => &[NAME, Of(K::STRING_EXPR), BRACE],
        K::TAG_DECL => &[NAME],
        K::SESSION_DECL => &[Type],
        // A variable with no `env` around it, whose error comes after parsing.
        K::ENV_BLOCK if !has(K::L_BRACE) => &[Of(K::ENV_DECL)],
        K::TOKENS_DECL | K::CONFIG_DECL | K::ENV_BLOCK | K::HEAD_BLOCK => &[BRACE],
        K::TEST_DECL => &[Of(K::STRING_EXPR), BLOCK],
        K::TOKEN_ENTRY if has(K::DESIGN_TOKEN_VALUE) => &[NAME, Of(K::COLON)],
        K::TOKEN_ENTRY => &[NAME, Of(K::COLON), Of(K::STRING_EXPR)],
        K::CONFIG_ENTRY if has(K::L_BRACE) || has(K::ENV_BLOCK) => &[Of(K::CONFIG_KEY)],
        K::CONFIG_ENTRY => &[Of(K::CONFIG_KEY), Of(K::COLON), VALUE],
        K::FIELD_DECL | K::ENV_DECL | K::PARAM if has(K::EQ) => &[Type, NAME, VALUE],
        K::FIELD_DECL | K::ENV_DECL | K::PARAM | K::REF_DECL => &[Type, NAME],
        K::COOKIE_DECL | K::METRIC_DECL => &[Type, NAME],
        K::VALUE_DECL if has(K::URL_KW) && !has(K::EQ) => &[Type, NAME],
        K::VALUE_DECL | K::MOUNT_DECL => &[Type, NAME, Of(K::EQ), VALUE],
        K::EFFECT_DECL | K::CLEANUP_CLAUSE | K::AFTER_RESPONSE_STMT => &[BLOCK],
        K::IMPORT_DECL => &[Of(K::STRING_EXPR)],
        K::IMPORT_ALIAS | K::TYPE_PARAM => &[NAME],
        K::IMPORT_LIST => &[Of(K::IMPORT_SPEC)],
        K::ATTRIBUTE => &[Of(K::NAME_REF)],
        K::SETUP_STMT => &[VALUE],

        // Types.
        K::TYPE_ARG_LIST | K::NULLABLE_TYPE | K::PAREN_TYPE | K::FUNCTION_TYPE => &[Type],
        K::TYPE_PARAM_LIST => &[Of(K::TYPE_PARAM)],

        // Statements.
        K::ASSIGN_STMT | K::MOCK_STMT => &[Values(2)],
        K::EXPR_STMT | K::CONDITION | K::FOR_KEY | K::ASSERT_STMT | K::PROVIDE_STMT => &[VALUE],
        K::IF_STMT | K::WHILE_STMT | K::MARKUP_IF => &[Of(K::CONDITION), BLOCK],
        K::ELSE_BRANCH => &[Any],
        K::FOR_STMT => &[Type, NAME, VALUE, BLOCK],
        K::MARKUP_FOR => &[Type, NAME, VALUE, Of(K::FOR_KEY), BLOCK],
        K::MARKUP_CATCH => &[NAME, BLOCK],
        K::HEAD_ENTRY if has(K::NAME_REF) => &[Of(K::COLON), VALUE],
        K::HEAD_ENTRY => &[VALUE],

        // Expressions.
        K::BIN_EXPR | K::INDEX_EXPR | K::MAP_ENTRY => &[Values(2)],
        K::PREFIX_EXPR | K::PAREN_EXPR | K::ARG | K::FIELD_EXPR | K::TRY_EXPR => &[VALUE],
        K::STRING_INTERP | K::INSERTION_EXPR => &[Any],
        K::IS_EXPR => &[VALUE, Type],
        K::CALL_EXPR => &[VALUE, Of(K::ARG_LIST)],
        K::RECORD_EXPR => &[Type, BRACE],
        K::RECORD_FIELD => &[Of(K::NAME_REF), Of(K::COLON), VALUE],
        K::IF_EXPR => &[Of(K::CONDITION), Of(K::ELSE_BRANCH)],
        K::LAMBDA_EXPR => &[PARAMS, Of(K::FAT_ARROW), Any],
        K::TIMER_EXPR => &[BLOCK],
        K::MATCH_EXPR | K::MARKUP_MATCH => &[VALUE, BRACE],
        K::MATCH_ARM => &[Any, Of(K::FAT_ARROW)],
        K::TAGGED_STRING_EXPR => &[Of(K::STRING_EXPR)],
        K::ATTR_VALUE_HOLE => &[Of(K::INSERTION_EXPR)],
        _ => &[],
    }
}
