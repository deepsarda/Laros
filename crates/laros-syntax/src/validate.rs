//! Structural CST validation pass (`validate(file)`, Compiler → 10. The front end → The typed layer
//! over the tree).
//!
//! Checks tree-level structural rules that the resilient grammar deliberately
//! accepts so broken files still parse cleanly (Language specification → Declarations → Components,
//! pages and layouts → The body):
//! - `head { ... }` stands only directly in a page's or a layout's body, first (`S027`) and once
//!   (`S029`).
//! - `style { ... }` stands only directly in a component's, a page's or a layout's body, last and once
//!   (`S028`).
//! - `@{ ... }` insertion blocks hold only constant `VALUE_DECL`s followed by a final value
//!   expression: any other statement is `S031`.
//! - An `if` used as a value has an `else` (`S094`): the grammar's `IfExpr` takes one. An `if`
//!   arm of a `match` with no `else` is a statement, never an `IF_EXPR`: body lowering checks it
//!   too, which knows whether that `match` is a value.
//! - The two `"""` of a string each stand on a line without its text (`S030`), and its lines are indented alike
//!   (`S064`).
//! - A brace in a text that Laros fills in has its `@` or its `\` (`S191`).
//! - The first letter of a declared name is its kind's (`S106`).
//! - A component requires nothing, and no `requires` has a `?` (`S207`).

#![expect(
    clippy::wildcard_enum_match_arm,
    reason = "each check names the few node kinds it's about; every other kind passes"
)]

mod awaits;
mod clauses;
mod decls;
mod filled_texts;
mod if_values;
mod markup;
mod names;
mod places;
mod stmts;
mod strings;

use laros_base::{FilePath, TextRange, TextSize};
use laros_diagnostics::{
    Change, Diagnostic, Edit, Message, Place,
    messages::{S027, S028, S029, S031, S208},
};

use crate::ast::{self, AstNode, MissingElses};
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
    // The function whose clauses were checked last, and whether it may have any.
    let mut asked = None;
    // Where the last `impl` ends. None stands in another.
    let mut impl_end = TextSize::default();
    for node in root.descendants() {
        markup::validate_markup(&node, &mut errors);
        match node.kind() {
            SyntaxKind::PAGE_DECL | SyntaxKind::LAYOUT_DECL | SyntaxKind::COMPONENT_DECL => {
                if let Some(body) = node.children().find(|c| c.kind() == SyntaxKind::BLOCK) {
                    validate_ui_body(&body, &mut errors);
                }
            }
            SyntaxKind::HEAD_BLOCK if !is_direct_body_stmt(&node, takes_head) => {
                let mut around = node.ancestors().map(|node| node.kind());
                if around.any(|kind| kind == SyntaxKind::COMPONENT_DECL) {
                    errors.push_at_word(S027::InAComponent {}, &node);
                } else {
                    errors.push_at_word(S027::Misplaced {}, &node);
                }
            }
            SyntaxKind::STYLE_BLOCK if !is_direct_body_stmt(&node, takes_style) => {
                errors.push_at_word(S028 {}, &node);
            }
            SyntaxKind::INSERTION_EXPR => validate_insertion_block(&node, &mut errors),
            SyntaxKind::STRING_EXPR => strings::validate_lines(&node, &mut errors),
            SyntaxKind::CONFIG_ENTRY => {
                filled_texts::validate_runtime_text(&node, &mut errors);
            }
            SyntaxKind::ATTRIBUTE => filled_texts::validate_message(&node, &mut errors),
            SyntaxKind::NAME_DEF => names::validate_first_letter(&node, &mut errors),
            SyntaxKind::RECORD_EXPR => decls::validate_record_literal(&node, &mut errors),
            SyntaxKind::CLAUSE => clauses::validate_clause(&node, &mut asked, &mut errors),
            SyntaxKind::IMPL_DECL => impl_end = node.text_range().end(),
            SyntaxKind::ASSIGN_STMT => {
                let is_in_an_impl = node.text_range().start() < impl_end;
                stmts::validate_assignment(&node, is_in_an_impl, &mut errors);
            }
            SyntaxKind::IF_EXPR => {
                if_values::validate_if_value(&node, &mut missing_elses, &mut errors);
            }
            _ => {}
        }
    }
    errors.list
}

/// Checks the words in the tree `root` of `file` that the grammar takes in more places than Laros does: an `await`
/// outside of a `derived` (`S205`), and what only a component's body has (`S208`). Apart from [`validate`], since a
/// piece of code alone doesn't show what's around it.
#[must_use]
pub fn validate_words(file: &FilePath, root: &SyntaxNode) -> Vec<Diagnostic> {
    let mut errors = Errors {
        file,
        list: Vec::new(),
    };
    let mut places = places::Places::default();
    for node in root.descendants() {
        places.enter(&node, &mut errors);
    }
    errors.list
}

/// Checks that each layout in the tree `root` of `file` uses its `children` somewhere, so that its pages show (`S208`).
/// What a function or a component does with them isn't followed. For a file without another error of its syntax:
/// `<main>{children}</main>` only lacks its `@`.
#[must_use]
pub fn validate_layouts(file: &FilePath, root: &SyntaxNode) -> Vec<Diagnostic> {
    // `props.children` has an error of its own.
    let is_the_page = |it: SyntaxElement| {
        it.into_token()
            .is_some_and(|it| it.kind() == SyntaxKind::NAME && it.text() == "children")
    };
    let layouts = root.children().filter_map(ast::LayoutDecl::cast);
    let without_a_page = layouts.filter_map(|decl| {
        let mut inside = decl.body()?.syntax().descendants_with_tokens();
        if inside.any(is_the_page) {
            return None;
        }
        let mut names = decl.syntax().descendants().filter_map(ast::NameDef::cast);
        let param = names.find(|name| name.syntax().text() == "children");
        let at = param.or_else(|| decl.name_def())?.syntax().text_range();
        Some(Diagnostic::new(
            S208::NoChildren {},
            syntax_anchor(file, at),
        ))
    });
    without_a_page.collect()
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

    /// Gives the error pushed last the safe quick fix that writes `text` in place of `replaced`.
    fn mend_last(&mut self, replaced: TextRange, text: &str) {
        self.mend_last_with([(replaced, text.to_owned())]);
    }

    /// [`Self::mend_last`] with several `changes`, in text order.
    fn mend_last_with(&mut self, changes: impl IntoIterator<Item = (TextRange, String)>) {
        let changes = changes.into_iter().map(|(replaced, text)| Change::Text {
            at: syntax_anchor(self.file, replaced),
            place: Place::Replace,
            text,
        });
        if let Some(last) = self.list.last_mut() {
            last.edit = Some(Edit {
                changes: changes.collect(),
                safe: true,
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
            // A component's `head` has its error from `validate`'s walk.
            SyntaxKind::HEAD_BLOCK if takes_head => {
                if seen_head {
                    errors.push_at_word(S029 {}, stmt);
                } else if idx != 0 {
                    errors.push_at_word(S027::Misplaced {}, stmt);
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
    let event = event_of(node);
    for (idx, stmt) in stmts.iter().enumerate() {
        let is_last = idx + 1 == total;
        let other = || Message::from(S031::Other {});
        // One without its body broke off, as `@{for}` does, and has its error.
        let has_body = || stmt.children().any(|it| it.kind() == SyntaxKind::BLOCK);
        let misplaced = match stmt.kind() {
            // The parser's error says where the declaration goes.
            SyntaxKind::VALUE_DECL if is_told_where_it_goes(stmt) => None,
            // Constants, then the value.
            SyntaxKind::VALUE_DECL => (is_last || declares_state(stmt)).then(other),
            SyntaxKind::ASSIGN_STMT => Some(match &event {
                Some(event) => Message::from(S031::ChangeInAnEvent { event: &**event }),
                None => Message::from(S031::Change {}),
            }),
            SyntaxKind::FOR_STMT => has_body().then(|| Message::from(S031::Loop {})),
            SyntaxKind::WHILE_STMT => has_body().then(other),
            // It stands for whatever goes there, and a command has its own error for it.
            SyntaxKind::EXPR_STMT if is_placeholder(stmt) => None,
            SyntaxKind::EXPR_STMT => (!is_last).then(other),
            // One mistake, one message: a `head` or a `style` here has the error of its place.
            SyntaxKind::HEAD_BLOCK | SyntaxKind::STYLE_BLOCK => None,
            _ => Some(other()),
        };
        // A value that is only out of place because the next statement runs into it on its
        // line is part of the parser's error for that line ("starts another statement on
        // this line", or the next one's own): one mistake, one message.
        let same_mistake = stmt.kind() == SyntaxKind::EXPR_STMT && runs_into_next_on_its_line(stmt);
        if let Some(message) = misplaced.filter(|_| !same_mistake) {
            errors.push(message, stmt.text_range());
            if event.is_some() && total == 1 && stmt.kind() == SyntaxKind::ASSIGN_STMT {
                let before = TextRange::empty(stmt.text_range().start());
                errors.mend_last(before, "() => ");
            }
        }
    }
}

/// The name of the attribute whose value the insertion at `node` is, when that's an event: `on:click`.
fn event_of(node: &SyntaxNode) -> Option<String> {
    let value = node.parent()?;
    let attribute = ast::TagAttribute::cast(value.parent()?)?;
    let name = attribute.name_token()?;
    let is_event = value.kind() == SyntaxKind::ATTR_VALUE_HOLE && name.text().starts_with("on:");
    is_event.then(|| name.text().to_owned())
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

/// Whether `stmt` declares state: it has `mut`, `derived`, `source`, `url mut` or `local mut`.
fn declares_state(stmt: &SyntaxNode) -> bool {
    ast::ValueDecl::cast(stmt.clone()).is_some_and(|decl| decl.modifier().is_some())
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
