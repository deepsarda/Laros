//! A refused `return` whose value is one thing to show or another, as React writes it: `return done
//! ? <p>a</p> : <b>b</b>`, or the same with an `if` that has values. In a body an `if` with blocks
//! says that, so the error writes it out (Language specification → Components, pages and layouts →
//! The body, rule 8). It does the same for `a and <p>x</p>`, whose test isn't Laros's yet.

use laros_base::{TextRange, TextSize};
use laros_diagnostics::Code;

use crate::parser::ahead::code_at;
use crate::parser::cursor::ErrorId;
use crate::parser::loop_text::{InLaros, test_at, test_both_ways_at};
use crate::parser::words::{is_of_statement, row_of};
use crate::parser::{CompletedMarker, Parser};
use crate::{SyntaxKind, SyntaxNode};

/// The most `if`s a message writes out: what's left of a longer chain is a `…`.
const MAX_IFS: usize = 3;

/// The most characters of the person's own markup that a message writes out.
const MAX_MARKUP_CHARS: usize = 40;

/// What stands for markup that a message doesn't write out.
const LEFT_OUT: &str = "…";

/// A choice that a refused `return` makes, for its error.
pub(super) struct Instead {
    /// The `if` that shows the same. `None` when it shows nothing, whatever its tests say.
    pub(super) written: Option<InLaros>,
    /// What's part of the one mistake: the `?` of each `? :`, and each test that's written with Laros's
    /// operators in the `if`, whatever they were written with.
    pub(super) parts: Vec<TextRange>,
}

/// What shows the same as `value`, the statement read last, after the `return` whose error is `error`.
/// `None` when it's no choice, or one that shows something but no markup. The
/// `else` that an `if` may lack is part of that error then.
pub(super) fn if_instead(
    p: &mut Parser<'_>,
    value: CompletedMarker,
    error: ErrorId,
) -> Option<Instead> {
    if value.kind(p) != SyntaxKind::EXPR_STMT || !may_choose(p, value, error) {
        return None;
    }
    let (stmt, start) = value.tree(p)?;
    let chosen = stmt.first_child()?;
    Choice::of(&without_brackets(chosen.clone())?)?;
    let (marks, shows_markup) = parts_of(chosen.clone());
    let text = &p.text()[usize::from(start)..];
    let mut writer = Writer {
        p,
        start,
        text,
        ifs_left: MAX_IFS,
        tests: Vec::new(),
        for_texts: Vec::new(),
    };
    let written = match writer.shown(Some(chosen.clone())) {
        Shown::Nothing => None,
        Shown::If(code) if shows_markup => Some(InLaros {
            code,
            for_texts: writer.for_texts,
        }),
        Shown::If(_) | Shown::This(_) => return None,
    };
    let parts = marks.into_iter().chain(writer.tests);
    let parts = parts.map(|range| range + start).collect();
    if lacks_else(&chosen) {
        value.restate(p, SyntaxKind::ERROR); // `validate` asks for none there
    }
    Some(Instead { written, parts })
}

/// Whether the statement `value` may be such a choice: an `if` starts it, misspelled or not, or a `? :`
/// or a word that's no operator of Laros's stands in it. Not with another refused `return` in it, whose own error has this
/// advice: so however they nest, no text is read again for one of them.
fn may_choose(p: &Parser<'_>, value: CompletedMarker, error: ErrorId) -> bool {
    let mut has_mark = false;
    for later in p.errors_after(error) {
        match later.code() {
            Code::S180 => return false,
            // Another sign, as in `a === b`, chooses nothing.
            Code::S159 | Code::S189 => {
                let is_choice = row_of(later).is_some_and(|row| {
                    row.words == ["? :"] || row.words[0].starts_with(char::is_alphabetic)
                });
                has_mark |= is_choice || is_of_statement(later);
            }
            _ => {}
        }
    }
    has_mark || value.span(p).is_some_and(|text| starts_with_if(p, text))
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

/// The [mark](Choice::mark) of each choice that `value` makes, and whether any of what it chooses from
/// is markup.
fn parts_of(value: SyntaxNode) -> (Vec<TextRange>, bool) {
    let (mut marks, mut shows_markup) = (Vec::new(), false);
    let mut waiting = vec![value];
    while let Some(value) = waiting.pop() {
        let Some(value) = without_brackets(value) else {
            continue;
        };
        if let Some(choice) = Choice::of(&value) {
            marks.extend(choice.mark);
            waiting.extend(choice.then);
            waiting.extend(choice.other);
        } else {
            shows_markup |= value.kind() == SyntaxKind::ELEMENT;
        }
    }
    (marks, shows_markup)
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

fn token_of(node: &SyntaxNode, kind: SyntaxKind) -> Option<TextRange> {
    let mut parts = node.children_with_tokens();
    let token = parts.find(|part| part.kind() == kind)?;
    Some(token.text_range())
}

/// A value that's one of two by a test.
struct Choice {
    /// Where the test stands.
    test: TextRange,
    /// The `?` of a `? :`, the `&&` before markup, or an `if` that's misspelled.
    mark: Option<TextRange>,
    then: Option<SyntaxNode>,
    other: Option<SyntaxNode>,
}

impl Choice {
    fn of(value: &SyntaxNode) -> Option<Self> {
        if value.kind() == SyntaxKind::IF_EXPR {
            Self::of_if(value)
        } else {
            Self::of_ternary(value).or_else(|| Self::of_and(value))
        }
    }

    /// `a && <p>x</p>`, however the `&&` is written: nothing, or the markup.
    fn of_and(value: &SyntaxNode) -> Option<Self> {
        if value.kind() != SyntaxKind::BIN_EXPR {
            return None;
        }
        let and = token_of(value, SyntaxKind::AMP_AMP)?;
        let then = value.last_child()?;
        let is_markup = without_brackets(then.clone())?.kind() == SyntaxKind::ELEMENT;
        is_markup.then(|| Self {
            test: TextRange::new(value.text_range().start(), and.start()),
            mark: Some(and),
            then: Some(then),
            other: None,
        })
    }

    fn of_if(value: &SyntaxNode) -> Option<Self> {
        let condition = child_of(value, SyntaxKind::CONDITION)?;
        let mut tokens = value
            .children_with_tokens()
            .filter_map(|part| part.into_token());
        let word = tokens.find(|token| token.kind() == SyntaxKind::KW_IF);
        let misspelled = word.filter(|word| word.text() != "if");
        // An error node with no node in it is a word or a mark of another language: `elif`, `then`.
        let is_word =
            |node: &SyntaxNode| node.kind() == SyntaxKind::ERROR && node.first_child().is_none();
        let is_branch = |node: &SyntaxNode| {
            !matches!(node.kind(), SyntaxKind::CONDITION | SyntaxKind::ELSE_BRANCH)
                && !is_word(node)
        };
        // With words behind the value that Laros can't read, that value isn't the whole test.
        let test = condition.first_child()?.text_range();
        let test = test.cover(condition.last_child()?.text_range());
        Some(Self {
            test,
            mark: misspelled.map(|word| word.text_range()),
            then: Some(value.children().find(is_branch)?),
            other: child_of(value, SyntaxKind::ELSE_BRANCH).and_then(|other| other.first_child()),
        })
    }

    /// A `? :` is an error node over all of it, whose first child is what it tests: `a && b` in
    /// `a && b ? c : d`. A `(` after its `?` may be read as a call's, before the `:` tells otherwise: then
    /// that child ends with the call of `b?`, whose arguments are the first value.
    fn of_ternary(value: &SyntaxNode) -> Option<Self> {
        if value.kind() != SyntaxKind::ERROR {
            return None;
        }
        let colon = token_of(value, SyntaxKind::COLON);
        let is_past = |node: &SyntaxNode, mark: TextRange| node.text_range().start() > mark.start();
        let (question, then) = if let Some(question) = token_of(value, SyntaxKind::QUESTION) {
            let then = value.children().find(|node| is_past(node, question))?;
            (question, then)
        } else {
            let mut last = value.first_child()?;
            while matches!(last.kind(), SyntaxKind::BIN_EXPR | SyntaxKind::PREFIX_EXPR) {
                last = last.last_child()?;
            }
            let tried = child_of(&last, SyntaxKind::TRY_EXPR)?;
            let question = token_of(&tried, SyntaxKind::QUESTION)?;
            (question, child_of(&last, SyntaxKind::ARG_LIST)?)
        };
        if colon.is_some_and(|colon| is_past(&then, colon)) {
            return None; // `a ?: b`
        }
        let other = colon.and_then(|colon| value.children().find(|node| is_past(node, colon)));
        Some(Self {
            test: TextRange::new(value.text_range().start(), question.start()),
            mark: Some(question),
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
    p: &'p mut Parser<'a>,
    /// Where the text starts that the ranges of the nodes count from.
    start: TextSize,
    text: &'a str,
    ifs_left: usize,
    /// The tests written out so far.
    tests: Vec<TextRange>,
    /// The calls in them that a text has another one for: see [`InLaros`].
    for_texts: Vec<String>,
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
        if test.is_known {
            self.tests.push(choice.test);
        }
        let texts_before = self.for_texts.len();
        let then = self.shown(choice.then);
        let other = self.shown(choice.other);
        let (test, sides) = match (then, other) {
            (Shown::Nothing, Shown::Nothing) => return Shown::Nothing,
            (Shown::Nothing, other) => (test.is_not, other.in_braces()),
            (then, Shown::Nothing) => (test.is, then.in_braces()),
            (then, Shown::If(next)) => (test.is, format!("{} else {next}", then.in_braces())),
            (then, other @ Shown::This(_)) => (
                test.is,
                format!("{} else {}", then.in_braces(), other.in_braces()),
            ),
        };
        self.for_texts
            .splice(texts_before..texts_before, test.for_texts);
        Shown::If(format!("if ({}) {sides}", test.code))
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
    is: InLaros,
    /// The test that's true when `is` isn't.
    is_not: InLaros,
    /// Whether they're more than a `…`.
    is_known: bool,
}

impl Test {
    /// The test at `written`, which is left out when Laros may write it some other way.
    fn of(p: &mut Parser<'_>, written: TextRange) -> Self {
        let both = test_both_ways_at(p, written.into()).and_then(|[mut is, mut is_not]| {
            for test in [&mut is, &mut is_not] {
                test.code = without_parens(p, &test.code)?.0.to_owned();
            }
            Some((is, is_not))
        });
        let both = both.or_else(|| {
            let test = test_at(p, written.into())?;
            let (test, kind) = without_parens(p, &test)?;
            Some((test.to_owned().into(), negated(p, test, kind).into()))
        });
        let is_known = both.is_some();
        let left_out = || (InLaros::unknown(), InLaros::unknown());
        let (is, is_not) = both.unwrap_or_else(left_out);
        Self {
            is,
            is_not,
            is_known,
        }
    }
}

/// The test `text`, which is Laros's, without the parentheses around it, and what value it is.
fn without_parens<'t>(p: &Parser<'_>, mut text: &'t str) -> Option<(&'t str, SyntaxKind)> {
    loop {
        let kind = p.kind_of_inserted(text)?;
        let inside = text
            .strip_prefix('(')
            .and_then(|text| text.strip_suffix(')'));
        match inside.filter(|_| kind == SyntaxKind::PAREN_EXPR) {
            Some(inside) => text = inside.trim(),
            None => return Some((text, kind)),
        }
    }
}

/// Whether a value of `kind` needs parentheses for a `!` before it to be of all of it.
const fn needs_parens_behind_not(kind: SyntaxKind) -> bool {
    matches!(
        kind,
        SyntaxKind::BIN_EXPR
            | SyntaxKind::IS_EXPR
            | SyntaxKind::RATE_EXPR
            | SyntaxKind::IF_EXPR
            | SyntaxKind::LAMBDA_EXPR
    )
}

/// The test that's true when `test`, a value of `kind`, isn't.
fn negated(p: &Parser<'_>, test: &str, kind: SyntaxKind) -> String {
    match kind {
        SyntaxKind::PREFIX_EXPR if test.starts_with('!') => {
            let positive = without_parens(p, &test[1..]);
            positive.map_or_else(|| format!("!({test})"), |(positive, _)| positive.to_owned())
        }
        SyntaxKind::BIN_EXPR => other_comparison(p, test).unwrap_or_else(|| format!("!({test})")),
        _ if needs_parens_behind_not(kind) => format!("!({test})"),
        _ => format!("!{test}"),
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
