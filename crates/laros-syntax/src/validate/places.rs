//! Where the words may stand that a component, a page or a layout has once: `mut`, `derived`, `source`, `url mut`,
//! `local mut`, `ref`, `mount` and `effect` (Language specification → Declarations → Values, The body, rule 7), the
//! `children` of a layout, a `<slot>`, and an [`await`](super::awaits).
//!
//! What's around a node is kept on one walk through the tree, so a text of nothing but `if (a) { if (a) { …` takes
//! no longer than any other.

use std::collections::BTreeMap;

use laros_base::{Name, TextRange, TextSize};
use laros_diagnostics::Arg;
use laros_diagnostics::messages::S208;

use super::Errors;
use crate::ast::support::{own_tokens, token_of};
use crate::ast::{self, AstNode, ValueModifier};
use crate::lexer::syntax_anchor;
use crate::name_case::starts_uppercase;
use crate::{SyntaxKind, SyntaxNode, SyntaxToken};

/// What the statements around a node are the body of.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Body {
    /// A component, a page or a layout.
    Part,
    Store,
    /// What runs from top to bottom each time: a function, a lambda, a timer, a test.
    Function,
    Effect,
    /// The top of a file, or a `@{ }`. What doesn't go there has another error.
    #[default]
    Other,
}

/// What's around a node.
#[derive(Clone, Default)]
pub(super) struct Place {
    pub(super) body: Body,
    /// Whether each call is waited for on its line, as in a function or a test (Language specification →
    /// Expressions → Calls, rule 6).
    pub(super) waits_by_itself: bool,
    /// The word that starts the branch or the row: `if`, `@for`.
    branch: Option<SyntaxToken>,
    is_in_a_row: bool,
    /// Whether it's the body of a layout itself, and of no function in it.
    is_a_layout: bool,
    end: TextSize,
}

impl Place {
    /// The place inside `node`, which stands here. `None` if it's the same one.
    fn inside(&self, node: &SyntaxNode) -> Option<Self> {
        let end = node.text_range().end();
        let body = match node.kind() {
            SyntaxKind::COMPONENT_DECL | SyntaxKind::PAGE_DECL | SyntaxKind::LAYOUT_DECL => {
                Body::Part
            }
            SyntaxKind::STORE_DECL => Body::Store,
            SyntaxKind::EFFECT_DECL => Body::Effect,
            SyntaxKind::FUNCTION_DECL
            | SyntaxKind::IMPL_DECL
            | SyntaxKind::TEST_DECL
            | SyntaxKind::LAMBDA_EXPR
            | SyntaxKind::TIMER_EXPR
            | SyntaxKind::AFTER_RESPONSE_STMT
            | SyntaxKind::CLEANUP_CLAUSE => Body::Function,
            SyntaxKind::INSERTION_EXPR => {
                let mut inside = self.clone();
                (inside.body, inside.end) = (Body::Other, end);
                return Some(inside);
            }
            SyntaxKind::IF_STMT
            | SyntaxKind::IF_EXPR
            | SyntaxKind::MATCH_EXPR
            | SyntaxKind::FOR_STMT
            | SyntaxKind::WHILE_STMT
            | SyntaxKind::MARKUP_IF
            | SyntaxKind::MARKUP_FOR
            | SyntaxKind::MARKUP_MATCH
            | SyntaxKind::MARKUP_CATCH => {
                let mut inside = self.clone();
                (inside.branch, inside.end) = (own_tokens(node).next(), end);
                inside.is_in_a_row |=
                    matches!(node.kind(), SyntaxKind::FOR_STMT | SyntaxKind::MARKUP_FOR);
                return Some(inside);
            }
            _ => return None,
        };
        let is_at_the_top = node.parent().is_some_and(|it| it.parent().is_none());
        let is_called = matches!(
            node.kind(),
            SyntaxKind::FUNCTION_DECL | SyntaxKind::IMPL_DECL | SyntaxKind::TEST_DECL
        );
        Some(Self {
            body,
            waits_by_itself: self.waits_by_itself || is_at_the_top && is_called,
            branch: None,
            is_in_a_row: false,
            is_a_layout: node.kind() == SyntaxKind::LAYOUT_DECL,
            end,
        })
    }

    /// The branch or the row with its article: "an `if`", "a `for`".
    fn named_branch(&self) -> Option<String> {
        let word = self.branch.as_ref()?.text();
        let is_if = word.trim_start_matches('@') == "if";
        Some(format!("{} `{word}`", if is_if { "an" } else { "a" }))
    }
}

/// A variable of a component, a page, a layout or a store.
pub(super) struct Variable {
    pub(super) decl: ast::ValueDecl,
    pub(super) is_in_a_store: bool,
    pub(super) is_in_a_branch: bool,
}

/// The walk through the tree of a file.
#[derive(Default)]
pub(super) struct Places {
    /// The place that the walk has reached.
    pub(super) here: Place,
    /// Those around it, outermost first.
    around: Vec<Place>,
    /// The last variable that a component, a page, a layout or a store has itself.
    pub(super) variable: Option<Variable>,
    /// The last `derived` in a function, which has its own error.
    pub(super) derived_in_a_function: TextRange,
    /// The `ref`s of the last component, page or layout whose tag hasn't come yet.
    refs: BTreeMap<String, ast::RefDecl>,
    /// Whether the last layout has put its `children` somewhere, outside of every branch.
    has_children: bool,
}

impl Places {
    /// Goes on to `node`, and checks whether it may stand there.
    pub(super) fn enter(&mut self, node: &SyntaxNode, errors: &mut Errors<'_>) {
        while self.here.end <= node.text_range().start()
            && let Some(outer) = self.around.pop()
        {
            self.here = outer;
        }
        match node.kind() {
            SyntaxKind::VALUE_DECL
            | SyntaxKind::REF_DECL
            | SyntaxKind::MOUNT_DECL
            | SyntaxKind::EFFECT_DECL => self.check_declaration(node, errors),
            SyntaxKind::TAG_ATTRIBUTE => self.check_tag_of_a_ref(node, errors),
            SyntaxKind::ELEMENT => check_slot(node, errors),
            SyntaxKind::PREFIX_EXPR => self.check_await(node, errors),
            // The page must not go while its layout stays (Markup → Slots, rule 6).
            SyntaxKind::PATH_EXPR if self.here.is_a_layout && node.text() == "children" => {
                if let Some(branch) = self.here.named_branch() {
                    errors.push(S208::ChildrenInABranch { branch }, node.text_range());
                } else if std::mem::replace(&mut self.has_children, true) {
                    errors.push(S208::ChildrenTwice {}, node.text_range());
                }
            }
            SyntaxKind::RETURN_STMT
                if self.here.body == Body::Effect && node.first_child().is_some() =>
            {
                errors.push(S208::EffectGivesNothing {}, node.text_range());
            }
            SyntaxKind::COMPONENT_DECL | SyntaxKind::PAGE_DECL | SyntaxKind::LAYOUT_DECL => {
                self.refs.clear();
                self.has_children = false;
            }
            _ => {}
        }
        if let Some(inside) = self.here.inside(node) {
            self.around.push(std::mem::replace(&mut self.here, inside));
        }
    }

    /// A component's body takes each of them, outside of every branch and row. Whatever runs from top to bottom takes
    /// only a `mut`, which it changes itself. What doesn't go in a store or in a `@{ }` has their errors.
    fn check_declaration(&mut self, node: &SyntaxNode, errors: &mut Errors<'_>) {
        let decl = ast::ValueDecl::cast(node.clone());
        let modifier = decl.as_ref().and_then(ast::ValueDecl::modifier);
        let is_constant = decl.is_some() && modifier.is_none();
        let body = self.here.body;
        let branch = self.here.named_branch();
        if let Some(decl) = decl.filter(|_| matches!(body, Body::Part | Body::Store)) {
            self.variable = Some(Variable {
                decl,
                is_in_a_store: body == Body::Store,
                is_in_a_branch: branch.is_some(),
            });
        }
        let Some((word, at)) = word_of(node).filter(|_| !is_constant) else {
            return;
        };
        let is_mut = modifier == Some(ValueModifier::Mut);
        if matches!(body, Body::Function | Body::Effect) && !is_mut {
            errors.push(S208::NotInAFunction { word }, at);
            if modifier == Some(ValueModifier::Derived) {
                self.derived_in_a_function = node.text_range();
            }
            return;
        }
        if body != Body::Part {
            return;
        }
        let name = name_of(node);
        let Some(branch) = branch else {
            if let Some((reference, name)) = ast::RefDecl::cast(node.clone()).zip(name) {
                self.refs.insert(name.text().to_owned(), reference);
            }
            return;
        };
        // A branch or a row is worked out again anyway, so only one that waits needs its `derived`.
        let is_awaited = || {
            let mut inside = node.descendants();
            inside.any(|it| token_of(&it, SyntaxKind::KW_AWAIT).is_some())
        };
        if node.kind() == SyntaxKind::EFFECT_DECL {
            errors.push(S208::EffectInABranch { branch }, at);
        } else if modifier == Some(ValueModifier::Derived) && !is_awaited() {
            errors.push(S208::DerivedNotNeeded { word: branch }, at);
        } else if let Some(name) = name.filter(|_| self.here.is_in_a_row) {
            let at = name.text_range();
            let name = Name::new(name.text());
            errors.push(S208::StateInARow { name }, at);
        } else {
            errors.push(S208::NotInABranch { word, branch }, at);
        }
    }

    /// Checks the `ref=@{box}` of a tag against how `box` is declared. In a branch the tag may be missing, and in a
    /// row there would be many of it (Declarations → ref, mount and effect, rule 2).
    fn check_tag_of_a_ref(&mut self, node: &SyntaxNode, errors: &mut Errors<'_>) {
        if self.here.branch.is_none() || !matches!(self.here.body, Body::Part | Body::Other) {
            return;
        }
        let attribute = token_of(node, SyntaxKind::ATTR_NAME).filter(|name| name.text() == "ref");
        let value = attribute.and_then(|_| node.descendants().find_map(ast::PathExpr::cast));
        let named = value.and_then(|value| self.refs.remove(&value.syntax().text().to_string()));
        let Some(reference) = named else {
            return;
        };
        let Some(name) = name_of(reference.syntax()) else {
            return;
        };
        let at = name.text_range();
        let name = Name::new(name.text());
        if self.here.is_in_a_row {
            errors.push(S208::RefInARow { name }, at);
        } else if let Some(ty) = reference.ty()
            && !matches!(ty, ast::Type::NullableType(_))
        {
            let ty = Arg::Quote(syntax_anchor(errors.file, ty.syntax().text_range()));
            errors.push(S208::RefMayBeMissing { name, ty }, at);
        }
    }
}

/// Checks that the element at `node`, if it's a `<slot>`, stands directly between the tags of a component (Markup →
/// Slots, rule 5). In an element that's never closed, it may be meant to, and that one has its error.
fn check_slot(node: &SyntaxNode, errors: &mut Errors<'_>) {
    let tag_of = |element: ast::Element| element.start_tag()?.name_token();
    let element = ast::Element::cast(node.clone());
    let Some(slot) = element.and_then(tag_of).filter(|it| it.text() == "slot") else {
        return;
    };
    let content = node.parent().filter(|it| it.kind() == SyntaxKind::CONTENT);
    let around = content.and_then(|it| ast::Element::cast(it.parent()?));
    let is_right = around.is_some_and(|around| {
        around.end_tag().is_none() || tag_of(around).is_some_and(|it| starts_uppercase(it.text()))
    });
    if !is_right {
        let prop = prop_of_slot(node).unwrap_or_else(|| "children".to_owned());
        errors.push(S208::SlotInNoComponent { prop }, slot.text_range());
    }
}

/// The prop that a `<slot>` means: `header` in `<slot header>`, and in the `<slot name="header">` of other languages.
fn prop_of_slot(slot: &SyntaxNode) -> Option<String> {
    let tag = ast::Element::cast(slot.clone())?.start_tag()?;
    let written = tag.tag_attributes().next()?.syntax().text().to_string();
    let name = written.strip_prefix("name=").unwrap_or(&written);
    let name = name.trim_matches('"');
    let is_a_name = !name.is_empty() && name.chars().all(char::is_alphanumeric);
    is_a_name.then(|| name.to_owned())
}

/// The word or the two words that a declaration starts with, `effect` or `url mut`, and where they stand.
fn word_of(decl: &SyntaxNode) -> Option<(String, TextRange)> {
    let is_modifier = |token: &SyntaxToken| {
        matches!(
            token.kind(),
            SyntaxKind::KW_MUT
                | SyntaxKind::DERIVED_KW
                | SyntaxKind::SOURCE_KW
                | SyntaxKind::URL_KW
                | SyntaxKind::LOCAL_KW
        )
    };
    let mut words: Vec<SyntaxToken> = own_tokens(decl).filter(is_modifier).collect();
    if words.is_empty() {
        words.extend(own_tokens(decl).next());
    }
    let first = words.first()?.text_range();
    let at = first.cover(words.last()?.text_range());
    let words: Vec<&str> = words.iter().map(SyntaxToken::text).collect();
    Some((words.join(" "), at))
}

/// The name that `decl` declares.
fn name_of(decl: &SyntaxNode) -> Option<SyntaxToken> {
    let name = decl
        .children()
        .find(|it| it.kind() == SyntaxKind::NAME_DEF)?;
    own_tokens(&name).next()
}
