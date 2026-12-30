//! A type parameter that's passed on twice, as in `Next<Two<T, T>>`, gives a type twice as many parts at each step.
//! Past 10,000 parts, a type is refused once, and nothing else is said about it.

use laros_diagnostics::Message;
use laros_diagnostics::messages::T045;

use crate::rows_in_a_project::assert_files;
use crate::{infer_diags_rendered, make_db};

const PATH: &str = "lib/a.lr";

/// Twelve steps of `P0<string>` make a type of 8,192 parts, and thirteen one of 16,384.
const MOST_STEPS: usize = 12;

fn too_large() -> Vec<Message> {
    vec![T045 {}.into()]
}

/// The records `P0` to the last one, each with the next one in `next`, for twice as many parts. The last has `end`.
fn steps(count: usize, end: &str) -> String {
    let mut text = "record Two<A, B> { A a; B b }\n".to_owned();
    for i in 0..count {
        text += &format!("record P{i}<T> {{ P{}<Two<T, T>> next }}\n", i + 1);
    }
    text + &format!("record P{count}<T> {{ {end} }}\n")
}

/// `name(name(…1…))`, `count` times.
fn calls(name: &str, count: usize) -> String {
    format!("{}1{}", format!("{name}(").repeat(count), ")".repeat(count))
}

#[test]
fn a_value_is_read_up_to_the_step_that_has_too_many_parts() {
    let read = |steps_of_it: usize| {
        let next = ".next".repeat(steps_of_it);
        let first = ".next".repeat(steps_of_it.min(MOST_STEPS + 1));
        let rest = &next[first.len()..];
        let marked = if steps_of_it > MOST_STEPS {
            format!("«p{first}»{rest}")
        } else {
            format!("p{next}")
        };
        format!(
            "{}function number f(P0<string> p) {{ return {marked}.id }}\n",
            steps(steps_of_it, "number id")
        )
    };
    assert_files(
        &[],
        vec![
            (PATH, &read(MOST_STEPS), vec![]),
            (PATH, &read(MOST_STEPS + 1), too_large()),
            // Once, though each of the steps behind it has a type that's too large as well.
            (PATH, &read(40), too_large()),
        ],
    );
}

#[test]
fn a_call_that_gives_too_many_parts_is_refused_and_not_the_ones_inside_it() {
    let pair = "record Two<A, B> { A a; B b }
function Two<T, T> pair<T>(T it) { return Two { a: it, b: it } }
function void take<T>(T it) {}
";
    let right = format!(
        "{pair}function void f() {{ take({}) }}\n",
        calls("pair", 12)
    );
    let wrong = format!(
        "{pair}function void f() {{ take(«pair({})») }}\n",
        calls("pair", 12)
    );
    assert_files(
        &[],
        vec![(PATH, &right, vec![]), (PATH, &wrong, too_large())],
    );
}

#[test]
fn a_written_type_with_too_many_parts_is_refused_once_in_a_declaration() {
    // With the function and what it gives, the parameters make 10,000 parts, and then one more.
    let function = |params: usize| format!("({}) => void", vec!["number"; params].join(", "));
    let (most, too_many) = (function(9_998), function(9_999));
    let rows = [
        (format!("record R {{ {most} onAll }}\n"), vec![]),
        (format!("record R {{ «{too_many}» onAll }}\n"), too_large()),
        (
            format!("record R {{ «{too_many}» onAll; {too_many} onNone }}\n"),
            too_large(),
        ),
    ];
    let rows = rows
        .iter()
        .map(|(text, says)| (PATH, &**text, says.clone()));
    assert_files(&[], rows.collect());
}

/// Nobody reads a part that's too large here, so nothing is wrong.
#[test]
fn values_whose_parts_have_too_many_parts_are_compared_and_passed_on() {
    let text = steps(40, "number id")
        + "\
function boolean same(P0<string> p, P0<string> q) { return p == q }
function P0<string> passed(P0<string> p) { return p }
function void shown(P0<string> p) { log.info(\"p\", p: p) }
function string written(P0<string> p) { return json.stringify(p) }
";
    assert_files(&[], vec![(PATH, &text, vec![])]);
}

/// A tree whose children have a larger type at each level never comes to the same type again. Everything that walks a
/// type ends all the same: with twice as many parts at each level, and with one more.
#[test]
fn a_record_that_holds_itself_with_a_larger_type_is_checked_to_its_end() {
    for larger in ["Two<T, T>", "List<T>"] {
        let text = format!(
            "\
record Two<A, B> {{ A a; B b }}
record Tree<T> {{ T value; List<Tree<{larger}>> children }}
function boolean same(Tree<string> t, Tree<string> u) {{ return t == u }}
function Tree<string> passed(Tree<string> t) {{ return t }}
function void shown(Tree<string> t) {{ log.info(\"t\", t: t) }}
function string written(Tree<string> t) {{ return json.stringify(t) }}
@public
expose function Tree<string> sent(string value) {{ return Tree {{ value: value, children: [] }} }}
"
        );
        assert_files(&[], vec![("lib/a.server.lr", &text, vec![])]);
    }
}

/// `kit` has a record for each step, and its last one an `it` that's a text.
fn kit(count: usize) -> String {
    let steps: String = (0..count)
        .map(|i| {
            format!(
                r#""Row{i}": {{"fields": [{{"name": "next", "type": {{"named": {{"name": "Row{}"}}}}}}]}}, "#,
                i + 1
            )
        })
        .collect();
    let last = format!(r#""Row{count}": {{"fields": [{{"name": "it", "type": "string"}}]}}"#);
    let exports = r#"{".": {"Row0": {"type": {"named": {"name": "Row0"}}}}}"#;
    format!(r#"{{"exports": {exports}, "types": {{{steps}{last}}}}}"#)
}

/// What's inside isn't known anymore where it has too many parts. That's no reason to take a text for a `Two`.
#[test]
fn a_packages_record_never_fits_by_a_part_that_is_too_large() {
    for (count, end, is_right) in [
        (3, "string it", true),
        (3, "T it", false),
        (40, "string it", true),
    ] {
        let text = format!(
            "import {{ Row0 }} from \"kit\"\n{}function P0<string> f(Row0 row) {{ return row }}\n",
            steps(count, end)
        );
        let db = make_db(&[(PATH, &text), (".laros/npm/kit.json", &kit(count))]);
        let errors = infer_diags_rendered(&db, PATH, "f");
        let places: Vec<&str> = errors.iter().filter_map(|e| e.text.as_deref()).collect();
        let expected: &[&str] = if is_right { &[] } else { &["row"] };
        assert_eq!(places, expected, "{count} steps to `{end}`: {errors:#?}");
    }
}
