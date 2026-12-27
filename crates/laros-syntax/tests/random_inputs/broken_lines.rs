//! Correct code stays correct over more lines. With a line break wherever the spec says that one only
//! continues ([`crate::line_breaks`]), a well-formed text has no error, and the same tree.

use laros_syntax::{SyntaxKind as K, SyntaxNode, SyntaxToken};
use laros_test_support::fuzz::{Exercised, Failure, Fuzz, Input};

use crate::invariants::{ENTRIES, entry_named, errors_of, file, parse};
use crate::line_breaks::only_continues;
use crate::tree_shape::{TreeShape, clean_shape, shape_if_clean};
use crate::well_formed::{well_formed, with_no_quotes};

/// Cases per run, sized for a few seconds in a debug build. `LAROS_FUZZ_CASES` overrides it.
const CASES: usize = 300;

/// Each place of `root` between two tokens of one line where a line break only continues. `in_code` is
/// whether the text is code where no bracket is around.
pub(crate) fn places(root: &SyntaxNode, in_code: bool) -> Vec<usize> {
    let mut places = Vec::new();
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
        if !broke
            && let Some(before) = last.take()
            && only_continues(&before, &after, in_code)
            && !goes_on_with_a_key(&after)
        {
            places.push(after.text_range().start().into());
        }
        broke = false;
        last = Some(after);
    }
    places
}

/// Whether `after` is a `(`, a `[` or a `-` in a map's key, as in `{ f(1): 2 }`. By the spec it may stand
/// on the next line, and the parser doesn't read it there. Nobody writes such a key, so it stays so.
fn goes_on_with_a_key(after: &SyntaxToken) -> bool {
    matches!(after.kind(), K::L_PAREN | K::L_BRACKET | K::MINUS)
        && after.parent_ancestors().any(|node| {
            let entry = node.parent();
            node.prev_sibling().is_none() && entry.is_some_and(|it| it.kind() == K::MAP_ENTRY)
        })
}

fn check(input: &Input) -> Result<Exercised, Failure> {
    let mut exercised = Vec::new();
    for (label, text) in &input.files {
        // In a file, a config's entries stand in its braces. There, a `?` alone on its line is no `? :`.
        let in_braces = format!("config {{\n{text}\n}}\n");
        let (entry, text) = match label.as_str() {
            "config" => ("file", &in_braces),
            entry => (entry, text),
        };
        let parsed = parse(entry, &file(), text);
        // An error here is `well_formed`'s to report.
        let Ok(before) = shape_if_clean(&parsed) else {
            continue;
        };
        exercised.push(entry_named(label));
        let places = places(&parsed.syntax(), entry != "content");
        if !places.is_empty() {
            exercised.push("a line break that continues");
            check_continues(entry, text, &places, &before)?;
        }
    }
    exercised.sort_unstable();
    exercised.dedup();
    Ok(exercised)
}

/// `text`, a clean text of the shape `before`, is as clean with a line break at each of `places`,
/// where one only continues, and its tree the same.
pub(crate) fn check_continues(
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

#[test]
fn a_line_break_that_only_continues_changes_nothing_in_well_formed_text() {
    let summary = Fuzz::new("well-formed syntax over more lines", CASES).run(well_formed, check);
    for entry in ENTRIES {
        summary.assert_share(entry, 20);
    }
    summary.assert_share("a line break that continues", 3);
}

/// Between the condition of an `if` that gives a value and its `else`, a line may start with
/// anything that goes on there in brackets. A `^` marks where the line breaks.
#[test]
fn a_value_goes_on_over_lines_up_to_its_else() {
    for text in [
        "number a = if (b) c^(1) else d\n",
        "number a = if (b) c^[1] else d\n",
        "number a = if (b) c ^- 1 else d\n",
        "number a = if (b) ^c else d\n",
        "number a = if (b) c ^else d\n",
        "number a = if (b) c else if (d) e^(1) else f\n",
        "number a = if (b) if (c) d else e^(1) else f\n",
        "number a = match (b) { _ => if (c) d^(1) else e }\n",
        "number a = match (b) { _ => [if (c) d ^- 1 else e] }\n",
    ] {
        let at = text.find('^').expect("a mark");
        let text = text.replace('^', "");
        let before = clean_shape("file", &text).expect("correct code");
        let result = check_continues("file", &text, &[at], &before);
        assert!(result.is_ok(), "{result:?}");
    }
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
    let is_over_two_lines = |node: SyntaxNode| {
        matches!(node.kind(), K::VALUE_DECL | K::MOUNT_DECL | K::REF_DECL)
            && node.text().contains_char('\n')
    };
    let mut joined = Vec::new();
    for around in ["component C()", "store C", "function void f()"] {
        for start in starts {
            for name in types {
                let text = format!("{around} {{\n  {start}{name}\n  x = 1\n}}\n");
                let (parsed, errors) = errors_of("file", &text);
                let mut nodes = parsed.syntax().descendants();
                if errors.is_empty() && nodes.any(is_over_two_lines) {
                    joined.push(text);
                }
            }
        }
    }
    assert_eq!(joined, [""; 0]);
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

/// Values of an arm that are complete on their line.
const COMPLETE_ABOVE_A_MINUS: [&str; 4] = ["d", "f(d)", "(d)", "if (c) d else e"];

/// A `match` with an arm of `value`, and another below it.
fn match_with(value: &str) -> String {
    format!("number a = match (b) {{\n  _ => {value}\n  2 => z\n}}\n")
}

/// The text of each arm of the `match` of `text`, which is correct.
fn arms_of(text: &str) -> Vec<String> {
    let parsed = parse("file", &file(), text);
    assert_eq!(shape_if_clean(&parsed).err(), None, "{text}");
    let mut nodes = parsed.syntax().descendants();
    let first = nodes.find(|node| node.kind() == K::MATCH_EXPR);
    let arms = first.expect("a `match`").children();
    let arms = arms.filter(|node| node.kind() == K::MATCH_ARM);
    arms.map(|arm| arm.to_string()).collect()
}

/// The arm goes on to the end of the line that starts with the `-`, and the next one starts below
/// it. The tree is the one of the value on one line.
#[test]
fn a_minus_goes_on_with_an_arm_that_the_line_above_leaves_open() {
    for (above, below) in OPEN_ABOVE_A_MINUS {
        let text = match_with(&format!("{above}\n    {below}"));
        let arms = [format!("_ => {above}\n    {below}"), "2 => z".to_owned()];
        assert_eq!(arms_of(&text), arms, "{text}");
        let on_one_line = clean_shape("file", &match_with(&format!("{above} {below}")));
        let over_two = clean_shape("file", &text);
        assert_eq!(
            over_two.as_ref().map(without_trivia),
            on_one_line.as_ref().map(without_trivia),
            "{text}"
        );
    }
}

/// The arm ends with its line, and the `-` starts an arm of its own.
#[test]
fn a_minus_starts_the_next_arm_below_one_that_has_its_value() {
    for above in COMPLETE_ABOVE_A_MINUS {
        let text = match_with(&format!("{above}\n  - 1 => y"));
        let first = format!("_ => {above}");
        assert_eq!(arms_of(&text), [first.as_str(), "- 1 => y", "2 => z"]);
    }
}
