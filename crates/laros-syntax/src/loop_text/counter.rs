//! A loop that counts, as C's `for (let i = 0; i < 3; i++)` does (Language specification →
//! Statements → Statements of other languages). Up or down by one, Laros has a list of the same
//! numbers. Any other count is a `while`, which shows no markup, so a loop that does goes over a list
//! of the numbers that's made first.

use laros_diagnostics::{Arg, NoteId};

use super::condition::{test_in_laros, value_in_laros, while_line};
use super::item::{type_and_name, without_words};
use super::numbers::{UNKNOWN, bound, shifted};
use super::{Joined, LoopStart, is_path, several, split_header, type_of, without_marks};

/// A variable that a loop declares, and changes on every turn.
#[derive(Debug)]
struct Counter {
    /// Its type, where the person wrote one.
    ty: Option<String>,
    name: String,
    /// What it starts at, as it's written.
    from: String,
}

/// What to write instead of the loop that `start` starts and whose `header` counts, as C's does. Each
/// part of it that Laros may write some other way is `…`.
pub(crate) fn count_instead(start: LoopStart, header: &str) -> Arg {
    let header = without_marks(header);
    let words: Vec<_> = header.split_whitespace().collect();
    let header = words.join(" ");
    // The header may lack its `(` alone.
    let has_extra_close = header.matches(')').count() > header.matches('(').count();
    let header = header
        .strip_suffix(')')
        .filter(|_| has_extra_close)
        .unwrap_or(&header);
    let mut parts = header.split(';').map(str::trim);
    let [declared, test, step] = [(); 3].map(|()| parts.next().unwrap_or_default());

    let counters: Vec<_> = split_outside(declared).map(Counter::of).collect();
    let steps: Vec<_> = split_outside(step).collect();
    let name = counters.first().map_or("i", |counter| &counter.name);
    let numbers = numbers_counted(&counters, test, &steps);
    if start.shows {
        let is_endless = counters.is_empty() && test.is_empty() && steps.is_empty();
        return if let Some(numbers) = numbers {
            write_instead(start.line(&format!("number {name}"), &numbers, name))
        } else if is_endless {
            write_instead(start.example())
        } else if goes_along(name, &steps) {
            write_instead(start.line_over(&several(name)))
        } else {
            let line = start.line(&format!("number {name}"), "numbers", name);
            with_code(NoteId::MakeAListOfNumbers, [line])
        };
    }
    if let Some(numbers) = numbers {
        return write_instead(start.line(&format!("number {name}"), &numbers, name));
    }

    let above: Vec<_> = counters
        .iter()
        .enumerate()
        .map(|(at, counter)| counter.declared(&steps, at == 0))
        .collect();
    let above = above.join("; ");
    let test = match test {
        "" => "true".to_owned(),
        // A test of whether there's anything left: `node` in `node = first; node; node = node.next`.
        test if counters.iter().any(|counter| counter.name == test) => {
            let none = if goes_along(test, &steps) {
                "null"
            } else {
                "0"
            };
            format!("{test} != {none}")
        }
        test => test_in_laros(test).unwrap_or_else(|| UNKNOWN.to_owned()),
    };
    let line = while_line(&test);
    let steps: Vec<_> = steps
        .iter()
        .map(|step| step_in_laros(step).unwrap_or_else(|| UNKNOWN.to_owned()))
        .collect();
    let steps = steps.join("; ");
    match (above.is_empty(), steps.is_empty()) {
        (true, true) => write_instead(line),
        (false, true) => with_code(NoteId::CountAbove, [above, line]),
        (true, false) => with_code(NoteId::StepInTheBlock, [line, steps]),
        (false, false) => with_code(NoteId::CountAboveAndStepInTheBlock, [above, line, steps]),
    }
}

/// The header of C's that counts as the loop with this `header` does, where that goes through numbers
/// down, or by more than one: Python's `i in range(10, 0, -1)`, and Rust's `i in (0..9).step_by(2)`.
pub(super) fn counter_of(header: &str) -> Option<String> {
    let looped = format!("{} ", header.split(';').next()?.trim());
    let (item, list, Joined::In) = split_header(&looped)? else {
        return None;
    };
    let name = type_and_name(without_words(item.trim()))?.1;
    let name = name.as_deref().unwrap_or("i");
    let list = list.trim();
    let backwards = list
        .strip_suffix(".rev()")
        .or_else(|| list.strip_prefix("reversed(")?.strip_suffix(')'));
    if let Some(list) = backwards {
        let (from, to, compare) = ends_of(list)?;
        let last = shifted(&bound(&to), if compare == "<" { -1 } else { 0 });
        return Some(format!("{name} = {last}; {name} >= {from}; {name}--"));
    }
    if let Some((list, by)) = list.strip_suffix(')')?.rsplit_once(".step_by(") {
        let (from, to, compare) = ends_of(list)?;
        return Some(format!(
            "{name} = {from}; {name} {compare} {to}; {name} += {by}"
        ));
    }
    let args = list.strip_prefix("range(")?.strip_suffix(')')?;
    let mut args = args.split(',').map(str::trim);
    let [Some(from), Some(to), Some(by), None] = [(); 4].map(|()| args.next()) else {
        return None;
    };
    Some(match by.strip_prefix('-') {
        Some(by) => format!("{name} = {from}; {name} > {to}; {name} -= {by}"),
        None => format!("{name} = {from}; {name} < {to}; {name} += {by}"),
    })
}

/// Where the numbers of `list`, `0..3`, `0..=3` or `range(3)`, start and end, and what compares each
/// with that end.
fn ends_of(list: &str) -> Option<(String, String, &'static str)> {
    let inside = list.strip_prefix('(').and_then(|of| of.strip_suffix(')'));
    let list = inside.unwrap_or(list).trim();
    if let Some((from, to)) = list.split_once("..") {
        let compare = if to.starts_with(['.', '=']) {
            "<="
        } else {
            "<"
        };
        let to = to.trim_start_matches(['.', '=', '<']);
        return Some((from.to_owned(), to.to_owned(), compare));
    }
    let args = list.strip_prefix("range(")?.strip_suffix(')')?;
    match args.split(',').collect::<Vec<_>>().as_slice() {
        [to] => Some(("0".to_owned(), (*to).to_owned(), "<")),
        [from, to] => Some(((*from).to_owned(), (*to).to_owned(), "<")),
        _ => None,
    }
}

impl Counter {
    /// The one that `written` declares: `let i = 0`, `int i = 0`, `i := 0` or `let i: number = 0`.
    fn of(written: &str) -> Self {
        let (declared, from) = written.split_once('=').unwrap_or((written, UNKNOWN));
        let declared = declared.split(':').next().unwrap_or(declared).trim();
        let (ty, name) = type_and_name(without_words(declared)).unwrap_or_default();
        Self {
            ty,
            name: name.unwrap_or_else(|| "i".to_owned()),
            from: from.trim().to_owned(),
        }
    }

    /// The line that declares it above the loop, whose turns end with `steps`. One that `is_first`
    /// may change in the block instead.
    fn declared(&self, steps: &[&str], is_first: bool) -> String {
        let Self { ty, name, from } = self;
        let goes_along = goes_along(name, steps);
        let ty = match ty {
            Some(ty) => ty.clone(),
            None if goes_along => match type_of(name).as_str() {
                "string" => "Item".to_owned(),
                ty => ty.to_owned(),
            },
            None if from.starts_with('"') => "string".to_owned(),
            None => "number".to_owned(),
        };
        // The last one has none after it.
        let ty = if goes_along { format!("{ty}?") } else { ty };
        let is_changed = is_first || steps.iter().any(|step| step.contains(name.as_str()));
        let word = if is_changed { "mut " } else { "" };
        let from = value_in_laros(from).unwrap_or_else(|| UNKNOWN.to_owned());
        format!("{word}{ty} {name} = {from}")
    }
}

/// Whether one of `steps` moves `name` on to a field of its own, `node = node.next`, so it's no number.
fn goes_along(name: &str, steps: &[&str]) -> bool {
    steps.iter().any(|step| {
        let moved = step.split_once('=');
        let to = moved.filter(|(of, _)| of.trim() == name);
        to.and_then(|(_, to)| to.trim_start().strip_prefix(name))
            .is_some_and(|rest| rest.starts_with(['.', '?']))
    })
}

/// `List.range(0, 3)` for a counter that goes up by one from what's read to what's read, and
/// `List.range(0, 3).reversed()` for one that goes down. `None` for any other. A length that's kept
/// beside the counter, as in `i = 0, n = todos.length`, is an end too.
fn numbers_counted(counters: &[Counter], test: &str, steps: &[&str]) -> Option<String> {
    let (counter, kept) = match counters {
        [counter] => (counter, None),
        [counter, kept] => (counter, Some(kept)),
        _ => return None,
    };
    let name = counter.name.as_str();
    let [step] = steps else {
        // `i = n; i--;`, whose test takes one away before each turn.
        let test: String = test.split_whitespace().collect();
        let test = test.strip_suffix(">0").unwrap_or(&test);
        let from = bound(&counter.from);
        let goes_down = kept.is_none() && steps.is_empty() && test == format!("{name}--");
        return (goes_down && from != UNKNOWN).then(|| format!("List.range(0, {from}).reversed()"));
    };
    let by = by_one(name, step)?;
    let compared = test.strip_prefix(name)?.trim_start();
    let (is_up, rest) = match compared.strip_prefix('<') {
        Some(rest) => (true, rest),
        None => (false, compared.strip_prefix('>')?),
    };
    let (has_end, end) = match rest.strip_prefix('=') {
        Some(end) => (true, end),
        None => (false, rest),
    };
    let end = match kept {
        Some(kept) if kept.name == end.trim() => kept.from.as_str(),
        Some(_) => return None,
        None => end,
    };
    let (from, end) = (bound(&counter.from), bound(end));
    if is_up != (by > 0) || from == UNKNOWN || end == UNKNOWN {
        return None;
    }
    // The one end that `List.range` leaves out is the last.
    Some(if is_up {
        let end = if has_end { shifted(&end, 1) } else { end };
        format!("List.range({from}, {end})")
    } else {
        let end = if has_end { end } else { shifted(&end, 1) };
        format!("List.range({end}, {}).reversed()", shifted(&from, 1))
    })
}

/// `1` for a `step` that adds one to `name`, and `-1` for one that takes one away.
fn by_one(name: &str, step: &str) -> Option<i8> {
    let step: String = step.split_whitespace().collect();
    [('+', 1), ('-', -1)].into_iter().find_map(|(sign, by)| {
        let forms = [
            format!("{name}{sign}{sign}"),
            format!("{sign}{sign}{name}"),
            format!("{name}{sign}=1"),
            format!("{name}={name}{sign}1"),
        ];
        forms.contains(&step).then_some(by)
    })
}

/// `i += 1` for `i++`, and any other step as Laros writes it. `None` when it may write it some other
/// way.
fn step_in_laros(step: &str) -> Option<String> {
    let step = step.trim();
    for (twice, sign) in [("++", '+'), ("--", '-')] {
        let of = step
            .strip_suffix(twice)
            .or_else(|| step.strip_prefix(twice));
        if let Some(of) = of.map(str::trim).filter(|of| is_path(of)) {
            return Some(format!("{of} {sign}= 1"));
        }
    }
    let (target, value) = step.split_once('=')?;
    let value = value_in_laros(value)?;
    let sign = target.chars().next_back().filter(|&c| "+-*/%".contains(c));
    let target = target.trim_end_matches(['+', '-', '*', '/', '%']).trim();
    let sign = sign.map(String::from).unwrap_or_default();
    is_path(target).then(|| format!("{target} {sign}= {value}"))
}

/// The parts of `text` between the commas that no brackets in it hold, unless there's no text.
fn split_outside(text: &str) -> impl Iterator<Item = &str> {
    let mut depth = 0_usize;
    let parts = text.split(move |c: char| {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth = depth.saturating_sub(1),
            _ => {}
        }
        c == ',' && depth == 0
    });
    parts.map(str::trim).filter(|part| !part.is_empty())
}

fn write_instead(line: String) -> Arg {
    with_code(NoteId::WriteInstead, [line])
}

fn with_code<const N: usize>(advice: NoteId, code: [String; N]) -> Arg {
    Arg::Note(advice, code.map(|code| Arg::Text(code.into())).into())
}
