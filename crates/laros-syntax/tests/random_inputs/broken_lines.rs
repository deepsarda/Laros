//! A line break in the middle of a well-formed text does just what the spec says it does
//! ([`crate::line_breaks`]), in both directions. Where it only continues, the text keeps its tree
//! and has no error. Where it ends a statement, no line goes on with the one above without an
//! error: `mount Pro` above `x = 1` is no declaration.

use laros_syntax::{SyntaxKind as K, SyntaxNode, SyntaxToken};
use laros_test_support::fuzz::{Exercised, Failure, Fuzz, Input};

use crate::invariants::{ENTRIES, entry_named, file, parse};
use crate::line_breaks::{Break, break_between, joined_line};
use crate::tree_shape::{TreeShape, clean_shape, shape_if_clean};
use crate::well_formed::{well_formed, with_no_quotes};

/// Cases per run, sized for a few seconds in a debug build. `LAROS_FUZZ_CASES` overrides it.
const CASES: usize = 300;

/// How many of a text's breaks that end a statement are tried, each alone.
const ENDS_A_TEXT: usize = 6;

/// Whether an entry's text is code where no bracket is around.
fn is_code(entry: &str) -> bool {
    entry != "content"
}

/// A token with another before it on its line, and what a line break between the two does.
struct Gap {
    after: SyntaxToken,
    does: Break,
}

impl Gap {
    fn at(&self) -> usize {
        self.after.text_range().start().into()
    }
}

/// Every gap of `root` between two tokens of code.
fn gaps(root: &SyntaxNode, in_code: bool) -> Vec<Gap> {
    let mut gaps = Vec::new();
    let mut last: Option<SyntaxToken> = None;
    let mut broke = false;
    for element in root.descendants_with_tokens() {
        let Some(after) = element.into_token() else {
            continue;
        };
        if after.kind().is_trivia() {
            broke |= after.text().contains('\n');
            continue;
        }
        if !broke && let Some(before) = last.take() {
            let does = break_between(&before, &after, in_code);
            gaps.push(Gap {
                after: after.clone(),
                does,
            });
        }
        broke = false;
        last = Some(after);
    }
    gaps
}

/// A line break the parser still gets wrong, reported and not fixed yet. Its example fails the test
/// once it's right, so an entry never outlives its bug.
struct Known {
    reason: &'static str,
    /// What the break in the example does by the spec, and not in the parser.
    does: Break,
    example: &'static str,
    is_it: fn(&Gap) -> bool,
}

const KNOWN: &[Known] = &[Known {
    reason: "`after` above its `(1s)`, before an `else`",
    does: Break::Continues,
    example: "Timer t = if (a) after\n(1s) {} else b\n",
    is_it: |gap| {
        let is_open = |token: &SyntaxToken| {
            matches!(token.kind(), K::L_PAREN | K::L_BRACKET | K::L_BRACE)
                && token.text_range().start() < gap.after.text_range().start()
        };
        // Inside brackets of the value's own it's right.
        let around = gap.after.parent_ancestors().find(|node| {
            let mut tokens = node.children_with_tokens().filter_map(|it| it.into_token());
            node.kind() == K::IF_EXPR || tokens.any(|token| is_open(&token))
        });
        let is_a_timers = gap
            .after
            .parent()
            .is_some_and(|it| it.kind() == K::TIMER_EXPR);
        gap.after.kind() == K::L_PAREN
            && is_a_timers
            && around.is_some_and(|node| node.kind() == K::IF_EXPR)
    },
}];

fn check(input: &Input) -> Result<Exercised, Failure> {
    let mut exercised = Vec::new();
    for (entry, text) in &input.files {
        let parsed = parse(entry, &file(), text);
        // An error here is `well_formed`'s to report.
        let Ok(before) = shape_if_clean(&parsed) else {
            continue;
        };
        exercised.push(entry_named(entry));
        // The text already holds line breaks, and none of them is read wrongly.
        if let Some((last, first)) = joined_line(&parsed.syntax(), is_code(entry)) {
            return Err(joined(&last, &first, text));
        }
        let mut gaps = gaps(&parsed.syntax(), is_code(entry));
        gaps.retain(|gap| !KNOWN.iter().any(|known| (known.is_it)(gap)));
        let places = |wanted| -> Vec<usize> {
            let of = gaps.iter().filter(|gap| gap.does == wanted);
            of.map(Gap::at).collect()
        };

        let continues = places(Break::Continues);
        if !continues.is_empty() {
            exercised.push("a line break that continues");
            check_continues(entry, text, &continues, &before)?;
        }
        let ends = places(Break::Ends);
        let step = ends.len().div_ceil(ENDS_A_TEXT).max(1);
        for at in ends.into_iter().step_by(step) {
            exercised.push("a line break that ends a statement");
            check_ends(entry, text, at)?;
        }
    }
    exercised.sort_unstable();
    exercised.dedup();
    Ok(exercised)
}

/// `text`, a clean text of the shape `before`, is as clean with a line break at each of `places`,
/// where one only continues, and its tree the same.
fn check_continues(
    entry: &str,
    text: &str,
    places: &[usize],
    before: &TreeShape,
) -> Result<(), Failure> {
    let problem = |places: &[usize]| {
        let mut broken = text.to_owned();
        for at in places.iter().rev() {
            broken.insert(*at, '\n');
        }
        let problem = match clean_shape(entry, &broken) {
            Ok(after) if without_trivia(&after) == without_trivia(before) => return None,
            Ok(_) => "no error, but another tree".to_owned(),
            Err(error) => error,
        };
        Some((problem, broken))
    };
    let Some(all) = problem(places) else {
        return Ok(());
    };
    // One break alone says more than all of them.
    let alone = places.iter().find_map(|at| problem(&[*at]));
    let (problem, broken) = alone.unwrap_or(all);
    Err(Failure::new(
        "a line break that only continues changes nothing",
        with_no_quotes(&problem),
        format!("{problem}\n      with the break: {broken:?}"),
    ))
}

/// The nodes and tokens of `shape` that a line break may not change.
fn without_trivia(shape: &TreeShape) -> Vec<K> {
    let kinds = shape.iter().map(|(kind, _)| *kind);
    kinds.filter(|kind| !kind.is_trivia()).collect()
}

/// `text` broken into two lines at `at`, where a break ends a statement, has an error, or two
/// statements there.
fn check_ends(entry: &str, text: &str, at: usize) -> Result<(), Failure> {
    let broken = format!("{}\n{}", &text[..at], &text[at..]);
    let parsed = parse(entry, &file(), &broken);
    if shape_if_clean(&parsed).is_err() {
        return Ok(());
    }
    let Some((last, first)) = joined_line(&parsed.syntax(), is_code(entry)) else {
        return Ok(());
    };
    Err(joined(&last, &first, &broken))
}

/// The line of `text` that starts with `first` is joined to the one above, which ends in `last`.
fn joined(last: &SyntaxToken, first: &SyntaxToken, text: &str) -> Failure {
    let around = first.parent().map(|node| node.kind());
    Failure::new(
        "a line isn't joined to the one above where the spec ends a statement",
        format!("{:?} after {:?} in {around:?}", first.kind(), last.kind()),
        format!("{:?} above {:?}: {text:?}", last.text(), first.text()),
    )
}

#[test]
fn a_line_break_in_well_formed_text_ends_a_statement_just_where_the_spec_says() {
    let summary = Fuzz::new("well-formed syntax over more lines", CASES).run(well_formed, check);
    for entry in ENTRIES {
        summary.assert_share(entry, 20);
    }
    summary.assert_share("a line break that continues", 3);
    summary.assert_share("a line break that ends a statement", 3);
}

/// Each known mistake is still made.
#[test]
fn the_line_breaks_known_to_go_wrong_still_do() {
    let is_right = |known: &&Known| {
        let parsed = parse("file", &file(), known.example);
        let is_clean = shape_if_clean(&parsed).is_ok();
        match known.does {
            Break::Ends => !is_clean || joined_line(&parsed.syntax(), true).is_none(),
            Break::Continues | Break::Unsaid => is_clean,
        }
    };
    let right: Vec<&str> = KNOWN
        .iter()
        .filter(is_right)
        .map(|known| known.reason)
        .collect();
    assert_eq!(right, [""; 0], "take these off the list");
}

/// A declaration's type at a line's end, above an assignment: each line stands for itself.
#[test]
fn a_declarations_type_never_takes_its_name_from_the_line_below() {
    let starts = [
        "",
        "mut ",
        "mount ",
        "ref ",
        "derived ",
        "source ",
        "url mut ",
        "local mut ",
    ];
    let types = [
        "Pro",
        "Set<Todo>",
        "string",
        "Todo?",
        "Stripe.Checkout.Session",
    ];
    let mut joined = Vec::new();
    for around in ["component C()", "store C", "function void f()"] {
        for start in starts {
            for name in types {
                let text = format!("{around} {{\n  {start}{name}\n  x = 1\n}}\n");
                let parsed = parse("file", &file(), &text);
                let is_clean = shape_if_clean(&parsed).is_ok();
                if is_clean && joined_line(&parsed.syntax(), true).is_some() {
                    joined.push(text);
                }
            }
        }
    }
    assert_eq!(joined, [""; 0], "read as one declaration, with no error");
}

/// Between the condition of an `if` that gives a value and its `else`, a line may start with
/// anything that goes on there in brackets.
#[test]
fn a_value_goes_on_over_lines_up_to_its_else() {
    let does = |text: &str| {
        let at = text.find('^').expect("a mark");
        let text = text.replace('^', "");
        let parsed = parse("file", &file(), &text);
        assert!(shape_if_clean(&parsed).is_ok(), "{text}");
        let gaps = gaps(&parsed.syntax(), true);
        let gap = gaps.iter().find(|gap| gap.at() == at);
        gap.expect("a token at the mark").does
    };
    let expected = [
        ("number a = if (b) c^(1) else d\n", Break::Continues),
        ("number a = if (b) c^[1] else d\n", Break::Continues),
        ("number a = if (b) c ^- 1 else d\n", Break::Continues),
        ("number a = if (b) ^c else d\n", Break::Continues),
        ("number a = if (b) c ^else d\n", Break::Continues),
        (
            "number a = if (b) c else if (d) e^(1) else f\n",
            Break::Continues,
        ),
        (
            "number a = if (b) if (c) d else e^(1) else f\n",
            Break::Continues,
        ),
        // Past the last `else`, a value ends as any other.
        ("number a = if (b) c else d^(1)\n", Break::Ends),
        ("number a = if (b) c else d ^- 1\n", Break::Ends),
        (
            "number a = if (b) if (c) d else e else f^(1)\n",
            Break::Ends,
        ),
        // Braces inside the value have their own rules.
        ("number a = if (b) { c^(1) } else d\n", Break::Ends),
        (
            "number a = if (b) match (c) { _ => d ^- 1 } else e\n",
            Break::Ends,
        ),
        // In an arm, a `-` starts the next one.
        (
            "number a = match (b) { _ => if (c) d^(1) else e }\n",
            Break::Continues,
        ),
        (
            "number a = match (b) { _ => if (c) d ^- 1 else e }\n",
            Break::Ends,
        ),
        (
            "number a = match (b) { _ => [if (c) d ^- 1 else e] }\n",
            Break::Continues,
        ),
        // Type arguments open on the line of their name.
        ("number a = if (b) c^<Todo>(1) else d\n", Break::Ends),
    ];
    let found = expected.map(|(text, _)| (text, does(text)));
    assert_eq!(found, expected);
}
