//! "An early `return` needs more than its removal, since a body shows all of its markup: without the
//! word, `if (loading) { return <p>Loading</p> }` above `return <p>Done</p>` would show both"
//! (Language specification → Declarations → Components, pages and layouts, rule 8). The advice is
//! the rule's, and each body here is run twice too, with its `return`s as in React and without them
//! as in Laros: a fix is offered only where both show the same.

use laros_diagnostics::Code;

use crate::{Entry, check};

/// A statement of a component's body.
#[derive(Debug, Clone)]
enum Line {
    /// `<p>name</p>`.
    Show(&'static str),
    /// `return <p>name</p>`.
    Return(&'static str),
    /// `return null`.
    ReturnNull,
    /// `number n = 1`, which shows nothing.
    Declare,
    /// `if (condition) { … }`, with an `else` where it has one.
    If(&'static str, Vec<Line>, Option<Vec<Line>>),
    /// `match (m) { 0 => { … }; _ => { … } }`.
    Match(Vec<Line>, Vec<Line>),
    /// `for (number i of l; key i) { … }`.
    For(Vec<Line>),
}

use Line::{Declare, For, If, Match, Return, ReturnNull, Show};

/// The conditions of the bodies here, each true or false on its own.
const CONDITIONS: [&str; 3] = ["a", "b", "c"];

/// What one run of a body starts with: the conditions that are true, `m`, and the length of `l`.
struct Values {
    on: Vec<&'static str>,
    m: usize,
    items: usize,
}

fn all_values() -> Vec<Values> {
    let mut all = Vec::new();
    for bits in 0..1usize << CONDITIONS.len() {
        for m in 0..2 {
            for items in 0..3 {
                let on = (0..CONDITIONS.len()).filter(|bit| bits & (1 << bit) != 0);
                let on = on.map(|bit| CONDITIONS[bit]).collect();
                all.push(Values { on, m, items });
            }
        }
    }
    all
}

/// What the error of a `return` says to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fix {
    Remove,
    PutTheRestInAnElse,
    PutTheRestInItsBranch,
    PutTheMarkupInAnIf,
    /// In a `for`, where React's `return` shows the first item and stops, and Laros shows them all.
    RemoveOrFindOne,
}

impl Fix {
    fn text(self) -> &'static str {
        match self {
            Fix::Remove => "Remove `return`.",
            Fix::PutTheRestInAnElse => "Remove `return`, and put the markup below in an else.",
            Fix::PutTheRestInItsBranch => {
                "Remove `return`, and put the markup below into the branch it belongs to."
            }
            Fix::PutTheMarkupInAnIf => {
                "To show nothing in some case, put the markup in an if: if (…) { <p>…</p> }."
            }
            Fix::RemoveOrFindOne => {
                "Remove `return`: without it, every item shows. To show only one, find it first, \
                 like l.find(…)."
            }
        }
    }
}

/// One `return` of a body: what its error says, and whether `laros fix` takes it out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Advice {
    fix: Fix,
    offered: bool,
}

fn text(body: &[Line], indent: usize) -> String {
    let pad = " ".repeat(indent);
    let block = |lines: &[Line], pad: &str| format!("{{\n{}{pad}}}", text(lines, pad.len() + 2));
    body.iter()
        .map(|line| match line {
            Show(name) => format!("{pad}<p>{name}</p>\n"),
            Return(name) => format!("{pad}return <p>{name}</p>\n"),
            ReturnNull => format!("{pad}return null\n"),
            Declare => format!("{pad}number n = 1\n"),
            If(condition, then, other) => {
                let then = block(then, &pad);
                let other = other.as_deref().map(|other| block(other, &pad));
                let other = other.map_or(String::new(), |other| format!(" else {other}"));
                format!("{pad}if ({condition}) {then}{other}\n")
            }
            Match(first, other) => {
                let arm = format!("{pad}  ");
                let (first, other) = (block(first, &arm), block(other, &arm));
                format!("{pad}match (m) {{\n{arm}0 => {first}\n{arm}_ => {other}\n{pad}}}\n")
            }
            For(each) => format!("{pad}for (number i of l; key i) {}\n", block(each, &pad)),
        })
        .collect()
}

/// The blocks of a statement.
fn blocks(line: &Line) -> Vec<&[Line]> {
    match line {
        Show(_) | Return(_) | ReturnNull | Declare => Vec::new(),
        If(_, then, other) => std::iter::once(&then[..]).chain(other.as_deref()).collect(),
        Match(first, other) => vec![first, other],
        For(each) => vec![each],
    }
}

fn returns(body: &[Line]) -> usize {
    body.iter()
        .map(|line| match line {
            Return(_) | ReturnNull => 1,
            Show(_) | Declare | If(..) | Match(..) | For(_) => {
                blocks(line).into_iter().map(returns).sum()
            }
        })
        .sum()
}

/// Runs `body`, whose first `return` has the number `next`, and adds the markup it shows to `shown`.
/// The `return`s in `removed` only show theirs, and any other one ends the component. Says whether
/// it goes on.
fn run(
    body: &[Line],
    values: &Values,
    removed: &[usize],
    mut next: usize,
    shown: &mut Vec<&'static str>,
) -> bool {
    for line in body {
        let goes_on = match line {
            Show(name) => {
                shown.push(name);
                true
            }
            Return(name) => {
                shown.push(name);
                removed.contains(&next)
            }
            ReturnNull => removed.contains(&next),
            Declare => true,
            If(condition, then, other) => {
                if values.on.contains(condition) {
                    run(then, values, removed, next, shown)
                } else {
                    let other = other.as_deref().unwrap_or_default();
                    run(other, values, removed, next + returns(then), shown)
                }
            }
            Match(first, _) if values.m == 0 => run(first, values, removed, next, shown),
            Match(first, other) => run(other, values, removed, next + returns(first), shown),
            For(each) => (0..values.items).all(|_| run(each, values, removed, next, shown)),
        };
        if !goes_on {
            return false;
        }
        next += returns(std::slice::from_ref(line));
    }
    true
}

/// What `body` shows for each of [`all_values`], without the `return`s in `removed`.
fn shows(body: &[Line], removed: &[usize]) -> Vec<Vec<&'static str>> {
    all_values()
        .iter()
        .map(|values| {
            let mut shown = Vec::new();
            run(body, values, removed, 0, &mut shown);
            shown
        })
        .collect()
}

/// Whether a statement shows markup in some case. A declaration doesn't, nor does `return null`.
fn may_show(line: &Line) -> bool {
    match line {
        Show(_) | Return(_) => true,
        ReturnNull | Declare | If(..) | Match(..) | For(_) => {
            blocks(line).into_iter().flatten().any(may_show)
        }
    }
}

/// The rule: the innermost statement around a `return` with markup below it tells the advice.
/// `below` is that of the statements further out, and `in_a_for` says whether one is a `for`.
fn advice(body: &[Line], below: Option<Fix>, in_a_for: bool) -> Vec<Advice> {
    let mut all = Vec::new();
    for (nth, line) in body.iter().enumerate() {
        let below = if !body[nth + 1..].iter().any(may_show) {
            below
        } else if matches!(line, If(..)) {
            Some(Fix::PutTheRestInAnElse)
        } else {
            Some(Fix::PutTheRestInItsBranch)
        };
        let in_a_for = in_a_for || matches!(line, For(_));
        match line {
            Return(_) => {
                let alone = if in_a_for {
                    Fix::RemoveOrFindOne
                } else {
                    Fix::Remove
                };
                all.push(Advice {
                    fix: below.unwrap_or(alone),
                    offered: below.is_none() && !in_a_for,
                });
            }
            ReturnNull => all.push(Advice {
                fix: Fix::PutTheMarkupInAnIf,
                offered: false,
            }),
            Show(_) | Declare | If(..) | Match(..) | For(_) => {
                for block in blocks(line) {
                    all.extend(advice(block, below, in_a_for));
                }
            }
        }
    }
    all
}

/// Whether nothing below `line` ever runs.
fn always_ends(line: &Line) -> bool {
    let ends = |block: &Vec<Line>| block.last().is_some_and(always_ends);
    match line {
        Return(_) | ReturnNull => true,
        If(_, then, Some(other)) => ends(then) && ends(other),
        Match(first, other) => ends(first) && ends(other),
        Show(_) | Declare | If(_, _, None) | For(_) => false,
    }
}

/// Whether some markup of `body` never shows, as below an `if` whose branches both return.
fn has_markup_that_never_shows(body: &[Line]) -> bool {
    body.iter().enumerate().any(|(nth, line)| {
        always_ends(line) && body[nth + 1..].iter().any(may_show)
            || blocks(line).into_iter().any(has_markup_that_never_shows)
    })
}

/// Every block with up to one statement that has blocks of its own, down to `conditions.len()`
/// levels of them, and what may stand below that one.
fn bodies(with_for: bool, conditions: &[&'static str], names: &[&'static str]) -> Vec<Vec<Line>> {
    let mut all = vec![
        vec![Return(names[0])],
        vec![ReturnNull],
        vec![Show(names[0])],
    ];
    let Some((condition, conditions)) = conditions.split_first() else {
        return all;
    };
    for inner in bodies(with_for, conditions, &names[1..]) {
        let mut around = vec![
            If(condition, inner.clone(), None),
            If(condition, inner.clone(), Some(vec![Return("other")])),
            If(condition, inner.clone(), Some(vec![ReturnNull])),
            Match(inner.clone(), vec![Show("other")]),
        ];
        if with_for {
            around = vec![For(inner.clone()), If(condition, vec![For(inner)], None)];
        }
        for one in around {
            for below in [
                vec![],
                vec![Declare],
                vec![Show("below")],
                vec![Return("below")],
                vec![Declare, ReturnNull],
                // Two early returns in a row.
                vec![If("c", vec![Return("second")], None), Return("below")],
            ] {
                all.push([vec![one.clone()], below].concat());
            }
        }
    }
    all
}

fn all_bodies(with_for: bool) -> Vec<Vec<Line>> {
    bodies(with_for, &["a", "b"], &["first", "nested", "deep"])
}

#[track_caller]
fn assert_every_return_has_its_advice(bodies: &[Vec<Line>]) {
    let mut wrong = Vec::new();
    for body in bodies {
        let header = "component Card(boolean a, boolean b, boolean c, number m, List<number> l)";
        let input = format!("{header} {{\n{}}}\n", text(body, 2));
        let found: Vec<_> = check(Entry::File, &input)
            .diags
            .into_iter()
            .map(|diag| (diag.code, diag.text, diag.fix, diag.safe))
            .collect();
        let expected: Vec<_> = advice(body, None, false)
            .into_iter()
            .map(|Advice { fix, offered }| {
                let safe = offered.then(String::new);
                (Code::S180, "return".to_owned(), fix.text().to_owned(), safe)
            })
            .collect();
        if found != expected {
            wrong.push(format!("{input}  found {found:?}\n  not   {expected:?}"));
        }
    }
    let shown = wrong.iter().take(6).cloned().collect::<Vec<_>>();
    assert!(
        wrong.is_empty(),
        "{} of {}:\n{}",
        wrong.len(),
        bodies.len(),
        shown.join("\n")
    );
}

#[test]
fn what_stands_below_an_if_or_a_match_tells_the_advice_of_a_return_in_it() {
    assert_every_return_has_its_advice(&all_bodies(false));
}

/// The rule keeps what React shows: one fix, or all of a body's at once as `laros fix` writes them,
/// changes nothing. And where a `return` of markup has none, taking out every `return` and doing no
/// more would change something.
#[test]
fn a_fix_is_offered_where_the_markup_shown_stays_the_same_and_only_there() {
    for body in [all_bodies(false), all_bodies(true)].concat() {
        let as_in_react = shows(&body, &[]);
        let advice = advice(&body, None, false);
        let fixes: Vec<usize> = (0..advice.len())
            .filter(|nth| advice[*nth].offered)
            .collect();
        for nth in &fixes {
            assert_eq!(shows(&body, &[*nth]), as_in_react, "{}", text(&body, 0));
        }
        assert_eq!(shows(&body, &fixes), as_in_react, "{}", text(&body, 0));
        let needs_more = advice
            .iter()
            .any(|advice| !advice.offered && advice.fix != Fix::PutTheMarkupInAnIf);
        if needs_more && !has_markup_that_never_shows(&body) {
            let all: Vec<usize> = (0..advice.len()).collect();
            assert_ne!(shows(&body, &all), as_in_react, "{}", text(&body, 0));
        }
    }
}

/// The model that the tests above trust, checked by hand on the body everybody writes.
#[test]
fn a_body_with_an_early_return_shows_both_markups_without_the_word() {
    let body = [If("a", vec![Return("Loading")], None), Return("Done")];
    let while_loading = Values {
        on: vec!["a"],
        m: 0,
        items: 0,
    };
    let shown = |removed: &[usize]| {
        let mut shown = Vec::new();
        run(&body, &while_loading, removed, 0, &mut shown);
        shown
    };
    assert_eq!(shown(&[]), ["Loading"]);
    assert_eq!(shown(&[0, 1]), ["Loading", "Done"]);
}

#[test]
fn a_return_in_a_for_has_no_fix_since_it_stops_at_the_first_item() {
    assert_every_return_has_its_advice(&all_bodies(true));
}
