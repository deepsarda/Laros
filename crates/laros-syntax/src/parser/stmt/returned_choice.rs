//! A refused `return` whose value is one thing to show or another, as React writes it: `return done
//! ? <p>a</p> : <b>b</b>`, or the same with an `if` that has values. In a body an `if` with blocks
//! says that, so the error writes it out (Language specification → Components, pages and layouts →
//! The body, rule 8).

use laros_base::{TextRange, TextSize};
use laros_diagnostics::Code;

use crate::parser::ahead::code_at;
use crate::parser::loop_text::test_at;
use crate::parser::{CompletedMarker, Parser};
use crate::{SyntaxKind, SyntaxNode};

/// The most `if`s a message writes out: what's left of a longer chain is a `…`.
const MAX_IFS: usize = 3;

/// The most characters of the person's own markup that a message writes out.
const MAX_MARKUP_CHARS: usize = 40;

/// What stands for code that a message doesn't write out.
const LEFT_OUT: &str = "…";

/// A choice that a refused `return` makes, for its error.
pub(super) struct Instead {
    /// The `if` that shows the same.
    pub(super) written: String,
    /// The `?` of each `? :`, which is part of the one mistake.
    pub(super) questions: Vec<TextRange>,
    /// The tests that `written` has with Laros's operators, whatever they were written with.
    pub(super) tests: Vec<TextRange>,
}

/// What shows the same as `value`, the statement read last, after the `return` whose error is the one
/// recorded at `error`. `None` when it's no choice, or one with no markup in it. The `else` that an
/// `if` may lack is part of that error then.
pub(super) fn if_instead(
    p: &mut Parser<'_>,
    value: CompletedMarker,
    error: usize,
) -> Option<Instead> {
    if value.kind(p) != SyntaxKind::EXPR_STMT || !may_choose(p, value, error) {
        return None;
    }
    let (stmt, start) = value.tree(p)?;
    let chosen = stmt.first_child()?;
    let (questions, shows_markup) = parts_of(chosen.clone());
    if !shows_markup {
        return None;
    }
    let reader: &Parser<'_> = p;
    let mut writer = Writer {
        p: reader,
        start,
        text: &reader.text()[usize::from(start)..],
        ifs_left: MAX_IFS,
        tests: Vec::new(),
    };
    let Shown::If(written) = writer.shown(Some(chosen.clone())) else {
        return None;
    };
    let in_file = |ranges: Vec<TextRange>| -> Vec<TextRange> {
        ranges.into_iter().map(|range| range + start).collect()
    };
    let tests = in_file(writer.tests);
    if lacks_else(&chosen) {
        value.restate(p, SyntaxKind::ERROR); // `validate` asks for none there
    }
    Some(Instead {
        written,
        questions: in_file(questions),
        tests,
    })
}

/// Whether the statement `value` may be such a choice: an `if` starts it, or a `? :` stands in it.
/// Not with another refused `return` in it, whose own error has this advice: so however they nest,
/// no text is read again for one of them.
fn may_choose(p: &Parser<'_>, value: CompletedMarker, error: usize) -> bool {
    let mut has_ternary = false;
    for code in p.codes_since(error + 1) {
        match code {
            Code::S180 => return false,
            Code::S059 => has_ternary = true,
            _ => {}
        }
    }
    has_ternary || value.span(p).is_some_and(|text| starts_with_if(p, text))
}

/// Whether the code in `text` starts with an `if`, in parentheses or not.
fn starts_with_if(p: &Parser<'_>, text: TextRange) -> bool {
    let mut first = code_at(p, text.start().into());
    while first.kind == SyntaxKind::L_PAREN {
        first = code_at(p, first.end);
    }
    first.kind == SyntaxKind::KW_IF
}

/// Whether `value` is an `if` whose last branch has no `else` after it.
fn lacks_else(value: &SyntaxNode) -> bool {
    let mut last = value.clone();
    while last.kind() == SyntaxKind::IF_EXPR {
        let branch = child_of(&last, SyntaxKind::ELSE_BRANCH);
        let Some(after) = branch.map(|branch| branch.first_child()) else {
            return true;
        };
        let Some(after) = after else {
            return false;
        };
        last = after;
    }
    false
}

/// The `?` of each `? :` that `value` chooses by, and whether any of what it chooses from is markup.
fn parts_of(value: SyntaxNode) -> (Vec<TextRange>, bool) {
    let (mut questions, mut shows_markup) = (Vec::new(), false);
    let mut waiting = vec![value];
    while let Some(value) = waiting.pop() {
        let Some(value) = without_brackets(value) else {
            continue;
        };
        if let Some(choice) = Choice::of(&value) {
            questions.extend(choice.question);
            waiting.extend(choice.then);
            waiting.extend(choice.other);
        } else {
            shows_markup |= value.kind() == SyntaxKind::ELEMENT;
        }
    }
    (questions, shows_markup)
}

/// The value alone in the parentheses or in the block that `value` is, or `value` itself. `None` for
/// an empty block.
fn without_brackets(mut value: SyntaxNode) -> Option<SyntaxNode> {
    while matches!(
        value.kind(),
        SyntaxKind::PAREN_EXPR | SyntaxKind::ARG_LIST | SyntaxKind::ARG | SyntaxKind::BLOCK
    ) {
        let mut held = value.children();
        let first = match (held.next(), value.kind()) {
            (Some(first), _) => first,
            (None, SyntaxKind::BLOCK) => return None,
            (None, _) => break,
        };
        if held.next().is_some() {
            break;
        }
        value = match first.kind() {
            SyntaxKind::EXPR_STMT => first.first_child()?,
            _ if value.kind() == SyntaxKind::BLOCK => break, // a statement that's no value
            _ => first,
        };
    }
    Some(value)
}

fn child_of(node: &SyntaxNode, kind: SyntaxKind) -> Option<SyntaxNode> {
    node.children().find(|child| child.kind() == kind)
}

/// A value that's one of two by a test.
struct Choice {
    /// Where the test stands.
    test: TextRange,
    /// The `?` of a `? :`.
    question: Option<TextRange>,
    then: Option<SyntaxNode>,
    other: Option<SyntaxNode>,
}

impl Choice {
    fn of(value: &SyntaxNode) -> Option<Self> {
        if value.kind() == SyntaxKind::IF_EXPR {
            Self::of_if(value)
        } else {
            Self::of_ternary(value)
        }
    }

    fn of_if(value: &SyntaxNode) -> Option<Self> {
        let condition = child_of(value, SyntaxKind::CONDITION)?;
        // An error node with no node in it is a word or a mark of another language: `elif`, `then`.
        let is_word =
            |node: &SyntaxNode| node.kind() == SyntaxKind::ERROR && node.first_child().is_none();
        let is_branch = |node: &SyntaxNode| {
            !matches!(node.kind(), SyntaxKind::CONDITION | SyntaxKind::ELSE_BRANCH)
                && !is_word(node)
        };
        Some(Self {
            test: condition.first_child()?.text_range(),
            question: None,
            then: Some(value.children().find(is_branch)?),
            other: child_of(value, SyntaxKind::ELSE_BRANCH).and_then(|other| other.first_child()),
        })
    }

    /// A `? :` is an error node, read right after the last operand of its test: `a && b ? c : d` is
    /// the `&&` of `a` and `b ? c : d`. A `(` after its `?` is read as a call's: `b ? (c) : d` holds
    /// the call of `b?` with `c`.
    fn of_ternary(value: &SyntaxNode) -> Option<Self> {
        let mut last = value.clone();
        while matches!(last.kind(), SyntaxKind::BIN_EXPR | SyntaxKind::PREFIX_EXPR) {
            last = last.last_child()?;
        }
        if last.kind() != SyntaxKind::ERROR {
            return None;
        }
        let token = |node: &SyntaxNode, kind| {
            let mut parts = node.children_with_tokens();
            parts
                .find(|part| part.kind() == kind)
                .map(|part| part.text_range())
        };
        let colon = token(&last, SyntaxKind::COLON);
        let is_past = |node: &SyntaxNode, mark: TextRange| node.text_range().start() > mark.start();
        let (question, then) = if let Some(question) = token(&last, SyntaxKind::QUESTION) {
            let then = last.children().find(|node| is_past(node, question))?;
            (question, then)
        } else {
            let call = child_of(&last, SyntaxKind::CALL_EXPR)?;
            let tried = child_of(&call, SyntaxKind::TRY_EXPR)?;
            let question = token(&tried, SyntaxKind::QUESTION)?;
            (question, child_of(&call, SyntaxKind::ARG_LIST)?)
        };
        if colon.is_some_and(|colon| is_past(&then, colon)) {
            return None; // `a ?: b`
        }
        let other = colon.and_then(|colon| last.children().find(|node| is_past(node, colon)));
        Some(Self {
            test: TextRange::new(value.text_range().start(), question.start()),
            question: Some(question),
            then: Some(then),
            other,
        })
    }
}

/// What a value shows, as a message writes it.
enum Shown {
    /// `null`, or what other languages write for it.
    Nothing,
    /// What a block holds.
    This(String),
    /// An `if`, which goes on after an `else` too.
    If(String),
}

impl Shown {
    fn in_braces(self) -> String {
        match self {
            Self::Nothing => "{ }".to_owned(),
            Self::This(text) | Self::If(text) => format!("{{ {text} }}"),
        }
    }
}

struct Writer<'p, 'a> {
    p: &'p Parser<'a>,
    /// Where the text starts that the ranges of the nodes count from.
    start: TextSize,
    text: &'p str,
    ifs_left: usize,
    /// The tests written out so far.
    tests: Vec<TextRange>,
}

impl Writer<'_, '_> {
    /// What `value` shows. It goes no deeper than [`MAX_IFS`], however long the chain is.
    fn shown(&mut self, value: Option<SyntaxNode>) -> Shown {
        let Some(value) = value.and_then(without_brackets) else {
            return Shown::Nothing;
        };
        let all = self.text;
        let text = &all[value.text_range()];
        let is_nothing = matches!(text, "null" | "undefined" | "false" | "\"\"" | "''");
        if is_nothing || value.kind() == SyntaxKind::EMPTY_BRACES_EXPR {
            return Shown::Nothing;
        }
        let Some(choice) = Choice::of(&value) else {
            let is_shown = value.kind() == SyntaxKind::ELEMENT && self.is_right_markup(text);
            return Shown::This(if is_shown { text } else { LEFT_OUT }.to_owned());
        };
        if self.ifs_left == 0 {
            return Shown::This(LEFT_OUT.to_owned());
        }
        self.ifs_left -= 1;
        let test = Test::of(self.p, choice.test + self.start);
        if test.kind.is_some() {
            self.tests.push(choice.test);
        }
        let then = self.shown(choice.then);
        let other = self.shown(choice.other);
        Shown::If(match (then, other) {
            (Shown::Nothing, Shown::Nothing) => return Shown::Nothing,
            (Shown::Nothing, other) => {
                format!("if ({}) {}", test.negated(self.p), other.in_braces())
            }
            (then, Shown::Nothing) => format!("if ({}) {}", test.text, then.in_braces()),
            (then, Shown::If(next)) => {
                format!("if ({}) {} else {next}", test.text, then.in_braces())
            }
            (then, other @ Shown::This(_)) => format!(
                "if ({}) {} else {}",
                test.text,
                then.in_braces(),
                other.in_braces()
            ),
        })
    }

    /// Whether a message writes `markup` out: it's short, on one line, and has no mistake.
    fn is_right_markup(&self, markup: &str) -> bool {
        !markup.contains(['\n', '\r'])
            && markup.chars().count() <= MAX_MARKUP_CHARS
            && self.p.reads_in_body(markup)
    }
}

/// The test of a choice, as Laros writes it.
struct Test {
    text: String,
    /// What value it is. `None` when the text is only [`LEFT_OUT`].
    kind: Option<SyntaxKind>,
}

impl Test {
    /// The test at `written`, which is left out when Laros may write it some other way.
    fn of(p: &Parser<'_>, written: TextRange) -> Self {
        let test = test_at(p, written.into());
        let test = test.and_then(|test| Self::without_parens(p, &test));
        test.unwrap_or_else(|| Self {
            text: LEFT_OUT.to_owned(),
            kind: None,
        })
    }

    /// The test `text`, which is Laros's, without the parentheses around it.
    fn without_parens(p: &Parser<'_>, mut text: &str) -> Option<Self> {
        loop {
            let kind = p.kind_of_inserted(text)?;
            let inside = text
                .strip_prefix('(')
                .and_then(|text| text.strip_suffix(')'));
            match inside.filter(|_| kind == SyntaxKind::PAREN_EXPR) {
                Some(inside) => text = inside.trim(),
                None => {
                    return Some(Self {
                        text: text.to_owned(),
                        kind: Some(kind),
                    });
                }
            }
        }
    }

    /// The test that's true when this one isn't.
    fn negated(&self, p: &Parser<'_>) -> String {
        let text = &self.text;
        match self.kind {
            None => text.clone(),
            Some(SyntaxKind::PREFIX_EXPR) if text.starts_with('!') => {
                let positive = Self::without_parens(p, &text[1..]);
                positive.map_or_else(|| format!("!({text})"), |positive| positive.text)
            }
            Some(SyntaxKind::BIN_EXPR) => {
                other_comparison(p, text).unwrap_or_else(|| format!("!({text})"))
            }
            Some(
                SyntaxKind::PATH_EXPR
                | SyntaxKind::FIELD_EXPR
                | SyntaxKind::CALL_EXPR
                | SyntaxKind::INDEX_EXPR,
            ) => format!("!{text}"),
            Some(_) => format!("!({text})"),
        }
    }
}

/// `a != b` for the `test` `a == b`, and the other way round. `None` for a test of anything more.
fn other_comparison(p: &Parser<'_>, test: &str) -> Option<String> {
    const JOINS: [&str; 5] = ["==", "!=", "&&", "||", "??"];
    // One in a string leaves half of it on each side.
    let is_value = |side: &str| {
        !JOINS.iter().any(|join| side.contains(join)) && p.kind_of_inserted(side).is_some()
    };
    [("==", "!="), ("!=", "==")].iter().find_map(|(is, other)| {
        let (left, right) = test.split_once(is)?;
        (is_value(left) && is_value(right)).then(|| format!("{left}{other}{right}"))
    })
}
