//! What's wrong in a syntax tree, worked out from the tree alone and the spec's grammar, never
//! from the parser's errors: where text doesn't fit the grammar there's an error (Language
//! specification → How to read this specification → Grammar notation). So a tree with a part
//! listed here is never of a text that has none. A part is wrong when it's:
//!
//! 1. an error node;
//! 2. a token only wrong text has: a character no code holds, a string of the wrong quotes, an
//!    operator of JavaScript's, a comment left open, a number or an escape its grammar refuses
//!    ([`crate::literals`]), a brace in page text without its `\`;
//! 3. an opening, of a bracket, a string, a tag or an element, with no close, or a close with no
//!    opening;
//! 4. two items of a list with nothing between them that separates two, or two separators in a
//!    row;
//! 5. a construct without a part its production requires ([`required`]);
//! 6. a token that stands by itself in a body, in content or in a file, where only items do.

use laros_syntax::ast::{self, AstNode};
use laros_syntax::{SyntaxElement, SyntaxKind as K, SyntaxNode, SyntaxToken};

use crate::literals::is_well_formed;
use crate::required::missing_part;

/// The first thing wrong in the tree of `root`, and the node or token that is it. `snippet` is
/// whether the text is a piece of an example, where a `...` stands for the code left out.
pub(crate) fn wrong_part(root: &SyntaxNode, snippet: bool) -> Option<(String, SyntaxElement)> {
    root.descendants_with_tokens().find_map(|element| {
        let what = match &element {
            SyntaxElement::Node(node) => wrong_node(node, snippet),
            SyntaxElement::Token(token) => wrong_token(token, snippet),
        };
        Some((what?, element))
    })
}

fn wrong_node(node: &SyntaxNode, snippet: bool) -> Option<String> {
    let kind = node.kind();
    if kind == K::ERROR {
        let around = node.parent().map(|parent| parent.kind());
        return Some(format!("an error node in {around:?}"));
    }
    if let Some(what) = unpaired(node) {
        return Some(format!("{kind:?} with {what}"));
    }
    // A `...` stands for any items, and for any part.
    if snippet && holds_placeholder(node) {
        return None;
    }
    let separators = Separators::of(kind).or_else(|| Separators::of_a_root(node));
    if let Some(what) = separators.and_then(|by| by.wrong_in(node)) {
        return Some(format!("{kind:?} with {what}"));
    }
    if snippet && is_empty_insertion_outside_an_element(node) {
        return None;
    }
    missing_part(node).map(|part| format!("{kind:?} without {part}"))
}

/// Whether `node` is an `@{ }` with no value, straight under the root of a piece of markup
/// content. That one place is left out: in a file, content is always an element's, where the
/// empty `@{ }` is `S125`, and the parser's entry for a piece of content, which gives it none, is
/// only for tests. Anything else wrong with an insertion there still counts.
fn is_empty_insertion_outside_an_element(node: &SyntaxNode) -> bool {
    node.kind() == K::INSERTION_EXPR
        && node.children().next().is_none()
        && node
            .parent()
            .is_some_and(|parent| parent.kind() == K::SOURCE_FILE)
}

fn holds_placeholder(node: &SyntaxNode) -> bool {
    node.descendants_with_tokens()
        .any(|element| element.kind() == K::PLACEHOLDER)
}

/// What's wrong with `token` wherever it stands, if anything.
#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "every other token has a place in the grammar, if its text is right"
)]
fn wrong_token(token: &SyntaxToken, snippet: bool) -> Option<String> {
    let kind = token.kind();
    let is_wrong = match kind {
        K::ERROR_CHAR | K::BAD_STRING | K::CSS_BAD_URL | K::CSS_UNCLOSED_URL => true,
        K::REFUSED_EQ_EQ_EQ
        | K::REFUSED_BANG_EQ_EQ
        | K::REFUSED_STAR_STAR
        | K::REFUSED_PLUS_PLUS
        | K::REFUSED_MINUS_MINUS
        | K::REFUSED_BIT_AND
        | K::REFUSED_BIT_XOR
        | K::REFUSED_BIT_NOT
        | K::REFUSED_SHL
        | K::REFUSED_SHR
        | K::REFUSED_USHR => true,
        K::PLACEHOLDER => !snippet,
        K::COMMENT => !is_whole_comment(token.text()),
        K::MARKUP_TEXT => holds_bare_brace(token.text()) && !is_script_or_style(token),
        _ if stands_loose(token) => return Some(format!("a {kind:?} token of no item")),
        _ => !is_well_formed(kind, token.text()),
    };
    is_wrong.then(|| format!("a {kind:?} token"))
}

/// Whether `text`, of a page, has a `{` or `}` with no `\` straight before it (Language specification →
/// Markup → Text, rule 1).
fn holds_bare_brace(text: &str) -> bool {
    let is_brace = |(at, _): (usize, &str)| !text[..at].ends_with('\\');
    text.match_indices(['{', '}']).any(is_brace)
}

/// Whether `token` stands straight in a `<script>` or a `<style>`, whose text is no page text.
fn is_script_or_style(token: &SyntaxToken) -> bool {
    let element = token.parent().and_then(|content| content.parent());
    let start = element.and_then(|it| it.children().find(|it| it.kind() == K::START_TAG));
    start.is_some_and(|start| {
        start
            .children_with_tokens()
            .filter_map(SyntaxElement::into_token)
            .any(|it| it.kind() == K::TAG_NAME && matches!(it.text(), "script" | "style"))
    })
}

/// Whether `token` stands straight in a node that holds items, and isn't one of its brackets, a
/// separator or text.
#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "no other node holds nothing but items"
)]
fn stands_loose(token: &SyntaxToken) -> bool {
    let kind = token.kind();
    let Some(node) = token.parent() else {
        return false;
    };
    let is_config = || node.children().any(|item| is_setting(item.kind()));
    let own: &[K] = match node.kind() {
        K::BLOCK => &[K::L_BRACE, K::R_BRACE, K::SEMI],
        K::INSERTION_EXPR => &[K::AT_BRACE, K::R_BRACE, K::SEMI],
        // Settings alone, as an example shows them: a `,` separates two.
        K::SOURCE_FILE if is_config() => &[K::SEMI, K::COMMA],
        K::SOURCE_FILE => &[K::SEMI, K::MARKUP_TEXT],
        K::CONTENT => &[K::MARKUP_TEXT],
        K::ELEMENT => &[],
        _ => return false,
    };
    !kind.is_trivia() && !own.contains(&kind)
}

/// Whether `kind` is an entry of the `config`.
const fn is_setting(kind: K) -> bool {
    matches!(kind, K::CONFIG_ENTRY | K::ENV_BLOCK)
}

/// Whether `text` is one `<!-- -->` comment, with every comment opened inside it closed.
fn is_whole_comment(text: &str) -> bool {
    let mut depth = 0_usize;
    let mut rest = text;
    while !rest.is_empty() {
        if let Some(after) = rest.strip_prefix("<!--") {
            depth += 1;
            rest = after;
        } else if depth == 0 {
            return false;
        } else if let Some(after) = rest.strip_prefix("-->") {
            depth -= 1;
            rest = after;
        } else {
            let mut chars = rest.chars();
            chars.next();
            rest = chars.as_str();
        }
    }
    depth == 0
}

/// An opening among the tokens of `node` itself with no close after it there, or a close with no
/// opening.
fn unpaired(node: &SyntaxNode) -> Option<String> {
    let mut open: Vec<K> = Vec::new();
    for token in node
        .children_with_tokens()
        .filter_map(SyntaxElement::into_token)
    {
        let kind = token.kind();
        // An operator, except where a list or a tag has it as its bracket.
        let is_angle = matches!(kind, K::LT | K::GT);
        if is_angle && !matches!(node.kind(), K::TYPE_ARG_LIST | K::TYPE_PARAM_LIST) {
            continue;
        }
        if closes_of(kind).is_some() {
            open.push(kind);
        } else if is_close(kind) {
            let closed = open.pop().and_then(closes_of);
            if closed != Some(kind) {
                return Some(format!("a {kind:?} that closes nothing"));
            }
        }
    }
    if let Some(kind) = open.first() {
        return Some(format!("a {kind:?} that nothing closes"));
    }
    unclosed_tag(node)
}

/// A tag with no `>`, or an element with no closing tag, or with another element's.
fn unclosed_tag(node: &SyntaxNode) -> Option<String> {
    let has = |node: &SyntaxNode, kind| node.children_with_tokens().any(|it| it.kind() == kind);
    let name = |node: &SyntaxNode| {
        let mut tokens = node
            .children_with_tokens()
            .filter_map(SyntaxElement::into_token);
        let name = tokens.find(|token| token.kind() == K::TAG_NAME);
        name.map(|token| token.text().to_owned())
    };
    let child = |kind| node.children().find(|child| child.kind() == kind);
    if node.kind() == K::START_TAG {
        let is_whole = has(node, K::GT) || has(node, K::SLASH_GT);
        return (!is_whole).then(|| "no `>`".to_owned());
    }
    if node.kind() == K::END_TAG {
        return (!has(node, K::GT)).then(|| "no `>`".to_owned());
    }
    if node.kind() != K::ELEMENT {
        return None;
    }
    let Some(start) = child(K::START_TAG) else {
        return Some("no opening tag".to_owned());
    };
    let opened = name(&start);
    let is_void = opened.as_deref().is_some_and(|it| VOID.contains(&it));
    match child(K::END_TAG) {
        None if has(&start, K::SLASH_GT) || is_void => None,
        None => Some("no closing tag".to_owned()),
        Some(end) => (name(&end) != opened).then(|| "another element's closing tag".to_owned()),
    }
}

/// The elements with no closing tag (`void_name`, Language specification → Markup → Tags).
const VOID: [&str; 13] = [
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track",
    "wbr",
];

/// The token that closes the opening `open`, if it is one.
#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "no other token opens anything"
)]
const fn closes_of(open: K) -> Option<K> {
    match open {
        K::L_PAREN => Some(K::R_PAREN),
        K::L_BRACKET => Some(K::R_BRACKET),
        K::L_BRACE | K::AT_BRACE | K::DOLLAR_L_BRACE => Some(K::R_BRACE),
        K::CSS_L_BRACE => Some(K::CSS_R_BRACE),
        K::LT => Some(K::GT),
        K::STRING_OPEN => Some(K::STRING_CLOSE),
        K::MULTILINE_STRING_OPEN => Some(K::MULTILINE_STRING_CLOSE),
        _ => None,
    }
}

const fn is_close(kind: K) -> bool {
    matches!(
        kind,
        K::R_PAREN
            | K::R_BRACKET
            | K::R_BRACE
            | K::CSS_R_BRACE
            | K::GT
            | K::STRING_CLOSE
            | K::MULTILINE_STRING_CLOSE
    )
}

/// What stands between two items of a list (Language specification → How to read this
/// specification → Grammar notation).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Separators {
    /// `List(X)`: a comma.
    Comma,
    /// `Lines(X)`: a line break or a `;`.
    Lines,
    /// `Fields(X)`: a comma, a line break or a `;`.
    Fields,
}

impl Separators {
    /// Those of the items `node` holds, if it's a list of any.
    #[expect(clippy::wildcard_enum_match_arm, reason = "no other node is a list")]
    const fn of(node: K) -> Option<Self> {
        match node {
            K::ARG_LIST
            | K::ATTR_ARG_LIST
            | K::PARAM_LIST
            | K::TYPE_ARG_LIST
            | K::TYPE_PARAM_LIST
            | K::LIST_EXPR
            | K::MAP_EXPR
            | K::BRACES_EXPR
            | K::IMPORT_LIST => Some(Self::Comma),
            K::BLOCK
            | K::INTERFACE_DECL
            | K::IMPL_DECL
            | K::TOKENS_DECL
            | K::THEME_DECL
            | K::ENV_BLOCK
            | K::MATCH_EXPR
            | K::MARKUP_MATCH
            | K::INSERTION_EXPR => Some(Self::Lines),
            K::RECORD_DECL
            | K::COLLECTION_DECL
            | K::RECORD_EXPR
            | K::HEAD_BLOCK
            | K::TOKEN_GROUP
            | K::CONFIG_DECL
            | K::CONFIG_ENTRY => Some(Self::Fields),
            _ => None,
        }
    }

    /// Those of a file's items, or of a piece of code on its own, which has no brackets around it.
    /// Markup has none, and a piece of a body that starts with an element looks the same.
    fn of_a_root(node: &SyntaxNode) -> Option<Self> {
        let holds = |kind| node.children_with_tokens().any(|item| item.kind() == kind);
        let is_markup = [
            K::MARKUP_TEXT,
            K::ELEMENT,
            K::INSERTION_EXPR,
            K::MARKUP_IF,
            K::MARKUP_FOR,
            K::MARKUP_MATCH,
        ];
        if node.kind() != K::SOURCE_FILE || is_markup.into_iter().any(holds) {
            None
        } else if node.children().any(|item| is_setting(item.kind())) {
            Some(Self::Fields)
        } else {
            Some(Self::Lines)
        }
    }

    /// What separates the items of `node` wrongly: those after its last opening bracket, or all of
    /// a root's.
    fn wrong_in(self, node: &SyntaxNode) -> Option<String> {
        let elements: Vec<SyntaxElement> = node.children_with_tokens().collect();
        let is_open = |kind| {
            matches!(kind, K::L_PAREN | K::L_BRACKET | K::L_BRACE | K::AT_BRACE)
                || (kind == K::LT && self == Self::Comma)
        };
        let first = match elements.iter().rposition(|it| is_open(it.kind())) {
            Some(open) => open + 1,
            None if node.kind() == K::SOURCE_FILE => 0,
            None => return None,
        };
        let mut after_item = false;
        let mut broke_line = false;
        for element in &elements[first..] {
            let kind = element.kind();
            if kind == K::ERROR {
                // Wrong itself, and it may stand for any number of items.
                (after_item, broke_line) = (true, true);
            } else if element.as_node().is_some() {
                if after_item && !(broke_line && self != Self::Comma) {
                    return Some(format!("a {kind:?} that nothing separates from the last"));
                }
                (after_item, broke_line) = (true, false);
            } else if kind == K::COMMA || kind == K::SEMI {
                let separates = match self {
                    Self::Comma => kind == K::COMMA,
                    Self::Lines => kind == K::SEMI,
                    Self::Fields => true,
                };
                if !separates || !after_item {
                    return Some(format!("a {kind:?} with no item before it"));
                }
                (after_item, broke_line) = (false, false);
            } else if let Some(token) = element.as_token() {
                broke_line |= kind.is_trivia() && token.text().contains('\n');
            }
        }
        None
    }
}

/// Whether `kind` holds items that a line break separates.
pub(crate) const fn holds_lines(kind: K) -> bool {
    matches!(
        Separators::of(kind),
        Some(Separators::Lines | Separators::Fields)
    )
}

/// Whether `kind` is an expression's node.
pub(crate) fn is_value(kind: K) -> bool {
    ast::Expr::can_cast(kind)
}

/// Whether `kind` is a type's node.
pub(crate) fn is_type(kind: K) -> bool {
    ast::Type::can_cast(kind)
}
