//! A loop that counts, as C's `for (let i = 0; i < 3; i++)` does (Language specification →
//! Statements → Statements of other languages). Up or down by one, Laros has a list of the same
//! numbers. Any other count is a `while`, which shows no markup, so a loop that does goes over a list
//! of the numbers that's made first.

use std::ops::Range;

use laros_diagnostics::{Arg, NoteId};

use crate::parser::Parser;

use super::LoopStart;
use super::condition::{test_in_laros, value_in_laros, while_line};
use super::header::{Joined, split_header, without_key};
use super::item::{type_and_name, without_words};
use super::names::{several, type_with_fields};
use super::numbers::{Ends, UNKNOWN, bound, is_right, shifted};
use super::pieces::{Kind, Tokens};

/// A loop that counts, as Laros writes it.
#[derive(Debug)]
pub(super) struct Count {
    /// What's counted with: `i`.
    name: String,
    /// `List.range(0, 3)`, when it goes up or down by one.
    numbers: Option<String>,
    /// What declares it, above the `while`: `mut number i = 0`.
    above: String,
    /// The test of the `while`: `i < 3`.
    test: String,
    /// What the block of the `while` ends with: `i += 1`.
    steps: String,
}

impl Count {
    /// The advice to write this instead of the loop that `start` starts.
    pub(super) fn instead(self, start: LoopStart) -> Arg {
        let name = &self.name;
        let over = |numbers: &str| start.line(&format!("number {name}"), numbers, name);
        if let Some(numbers) = &self.numbers {
            return start.write(over(numbers));
        }
        if start.shows() {
            return with_code(NoteId::MakeAListOfNumbers, [over("numbers")]);
        }
        let line = while_line(&self.test);
        let (above, steps) = (self.above, self.steps);
        match (above.is_empty(), steps.is_empty()) {
            (true, true) => start.write(line),
            (false, true) => with_code(NoteId::CountAbove, [above, line]),
            (true, false) => with_code(NoteId::StepInTheBlock, [line, steps]),
            (false, false) => with_code(NoteId::CountAboveAndStepInTheBlock, [above, line, steps]),
        }
    }
}

fn with_code<const N: usize>(advice: NoteId, code: [String; N]) -> Arg {
    Arg::Note(advice, code.map(|code| Arg::Text(code.into())).into())
}

/// What to write instead of the loop that `start` starts and whose header, at `header`, counts as C's
/// does. Each part of it that Laros may write some other way is `…`.
pub(crate) fn count_instead(p: &Parser<'_>, start: LoopStart, header: Range<usize>) -> Arg {
    let pieces = p.pieces_of_loop(header);
    let parts = Tokens::of(&pieces).split(";");
    let part = |nth: usize| parts.get(nth).copied().unwrap_or(Tokens::NONE);
    let (declared, test, steps) = (part(0), part(1), values_in(part(2)));
    let counters: Vec<_> = values_in(declared).into_iter().map(Counter::of).collect();
    let name = counters.first().map_or("i", |counter| &counter.name);
    let numbers = numbers_counted(&counters, test, &steps).filter(|numbers| is_right(p, numbers));
    if start.shows() && numbers.is_none() {
        if declared.is_empty() && test.is_empty() && steps.is_empty() {
            return start.write(start.example());
        }
        if goes_along(name, &steps) {
            return start.write(start.line_over(&several(name)));
        }
    }
    let above = counters.iter().enumerate();
    let above: Vec<_> = above
        .map(|(nth, counter)| counter.declared(p, &steps, nth == 0))
        .collect();
    let laros = steps.iter().map(|step| step_in_laros(p, *step));
    let laros: Vec<_> = laros
        .map(|step| step.unwrap_or_else(|| UNKNOWN.to_owned()))
        .collect();
    let count = Count {
        name: name.to_owned(),
        numbers,
        above: above.join("; "),
        test: test_of(p, &counters, test, &steps),
        steps: laros.join("; "),
    };
    count.instead(start)
}

/// The values in `list`, with a `,` between them.
fn values_in<'p, 'a>(list: Tokens<'p, 'a>) -> Vec<Tokens<'p, 'a>> {
    let mut values = list.split(",");
    values.retain(|value| !value.is_empty());
    values
}

/// The test of a `while` for the `test` of a loop that counts with `counters`.
fn test_of(
    p: &Parser<'_>,
    counters: &[Counter<'_, '_>],
    test: Tokens<'_, '_>,
    steps: &[Tokens<'_, '_>],
) -> String {
    if test.is_empty() {
        return "true".to_owned();
    }
    // Whether there's anything left: `node` in `node = first; node; node = node.next`.
    if let Some(counter) = counters.iter().find(|counter| test.is(&[&counter.name])) {
        let none = if goes_along(&counter.name, steps) {
            "null"
        } else {
            "0"
        };
        return format!("{} != {none}", counter.name);
    }
    test_in_laros(p, test).unwrap_or_else(|| UNKNOWN.to_owned())
}

/// The loop with this `header` when it goes through numbers down, or by more than one: Python's `i in
/// range(10, 0, -1)`, and Rust's `i in (0..9).step_by(2)`.
pub(super) fn count_through(p: &Parser<'_>, header: Tokens<'_, '_>) -> Option<Count> {
    let (item, list, joined) = split_header(without_key(header).0)?;
    if matches!(joined, Joined::Of | Joined::Range) {
        return None;
    }
    let name = type_and_name(without_words(item))?.1;
    let name = name.unwrap_or_else(|| "i".to_owned());
    let value = |end: Option<Tokens<'_, '_>>| {
        end.map_or_else(|| "0".to_owned(), |end| value_in_laros(p, end))
    };
    let backwards = list
        .before(&[".", "rev", "(", ")"])
        .or_else(|| list.args_of("reversed"));
    if let Some(list) = backwards {
        let ends = Ends::of(list)?;
        let numbers = range_of(&ends.first(), &ends.past_last());
        let numbers = numbers.map(|numbers| format!("{numbers}.reversed()"));
        return Some(Count {
            numbers: numbers.filter(|numbers| is_right(p, numbers)),
            above: format!("mut number {name} = {}", shifted(&ends.past_last(), -1)),
            test: format!("{name} >= {}", value(ends.from)),
            steps: format!("{name} -= 1"),
            name,
        });
    }
    let (ends, by) = if let Some(at) = list.find(&["step_by"]) {
        let (of, by) = list.around(at);
        (Ends::of(of.before(&["."])?)?, by.inside("(", ")")?)
    } else {
        let args = list.args_of("range")?.split(",");
        let [from, to, by] = args.as_slice() else {
            return None;
        };
        let ends = Ends {
            from: Some(*from),
            to: *to,
            has_last: false,
        };
        (ends, *by)
    };
    let down = by.after(&["-"]);
    let (compare, sign) = match (down.is_some(), ends.has_last) {
        (false, false) => ("<", '+'),
        (false, true) => ("<=", '+'),
        (true, false) => (">", '-'),
        (true, true) => (">=", '-'),
    };
    let by = down.unwrap_or(by);
    let first = ends.first();
    let numbers = || {
        let numbers = numbers_between(&first, compare, &bound(ends.to), sign == '+');
        numbers.filter(|numbers| is_right(p, numbers))
    };
    Some(Count {
        numbers: by.is(&["1"]).then(numbers).flatten(),
        above: format!("mut number {name} = {}", value(ends.from)),
        test: format!("{name} {compare} {}", value(Some(ends.to))),
        steps: format!("{name} {sign}= {}", value(Some(by))),
        name,
    })
}

/// `List.range(from, to)`, where both ends can be read.
fn range_of(from: &str, to: &str) -> Option<String> {
    (from != UNKNOWN && to != UNKNOWN).then(|| format!("List.range({from}, {to})"))
}

/// `List.range(0, 3)` for the numbers from `from` on while `compare` holds of each and `end`, when they
/// go up by one, and `List.range(0, 3).reversed()` when they go down.
fn numbers_between(from: &str, compare: &str, end: &str, goes_up: bool) -> Option<String> {
    // The one end that `List.range` leaves out is the last.
    let past_last = |end: &str, is_in: bool| shifted(end, i64::from(is_in));
    match (compare, goes_up) {
        ("<" | "<=", true) => range_of(from, &past_last(end, compare == "<=")),
        (">" | ">=", false) => {
            let numbers = range_of(&past_last(end, compare == ">"), &past_last(from, true))?;
            Some(format!("{numbers}.reversed()"))
        }
        _ => None,
    }
}

/// A variable that a loop declares, and changes on every turn.
#[derive(Debug)]
struct Counter<'p, 'a> {
    /// Its type, where the person wrote one.
    ty: Option<String>,
    name: String,
    /// What it starts at, as it's written.
    from: Tokens<'p, 'a>,
}

impl<'p, 'a> Counter<'p, 'a> {
    /// The one that `written` declares: `let i = 0`, `int i = 0`, `i := 0` or `let i: number = 0`.
    fn of(written: Tokens<'p, 'a>) -> Self {
        let eq = written.find(&["=", ":="]);
        let (declared, from) = eq.map_or((written, Tokens::NONE), |at| written.around(at));
        let declared = without_words(declared);
        let name_alone = || type_and_name(declared.split_once(":")?.0);
        let (ty, name) = type_and_name(declared)
            .or_else(name_alone)
            .unwrap_or_default();
        Self {
            ty,
            name: name.unwrap_or_else(|| "i".to_owned()),
            from,
        }
    }

    /// The line that declares it above the loop, whose turns end with `steps`. One that `is_first`
    /// may change in the block instead.
    fn declared(&self, p: &Parser<'_>, steps: &[Tokens<'_, '_>], is_first: bool) -> String {
        let Self { ty, name, from } = self;
        let goes_along = goes_along(name, steps);
        let ty = match ty {
            Some(ty) => ty.clone(),
            None if goes_along => type_with_fields(name),
            None if from.0.first().is_some_and(|first| first.kind == Kind::Text) => {
                "string".to_owned()
            }
            None => "number".to_owned(),
        };
        // The last one has none after it.
        let ty = if goes_along { format!("{ty}?") } else { ty };
        let mut changed = steps.iter().flat_map(|step| step.0);
        let is_changed = is_first || changed.any(|piece| piece.text() == name);
        let word = if is_changed { "mut " } else { "" };
        format!("{word}{ty} {name} = {}", value_in_laros(p, *from))
    }
}

/// Whether one of `steps` moves `name` on to a field of its own, `node = node.next`, so it's no number.
fn goes_along(name: &str, steps: &[Tokens<'_, '_>]) -> bool {
    steps.iter().any(|step| {
        let to = step.after(&[name, "=", name]);
        let next = to.and_then(|to| to.0.first());
        next.is_some_and(|next| matches!(next.text(), "." | "?." | "?"))
    })
}

/// [The numbers](numbers_between) that a counter goes through by one, up or down, from what's read to
/// what's read. `None` for any other. A length that's kept beside the counter, as in `i = 0, n =
/// todos.length`, is an end too.
fn numbers_counted(
    counters: &[Counter<'_, '_>],
    test: Tokens<'_, '_>,
    steps: &[Tokens<'_, '_>],
) -> Option<String> {
    let (counter, kept) = match counters {
        [counter] => (counter, None),
        [counter, kept] => (counter, Some(kept)),
        _ => return None,
    };
    let name = counter.name.as_str();
    let from = bound(counter.from);
    let [step] = steps else {
        // `i = n; i--;`, whose test takes one away before each turn.
        let goes_down = test.is(&[name, "--"]) || test.is(&[name, "--", ">", "0"]);
        let numbers = range_of("0", &from).filter(|_| goes_down && kept.is_none())?;
        return steps.is_empty().then(|| format!("{numbers}.reversed()"));
    };
    let goes_up = by_one(name, *step)?;
    let (compare, end) = test.after(&[name])?.0.split_first()?;
    let end = match kept {
        Some(kept) if Tokens(end).is(&[&kept.name]) => kept.from,
        Some(_) => return None,
        None => Tokens(end),
    };
    numbers_between(&from, compare.text(), &bound(end), goes_up)
}

/// Whether `step` adds one to `name`, or takes one away. `None` when it does neither.
fn by_one(name: &str, step: Tokens<'_, '_>) -> Option<bool> {
    let signs = [("++", "+=", "+", true), ("--", "-=", "-", false)];
    signs
        .into_iter()
        .find_map(|(twice, assign, sign, goes_up)| {
            let is_step = step.is(&[name, twice])
                || step.is(&[twice, name])
                || step.is(&[name, assign, "1"])
                || step.is(&[name, "=", name, sign, "1"]);
            is_step.then_some(goes_up)
        })
}

/// `i += 1` for `i++`, and any other step as Laros writes it. `None` for what's no step.
fn step_in_laros(p: &Parser<'_>, step: Tokens<'_, '_>) -> Option<String> {
    const ASSIGNS: [&str; 6] = ["=", "+=", "-=", "*=", "/=", "%="];
    for (twice, assign) in [("++", "+="), ("--", "-=")] {
        let of = step.before(&[twice]).or_else(|| step.after(&[twice]));
        if let Some(of) = of.filter(|of| of.is_path()) {
            return Some(format!("{} {assign} 1", of.written()));
        }
    }
    let at = step.find(&ASSIGNS)?;
    let (target, value) = step.around(at);
    let assign = step.0[at].text();
    let value = value_in_laros(p, value);
    (target.is_path() && value != UNKNOWN).then(|| format!("{} {assign} {value}", target.written()))
}
