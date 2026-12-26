//! Statements' rules that the tree shows and the parser accepts.

use std::collections::VecDeque;
use std::iter::successors;

use laros_base::TextRange;
use laros_diagnostics::{
    Arg, MessageLine,
    messages::{S154, S155},
};

use super::Errors;
use crate::lexer::syntax_anchor;
use crate::parser::{LEFT_OUT, value_in_laros};
use crate::{SyntaxElement, SyntaxKind, SyntaxNode, SyntaxToken};

/// The target of `assign`, a statement's or a lambda's body: a name, then its fields and items,
/// `Target = identifier { "." identifier | "[" Expression "]" }` (Language specification →
/// Statements → Grammar). Any other value is an error (`S154`), and so is a `?.` on the way
/// (`S155`): a target can't step through a nullable (Statements → Assignment, rule 6).
///
/// The parser reads any expression before the `=`, so what stands in one still resolves. `targets`
/// is the tree's, which is walked in preorder.
pub(super) fn validate_assignment(
    assign: &SyntaxNode,
    is_in_an_impl: bool,
    targets: &mut Targets,
    errors: &mut Errors<'_>,
) {
    let Some(target) = assign.children().next() else {
        return;
    };
    let Target { is_broken, code } = targets.next(&target);
    // An assignment in an `@{ }` has its own error (`S031`).
    if assign
        .parent()
        .is_some_and(|parent| parent.kind() == SyntaxKind::INSERTION_EXPR)
    {
        return;
    }
    if is_broken {
        return; // the parser reported it
    }
    let Some(whole) = code else {
        return;
    };
    let mut part = target;
    loop {
        match part.kind() {
            SyntaxKind::FIELD_EXPR => {
                let Some(owner) = part.children().next() else {
                    return;
                };
                if tokens(&part).any(|token| token.kind() == SyntaxKind::QUESTION_DOT) {
                    if let Some(code) = code_range(&owner) {
                        let in_laros = Arg::Text(in_laros(errors, &owner, code).into());
                        let message = S155 {
                            found: quote(errors, whole),
                            before: quote(errors, code),
                            tested: in_laros,
                        };
                        errors.push(message, whole);
                    }
                    return;
                }
                part = owner;
            }
            SyntaxKind::INDEX_EXPR => {
                let Some(owner) = part.children().next() else {
                    return;
                };
                part = owner;
            }
            // `...` stands for the code an example leaves out.
            SyntaxKind::PATH_EXPR | SyntaxKind::LITERAL_EXPR
                if tokens(&part).any(|token| {
                    matches!(token.kind(), SyntaxKind::NAME | SyntaxKind::PLACEHOLDER)
                }) =>
            {
                return;
            }
            // Name lookup says that there's no `self` here (`F039`).
            SyntaxKind::SELF_EXPR if !is_in_an_impl => return,
            _ => {
                let message = S154 {
                    found: quote(errors, whole),
                };
                errors.push(message, whole);
                return;
            }
        }
    }
}

/// What the targets hold of the assignments not checked yet. A target may hold more assignments, as
/// a lambda's body in it does, and nothing limits how deep: reading each target on its own would
/// read the innermost once for every one around it. So the outermost is read once, for all of them.
#[derive(Debug, Default)]
pub(super) struct Targets(VecDeque<Target>);

/// What the target of an assignment holds.
#[derive(Debug, Clone, Copy, Default)]
struct Target {
    /// The parser found a mistake in it and reported it.
    is_broken: bool,
    /// Its code, without the blanks and comments at its ends, if it holds any.
    code: Option<TextRange>,
}

impl Targets {
    /// What `target` holds: the target of the first assignment, in preorder, not asked about yet.
    fn next(&mut self, target: &SyntaxNode) -> Target {
        if self.0.is_empty() {
            self.read(target);
        }
        self.0.pop_front().unwrap_or_default()
    }

    /// Reads `outermost`, and the targets in it.
    fn read(&mut self, outermost: &SyntaxNode) {
        let mut code: Vec<TextRange> = Vec::new();
        let mut broken = 0_usize;
        // The nodes around the walk, innermost last: what's left to read in each, and, for a
        // target, its place in the queue, and how much code and how many mistakes come before it.
        let mut around = Vec::new();
        let mut entered = Some(outermost.clone());
        loop {
            if let Some(node) = entered.take() {
                let is_target = around.is_empty() || is_target(&node);
                let before = is_target.then_some((self.0.len(), code.len(), broken));
                if is_target {
                    self.0.push_back(Target::default());
                }
                broken += usize::from(is_mistake(&node));
                around.push((node.children_with_tokens(), before));
            }
            let Some((parts, before)) = around.last_mut() else {
                return;
            };
            match parts.next() {
                Some(SyntaxElement::Node(node)) => entered = Some(node),
                Some(SyntaxElement::Token(token)) if token.kind().is_trivia() => {}
                Some(SyntaxElement::Token(token)) => code.push(token.text_range()),
                None => {
                    if let Some((place, code_before, broken_before)) = *before {
                        let first = code.get(code_before);
                        self.0[place] = Target {
                            is_broken: broken > broken_before,
                            code: first
                                .zip(code.last())
                                .map(|(first, last)| first.cover(*last)),
                        };
                    }
                    around.pop();
                }
            }
        }
    }
}

/// Whether `node` is the target of an assignment.
fn is_target(node: &SyntaxNode) -> bool {
    node.parent()
        .is_some_and(|parent| parent.kind() == SyntaxKind::ASSIGN_STMT)
        && node.prev_sibling().is_none()
}

/// Whether the parser found a mistake at `node` and reported it: it's an error node, or an operand
/// or a closing bracket is missing.
fn is_mistake(node: &SyntaxNode) -> bool {
    let last = || tokens(node).last().map(|token| token.kind());
    match node.kind() {
        SyntaxKind::ERROR => true,
        SyntaxKind::BIN_EXPR => node.children().count() < 2,
        SyntaxKind::PREFIX_EXPR => node.children().next().is_none(),
        SyntaxKind::ARG_LIST | SyntaxKind::PAREN_EXPR => last() != Some(SyntaxKind::R_PAREN),
        SyntaxKind::LIST_EXPR | SyntaxKind::INDEX_EXPR => last() != Some(SyntaxKind::R_BRACKET),
        _ => false,
    }
}

/// The tokens directly in `node`, blanks and comments left out.
fn tokens(node: &SyntaxNode) -> impl Iterator<Item = SyntaxToken> + use<> {
    node.children_with_tokens()
        .filter_map(SyntaxElement::into_token)
        .filter(|token| !token.kind().is_trivia())
}

/// The code of `node`, without the blanks and comments at its ends.
fn code_range(node: &SyntaxNode) -> Option<TextRange> {
    let is_code = |token: &SyntaxToken| !token.kind().is_trivia();
    let first = successors(node.first_token(), SyntaxToken::next_token).find(is_code)?;
    let last = successors(node.last_token(), SyntaxToken::prev_token).find(is_code)?;
    let (start, end) = (first.text_range().start(), last.text_range().end());
    (start < end).then(|| TextRange::new(start, end)) // else it holds no code, and they're outside it
}

/// The value `node`, whose code stands at `code`, as advice writes it.
fn in_laros(errors: &Errors<'_>, node: &SyntaxNode, code: TextRange) -> String {
    /// The bytes that the most characters take which a message shows. A target may hold thousands of
    /// others, and none of them reads more than this again.
    const MOST_SHOWN: usize = 4 * MessageLine::Fix.most_chars();
    if usize::from(code.len()) > MOST_SHOWN {
        return LEFT_OUT.to_owned();
    }
    value_in_laros(errors.file, &node.text().to_string())
}

fn quote(errors: &Errors<'_>, range: TextRange) -> Arg {
    Arg::Quote(syntax_anchor(errors.file, range))
}
