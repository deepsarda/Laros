//! A list of parameters that's never closed, after a type or in the middle of one. "One mistake gives
//! one message" (Compiler → 12. Diagnostics → What stops a flood of follow-on errors), and these are
//! two: the parameter that's taken apart, and the bracket. "A declaration below an unfinished one is
//! kept whole" (Compiler → 10. The front end → The parser → Recovery).

use laros_diagnostics::Code;
use laros_syntax::{SyntaxKind, SyntaxNode};

use crate::around::assert_none;
use crate::reads_as::without_trivia;
use crate::{Diag, Entry, assert_parse, at, check, diag};

use super::{apart, declared_in, stands_for_a_parameter, types};

/// Declarations with a parameter, up to its `(`, and their body.
const HEADERS: [(&str, &str); 6] = [
    ("function number f", "{ return 1 }"),
    ("export function void f", "{\n  g({ a: 1 })\n}"),
    ("component Card", "{ <p>a</p> }"),
    ("export component Card", "{\n  if (a) { <p>a</p> }\n}"),
    ("page Home", "{ <p>a</p> }"),
    ("layout Frame", "{ <p>a</p> }"),
];

/// Declarations that stand below.
const BELOW: [&str; 3] = [
    "component B(number n) { <p>@{n}</p> }\n",
    "record R { string s }\n",
    "function void g() { h() }\n",
];

/// The error over `written`, whose parts are `{ title }`, in the declaration that `header` starts.
/// A component's advice has the type `string`, which each type here gives it.
fn title_apart(start: usize, header: &str, written: &str) -> Diag {
    if header.contains("function") {
        return apart(start, written);
    }
    let header = header.trim_start_matches("export ");
    let fix = format!("Write a parameter for each prop, like `{header}(string title)`.");
    stands_for_a_parameter(start, written, &fix)
}

/// The error at the body's `{`, at byte `brace`, where the `)` goes.
fn no_close_before(brace: usize) -> Diag {
    diag(
        Code::S020,
        brace..brace + 1,
        "{",
        "expected `)`, found `{`",
        "Add `)` here.",
    )
}

/// The body of the first declaration, and each declaration below it.
fn body_and_below(root: &SyntaxNode) -> Vec<Vec<String>> {
    let body = root
        .first_child()
        .into_iter()
        .flat_map(|first| first.children())
        .filter(|child| child.kind() == SyntaxKind::BLOCK);
    let below = root.children().skip(1);
    body.chain(below)
        .map(|node| without_trivia(&node))
        .collect()
}

/// What's wrong with `input`, if anything: its errors aren't `expected`, what's in its first
/// declaration's body or below it isn't what's in `meant`, which is valid, or it declares more or
/// less than `title` in `parameter`.
#[track_caller]
fn wrong_in(input: &str, meant: &str, parameter: &Diag, expected: &[Diag]) -> Option<String> {
    let whole = check(Entry::File, meant);
    assert_eq!(whole.diags, [], "{meant:?}");
    let checked = check(Entry::File, input);
    let declared = declared_in(&checked.root(), &parameter.at);
    let stays = body_and_below(&checked.root()) == body_and_below(&whole.root());
    if checked.diags == expected && declared == ["title"] && stays {
        return None;
    }
    Some(format!(
        "{input:?}\n  declares {declared:?}, the rest stays: {stays}\n  {:?}",
        checked.diags
    ))
}

/// The `{` after a whole type is the body's, so the `)` is what's missing there.
#[test]
fn a_list_not_closed_after_a_type_is_a_second_error_at_the_body_which_stays() {
    let mut wrong = Vec::new();
    let mut all = 0;
    for (header, body) in HEADERS {
        for ty in types().chain(["Props", "{ title: string }"]) {
            // What a type by name gives the advice is in `props.rs`.
            let ty = if header.contains("function") {
                ty.to_owned()
            } else {
                format!("PropsWithChildren<{{ title: string }} & {{ a: {ty} }}>")
            };
            let written = format!("{{ title }}: {ty}");
            let start = header.len() + 1;
            let input = format!("{header}({written} {body}\n{}", BELOW[1]);
            let meant = format!("{header}(Point p) {body}\n{}", BELOW[1]);
            let brace = start + written.len() + 1;
            let parameter = title_apart(start, header, &written);
            let expected = [parameter.clone(), no_close_before(brace)];
            wrong.extend(wrong_in(&input, &meant, &parameter, &expected));
            all += 1;
        }
    }
    assert_none(&wrong, all);
}

/// A `>` that closes nothing is one more slip in the parameter, which has its one error already. The
/// `{` after it is the body's, with a `)` before it or without.
#[test]
fn a_type_with_a_close_too_many_is_part_of_the_one_error_and_the_body_stays() {
    let mut wrong = Vec::new();
    let types = [
        "Props>",
        "Props<A>>",
        "{ title: string }>",
        "Props<{ a: string }>>",
    ];
    for (header, body) in HEADERS.into_iter().take(2) {
        for ty in types {
            for close in [")", ""] {
                let written = format!("{{ title }}: {ty}");
                let start = header.len() + 1;
                let input = format!("{header}({written}{close} {body}\n{}", BELOW[1]);
                let meant = format!("{header}(Point p) {body}\n{}", BELOW[1]);
                let parameter = title_apart(start, header, &written);
                let mut expected = vec![parameter.clone()];
                if close.is_empty() {
                    let brace = start + written.len() + 1;
                    expected.push(no_close_before(brace));
                }
                wrong.extend(wrong_in(&input, &meant, &parameter, &expected));
            }
        }
    }
    assert_none(&wrong, 2 * types.len() * 2);
}

/// Types that break off, each with a field `title` that's a `string`, or in a place where it could
/// still come.
const BROKEN_OFF: [&str; 12] = [
    "Props<{ title: string",
    "Props<{ title: string;",
    "Props<{ title: string }",
    "PropsWithChildren<{ title: string; a: { b: string }",
    "PropsWithChildren<{\n    title: string",
    "PropsWithChildren<{\n    title: string\n    a: {",
    "{ title: string",
    "{ title: string }[",
    "{ title: string } & {",
    "{ title: string } |",
    "{ title: string } & { a: string",
    "(a: { title: string",
];

/// The error over the `(` at byte `open`, which nothing closes.
fn never_closed(open: usize) -> Diag {
    diag(
        Code::S021,
        open..open + 1,
        "(",
        "this `(` is never closed",
        "Close it with `)`.",
    )
}

#[test]
fn a_type_that_breaks_off_is_an_error_at_the_bracket_and_one_over_the_parameter() {
    let mut wrong = Vec::new();
    for (header, _) in HEADERS {
        for ty in BROKEN_OFF {
            for below in BELOW {
                let written = format!("{{ title }}: {ty}");
                let input = format!("{header}({written}\n{below}");
                let parameter = title_apart(header.len() + 1, header, &written);
                let expected = [never_closed(header.len()), parameter.clone()];
                // There's no body yet, so only what's below is there to compare.
                let meant = format!("union A = B\n{below}");
                wrong.extend(wrong_in(&input, &meant, &parameter, &expected));
            }
        }
    }
    assert_none(&wrong, HEADERS.len() * BROKEN_OFF.len() * BELOW.len());
}

/// Types that break off in any other place.
const BROKEN_OFF_ELSEWHERE: [&str; 30] = [
    "Map<string, { a: string",
    "Map<string, List<{ a: string",
    "() => { a: string",
    "() =>",
    "(a: string, b",
    "Props<() => {",
    "new () => {",
    "new",
    "<T>(a: T) =>",
    "<T",
    "React.ComponentProps<typeof Button",
    "React.ComponentProps<typeof",
    "React.",
    "typeof",
    "keyof",
    "readonly",
    "Props<{ a: string },",
    "Props<",
    "Map<string,",
    "A |",
    "A &",
    "Props<{ a: string }> &",
    "A extends",
    "A extends B ?",
    "A extends B ? { a: string } :",
    "Props[",
    "[A,",
    "(A |",
    "{",
    "import(\"react\")",
];

#[test]
fn a_type_that_breaks_off_anywhere_ends_above_the_next_declaration() {
    let mut wrong = Vec::new();
    let headers = ["function number f", "export function void f"];
    let below = BELOW.into_iter().chain([""]);
    for header in headers {
        for ty in BROKEN_OFF_ELSEWHERE {
            for below in below.clone() {
                let written = format!("{{ title }}: {ty}");
                let input = format!("{header}({written}\n{below}");
                let parameter = title_apart(header.len() + 1, header, &written);
                let expected = [never_closed(header.len()), parameter.clone()];
                let meant = format!("union A = B\n{below}");
                wrong.extend(wrong_in(&input, &meant, &parameter, &expected));
            }
        }
    }
    let all = headers.len() * BROKEN_OFF_ELSEWHERE.len() * below.count();
    assert_none(&wrong, all);
}

#[test]
fn the_tree_of_a_component_with_no_close_after_its_props_type() {
    let input = concat!(
        "component Card({ title }: Array<{ a: string }> { <p>@{title}</p> }\n",
        "record R { string s }\n",
    );
    let written = "{ title }: Array<{ a: string }>";
    let brace = at(input, " { <p>", 0).start + 1;
    assert_parse(
        "props_with_a_type_and_no_close",
        Entry::File,
        input,
        &[
            stands_for_a_parameter(
                at(input, written, 0).start,
                written,
                "Write a parameter for each prop, like `component Card(… title)`, with its type from `Array`.",
            ),
            no_close_before(brace),
        ],
    );
}

#[test]
fn the_tree_of_a_component_whose_props_type_breaks_off_above_another() {
    let input = concat!(
        "component Card({ title }: Props<{ title: string\n",
        "component B() { <p>a</p> }\n",
    );
    let written = "{ title }: Props<{ title: string";
    assert_parse(
        "props_whose_type_breaks_off",
        Entry::File,
        input,
        &[
            never_closed(at(input, "(", 0).start),
            title_apart(at(input, written, 0).start, "component Card", written),
        ],
    );
}

/// A `<` that's first on its line starts markup, and never what a type above it takes.
#[test]
fn markup_below_a_type_in_a_list_not_closed_stays() {
    let mut wrong = Vec::new();
    let types = ["Props", "a.Props", "A | Props", "typeof card", "Props[]"];
    let markup = [
        "<p>a</p>\n",
        "<Card a=\"b\" />\n",
        "<div>\n  <p>a</p>\n</div>\n",
    ];
    for ty in types {
        for below in markup {
            let alone = check(Entry::Body, below);
            assert_eq!(alone.diags, [], "{below:?}");
            let written = format!("{{ title }}: {ty}");
            let input = format!("f(({written}\n{below}");
            let checked = check(Entry::Body, &input);
            let open = |at: usize| {
                diag(
                    Code::S021,
                    at..at + 1,
                    "(",
                    "this `(` is never closed",
                    "Close it with `)`.",
                )
            };
            let expected = [open(1), open(2), apart(3, &written)];
            let last = |root: &SyntaxNode| root.last_child().map(|node| without_trivia(&node));
            if checked.diags != expected || last(&checked.root()) != last(&alone.root()) {
                wrong.push(format!("{input:?}\n  {:?}", checked.diags));
            }
        }
    }
    assert_none(&wrong, types.len() * markup.len());
}
