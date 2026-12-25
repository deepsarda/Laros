//! A `new` whose brackets go over lines, or that nothing closes yet, as while it's being typed. The
//! advice is one line of code, so of what goes over lines it shows the form.

use laros_diagnostics::{NoteId, messages::S021};
use laros_syntax::SyntaxKind;

use super::{Advice, Call, DATE, PATTERN, Without, Write, no_new, no_new_at};
use crate::around::{around, assert_none};
use crate::{Entry, assert_parse, at, check, diag};

#[test]
fn a_new_over_lines_is_one_error_with_its_advice_on_one_line() {
    let input = concat!(
        "a = new Set([\n",
        "  a,\n",
        "  b,\n",
        "])\n",
        "a = new Map([\n",
        "  [\"a\", 1],\n",
        "  [\"b\", 2],\n",
        "])\n",
        "a = new Set(xs.map(\n",
        "  f\n",
        "))\n",
        "a = new Set(\n",
        "  xs\n",
        ")\n",
        "a = new Date()\n",
        "  .getTime()\n",
        "a = new RegExp(\n",
        "  \"a\",\n",
        "  \"i\",\n",
        ")\n",
        "a = new Map(\n",
        "  users.map((User u) => [u.id, u]),\n",
        ")\n",
    );
    let checked = assert_parse(
        "new_over_lines",
        Entry::Body,
        input,
        &[
            no_new(input, 0, Write("Set(a, b)")),
            no_new(input, 1, Write("{ \"a\": 1, \"b\": 2 }")),
            no_new(input, 2, Write("Set.from(xs.map( … ))")),
            no_new(input, 3, Write("Set.from(xs)")),
            no_new(input, 4, DATE),
            no_new(input, 5, Write("regex(\"a\", ignoreCase: true)")),
            no_new(input, 6, Write("users.indexedBy((User u) => u.id)")),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::ASSIGN_STMT), 7);
}

/// A class's name ends its statement, and neither `(` nor `[` is a token "that only ever continues
/// what came before it" (Lexical structure → Statements and line breaks, rule 2). So what's in those
/// brackets is none of the object's.
#[test]
fn brackets_on_the_line_below_are_no_part_of_the_object() {
    let input = concat!(
        "a = new Set\n",
        "(b).c()\n",
        "a = new Map\n",
        "[b].forEach(f)\n",
        "a = new Foo\n",
        "(b).c()\n",
    );
    let checked = assert_parse(
        "new_above_brackets",
        Entry::Body,
        input,
        &[
            no_new(input, 0, Write("Set()")),
            no_new(input, 1, Write("{}")),
            no_new(input, 2, Call("Foo()")),
        ],
    );
    assert_eq!(checked.root().children().count(), 6);
}

/// What it holds isn't known yet, so the advice leaves it out and never shows half of it. The bracket's
/// own error shows on another line than the `new`.
#[test]
fn a_new_left_open_is_its_error_and_the_brackets() {
    let input = "a = new Set(xs\ny = 2\n";
    let checked = assert_parse(
        "new_left_open",
        Entry::Body,
        input,
        &[no_new(input, 0, Write("Set.from(…)"))],
    );
    assert_eq!(checked.count(SyntaxKind::ASSIGN_STMT), 2);

    let input = "a = new Set<\n  string>(xs\ny = 2\n";
    let expected = [
        no_new(input, 0, Write("Set.from(…)")),
        diag(
            S021 {
                open: "(",
                close: NoteId::Quoted.with([")"]),
            },
            at(input, "(", 0),
            "(",
        ),
    ];
    assert_eq!(check(Entry::Body, input).diags, expected);
}

/// Objects that aren't whole yet, each with what its error says.
const LEFT_OPEN: [(&str, Advice<'_>); 11] = [
    ("new Set(", Write("Set.from(…)")),
    ("new Set(xs", Write("Set.from(…)")),
    ("new Set([a, b", Write("Set.from(…)")),
    ("new Set([a, b]", Write("Set.from(…)")),
    ("new Set<string>(xs", Write("Set.from(…)")),
    ("new Map([[\"a\", 1]", Write("Map.from(…)")),
    ("new Map([[\"a\", 1], [", Write("Map.from(…)")),
    ("new Date(", DATE),
    ("new Date(y, m", DATE),
    ("new RegExp(\"a\"", PATTERN),
    ("new WeakMap(", Without("WeakMap")),
];

/// Where one breaks off: at the file's end, above other lines, and before a `}`.
const BREAKS_OFF: [(Entry, &str); 6] = [
    (Entry::Body, "x = §"),
    (Entry::Body, "x = §\n"),
    (Entry::Body, "x = §\ny = 2\n"),
    (Entry::Body, "x = §\nf(b)\ny = 2\n"),
    (Entry::Body, "if (c) {\n  x = §\n}\ny = 2\n"),
    (
        Entry::File,
        "function void f() {\n  g(§\n  h()\n}\nrecord Below { string s }\n",
    ),
];

/// The `new` changes nothing of what else is said: a call of `new_Set`, which is as long as `new
/// Set`, has the same errors at the same places, and the same tree around the name. With a line break in
/// the type arguments, the `new` hides none of them. On one line it hides what comes behind it there.
#[test]
fn a_new_left_open_in_any_place_has_the_errors_of_a_call_left_open_there() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (entry, place) in BREAKS_OFF {
        for (object, advice) in LEFT_OPEN {
            let class_ends = object.find(['(', '<']).expect("what's left open");
            let (class, open) = object.split_at(class_ends);
            let open = open.strip_prefix("<string>").unwrap_or(open);
            let over_lines = format!("{class}<\n  string>{open}");
            for object in [object, &over_lines] {
                all += 1;
                let start = place.find('§').expect("a place for the object");
                let input = place.replace('§', object);
                let called = input.replacen("new ", "new_", 1);
                let (checked, call) = (check(entry, &input), check(entry, &called));
                assert_ne!(call.diags, [], "{called:?} is left open");
                let line_ends = input[start..]
                    .find('\n')
                    .map_or(input.len(), |end| start + end);
                let mut expected = call.diags.clone();
                if expected.iter().any(|error| error.at.start < start) {
                    // The call around it is left open too, and stands first on the line.
                    expected.retain(|error| !(start..=line_ends).contains(&error.at.start));
                } else {
                    expected.retain(|error| error.at.start > line_ends);
                    expected.insert(0, no_new_at(start, advice));
                }
                let name = start..start + class_ends;
                let same = around(&checked.root(), &name) == around(&call.root(), &name);
                if checked.diags != expected || !same {
                    wrong.push(format!(
                        "{input:?}, the same tree: {same}\n  {:?}\n  not {expected:?}",
                        checked.diags
                    ));
                }
            }
        }
    }
    assert_none(&wrong, all);
}
