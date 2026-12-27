//! Which line breaks change nothing, from the spec's own lists and never from the parser (Language
//! specification → Lexical structure → Statements and line breaks). A break after a complete statement
//! ends it when the last token can end one, unless the next line starts with a token that only
//! continues, or the innermost brackets are `( )`, `[ ]` or a map's braces. An `if` that gives a value
//! isn't complete before its `else`, so nothing in between ends there either. And a type's name isn't
//! complete before the `{` of its record.

use std::iter::successors;

use laros_syntax::{SyntaxKind as K, SyntaxNode, SyntaxToken};
use laros_test_support::fuzz::generate::CONTEXTUAL_WORDS;

/// Whether a line break between `before` and `after` is only white space: two tokens of one tree, with
/// nothing but trivia between them. `in_code` is whether the text is code where no bracket is around.
/// Where the break ends something, or the spec's lists don't say, it's `false`.
pub(crate) fn only_continues(before: &SyntaxToken, after: &SyntaxToken, in_code: bool) -> bool {
    let Some(around) = common_node(before, after) else {
        return false;
    };
    let is_one_token = around.kind() == K::TAGGED_STRING_EXPR;
    // An attribute's own parentheses open on its line, and a `(` below it starts the declaration.
    let is_an_attributes = after.kind() == K::L_PAREN && is_child_of(after, K::ATTR_ARG_LIST);
    // `raise` and `return` have their value on their own line, in brackets too.
    let is_a_jump = matches!(before.kind(), K::KW_RAISE | K::KW_RETURN);
    // `5.` at a line's end is a number without the digit after its point.
    let ends_a_number =
        before.kind() == K::DOT && before.prev_token().is_some_and(|it| it.kind() == K::NUMBER);
    if is_one_token || is_an_attributes || is_a_jump || ends_a_number || opens_no_comparison(after)
    {
        return false;
    }
    match innermost(&around, before, in_code) {
        Around::NoCode => return false,
        // A `-` starts the next arm once the arm above has its value. Where the line above leaves
        // that open, as the condition of an `if`, an `else`, an operator or a `=>` does, it's part
        // of the value.
        Around::BeforeElseInAnArm
            if after.kind() == K::MINUS
                && can_end_a_statement(before)
                && !ends_a_header(before) =>
        {
            return false;
        }
        Around::Items => {}
        Around::Free | Around::BeforeElseInAnArm => return true,
    }
    let mut nodes = before.parent_ancestors();
    if nodes.any(|it| it.kind() == K::ATTRIBUTE)
        || is_separator(before.kind())
        || is_separator(after.kind())
    {
        // A line of attributes belongs to the next one, and only a whole line of them does. A
        // separator at a line's start or end stands beside another one, the break itself.
        return false;
    }
    if !can_end_a_statement(before) || is_close(after.kind()) {
        return true;
    }
    if is_a_contextual_keyword(before) {
        return false;
    }
    if after.kind() == K::L_BRACE {
        if is_child_of(after, K::RECORD_EXPR) {
            return is_a_records(before, after);
        }
        // A body's `{` goes on with its header on any line. Another `{` starts a map there.
        let with_a_body = [
            K::BLOCK,
            K::MATCH_EXPR,
            K::RECORD_DECL,
            K::INTERFACE_DECL,
            K::IMPL_DECL,
            K::COLLECTION_DECL,
        ];
        return with_a_body.iter().any(|kind| is_child_of(after, *kind));
    }
    !ends_a_header(before) && continues_a_statement(after)
}

/// Whether the `{` of a record goes on with its type on the line above: "below a type's name, one that
/// starts with a capital letter, where a field's name and a `:` follow it, or a `}`" (Compiler → 10. The
/// front end → The parser → Where a statement ends).
fn is_a_records(before: &SyntaxToken, open: &SyntaxToken) -> bool {
    let mut inside = successors(open.next_token(), SyntaxToken::next_token)
        .map(|token| token.kind())
        .filter(|kind| !kind.is_trivia());
    let is_a_types_name = before.kind() == K::NAME && before.text().starts_with(char::is_uppercase);
    let holds_a_record = match inside.next() {
        Some(K::NAME) => inside.next() == Some(K::COLON),
        first => first == Some(K::R_BRACE),
    };
    is_a_types_name && holds_a_record
}

fn is_child_of(token: &SyntaxToken, kind: K) -> bool {
    token.parent().is_some_and(|it| it.kind() == kind)
}

/// Whether `token` is the `)` of what an `if`, a `for`, a `while` or a `match` stands on.
fn ends_a_header(token: &SyntaxToken) -> bool {
    token.kind() == K::R_PAREN
        && [K::CONDITION, K::FOR_STMT, K::IF_EXPR, K::MATCH_EXPR]
            .iter()
            .any(|kind| is_child_of(token, *kind))
}

/// Whether `token` is a `<` after a value or a type that can't be less-than at a line's start: one
/// of type arguments, or one straight before a name.
fn opens_no_comparison(token: &SyntaxToken) -> bool {
    let parent = token.parent().map(|node| node.kind());
    let is_before_a_name = token.next_token().is_some_and(|next| {
        matches!(
            next.kind(),
            K::NAME | K::TAG_NAME | K::KW_STRING | K::KW_NUMBER | K::KW_BOOLEAN
        )
    });
    let is_a_lists = matches!(parent, Some(K::TYPE_ARG_LIST | K::TYPE_PARAM_LIST));
    let is_an_operator = parent == Some(K::BIN_EXPR);
    token.kind() == K::LT && (is_a_lists || is_an_operator && is_before_a_name)
}

/// Whether a line that starts with `token` goes on with a statement that the line above could end.
#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "the spec lists the tokens that continue, and every other one doesn't"
)]
fn continues_a_statement(token: &SyntaxToken) -> bool {
    let parent = token.parent().map(|node| node.kind());
    match token.kind() {
        K::DOT | K::QUESTION_DOT | K::FAT_ARROW | K::PIPE | K::KW_IS | K::KW_ELSE => true,
        K::QUESTION => parent == Some(K::TRY_EXPR),
        K::PLUS
        | K::STAR
        | K::SLASH
        | K::PERCENT
        | K::EQ_EQ
        | K::BANG_EQ
        | K::LT_EQ
        | K::GT
        | K::GT_EQ
        | K::AMP_AMP
        | K::PIPE_PIPE
        | K::QUESTION_QUESTION => true,
        K::EQ | K::PLUS_EQ | K::MINUS_EQ | K::STAR_EQ | K::SLASH_EQ | K::PERCENT_EQ => true,
        // One that starts a tag, or type arguments, isn't less-than.
        K::LT => parent == Some(K::BIN_EXPR),
        // A clause after a parameter list, and the `cleanup { }` of a `mount` or an `effect`.
        _ => {
            let is_first = token.prev_sibling_or_token().is_none();
            is_first && matches!(parent, Some(K::CLAUSE | K::CLEANUP_CLAUSE))
        }
    }
}

/// Whether `token` is one of `statement_end`.
fn can_end_a_statement(token: &SyntaxToken) -> bool {
    let is_a_member = token
        .prev_token()
        .is_some_and(|dot| matches!(dot.kind(), K::DOT | K::QUESTION_DOT));
    let parent = token.parent().map(|node| node.kind());
    if token.kind() == K::GT {
        // The end of a tag, or of type arguments; not the operator.
        let ends = [
            K::START_TAG,
            K::END_TAG,
            K::TYPE_ARG_LIST,
            K::TYPE_PARAM_LIST,
        ];
        return parent.is_some_and(|parent| ends.contains(&parent));
    }
    is_a_member
        || matches!(
            token.kind(),
            K::NAME
                | K::URL_KW
                | K::LOCAL_KW
                | K::DERIVED_KW
                | K::SOURCE_KW
                | K::PUBLIC_KW
                | K::TAGGED_STRING_NAME
                | K::NUMBER
                | K::DURATION_LIT
                | K::SIZE_LIT
                | K::PERCENT_LIT
                | K::STRING_CLOSE
                | K::MULTILINE_STRING_CLOSE
                | K::KW_RETURN
                | K::KW_BREAK
                | K::KW_CONTINUE
                | K::KW_RAISE
                | K::KW_TRUE
                | K::KW_FALSE
                | K::KW_NULL
                | K::KW_NOTHING
                | K::KW_NOT_FOUND
                | K::KW_SELF
                | K::KW_STRING
                | K::KW_NUMBER
                | K::KW_BOOLEAN
                | K::KW_VOID
                | K::KW_NEVER
                | K::KW_SELF_TYPE
                | K::R_PAREN
                | K::R_BRACKET
                | K::R_BRACE
                | K::QUESTION
                | K::SLASH_GT
        )
}

/// Whether `token` is a contextual keyword where it is one: a child of what it starts.
fn is_a_contextual_keyword(token: &SyntaxToken) -> bool {
    let names = [
        K::PATH_EXPR,
        K::NAME_REF,
        K::NAME_DEF,
        K::BIND_PAT,
        K::FIELD_EXPR,
        K::NAME_TYPE,
    ];
    let is_a_name = token
        .parent()
        .is_some_and(|parent| names.contains(&parent.kind()));
    CONTEXTUAL_WORDS.contains(&token.text()) && !is_a_name
}

const fn is_separator(kind: K) -> bool {
    matches!(kind, K::COMMA | K::SEMI)
}

const fn is_close(kind: K) -> bool {
    matches!(kind, K::R_PAREN | K::R_BRACKET | K::R_BRACE)
}

/// The innermost node that holds both tokens.
fn common_node(before: &SyntaxToken, after: &SyntaxToken) -> Option<SyntaxNode> {
    let end = after.text_range().end();
    before
        .parent_ancestors()
        .find(|node| node.text_range().end() >= end)
}

/// What a line break means inside the innermost brackets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Around {
    /// Braces with items in them, or a file: it can end one.
    Items,
    /// `( )`, `[ ]` or a map's braces, or an `if` up to its `else`, whose value has no braces:
    /// it's white space.
    Free,
    /// The same for an `if` directly in an arm of a `match`.
    BeforeElseInAnArm,
    /// A tag, text, a string or a style.
    NoCode,
}

/// What's around `before` from `node` out.
#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "no other token opens anything, and no other node is code of its own kind"
)]
fn innermost(node: &SyntaxNode, before: &SyntaxToken, in_code: bool) -> Around {
    // A hole of a string, and one in a quoted value, ends on its line, whatever is inside it. A
    // design token's value runs to its line's end.
    let on_one_line = [
        K::STRING_INTERP,
        K::ATTR_VALUE_STR,
        K::TOKENS_DECL,
        K::THEME_DECL,
        K::STYLE_BLOCK,
    ];
    if node.ancestors().any(|it| on_one_line.contains(&it.kind())) {
        return Around::NoCode;
    }
    let mut is_before_an_else = false;
    for node in node.ancestors() {
        let mut open = Vec::new();
        for token in node
            .children_with_tokens()
            .filter_map(|element| element.into_token())
            .take_while(|token| token.text_range().end() <= before.text_range().end())
        {
            match token.kind() {
                K::L_PAREN | K::L_BRACKET => open.push(Around::Free),
                K::L_BRACE if matches!(node.kind(), K::MAP_EXPR | K::BRACES_EXPR) => {
                    open.push(Around::Free);
                }
                K::L_BRACE => open.push(Around::Items),
                K::AT_BRACE if node.kind() == K::STRING_INTERP => open.push(Around::NoCode),
                K::AT_BRACE => open.push(Around::Items),
                K::CSS_L_BRACE => open.push(Around::NoCode),
                kind if is_close(kind) || kind == K::CSS_R_BRACE => {
                    open.pop();
                }
                _ => {}
            }
        }
        if let Some(around) = open.pop() {
            return match around {
                Around::Items if is_before_an_else && is_a_match(node.kind()) => {
                    Around::BeforeElseInAnArm
                }
                Around::Items if is_before_an_else => Around::Free,
                around => around,
            };
        }
        is_before_an_else |= is_between_condition_and_else(&node, before);
        match node.kind() {
            K::ELEMENT
            | K::START_TAG
            | K::END_TAG
            | K::CONTENT
            | K::STRING_EXPR
            | K::BRACES_EXPR
            | K::ERROR => return Around::NoCode,
            _ => {}
        }
    }
    // Arms alone, as an example shows them, have no `match` around them.
    let mut roots = node.ancestors().filter(|it| it.kind() == K::SOURCE_FILE);
    let is_in_arms = roots.any(|root| root.children().any(|it| it.kind() == K::MATCH_ARM));
    match in_code {
        true if is_before_an_else && is_in_arms => Around::BeforeElseInAnArm,
        true if is_before_an_else => Around::Free,
        true => Around::Items,
        false => Around::NoCode,
    }
}

const fn is_a_match(kind: K) -> bool {
    matches!(kind, K::MATCH_EXPR | K::MARKUP_MATCH)
}

/// Whether `before` is the end of the condition of `node`, an `if` that gives a value, or in the
/// value between it and the `else`.
fn is_between_condition_and_else(node: &SyntaxNode, before: &SyntaxToken) -> bool {
    let end = before.text_range().end();
    let range_of = |kind| {
        let child = node.children().find(|child| child.kind() == kind);
        child.map(|child| child.text_range())
    };
    node.kind() == K::IF_EXPR
        && range_of(K::CONDITION).is_some_and(|condition| condition.end() <= end)
        && range_of(K::ELSE_BRANCH).is_none_or(|other| end <= other.start())
}
