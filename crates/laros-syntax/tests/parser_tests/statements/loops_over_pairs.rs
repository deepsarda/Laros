//! A loop that gives a position and an item, or a key and its value, has two names, and Laros's has
//! one (Language specification → Statements → for, rule 2). "Both of the two above, since a list and
//! a map may each have it: 'For a list, …. For a map, ….'" is the advice for `for (const [i, todo]
//! of todos.entries())` (Statements → Statements of other languages), and Go's `for i, todo := range
//! todos` may go over either too. Where the list says which of the two it is, as Python's
//! `enumerate(todos)` does, the advice is that one.

use laros_diagnostics::{
    NoteId,
    messages::{S020, S159},
};

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, diag};

/// The advice for a list and for a map, each of `word`'s loop, with a `key` in one that shows markup.
struct Advice<'a> {
    word: &'a str,
    of: &'a str,
}

impl Advice<'_> {
    fn key(&self, key: &str) -> String {
        if self.word == "@for" {
            format!("; key {key}")
        } else {
            String::new()
        }
    }

    fn list(&self) -> String {
        let Self { word, of } = self;
        let key = self.key("i");
        format!(
            "rite `{word} (number i of List.range(0, {of}.length){key}) {{ … }}`, and read each item in the block, like `{of}[i]`."
        )
    }

    fn map(&self) -> String {
        let Self { word, of } = self;
        let key = self.key("e.key");
        format!(
            "rite `{word} (MapEntry<string, number> e of {of}.entries{key}) {{ … }}`, and read `e.key` and `e.value` in the block."
        )
    }

    fn either(&self) -> String {
        format!("For a list, w{} For a map, w{}", self.list(), self.map())
    }
}

/// Texts with `§` for a whole loop.
const PLACES: [(Entry, &str); 4] = [
    (Entry::Body, "§\ny = 2\n"),
    (Entry::Body, "if (a) { § }\ny = 2\n"),
    (Entry::Body, "f(() => {\n  §\n  g()\n})\n"),
    (
        Entry::File,
        "function void f() {\n  §\n  g()\n}\nrecord R { string s }\n",
    ),
];

/// The error over a loop of `word` that starts at `start`, up to the `parts` in its parentheses.
fn taken_apart(start: usize, word: &str, parts: &str, fix: &str) -> Diag {
    let marked = format!("{word} ({parts}");
    diag(
        S159 {
            word: format!("{word} ({parts} of …)"),
            fix,
        },
        start..start + marked.len(),
        &marked,
    )
}

#[test]
fn the_entries_of_a_list_or_a_map_are_one_error_with_the_advice_for_either() {
    let mut wrong = Vec::new();
    let loops = [
        ("const [i, x]", "xs"),
        ("let [i, x]", "xs"),
        ("[key, value]", "ages"),
        ("const [i, x]", "a.xs"),
    ];
    let blocks = ["{ g(i, x) }", "{\n    g(i)\n    h(x)\n  }", "{ }"];
    for place in PLACES {
        for (parts, of) in loops {
            for block in blocks {
                let written = format!("for ({parts} of {of}.entries()) {block}");
                wrong.extend(differs(place, &written, "g(1)", |start| {
                    let advice = Advice { word: "for", of };
                    taken_apart(start, "for", parts, &advice.either())
                }));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * loops.len() * blocks.len());
}

/// In markup each has a `key`, which is what an item is told apart by.
#[test]
fn the_entries_of_a_list_or_a_map_shown_in_markup_have_a_key_in_the_advice() {
    let parts = "const [i, x]";
    let written = format!("@for ({parts} of xs.entries()) {{ <li>@{{x}}</li> }}");
    let places = [
        (Entry::Content, "<ul>§</ul>\n<b>c</b>\n"),
        (
            Entry::File,
            "component A() {\n  <ul>\n    §\n  </ul>\n}\nnumber n = 1\n",
        ),
    ];
    let mut wrong = Vec::new();
    for place in places {
        wrong.extend(differs(place, &written, "@{a}", |start| {
            let advice = Advice {
                word: "@for",
                of: "xs",
            };
            taken_apart(start, "@for", parts, &advice.either())
        }));
    }
    assert_none(&wrong, places.len());
}

/// With no parentheses the error is over the word and the whole header, as for any loop of another
/// language.
#[test]
fn two_names_with_no_parentheses_are_one_error_over_the_header() {
    let either = |of| Advice { word: "for", of }.either();
    let list = |of| format!("W{}", Advice { word: "for", of }.list());
    let map = |of| format!("W{}", Advice { word: "for", of }.map());
    let headers = [
        ("i, x := range xs", either("xs")),
        ("i, x := range a.xs", either("a.xs")),
        ("i, x in enumerate(xs)", list("xs")),
        ("(i, x) in xs.iter().enumerate()", list("xs")),
        ("name, age in ages.items()", map("ages")),
    ];
    let mut wrong = Vec::new();
    for place in PLACES {
        for (header, fix) in &headers {
            let marked = format!("for {header}");
            let written = format!("{marked} {{ g(1) }}");
            wrong.extend(differs(place, &written, "g(1)", |start| {
                diag(
                    S159 { word: &marked, fix },
                    start..start + marked.len(),
                    &marked,
                )
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * headers.len());
}

/// Two names that have their own parentheses, or brackets in them, are the same mistake, whatever
/// joins them to the list. In markup, what a loop shows has a key.
#[test]
fn two_names_alone_in_the_parentheses_are_one_error_over_the_header() {
    let headers = [
        "(a, b) in xs",
        "(a, b) of xs",
        "((a, b)) in xs",
        "([a, b]) in xs",
        "([a, b]) of xs",
        "(const [a, b]) of xs",
    ];
    let shown = [
        (Entry::Content, "@for", "<p>§</p>\n<b>c</b>\n", "@{a}"),
        (
            Entry::File,
            "@for",
            "component A() {\n  <ul>\n    §\n  </ul>\n}\nnumber n = 1\n",
            "@{a}",
        ),
    ];
    let places = PLACES
        .into_iter()
        .map(|(entry, text)| (entry, "for", text, "g(1)"))
        .chain(shown);
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (entry, word, text, right) in places {
        for header in headers {
            all += 1;
            let block = if word == "for" {
                "g(a, b)"
            } else {
                "<li>x</li>"
            };
            let marked = format!("{word} {header}");
            let written = format!("{marked} {{ {block} }}");
            wrong.extend(differs((entry, text), &written, right, |start| {
                diag(
                    S159 {
                        word: &marked,
                        fix: Advice { word, of: "xs" }.either(),
                    },
                    start..start + marked.len(),
                    &marked,
                )
            }));
        }
    }
    assert_none(&wrong, all);
}

/// PHP's, whose list comes first, is a `for` that lacks its `(`: the error is over the header that goes
/// in them, from its first word on, and its advice has the loop whole. The `$` of its names is in the
/// error too.
#[test]
fn a_list_before_its_two_names_with_no_parentheses_is_one_error_over_the_header() {
    let mut wrong = Vec::new();
    let headers = [
        ("names as i => n", "names", "names"),
        ("$names as $i => $n", "names", "names"),
        ("a.names as i => n", "a", "a.names"),
    ];
    for place in PLACES {
        for (header, first, of) in headers {
            let written = format!("for {header} {{ g(1) }}");
            wrong.extend(differs(place, &written, "g(1)", |start| {
                let start = start + written.find(first).expect("the list");
                let marked = header.trim_start_matches('$');
                diag(
                    S020 {
                        expected: NoteId::Quoted.with(["("]),
                        found: NoteId::Quoted.with([first]),
                        fix: Advice { word: "for", of }.either(),
                    },
                    start..start + marked.len(),
                    marked,
                )
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * headers.len());
}

#[test]
fn the_trees_of_loops_over_pairs() {
    let input = concat!(
        "for (const [i, x] of xs.entries()) { g(i, x) }\n",
        "for i, x := range xs {\n  g(i, x)\n}\n",
        "for (a, b) in xs {\n  h(a, b)\n}\n",
        "b()\n",
    );
    let fix = Advice {
        word: "for",
        of: "xs",
    }
    .either();
    let parts = "const [i, x]";
    let over = |header: &str| {
        let marked = format!("for {header}");
        diag(
            S159 {
                word: format!("for {header}"),
                fix: &fix,
            },
            at(input, &marked, 0),
            &marked,
        )
    };
    assert_parse(
        "loops_over_pairs",
        Entry::Body,
        input,
        &[
            taken_apart(0, "for", parts, &fix),
            over("i, x := range xs"),
            over("(a, b) in xs"),
        ],
    );
}
