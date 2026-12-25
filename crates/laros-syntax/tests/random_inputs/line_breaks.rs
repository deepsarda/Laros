//! Which line breaks end a statement, from the spec's own lists and never from the parser
//! (Language specification → Lexical structure → Statements and line breaks). A break after a
//! complete statement ends it when the last token can end one, unless the next line starts with a
//! token that only continues, or the innermost brackets are `( )`, `[ ]` or a map's braces. An `if`
//! that gives a value isn't complete before its `else`, so nothing in between ends there either.

use laros_syntax::{SyntaxKind as K, SyntaxNode, SyntaxToken};
use laros_test_support::fuzz::generate::CONTEXTUAL_WORDS;

use crate::wrong_parts::{holds_lines, is_type, is_value};

/// What a line break between two tokens does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Break {
    /// It's white space: the second token goes on with what the first is in.
    Continues,
    /// It ends the statement, the item or the arm the first token is in.
    Ends,
    /// The spec's lists don't say, or the place isn't code, or it's one where a line break is a
    /// mistake of its own.
    Unsaid,
}

/// What a line break between `before` and `after` does: two tokens of one tree, with nothing but
/// trivia between them. `in_code` is whether the text is code where no bracket is around.
pub(crate) fn break_between(before: &SyntaxToken, after: &SyntaxToken, in_code: bool) -> Break {
    let Some(around) = common_node(before, after) else {
        return Break::Unsaid;
    };
    if around.kind() == K::TAGGED_STRING_EXPR {
        // One token, by the spec's grammar: nothing stands between the name and the quote.
        return Break::Unsaid;
    }
    let brackets = innermost(&around, before, in_code);
    if brackets != Around::NoCode && opens_no_comparison(after) {
        // It would start a tag, and type arguments open on the line of the name they belong to,
        // inside parentheses too.
        return Break::Ends;
    }
    let is_an_attributes = |token: &SyntaxToken| {
        let parent = token.parent();
        parent.is_some_and(|node| node.kind() == K::ATTR_ARG_LIST)
    };
    if after.kind() == K::L_PAREN && is_an_attributes(after) {
        // An attribute's own parentheses open on its line, and a `(` below it starts the
        // declaration, like a function's type.
        return Break::Ends;
    }
    match brackets {
        // `raise` and `return` have their value on their own line, in brackets too.
        _ if matches!(before.kind(), K::KW_RAISE | K::KW_RETURN) => return Break::Unsaid,
        Around::NoCode => return Break::Unsaid,
        // A `-` starts the next arm once the arm above has its value. Where the line above leaves
        // that open, as the condition of an `if`, an `else`, an operator or a `=>` does, it's part
        // of the value.
        Around::BeforeElseInAnArm
            if after.kind() == K::MINUS
                && can_end_a_statement(before)
                && !ends_a_header(before) =>
        {
            return Break::Ends;
        }
        Around::Items => {}
        Around::Free | Around::BeforeElseInAnArm => return Break::Continues,
    }
    if before
        .parent_ancestors()
        .any(|it| it.kind() == K::ATTRIBUTE)
        || is_separator(before.kind())
        || is_separator(after.kind())
    {
        // A line of attributes belongs to the next one, and only a whole line of them does. A
        // separator at a line's start or end stands beside another one, the break itself.
        return Break::Unsaid;
    }
    if !can_end_a_statement(before) || is_close(after.kind()) {
        return Break::Continues;
    }
    let is_a_keyword = is_a_contextual_keyword(before);
    if after.kind() == K::L_BRACE {
        // A body's `{` goes on with its header on any line. Another `{` starts a map there.
        let with_a_body = [
            K::BLOCK,
            K::MATCH_EXPR,
            K::RECORD_DECL,
            K::INTERFACE_DECL,
            K::IMPL_DECL,
            K::COLLECTION_DECL,
        ];
        let is_a_body = with_a_body.iter().any(|kind| is_child_of(after, *kind));
        return if is_a_body && !is_a_keyword {
            Break::Continues
        } else {
            Break::Unsaid
        };
    }
    if ends_a_header(before) || is_a_keyword {
        // What stands before it isn't a complete statement, though it ends as one can.
        return Break::Unsaid;
    }
    let does = starts_with(after);
    if does == Break::Ends && !is_complete(&around, before) {
        // The statement goes on where no shorter one could stand: `component C` above `()`.
        return Break::Unsaid;
    }
    does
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

/// Whether what `before` ends is a statement of its own inside `around`: the value another value
/// starts with, as `f` in `f(a)`; or the type of a declaration, since a type's name is a value.
fn is_complete(around: &SyntaxNode, before: &SyntaxToken) -> bool {
    let end = before.text_range().end();
    let ends_there = |is_a: fn(K) -> bool| {
        around
            .children()
            .any(|child| child.text_range().end() == end && is_a(child.kind()))
    };
    let kind = around.kind();
    if matches!(kind, K::VALUE_DECL | K::MOUNT_DECL | K::REF_DECL) {
        return ends_there(is_type);
    }
    kind == K::RATE_EXPR || is_value(kind) && ends_there(is_value)
}

/// What a line that starts with `token`, after a token that can end a statement, does.
#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "the spec lists the tokens that continue, and every other one doesn't"
)]
fn starts_with(token: &SyntaxToken) -> Break {
    let parent = token.parent().map(|node| node.kind());
    let continues = match token.kind() {
        K::DOT | K::QUESTION_DOT | K::FAT_ARROW | K::PIPE | K::KW_IS | K::KW_ELSE => true,
        K::QUESTION if parent == Some(K::TRY_EXPR) => true,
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
        // A type's `?`, and an `@`, stand where the rules above say nothing of them.
        K::QUESTION | K::AT => return Break::Unsaid,
        // A clause after a parameter list, and the `cleanup { }` of a `mount` or an `effect`.
        _ => {
            let is_first = token.prev_sibling_or_token().is_none();
            is_first && matches!(parent, Some(K::CLAUSE | K::CLEANUP_CLAUSE))
        }
    };
    if continues {
        Break::Continues
    } else {
        Break::Ends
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

/// Whether `before` and `after` are in two items of one list, or a list's item and its close.
pub(crate) fn are_apart(before: &SyntaxToken, after: &SyntaxToken) -> bool {
    common_node(before, after).is_some_and(|node| {
        let opens_before = |node: &SyntaxNode| {
            node.children_with_tokens().any(|element| {
                matches!(element.kind(), K::L_BRACE | K::AT_BRACE)
                    && element.text_range().end() <= before.text_range().start()
            })
        };
        node.kind() == K::SOURCE_FILE || holds_lines(node.kind()) && opens_before(&node)
    })
}

/// The first line of the tree of `root` that goes on with the one above where the spec ends a
/// statement: the last token above, and the line's first.
pub(crate) fn joined_line(root: &SyntaxNode, in_code: bool) -> Option<(SyntaxToken, SyntaxToken)> {
    let mut last: Option<SyntaxToken> = None;
    let mut broke = false;
    for element in root.descendants_with_tokens() {
        let Some(token) = element.into_token() else {
            continue;
        };
        if token.kind().is_trivia() {
            broke |= token.text().contains('\n');
            continue;
        }
        if broke
            && let Some(last) = &last
            && break_between(last, &token, in_code) == Break::Ends
            && !are_apart(last, &token)
        {
            return Some((last.clone(), token));
        }
        broke = false;
        last = Some(token);
    }
    None
}
