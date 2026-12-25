//! `for (let i = 0; i < 3; i++)` is `for (number i of List.range(0, 3))` in Laros, and `for (let i =
//! 10; i > 0; i--)` is `for (number i of List.range(1, 11).reversed())`. Any other step in code has
//! its counter above, and a `while` that changes it "at the end of its block, and before each
//! `continue`" (Language specification → Statements → Statements of other languages). The loop that
//! the advice writes goes over the same numbers as the one that's written, so each is run here.

use laros_diagnostics::Code;

use crate::{Entry, check};

/// No loop here has as many rounds unless it never ends.
const ENDLESS: usize = 40;

/// What a loop's block holds. It's the same block in Laros, but for the line that changes `i`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Line {
    /// `g(i)`, which is what's compared.
    Use,
    /// `if (i == n) { continue }`.
    ContinueAt(i64),
    /// A loop over two items with a `continue` of its own, after which `g(i)` is never reached.
    LoopThatContinues,
    /// A lambda with such a loop in it, called in every round.
    LambdaWithALoopThatContinues,
    /// `i -= 1`, as the advice says to write it.
    Change,
}

impl Line {
    fn text(self) -> String {
        let inner = "for (string s of l) { if (a) { continue }; h(s) }";
        match self {
            Line::Use => "g(i)".to_owned(),
            Line::ContinueAt(n) => format!("if (i == {n}) {{ continue }}"),
            Line::LoopThatContinues => inner.to_owned(),
            Line::LambdaWithALoopThatContinues => format!("each(() => {{ {inner} }})"),
            Line::Change => panic!("a line that only the advice writes"),
        }
    }
}

/// A loop that counts: the first number, the test of each, and what changes it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Count {
    first: i64,
    test: (String, i64),
    step: i64,
    /// Whether the loop itself changes the number after each round, whatever ends it. If not, only
    /// the block's own [`Line::Change`] does.
    changes_itself: bool,
}

impl Count {
    /// A loop whose header changes its number.
    fn itself(first: i64, operator: &str, bound: i64, step: i64) -> Self {
        Self {
            first,
            test: (operator.to_owned(), bound),
            step,
            changes_itself: true,
        }
    }

    /// The numbers that `block` uses, of up to [`ENDLESS`] rounds.
    fn run(&self, block: &[Line]) -> Vec<i64> {
        let mut i = self.first;
        let mut used = Vec::new();
        let (operator, bound) = &self.test;
        for _ in 0..ENDLESS {
            let goes_on = match operator.as_str() {
                "<" => i < *bound,
                "<=" => i <= *bound,
                ">" => i > *bound,
                ">=" => i >= *bound,
                "!=" | "!==" => i != *bound,
                other => panic!("no test of a number: {other}"),
            };
            if !goes_on {
                break;
            }
            let mut left = block.iter().peekable();
            while let Some(line) = left.next() {
                match line {
                    Line::Use => used.push(i),
                    // The change that stands before a `continue` is in the braces of its `if`.
                    Line::Change => match left.peek() {
                        Some(Line::ContinueAt(n)) if i != *n => {}
                        Some(Line::ContinueAt(_)) => {
                            i += self.step;
                            break;
                        }
                        _ => i += self.step,
                    },
                    Line::ContinueAt(n) if i == *n => break,
                    // A `continue` ends a round of the innermost loop, which is another one here.
                    Line::ContinueAt(_)
                    | Line::LoopThatContinues
                    | Line::LambdaWithALoopThatContinues => {}
                }
            }
            if self.changes_itself {
                i += self.step;
            }
        }
        used
    }
}

/// What a number's text is worth: a literal, `n` or `todos.length`, with `+`, `-` and parentheses.
fn value(text: &str) -> Option<i64> {
    let text = text.trim();
    let mut depth = 0;
    let mut last = None;
    for (at, c) in text.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            '+' | '-' if depth == 0 && text[..at].ends_with(' ') => last = Some((at, c)),
            _ => {}
        }
    }
    if let Some((at, c)) = last {
        let (left, right) = (value(&text[..at])?, value(&text[at + 1..])?);
        return Some(if c == '+' { left + right } else { left - right });
    }
    if let Some(inner) = text.strip_prefix('(') {
        return value(inner.strip_suffix(')')?);
    }
    match text {
        "n" => Some(4),
        "todos.length" => Some(6),
        _ => text.parse().ok(),
    }
}

/// The numbers that the loop `advice` writes uses in `block`, followed as the advice says: over a
/// `List.range`, which may be reversed, or a counter with its `while`.
fn advised(advice: &str, block: &[Line]) -> Option<Vec<i64>> {
    let after = |start: &str, end: &str| {
        let from = advice.find(start)? + start.len();
        Some(&advice[from..from + advice[from..].find(end)?])
    };
    if let Some(list) = after("`for (number i of List.range(", ") { … }`") {
        let (range, reversed) = match list.strip_suffix(").reversed()") {
            Some(range) => (range, true),
            None => (list.strip_suffix(')')?, false),
        };
        let (from, to) = range.split_once(", ")?;
        // "Whole numbers from `from` up to `to`, `to` left out."
        let (from, to) = (value(from)?, value(to)?);
        let count = if reversed {
            Count::itself(to - 1, ">=", from, -1)
        } else {
            Count::itself(from, "<", to, 1)
        };
        return Some(count.run(block));
    }
    let (operator, bound) = after("`while (i ", ") { … }`")?.split_once(' ')?;
    let up = after("`i += ", "`").or_else(|| after("`i = i + ", "`"));
    let step = match (up, after("`i -= ", "`")) {
        (Some(up), None) => value(up)?,
        (None, Some(down)) => -value(down)?,
        _ => return None,
    };
    let count = Count {
        changes_itself: false,
        ..Count::itself(
            value(after("`mut number i = ", "`")?)?,
            operator,
            value(bound)?,
            step,
        )
    };
    let before_a_continue = advice.contains("before each `continue`");
    let mut followed = Vec::new();
    for line in block {
        if before_a_continue && matches!(line, Line::ContinueAt(_)) {
            followed.push(Line::Change);
        }
        followed.push(*line);
    }
    if advice.contains("at the end of its block") {
        followed.push(Line::Change);
    }
    Some(count.run(&followed))
}

/// How a loop's last part is written, and what it adds.
const STEPS: [(&str, i64); 9] = [
    ("i++", 1),
    ("++i", 1),
    ("i += 1", 1),
    ("i += 2", 2),
    ("i = i + 3", 3),
    ("i--", -1),
    ("--i", -1),
    ("i -= 1", -1),
    ("i -= 2", -2),
];

/// Loops that count: each of `words` before the name, with each of `ends` as its first number and as
/// what it's compared with, by each of `operators`, and each of `steps`.
struct Counts<'a> {
    words: &'a [&'a str],
    ends: &'a [&'a str],
    operators: &'a [&'a str],
    steps: &'a [(&'a str, i64)],
}

impl Counts<'_> {
    /// Each header, with the loop it is.
    fn headers(&self) -> Vec<(String, Count)> {
        let mut headers = Vec::new();
        for word in self.words {
            for first in self.ends {
                for bound in self.ends {
                    for operator in self.operators {
                        for (step, adds) in self.steps {
                            let [from, to] =
                                [first, bound].map(|end| value(end).expect("a number"));
                            headers.push((
                                format!("{word}i = {first}; i {operator} {bound}; {step}"),
                                Count::itself(from, operator, to, *adds),
                            ));
                        }
                    }
                }
            }
        }
        headers
    }
}

/// Asserts that each of `counts` with each of `blocks` is one error whose advice uses the same
/// numbers.
#[track_caller]
fn assert_the_same_numbers(counts: &Counts<'_>, blocks: &[&[Line]]) {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (header, written) in counts.headers() {
        for block in blocks {
            all += 1;
            let lines: Vec<String> = block.iter().map(|line| line.text()).collect();
            let input = format!("for ({header}) {{\n  {}\n}}\ny = 2\n", lines.join("\n  "));
            let diags = check(Entry::Body, &input).diags;
            let right = match &diags[..] {
                [one] if one.code == Code::S159 && one.text == format!("for ({header})") => {
                    advised(&one.fix, block) == Some(written.run(block))
                }
                _ => false,
            };
            if !right {
                wrong.push(format!("{input}  {diags:?}"));
            }
        }
    }
    let shown = wrong.iter().take(12).cloned().collect::<Vec<_>>();
    assert!(
        wrong.is_empty(),
        "{} of {all}:\n{}",
        wrong.len(),
        shown.join("\n")
    );
}

/// Each range has both of its ends below, at and above the other one, so some of them are empty.
#[test]
fn the_loop_that_the_advice_writes_goes_over_the_numbers_of_the_one_that_is_written() {
    let counts = Counts {
        words: &["let "],
        ends: &["-2", "0", "3", "10", "n", "n - 1", "todos.length - 1"],
        operators: &["<", "<=", ">", ">=", "!="],
        steps: &STEPS,
    };
    assert_the_same_numbers(&counts, &[&[Line::Use]]);
    let of_other_words = Counts {
        words: &["int ", "var ", ""],
        ends: &["0", "3"],
        operators: &["<", ">=", "!=="],
        ..counts
    };
    assert_the_same_numbers(&of_other_words, &[&[Line::Use]]);
}

/// JavaScript's `continue` still changes the number, and that of a `while` in Laros goes straight to
/// the next round. One in a loop inside the block, or in a lambda's, ends a round of that loop alone.
#[test]
fn a_continue_in_the_block_leaves_the_numbers_as_they_are() {
    assert_the_same_numbers(
        &Counts {
            words: &["let "],
            ends: &["0", "3", "todos.length"],
            operators: &["<", "<=", ">", ">="],
            steps: &[("i++", 1), ("i--", -1), ("i += 2", 2), ("i -= 2", -2)],
        },
        &[
            &[Line::ContinueAt(3), Line::Use],
            &[
                Line::ContinueAt(0),
                Line::Use,
                Line::ContinueAt(2),
                Line::Use,
            ],
            &[Line::LoopThatContinues, Line::Use],
            &[Line::LambdaWithALoopThatContinues, Line::Use],
            &[Line::LoopThatContinues, Line::ContinueAt(4), Line::Use],
        ],
    );
}

/// Python's `range` has its step last, and Rust's list of numbers has it after the list. A number to
/// begin with is `0` where there's none.
#[test]
fn the_loop_that_the_advice_writes_goes_over_the_numbers_of_a_range_with_a_step() {
    let mut wrong = Vec::new();
    let ranges = [
        ("range(4)", Count::itself(0, "<", 4, 1)),
        ("range(2, n)", Count::itself(2, "<", 4, 1)),
        ("range(0, 10, 2)", Count::itself(0, "<", 10, 2)),
        ("range(1, 10, 3)", Count::itself(1, "<", 10, 3)),
        ("range(10, 0, -1)", Count::itself(10, ">", 0, -1)),
        ("range(10, -1, -1)", Count::itself(10, ">", -1, -1)),
        ("range(10, 0, -3)", Count::itself(10, ">", 0, -3)),
        ("range(n - 1, -1, -1)", Count::itself(3, ">", -1, -1)),
        ("range(3, 3)", Count::itself(3, "<", 3, 1)),
        ("reversed(range(5))", Count::itself(4, ">", -1, -1)),
        ("reversed(range(1, 5))", Count::itself(4, ">", 0, -1)),
        ("(0..5).rev()", Count::itself(4, ">", -1, -1)),
        ("(1..=5).rev()", Count::itself(5, ">", 0, -1)),
        ("(0..10).step_by(2)", Count::itself(0, "<", 10, 2)),
    ];
    let blocks: [&[Line]; 2] = [&[Line::Use], &[Line::ContinueAt(4), Line::Use]];
    for (range, written) in &ranges {
        for block in blocks {
            let lines: Vec<String> = block.iter().map(|line| line.text()).collect();
            let input = format!("for i in {range} {{\n  {}\n}}\ny = 2\n", lines.join("\n  "));
            let diags = check(Entry::Body, &input).diags;
            let right = match &diags[..] {
                [one] if one.code == Code::S159 => {
                    advised(&one.fix, block) == Some(written.run(block))
                }
                _ => false,
            };
            if !right {
                wrong.push(format!("{input}  {diags:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
}

/// The two ways to run a loop are what the tests above compare, so they're checked by hand.
#[test]
fn a_while_that_changes_its_number_only_at_its_end_stops_at_a_continue() {
    let block = [Line::ContinueAt(3), Line::Use];
    let written = Count::itself(4, ">", 0, -1);
    assert_eq!(written.run(&block), [4, 2, 1]);
    let as_a_while = Count {
        changes_itself: false,
        ..written
    };
    let followed = [Line::Change, Line::ContinueAt(3), Line::Use, Line::Change];
    assert_eq!(as_a_while.run(&followed), [4, 2, 1]);
    let forgotten = [Line::ContinueAt(3), Line::Use, Line::Change];
    assert_eq!(as_a_while.run(&forgotten), [4]);
    let advice = |list: &str| advised(&format!("Write `for (number i of {list}) {{ … }}`"), &block);
    assert_eq!(advice("List.range(1, 5).reversed()"), Some(vec![4, 2, 1]));
    assert_eq!(advice("List.range(1, n + 1)"), Some(vec![1, 2, 4]));
    assert_eq!(advice("List.range(6, 1).reversed()"), Some(vec![]));
}
