//! Structural CST validation pass (`validate(file)`, Compiler → 10. The front end → The typed layer
//! over the tree).
//!
//! Checks tree-level structural rules that the resilient grammar deliberately
//! accepts so broken files still parse cleanly (Language specification → Declarations → Components,
//! pages and layouts → The body):
//! - `head { ... }` stands only directly in a page's or a layout's body (`S033`), first
//!   (`S027`) and once (`S029`).
//! - `style { ... }` stands only directly in a component's, a page's or a layout's body
//!   (`S036`), last and once (`S028`).
//! - `@{ ... }` insertion blocks hold only constant `VALUE_DECL`s followed by a final value
//!   expression: a state declaration, an assignment or a loop is `S031`, and any other
//!   statement out of place `S092`.
//! - An `if` used as a value has an `else` (`S094`): the grammar's `IfExpr` takes one. An `if`
//!   arm of a `match` with no `else` is a statement, never an `IF_EXPR`: body lowering checks it
//!   too, which knows whether that `match` is a value.
//! - The first letter of a declared name is its kind's (`S106`, `S177`).

#![expect(
    clippy::wildcard_enum_match_arm,
    reason = "each check names the few node kinds it's about; every other kind passes"
)]

mod decls;
mod if_values;
mod markup;
mod names;
mod stmts;

use laros_base::{FilePath, TextRange};
use laros_diagnostics::{
    Arg, Change, Diagnostic, Edit, Message, NoteId, Place,
    messages::{S027, S028, S029, S031, S033, S036, S092},
};

use crate::ast::MissingElses;
use crate::lexer::syntax_anchor;
use crate::{SyntaxElement, SyntaxKind, SyntaxNode};

/// Runs structural validation over the tree `root` of `file`, its errors anchored in `file`.
#[must_use]
pub fn validate(file: &FilePath, root: &SyntaxNode) -> Vec<Diagnostic> {
    let mut errors = Errors {
        file,
        list: Vec::new(),
    };
    let mut missing_elses = MissingElses::default();
    let mut targets = stmts::Targets::default();
    for node in root.descendants() {
        markup::validate_markup(&node, &mut errors);
        match node.kind() {
            SyntaxKind::PAGE_DECL | SyntaxKind::LAYOUT_DECL | SyntaxKind::COMPONENT_DECL => {
                if let Some(body) = node.children().find(|c| c.kind() == SyntaxKind::BLOCK) {
                    validate_ui_body(&body, &mut errors);
                }
            }
            SyntaxKind::HEAD_BLOCK if !is_direct_body_stmt(&node, takes_head) => {
                errors.push_at_word(
                    S033 {
                        r#where: holder(&node),
                    },
                    &node,
                );
            }
            SyntaxKind::STYLE_BLOCK if !is_direct_body_stmt(&node, takes_style) => {
                errors.push_at_word(
                    S036 {
                        r#where: holder(&node),
                    },
                    &node,
                );
            }
            SyntaxKind::INSERTION_EXPR => validate_insertion_block(&node, &mut errors),
            SyntaxKind::NAME_DEF => names::validate_first_letter(&node, &mut errors),
            SyntaxKind::RECORD_EXPR => decls::validate_record_literal(&node, &mut errors),
            SyntaxKind::ASSIGN_STMT => {
                stmts::validate_assignment(&node, &mut targets, &mut errors);
            }
            SyntaxKind::IF_EXPR => {
                if_values::validate_if_value(&node, &mut missing_elses, &mut errors);
            }
            _ => {}
        }
    }
    errors.list
}

/// The errors found so far, and the file they're anchored in.
struct Errors<'a> {
    file: &'a FilePath,
    list: Vec<Diagnostic>,
}

impl Errors<'_> {
    fn push(&mut self, message: impl Into<Message>, range: TextRange) {
        let anchor = syntax_anchor(self.file, range);
        self.list.push(Diagnostic::new(message, anchor));
    }

    /// [`Self::push`] with a quick fix that may not be what was meant, unless there are no `changes`: it writes
    /// each of them, in text order, in place of its range.
    fn push_with_guess(
        &mut self,
        message: impl Into<Message>,
        range: TextRange,
        changes: Vec<(TextRange, &str)>,
    ) {
        self.push(message, range);
        if let Some(last) = self.list.last_mut().filter(|_| !changes.is_empty()) {
            let changes = changes.into_iter().map(|(replaced, text)| Change::Text {
                at: syntax_anchor(self.file, replaced),
                place: Place::Replace,
                text: text.to_owned(),
            });
            last.edit = Some(Edit {
                changes: changes.collect(),
                safe: false,
            });
        }
    }

    /// Marks the error pushed last as one that [repeats](Diagnostic::repeats) another.
    fn repeat_last(&mut self) {
        if let Some(last) = self.list.last_mut() {
            last.repeats = true;
        }
    }

    /// An error at the first word of `block`, a `head` or a `style`, about its place. One that's
    /// spelled wrong has its error there, and its place shows once it's spelled right.
    fn push_at_word(&mut self, message: impl Into<Message>, block: &SyntaxNode) {
        if let Some(word) = block.first_token()
            && matches!(word.text(), "head" | "style")
        {
            self.push(message, word.text_range());
        }
    }
}

/// A page's and a layout's body may start with `head`.
fn takes_head(kind: SyntaxKind) -> bool {
    matches!(kind, SyntaxKind::PAGE_DECL | SyntaxKind::LAYOUT_DECL)
}

/// A component's, a page's and a layout's body may end with `style`.
fn takes_style(kind: SyntaxKind) -> bool {
    matches!(
        kind,
        SyntaxKind::PAGE_DECL | SyntaxKind::LAYOUT_DECL | SyntaxKind::COMPONENT_DECL
    )
}

/// Returns `true` if `node` stands directly in the body of a declaration whose kind
/// `owner` accepts.
fn is_direct_body_stmt(node: &SyntaxNode, owner: fn(SyntaxKind) -> bool) -> bool {
    node.parent()
        .filter(|body| body.kind() == SyntaxKind::BLOCK)
        .and_then(|body| body.parent())
        .is_some_and(|decl| owner(decl.kind()))
}

/// What holds a misplaced `head` (`S033`) or `style` (`S036`), as the note its message names it
/// by.
fn holder(block: &SyntaxNode) -> Arg {
    Arg::Note(block_holder(block), [].into())
}

/// What holds a misplaced `head` or `style`: the nearest of a component, a store, a function,
/// an `if`, a `for`, a `match` arm, a block or markup (Language specification → Declarations →
/// Components, pages and layouts → The body).
fn block_holder(block: &SyntaxNode) -> NoteId {
    for ancestor in block.ancestors().skip(1) {
        if let Some(holder) = describe_holder(ancestor.kind()) {
            return holder;
        }
        let parent_described = ancestor
            .parent()
            .is_some_and(|parent| describe_holder(parent.kind()).is_some());
        if ancestor.kind() == SyntaxKind::BLOCK && !parent_described {
            return NoteId::ABlock;
        }
    }
    NoteId::ABlock
}

fn describe_holder(kind: SyntaxKind) -> Option<NoteId> {
    Some(match kind {
        SyntaxKind::COMPONENT_DECL => NoteId::AComponent,
        SyntaxKind::STORE_DECL => NoteId::AStore,
        SyntaxKind::FUNCTION_DECL | SyntaxKind::LAMBDA_EXPR => NoteId::AFunction,
        SyntaxKind::IF_STMT
        | SyntaxKind::IF_EXPR
        | SyntaxKind::MARKUP_IF
        | SyntaxKind::ELSE_BRANCH => NoteId::AnIf,
        SyntaxKind::FOR_STMT | SyntaxKind::MARKUP_FOR => NoteId::AFor,
        SyntaxKind::MATCH_ARM => NoteId::AMatchArm,
        SyntaxKind::ELEMENT
        | SyntaxKind::CONTENT
        | SyntaxKind::INSERTION_EXPR
        | SyntaxKind::MARKUP_MATCH
        | SyntaxKind::MARKUP_CATCH => NoteId::Markup,
        _ => return None,
    })
}

/// `head` first and once, `style` last and once, in a component's, a page's or a
/// layout's body. An error node takes no place: what broke is its own error.
fn validate_ui_body(body: &SyntaxNode, errors: &mut Errors<'_>) {
    let stmts: Vec<SyntaxNode> = body
        .children()
        .filter(|stmt| stmt.kind() != SyntaxKind::ERROR)
        .collect();
    let takes_head = body.parent().is_some_and(|decl| takes_head(decl.kind()));
    let mut seen_head = false;

    for (idx, stmt) in stmts.iter().enumerate() {
        match stmt.kind() {
            // A component's `head` is `S033`, from `validate`'s walk.
            SyntaxKind::HEAD_BLOCK if takes_head => {
                if seen_head {
                    errors.push_at_word(S029 {}, stmt);
                } else if idx != 0 {
                    errors.push_at_word(S027 {}, stmt);
                }
                seen_head = true;
            }
            SyntaxKind::STYLE_BLOCK => {
                // With two, the last one is right (Language specification → Styles → Syntax).
                if idx + 1 != stmts.len() {
                    errors.push_at_word(S028 {}, stmt);
                }
            }
            _ => {}
        }
    }
}

fn validate_insertion_block(node: &SyntaxNode, errors: &mut Errors<'_>) {
    // An error node isn't a statement: the parser reported it, and the value is the last
    // statement around it.
    let stmts: Vec<SyntaxNode> = node
        .children()
        .filter(|c| c.kind() != SyntaxKind::ERROR)
        .collect();
    let total = stmts.len();
    for (idx, stmt) in stmts.iter().enumerate() {
        let is_last = idx + 1 == total;
        let found = || Arg::Quote(syntax_anchor(errors.file, stmt.text_range()));
        let changes = || Message::from(S031 { found: found() });
        let ignored = || Message::from(S092 { found: found() });
        let misplaced = match stmt.kind() {
            // The parser's error says where the declaration goes.
            SyntaxKind::VALUE_DECL if is_told_where_it_goes(stmt) => None,
            // Code inside markup can't change variables: a state declaration (`mut`,
            // `derived`, `source`, `url mut`, `local mut`), an assignment or a loop.
            SyntaxKind::VALUE_DECL if has_state_modifier(stmt) => Some(changes()),
            SyntaxKind::ASSIGN_STMT => Some(changes()),
            // One without its body broke off, as `@{for}` does, and has its error.
            SyntaxKind::FOR_STMT | SyntaxKind::WHILE_STMT => stmt
                .children()
                .any(|child| child.kind() == SyntaxKind::BLOCK)
                .then(changes),
            // Constants, then the value.
            SyntaxKind::VALUE_DECL => is_last.then(ignored),
            // It stands for whatever goes there, and a command has its own error for it.
            SyntaxKind::EXPR_STMT if is_placeholder(stmt) => None,
            SyntaxKind::EXPR_STMT => (!is_last).then(ignored),
            // A `head` or a `style` here is its own placement error (`S033`, `S036`):
            // one mistake, one message.
            SyntaxKind::HEAD_BLOCK | SyntaxKind::STYLE_BLOCK => None,
            _ => Some(ignored()),
        };
        // A value that is only out of place because the next statement runs into it on its
        // line is part of the parser's error for that line ("starts another statement on
        // this line", or the next one's own): one mistake, one message.
        let same_mistake = stmt.kind() == SyntaxKind::EXPR_STMT && runs_into_next_on_its_line(stmt);
        if let Some(message) = misplaced.filter(|_| !same_mistake) {
            errors.push(message, stmt.text_range());
        }
    }
}

/// Whether `stmt` is a `...` alone, which an example writes for statements left out.
fn is_placeholder(stmt: &SyntaxNode) -> bool {
    stmt.first_token().is_some_and(|token| {
        token.kind() == SyntaxKind::PLACEHOLDER && token.text_range() == stmt.text_range()
    })
}

/// Whether the next node after `stmt` starts on the same line, with no `;` between them.
/// The parser reports every such line: a statement is ended by a line break or a `;`.
fn runs_into_next_on_its_line(stmt: &SyntaxNode) -> bool {
    let mut next = stmt.next_sibling_or_token();
    while let Some(element) = next {
        match &element {
            SyntaxElement::Node(_) => return true,
            SyntaxElement::Token(token)
                if matches!(token.kind(), SyntaxKind::SEMI | SyntaxKind::NEWLINE)
                    || token.text().contains('\n') =>
            {
                return false;
            }
            SyntaxElement::Token(_) => {}
        }
        next = element.next_sibling_or_token();
    }
    false
}

/// Returns `true` if `value_decl` declares state: it carries `mut`, `derived`, `source`,
/// `url mut` or `local mut`.
fn has_state_modifier(value_decl: &SyntaxNode) -> bool {
    value_decl
        .children_with_tokens()
        .filter_map(SyntaxElement::into_token)
        .any(|tok| {
            matches!(
                tok.kind(),
                SyntaxKind::KW_MUT
                    | SyntaxKind::DERIVED_KW
                    | SyntaxKind::SOURCE_KW
                    | SyntaxKind::URL_KW
                    | SyntaxKind::LOCAL_KW
            )
        })
}

/// Whether `decl` is written as in another language, with a word like `const` or with a `:` after
/// its name, as in `a := 1` and `a: number = 1`: each of them is an error node.
fn is_told_where_it_goes(decl: &SyntaxNode) -> bool {
    decl.children().any(|child| {
        child.kind() == SyntaxKind::ERROR
            && [":", "?:", "let", "const", "var"]
                .iter()
                .any(|written| child.text() == *written)
    })
}
