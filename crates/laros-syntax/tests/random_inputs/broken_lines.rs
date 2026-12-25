//! A line break in the middle of a well-formed text does just what the spec says it does
//! ([`crate::line_breaks`]), in both directions. Where it only continues, the text keeps its tree
//! and has no error. Where it ends a statement, no line goes on with the one above without an
//! error: `mount Pro` above `x = 1` is no declaration.

use laros_diagnostics::{Code, Message, NoSource, NoteId, messages::S020};
use laros_syntax::{SyntaxKind as K, SyntaxNode, SyntaxToken};
use laros_test_support::fuzz::{Exercised, Failure, Fuzz, Input};

use crate::invariants::{ENTRIES, entry_named, errors_in_place, file, parse};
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

const KNOWN: &[Known] = &[
    Known {
        reason: "a key goes on in a `(`, a `[` or a `-` on the next line, in a map's second entry",
        does: Break::Continues,
        example: "number a = { x: 1, f\n(1): 2 }\n",
        is_it: goes_on_with_a_key,
    },
    Known {
        reason: "the same in a map's first entry, where a block could stand too",
        does: Break::Continues,
        example: "number a = if (b) c else { f\n(1): 2 }\n",
        is_it: goes_on_with_a_key_where_a_block_could_stand,
    },
];

fn goes_on_with_a_key(gap: &Gap) -> bool {
    entry_of_the_key(gap).is_some_and(|entry| entry.prev_sibling().is_some())
}

fn goes_on_with_a_key_where_a_block_could_stand(gap: &Gap) -> bool {
    let block_or_map = [K::IF_EXPR, K::ELSE_BRANCH, K::LAMBDA_EXPR, K::MATCH_ARM];
    let map = entry_of_the_key(gap).and_then(|entry| entry.parent());
    let around = map.and_then(|map| map.parent());
    around.is_some_and(|node| block_or_map.contains(&node.kind()))
}

/// The entry of a map whose key goes on after `gap`, with a token that could start a line of its
/// own.
fn entry_of_the_key(gap: &Gap) -> Option<SyntaxNode> {
    let could_start_a_line = matches!(gap.after.kind(), K::L_PAREN | K::L_BRACKET | K::MINUS);
    let mut nodes = gap.after.parent_ancestors();
    let key = nodes.find(|node| {
        let entry = node.parent();
        node.prev_sibling().is_none() && entry.is_some_and(|it| it.kind() == K::MAP_ENTRY)
    });
    key.filter(|_| could_start_a_line)?.parent()
}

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
        // Where the line above leaves the arm's value open, the `-` is part of it.
        (
            "number a = match (b) { _ => if (c) ^- 1 else e }\n",
            Break::Continues,
        ),
        (
            "number a = match (b) { _ => if (c) d + ^- 1 else e }\n",
            Break::Continues,
        ),
        (
            "number a = match (b) { _ => if (c) (T x) => ^- 1 else e }\n",
            Break::Continues,
        ),
        (
            "number a = match (b) { _ => if (c) if (d) e else ^- 1 else f }\n",
            Break::Continues,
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

/// Values of an arm over two lines, the second of which starts with a `-`. The first leaves the
/// value open, so the `-` is part of it.
const OPEN_ABOVE_A_MINUS: [(&str, &str); 23] = [
    ("", "- 1"),
    ("d +", "- 1"),
    ("(d", "- 1)"),
    ("(T x) =>", "- 1"),
    ("if (c) d else", "- 1"),
    // And before the `else` of an `if`, where a `-` can start an arm too.
    ("if (c)", "- 1 else e"),
    ("if (c) d +", "- 1 else e"),
    ("if (c) d -", "- 1 else e"),
    ("if (c) d ==", "- 1 else e"),
    ("if (c) d >", "- 1 else e"),
    ("if (c) d ??", "- 1 else e"),
    ("if (c) d &&", "- 1 else e"),
    ("if (c) if (d)", "- 1 else e else g"),
    ("if (c) if (d) e else", "- 1 else g"),
    ("if (c) d else if (e)", "- 1 else g"),
    ("if (c) (T x) =>", "- 1 else e"),
    ("if (c) (T x) => y =", "- 1 else e"),
    ("if (c) (", "- 1) else e"),
    ("if (c) f(", "- 1) else e"),
    ("if (c) f(d", "- 1) else e"),
    ("if (c) [", "- 1] else e"),
    ("if (c) d[", "- 1] else e"),
    ("if (c) { \"a\":", "- 1 } else e"),
];

/// The same, where the first line has the arm's value, so the `-` starts the next arm.
const COMPLETE_ABOVE_A_MINUS: [(&str, &str); 4] = [
    ("d", "- 1"),
    ("f(d)", "- 1"),
    ("(d)", "- 1"),
    ("if (c) d else e", "- 1"),
];

/// The same before the `else` of an `if`, with the first token of the branch that ends there without
/// one. An `if` in an arm is then a statement, whose branch needs its braces.
const COMPLETE_BEFORE_ITS_ELSE: [(&str, &str, &str); 13] = [
    ("if (c) d", "- 1 else e", "d"),
    ("if (c) f(d)", "- 1 else e", "f"),
    ("if (c) (d)", "- 1 else e", "("),
    ("if (c) d[0]", "- 1 else e", "d"),
    ("if (c) f()?", "- 1 else e", "f"),
    ("if (c) \"a\"", "- 1 else e", "\""),
    ("if (c) 1", "- 1 else e", "1"),
    ("if (c) null", "- 1 else e", "null"),
    ("if (c) d.x", "- 1 else e", "d"),
    ("if (c) T { a: 1 }", "- 1 else e", "T"),
    ("if (c) match (d) { _ => 1 }", "- 1 else e", "match"),
    ("if (c) (T x) => d", "- 1 else e", "("),
    ("if (c) d + e", "- 1 else g", "d"),
];

/// The same with an `if` in the branch of another.
const COMPLETE_IN_TWO_IFS: (&str, &str) = ("if (c) if (d) e", "- 1 else g else h");

/// A `match` with an arm of `value`, and another below it.
fn match_with(value: &str) -> String {
    format!("number a = match (b) {{\n  _ => {value}\n  2 => z\n}}\n")
}

/// What [`break_between`] says of a line break between `above` and `below`, on one line a value.
fn rule_between(above: &str, below: &str) -> Break {
    let text = match_with(&format!("{above} {below}"));
    let parsed = parse("file", &file(), &text);
    assert_eq!(shape_if_clean(&parsed).err(), None, "{text}");
    let at = text.find(below).expect("the second line");
    let gaps = gaps(&parsed.syntax(), true);
    let gap = gaps.iter().find(|gap| gap.at() == at);
    gap.expect("a token there").does
}

/// The text of each arm of the first `match` of `text`, and each error with its line, up to its end and
/// with « » around the part it's at.
fn arms_and_errors(text: &str) -> (Vec<String>, Vec<(Code, String, String)>) {
    let root = parse("file", &file(), text).syntax();
    let first = root.descendants().find(|node| node.kind() == K::MATCH_EXPR);
    let arms = first.expect("a `match`").children();
    let arms = arms.filter(|node| node.kind() == K::MATCH_ARM);
    let errors = errors_in_place("file", text).into_iter();
    let errors = errors.map(|(code, message, range)| {
        let line = text[..range.start].rfind('\n').map_or(0, |at| at + 1);
        let before = &text[line..range.start];
        (code, message, format!("{before}«{}»", &text[range]))
    });
    (arms.map(|arm| arm.to_string()).collect(), errors.collect())
}

/// The arm goes on to the end of the line that starts with the `-`, and the next one starts below
/// it. The tree is the one of the value on one line.
#[test]
fn a_minus_goes_on_with_an_arm_that_the_line_above_leaves_open() {
    for (above, below) in OPEN_ABOVE_A_MINUS {
        let rule = rule_between(above, below);
        assert_eq!(rule, Break::Continues, "{above:?} above {below:?}");

        let text = match_with(&format!("{above}\n    {below}"));
        let arms = vec![format!("_ => {above}\n    {below}"), "2 => z".to_owned()];
        assert_eq!(arms_and_errors(&text), (arms, vec![]), "{text}");
        let on_one_line = clean_shape("file", &match_with(&format!("{above} {below}")));
        let over_two = clean_shape("file", &text);
        assert_eq!(
            over_two.as_ref().map(without_trivia),
            on_one_line.as_ref().map(without_trivia),
            "{text}"
        );
    }
}

/// The arm ends with its line, whatever stands on the next one, and the `-` starts an arm of its
/// own.
#[test]
fn a_minus_starts_the_next_arm_below_one_that_has_its_value() {
    for (above, below) in COMPLETE_ABOVE_A_MINUS {
        assert_eq!(errors_below_a_whole_arm(above, below), [], "{above}");
    }
    for (above, below, branch) in COMPLETE_BEFORE_ITS_ELSE {
        let quoted = |sign: &str| NoteId::Quoted.with([sign]);
        let message = Message::from(S020 {
            expected: quoted("{"),
            found: quoted(branch),
            fix: NoteId::AddHere.with([quoted("{")]),
        });
        let place = String::from("  _ => if (c)«»");
        let error = (message.code(), message.text(&NoSource), place);
        assert_eq!(errors_below_a_whole_arm(above, below), [error], "{above}");
    }
}

/// Only where the arms end is checked, and not what the errors say. The second one asks for an `else`
/// for the inner `if`, where the same line in a function is told that the branch needs its braces.
#[test]
fn a_minus_starts_the_next_arm_below_an_if_in_an_if_that_has_its_value() {
    let (above, below) = COMPLETE_IN_TWO_IFS;
    assert!(!errors_below_a_whole_arm(above, below).is_empty());
}

/// Checks that an arm of `above` ends with its line: above an arm that starts with a `-`, and above
/// `below`, the rest of a subtraction. Returns the errors of the first.
fn errors_below_a_whole_arm(above: &str, below: &str) -> Vec<(Code, String, String)> {
    let rule = rule_between(above, below);
    assert_eq!(rule, Break::Ends, "{above:?} above {below:?}");

    let first = format!("_ => {above}");
    let text = match_with(&format!("{above}\n  - 1 => y"));
    let (arms, errors) = arms_and_errors(&text);
    assert_eq!(arms, [first.as_str(), "- 1 => y", "2 => z"], "{text}");

    let text = match_with(&format!("{above}\n    {below}"));
    assert_eq!(arms_and_errors(&text).0[0], first, "{text}");
    errors
}
