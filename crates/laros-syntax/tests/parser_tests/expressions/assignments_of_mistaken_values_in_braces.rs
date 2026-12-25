//! An assignment in an argument's braces whose value has a mistake of its own, as in `g({ x = i++ })`.
//! `laros fix` writes the `:` of a field or an entry only "where nothing else can be meant" (Language
//! specification → Expressions, rule 2). In an argument's braces an assignment can be meant, whatever its
//! value is: with a `:` it would be gone without a word. The value's mistake is an error of its own, and
//! with it the lambda can't be written out.

use laros_diagnostics::{Arg, Code, Message, NoteId, messages::S173};

use super::statements_in_an_arguments_braces::PLACES;
use crate::around::assert_none;
use crate::{Checked, Diag, Entry, check, diag};

/// Values with one mistake each, and what stands for them in an advice: Laros's form, or nothing. A count
/// needs a line of its own beside the value, which no advice for the braces shows.
const VALUES: [(&str, Option<&str>); 9] = [
    ("i++", None),
    ("a.b--", None),
    ("c ** 2", Some("math.pow(c, 2)")),
    ("y!", None),
    ("a->b", Some("a.b")),
    ("(a) => a", None),
    ("1 +", None),
    ("f(1", None),
    ("[1, 2", None),
];

/// The error at the `=` in `{ x = … }`, which starts at `start`. It has no automatic fix.
fn no_value(start: usize, fix: Arg) -> Diag {
    let equals = start + "{ x ".len();
    diag(S173::InsideAValue { fix }, equals..equals + 1, "=")
}

/// The advice to write a lambda that does `what`.
fn a_lambda(what: &str) -> Arg {
    NoteId::WriteTheCode.with([format!("() => {{ {what} }}")])
}

/// Between the assignment's `=` and its value. The value's mistake has its own error on another line.
const BEFORE_THE_VALUE: [&str; 2] = [" ", "\n"];

/// How `checked` differs from the errors of the `assignment` and of the `mistake` in its value, if it does.
/// With both on one line, both are found, and the assignment's is shown.
fn wrong_with(
    checked: &Checked,
    before_the_value: &str,
    assignment: Diag,
    mistake: Diag,
) -> Option<String> {
    let is_found = checked.found.contains(&assignment) && checked.found.contains(&mistake);
    let mut shown = vec![assignment, mistake];
    if before_the_value == " " {
        shown.truncate(1);
    }
    (!is_found || checked.diags != shown)
        .then(|| format!("{:?}\n  of {:?}", checked.diags, checked.found))
}

/// The one error of `value`, which stands in `text`, `moved` bytes further on.
#[track_caller]
fn mistake_in(entry: Entry, text: &str, value: &str, moved: usize) -> Diag {
    let [mistake] = &check(entry, text).diags[..] else {
        panic!("{value} is one mistake: {text:?}");
    };
    Diag {
        at: mistake.at.start + moved..mistake.at.end + moved,
        ..mistake.clone()
    }
}

/// A call may take a function or a record, so there "the advice names both". A tag's event takes a
/// function.
#[test]
fn an_assignment_of_a_mistaken_value_in_an_arguments_braces_is_never_made_an_entry() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (entry, text) in PLACES {
        let start = text.find('§').expect("a place");
        for (value, right) in VALUES {
            for before in BEFORE_THE_VALUE {
                // Over lines, a bracket left open in the value takes the braces' own `}`.
                if before == "\n" && ["f(1", "[1, 2"].contains(&value) {
                    continue;
                }
                all += 1;
                // `x = ` is one longer than `x: `.
                let as_a_field = text.replace('§', &format!("{{ x:{before}{value} }}"));
                let mut mistake = mistake_in(entry, &as_a_field, value, 1);
                // The statement in the braces reads as a lambda's, where a count has a line of its own, in
                // markup too.
                if mistake.code == Code::S055 {
                    let as_a_lambda = text.replace('§', &format!("() => {{ x = {value} }}"));
                    mistake.fix = mistake_in(entry, &as_a_lambda, value, 0).fix;
                }
                let fix = match right {
                    // The advice shows no block over lines.
                    _ if before == "\n" => a_lambda("…"),
                    Some(right) if text.contains("on:") => a_lambda(&format!("x = {right}")),
                    None if text.contains("on:") => a_lambda("…"),
                    _ => NoteId::AssignInALambdaOrWriteAField.with(["x"]),
                };
                let input = text.replace('§', &format!("{{ x ={before}{value} }}"));
                let checked = check(entry, &input);
                let is_wrong = wrong_with(&checked, before, no_value(start, fix), mistake);
                wrong.extend(is_wrong.map(|found| format!("{input:?}\n  {found}")));
            }
        }
    }
    assert_none(&wrong, all);
}

/// No record has a statement in it, so beside one the assignment is a lambda's everywhere.
#[test]
fn an_assignment_of_a_mistaken_value_beside_another_statement_is_told_to_write_a_lambda() {
    let mut wrong = Vec::new();
    // The rest leaves the braces open.
    let values = &VALUES[..6];
    for (entry, text) in PLACES {
        let start = text.find('§').expect("a place");
        for (value, right) in values {
            for before in BEFORE_THE_VALUE {
                // What's in the braces is right in a lambda, but for the value's own mistake.
                let braces = format!("{{ x ={before}{value}; save() }}");
                let input = text.replace('§', &braces);
                let as_a_lambda = text.replace('§', &format!("() => {braces}"));
                let written = check(entry, &as_a_lambda).diags;
                let [mistake] = &written[..] else {
                    panic!("{value} is one mistake: {as_a_lambda:?}");
                };
                let arrow = "() => ".len();
                let mistake = Diag {
                    at: mistake.at.start - arrow..mistake.at.end - arrow,
                    ..mistake.clone()
                };
                let checked = check(entry, &input);
                let fix = match right {
                    Some(right) if before == " " => a_lambda(&format!("x = {right}; save()")),
                    _ => a_lambda("…"),
                };
                let is_wrong = wrong_with(&checked, before, no_value(start, fix), mistake);
                wrong.extend(is_wrong.map(|found| format!("{input:?}\n  {found}")));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * values.len() * BEFORE_THE_VALUE.len());
}

/// The same outside of braces, where one more error writes the value: a count that it left out without a
/// word would be lost.
#[test]
fn an_assignment_of_a_used_count_as_a_value_leaves_the_count_out_of_its_advice() {
    for (value, right) in &VALUES[..3] {
        let right = right.unwrap_or("…");
        // The value stands on the line below, where its own error shows.
        for (text, equals, message) in [
            (
                format!("x = y =\n  {value}\nz = 1\n"),
                "x = y ".len(),
                Message::from(S173::InsideAValue {
                    fix: NoteId::AssignAbove.with(["y", "=", right]),
                }),
            ),
            (
                format!("f(c, b =\n  {value})\nz = 1\n"),
                "f(c, b ".len(),
                Message::from(S173::Argument {
                    fix: NoteId::WriteAColon.with(["b", right]),
                }),
            ),
        ] {
            let found = check(Entry::Body, &text).diags;
            let [assignment, own] = &found[..] else {
                panic!("two mistakes: {text:?}\n  {found:?}");
            };
            let expected = diag(message, equals..equals + 1, "=");
            assert_eq!(*assignment, expected, "{text:?}");
            let on_one_line = text.replacen("\n  ", " ", 1);
            assert_eq!(
                check(Entry::Body, &on_one_line).diags,
                [expected],
                "{on_one_line:?}"
            );
            // The value's own error is the one it has alone.
            let alone = mistake_in(Entry::Body, &format!("x = {value}\nz = 1\n"), value, 0);
            assert_eq!((own.code, &own.fix), (alone.code, &alone.fix), "{text:?}");
        }
    }
}
