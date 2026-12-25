//! Which line gets the assignment of a `++` whose value is used (Language specification → Lexical structure
//! → Operators and punctuation), as `below` and `above` in `S055`'s advice name it. The parser chooses by
//! where the value stands, like in a header, and [this](name_lines) corrects it by what's around it:
//!
//! - Where a condition decides whether the `++` runs, as in `open && i++`, or its statement has the
//!   variable once more, as in `f(i++, i)`, on any other line it would do something else. So the advice
//!   names none.
//! - A lambda whose body is one value has no other line, and needs braces first.
//!
//! What's behind the `++` counts too, so this is asked of the finished tree. In a value of markup nothing
//! may change at all, and that advice stays.

use std::collections::BTreeMap;

use laros_base::{TextRange, TextSize};
use laros_diagnostics::{Arg, Code, Diagnostic, NoteId};

use crate::{SyntaxElement, SyntaxKind, SyntaxNode};

/// Corrects the line that the advice of each `++` in the `errors` of `text` names. What `tree` gives is
/// asked for only where one does.
pub(in crate::parser) fn name_lines(
    text: &str,
    errors: &mut [Diagnostic],
    tree: impl FnOnce() -> SyntaxNode,
) {
    let mut advice: BTreeMap<TextSize, &mut Arg> = errors
        .iter_mut()
        .filter_map(|error| {
            let sign = error.anchor.direct_range()?;
            Some((sign.start(), advice_with_line(error)?))
        })
        .collect();
    if advice.is_empty() {
        return;
    }
    let mut steps = Vec::new();
    let mut names = Names {
        text,
        places: BTreeMap::new(),
    };
    for element in tree().descendants_with_tokens() {
        match element {
            SyntaxElement::Node(node) => names.add(&node),
            SyntaxElement::Token(token) => {
                if let Some(advice) = advice.remove(&token.text_range().start()) {
                    steps.push((token.parent(), advice));
                }
            }
        }
    }
    for (node, advice) in steps {
        let step = node.and_then(|node| Step::of(&node));
        let step = step.filter(|step| !names.has_another(step));
        let line = match step.map(|step| step.stands) {
            Some(Stands::InStatement) => continue,
            Some(Stands::InLambda) => NoteId::AssignInTheLambda,
            None => NoteId::AssignOnItsOwn,
        };
        if let Arg::Note(note, parts) = advice {
            *note = line;
            // The assignment is the first.
            *parts = parts.iter().take(1).cloned().collect();
        }
    }
}

/// The advice of `error`, where that names the line of a `++`'s assignment.
fn advice_with_line(error: &mut Diagnostic) -> Option<&mut Arg> {
    if error.code() != Code::S055 {
        return None;
    }
    error.message.word_mut("fix").filter(|advice| {
        matches!(
            advice,
            Arg::Note(
                NoteId::AssignBelow | NoteId::AssignOnTheLineAbove | NoteId::AssignFirstInTheLoop,
                _
            )
        )
    })
}

/// A `++` or a `--` that always runs, once, where the code around it does.
struct Step {
    /// Where what it changes stands.
    target: TextRange,
    stands: Stands,
    /// What's read together with it: its statement up to the first block of that, or its lambda.
    around: TextRange,
}

/// What a `++` stands in.
#[derive(Debug, Clone, Copy)]
enum Stands {
    InStatement,
    /// All of the lambda's body is one value, or one assignment.
    InLambda,
}

/// How many nodes around a `++` are looked at for its statement. Nobody reads one as long, and a
/// chain of thousands, `i++ + i++ + …`, would be passed again for each.
const MOST_AROUND: usize = 300;

impl Step {
    /// The one that `node` is. `None` where a condition decides whether it runs, or where no statement
    /// stands around it, as in the text of another mistake.
    fn of(node: &SyntaxNode) -> Option<Self> {
        let target = node.first_child()?.text_range();
        let mut inner = node.clone();
        for outer in node.ancestors().skip(1).take(MOST_AROUND) {
            let stands = match outer.kind() {
                SyntaxKind::LAMBDA_EXPR => Stands::InLambda,
                kind if is_statement(&outer, kind) => match outer.parent().map(|it| it.kind()) {
                    // The header of an `else if`.
                    Some(SyntaxKind::ELSE_BRANCH) => return None,
                    Some(SyntaxKind::LAMBDA_EXPR) => Stands::InLambda,
                    _ => Stands::InStatement,
                },
                _ if may_skip(&outer, &inner) => return None,
                _ => {
                    inner = outer;
                    continue;
                }
            };
            // One in a branch without braces, or in a parameter, isn't read with what's around it.
            let is_part = match outer.kind() {
                SyntaxKind::IF_STMT | SyntaxKind::WHILE_STMT => {
                    inner.kind() == SyntaxKind::CONDITION
                }
                SyntaxKind::LAMBDA_EXPR => inner.kind() != SyntaxKind::PARAM_LIST,
                _ => true,
            };
            return is_part.then(|| Self {
                target,
                stands,
                around: before_block(&outer),
            });
        }
        None
    }
}

/// Whether `node` of `kind` is a statement or a declaration, or a `match` that is one.
fn is_statement(node: &SyntaxNode, kind: SyntaxKind) -> bool {
    if kind == SyntaxKind::MATCH_EXPR {
        let parent = node.parent().map(|parent| parent.kind());
        return matches!(parent, Some(SyntaxKind::EXPR_STMT | SyntaxKind::BLOCK));
    }
    matches!(
        kind,
        SyntaxKind::VALUE_DECL
            | SyntaxKind::REF_DECL
            | SyntaxKind::MOUNT_DECL
            | SyntaxKind::ASSIGN_STMT
            | SyntaxKind::EXPR_STMT
            | SyntaxKind::IF_STMT
            | SyntaxKind::FOR_STMT
            | SyntaxKind::WHILE_STMT
            | SyntaxKind::RETURN_STMT
            | SyntaxKind::ASSERT_STMT
            | SyntaxKind::MOCK_STMT
            | SyntaxKind::PROVIDE_STMT
    )
}

/// Whether the code in `outer` may run without that in `inner`, a node in it, or isn't Laros's, so that
/// nothing says when it runs.
fn may_skip(outer: &SyntaxNode, inner: &SyntaxNode) -> bool {
    let is_first = inner.text_range().start() == outer.text_range().start();
    match outer.kind() {
        SyntaxKind::ERROR | SyntaxKind::BLOCK | SyntaxKind::ELSE_BRANCH | SyntaxKind::MATCH_ARM => {
            true
        }
        SyntaxKind::IF_EXPR => inner.kind() != SyntaxKind::CONDITION,
        SyntaxKind::BIN_EXPR => {
            let decides = |kind| {
                matches!(
                    kind,
                    SyntaxKind::AMP_AMP | SyntaxKind::PIPE_PIPE | SyntaxKind::QUESTION_QUESTION
                )
            };
            !is_first && has_token(outer, decides)
        }
        SyntaxKind::CALL_EXPR | SyntaxKind::INDEX_EXPR => !is_first && ends_at_null(outer),
        _ => false,
    }
}

/// Whether a `?.` stands before the arguments of `call`, as in `a?.b.f(i++)`.
fn ends_at_null(call: &SyntaxNode) -> bool {
    let mut left = call.first_child();
    for _ in 0..MOST_AROUND {
        let Some(node) = left else {
            return false;
        };
        let goes_on = matches!(
            node.kind(),
            SyntaxKind::FIELD_EXPR | SyntaxKind::CALL_EXPR | SyntaxKind::INDEX_EXPR
        );
        if !goes_on {
            return false;
        }
        if has_token(&node, |kind| kind == SyntaxKind::QUESTION_DOT) {
            return true;
        }
        left = node.first_child();
    }
    true
}

/// Whether one of the tokens of `node` itself `is` what's looked for.
fn has_token(node: &SyntaxNode, is: impl Fn(SyntaxKind) -> bool) -> bool {
    node.children_with_tokens()
        .any(|child| child.as_token().is_some_and(|token| is(token.kind())))
}

/// `statement` up to its first block, or the first arm: the assignment stands before the code of those too.
fn before_block(statement: &SyntaxNode) -> TextRange {
    let is_apart = |node: &SyntaxNode| {
        matches!(
            node.kind(),
            SyntaxKind::BLOCK | SyntaxKind::ELSE_BRANCH | SyntaxKind::MATCH_ARM
        )
    };
    let whole = statement.text_range();
    let block = statement.children().find(is_apart);
    let end = block.map_or(whole.end(), |block| block.text_range().start());
    TextRange::new(whole.start(), end)
}

/// Where each name of a value stands in a text.
struct Names<'a> {
    text: &'a str,
    places: BTreeMap<&'a str, Vec<TextSize>>,
}

/// How many places of one name are looked at for one `++`. In a statement with more, the variable most
/// likely stands there once more.
const MOST_PLACES: usize = 300;

impl Names<'_> {
    /// Adds the name of `node`, the next node of the text, if it's a value's.
    fn add(&mut self, node: &SyntaxNode) {
        if matches!(node.kind(), SyntaxKind::PATH_EXPR | SyntaxKind::SELF_EXPR) {
            let start = node.text_range().start();
            let name = names_of_path(self.text, start).next().unwrap_or_default();
            self.places.entry(name).or_default().push(start);
        }
    }

    /// Whether what `step` changes, a part of it, or something that it's a part of is read together with it
    /// once more.
    fn has_another(&self, step: &Step) -> bool {
        let path = || names_of_path(self.text, step.target.start());
        let places = path().next().and_then(|name| self.places.get(name));
        let places = places.map_or(&[][..], Vec::as_slice);
        let first = places.partition_point(|&at| at < step.around.start());
        let mut others = places[first..]
            .iter()
            .take_while(|&&at| at < step.around.end())
            .filter(|&&at| !step.target.contains(at));
        let is_same = |at: TextSize| {
            let other = names_of_path(self.text, at);
            path().zip(other).all(|(name, other)| name == other)
        };
        others.by_ref().take(MOST_PLACES).any(|&at| is_same(at)) || others.next().is_some()
    }
}

/// The names of the path at byte `start` of `text`: `a` and `b` of `a.b[0].c`.
fn names_of_path(text: &str, start: TextSize) -> impl Iterator<Item = &str> {
    let path = &text[usize::from(start)..];
    let is_part = |c: char| c.is_alphanumeric() || matches!(c, '_' | '.');
    let end = path.find(|c| !is_part(c)).unwrap_or(path.len());
    path[..end].split('.').filter(|name| !name.is_empty())
}
