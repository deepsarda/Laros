//! The props of a component, a page or a layout. "In a component, each name in it is a prop, so its
//! advice is a parameter for each", with the type that's written for it. "Where the props have a type
//! by name, like `Props`, nothing is guessed, and the advice says to take the types from there"
//! (Language specification → Declarations → The order of parts).

use laros_diagnostics::Code;

use crate::around::assert_none;
use crate::{Diag, Entry, assert_parse, at, diag};

use super::{misread, stands_for_a_parameter, types};

/// Files with `§` for a parameter, and the header up to its `(`.
const PLACES: [(&str, &str); 6] = [
    (
        "component Card",
        "component Card(§) {\n  <p>a</p>\n}\nrecord R { string s }\n",
    ),
    (
        "component Card",
        "export component Card(§, number n) { <p>@{n}</p> }\nnumber a = 1\n",
    ),
    (
        "component Card",
        "component Card(number n, §) uses Cart { <p>a</p> }\nnumber a = 1\n",
    ),
    (
        "page Home",
        "page Home(§) { <p>a</p> }\ncomponent B() { <p>b</p> }\n",
    ),
    (
        "page Home",
        "page Home(§) requires User {\n  <p>a</p>\n}\nnumber a = 1\n",
    ),
    (
        "layout Frame",
        "layout Frame(§) { <p>a</p> }\nnumber a = 1\n",
    ),
];

/// Props with a type after them, the names they declare, the parameters they are in Laros, and the
/// type by name that has the ones left out there.
type Props = (
    &'static str,
    &'static [&'static str],
    &'static str,
    Option<&'static str>,
);

#[rustfmt::skip]
const PROPS: [Props; 19] = [
    // What React adds to a component's own props says nothing of them.
    ("{ title }: PropsWithChildren<{ title: string }>", &["title"], "string title", None),
    ("{ title, children }: React.PropsWithChildren<{ title: string }>", &["title", "children"], "string title, Markup children", None),
    ("{ title, onSave }: PropsWithChildren<{ title: string; onSave: () => void }>", &["title", "onSave"], "string title, () => void onSave", None),
    ("{ title, size }: Readonly<PropsWithChildren<{ title: string; size: number }>>", &["title", "size"], "string title, number size", None),
    ("{ children }: PropsWithChildren<{}>", &["children"], "Markup children", None),
    // Each side of a `&` has fields.
    ("{ title, size }: { title: string } & { size: number }", &["title", "size"], "string title, number size", None),
    ("{ title, size }: Props & { size: number }", &["title", "size"], "… title, number size", Some("Props")),
    ("{ size }: Props & { size: number }", &["size"], "number size", None),
    ("{ title }: { title: string } | null", &["title"], "string title", None),
    ("{ title }: { title: string }[]", &["title"], "string title", None),
    // A name's own arguments don't have the field.
    ("{ title }: Props<{ size: number }>", &["title"], "… title", Some("Props")),
    ("{ title, size = 2 }: Props<A, { b: string }>", &["title", "size"], "… title, number size = 2", Some("Props")),
    // A function's type has no fields, and no name to look them up by.
    ("{ title }: () => void", &["title"], "string title", None),
    ("{ title: heading }: (a: { b: string }) => { c: string }", &["heading"], "string title", None),
    // Over lines.
    ("{\n  title,\n  size = 1,\n}: PropsWithChildren<{\n  title: string\n  size?: number\n}>", &["title", "size"], "string title, number size = 1", None),
    ("{ title }: Props<\n  A\n>", &["title"], "… title", Some("Props")),
    ("{ title, size }:\n  & { title: string }\n  & { size: number }", &["title", "size"], "string title, number size", None),
    // And a default for them all.
    ("{ title }: PropsWithChildren<{ title: string }> = {}", &["title"], "string title", None),
    ("{ title }: () => void = a", &["title"], "string title", None),
];

/// The error over `written`, which is `params` in `header`.
fn props_apart(
    start: usize,
    header: &str,
    written: &str,
    params: &str,
    from: Option<&str>,
) -> Diag {
    let from = from.map_or(String::new(), |ty| format!(", with its type from `{ty}`"));
    let fix = format!("Write a parameter for each prop, like `{header}({params})`{from}.");
    stands_for_a_parameter(start, written, &fix)
}

#[test]
fn a_type_after_the_props_is_part_of_the_one_error_and_gives_its_advice_their_types() {
    let mut wrong = Vec::new();
    for (header, file) in PLACES {
        for (written, names, params, from) in PROPS {
            let place = (Entry::File, file);
            wrong.extend(misread(place, written, "Point p", names, |start| {
                props_apart(start, header, written, params, from)
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * PROPS.len());
}

/// The items of a list are no props, so whatever type they have, the advice is a function's.
#[test]
fn a_type_after_a_list_in_a_component_is_part_of_the_one_error() {
    let mut wrong = Vec::new();
    let mut all = 0;
    for (_, file) in PLACES {
        for ty in types() {
            let written = format!("[x, z]: {ty}");
            let place = (Entry::File, file);
            wrong.extend(misread(place, &written, "Point p", &["x", "z"], |start| {
                super::apart(start, &written)
            }));
            all += 1;
        }
    }
    assert_none(&wrong, all);
}

/// The error over the whole `header` of a component written as in React.
fn as_in_react(start: usize, header: &str, params: &str, from: Option<&str>) -> Diag {
    let from = from.map_or(String::new(), |ty| {
        format!("each prop's type from `{ty}`, ")
    });
    diag(
        Code::S179,
        start..start + header.len(),
        header,
        "`Card` is a component, written as in React",
        &format!(
            "Write `component Card({params}) {{ … }}`, with {from}its markup in the body and no `return`."
        ),
    )
}

/// "A component written as in React is one error over its header", and the type is in the header. The
/// `=>` after it is the component's.
#[test]
fn a_type_after_the_props_of_a_component_as_in_react_is_part_of_its_header() {
    let mut wrong = Vec::new();
    let forms = [
        ("function Card(§)", " { return <p>a</p> }"),
        (
            "function Card(§): JSX.Element",
            " {\n  return (\n    <p>a</p>\n  );\n}",
        ),
        ("const Card = (§) =>", " <p>a</p>"),
        ("const Card = (§) =>", " {\n  return <p>a</p>\n}"),
    ];
    let place = (Entry::File, "number a = 1\n§\nrecord R { string s }\n");
    for (form, body) in forms {
        for (props, names, params, from) in PROPS {
            let header = form.replace('§', props);
            let written = format!("{header}{body}");
            let names: Vec<_> = ["Card"].into_iter().chain(names.iter().copied()).collect();
            let right = "component Card(string title) { <p>a</p> }";
            wrong.extend(misread(place, &written, right, &names, |start| {
                as_in_react(start, &header, params, from)
            }));
        }
    }
    assert_none(&wrong, forms.len() * PROPS.len());
}

#[test]
fn the_trees_of_props_with_a_type_after_them() {
    let input = concat!(
        "component Card({ title }: PropsWithChildren<{ title: string }>) { <p>@{title}</p> }\n",
        "page Home({ id }: Props & { id: string }) { <p>@{id}</p> }\n",
        "layout Frame({\n  children,\n}: PropsWithChildren<{\n  a: string\n}>) {\n  <p>@{children}</p>\n}\n",
        "record R { string s }\n",
    );
    let over = |header: &str, written: &str, params: &str| {
        props_apart(at(input, written, 0).start, header, written, params, None)
    };
    assert_parse(
        "props_with_types_after_them",
        Entry::File,
        input,
        &[
            over(
                "component Card",
                "{ title }: PropsWithChildren<{ title: string }>",
                "string title",
            ),
            over("page Home", "{ id }: Props & { id: string }", "string id"),
            over(
                "layout Frame",
                "{\n  children,\n}: PropsWithChildren<{\n  a: string\n}>",
                "Markup children",
            ),
        ],
    );
}
