//! "In a component, each name in it is a prop, so its advice is a parameter for each: `component
//! Card(string title = "x")`. A type that isn't written comes from the default value. Where there's
//! none, it's `Markup` for `children`, a function for a name like `onSave`, as `void onSave()`, and
//! `string` for any other" (Language specification → Declarations → The order of parts). It's the one
//! error of a parameter taken apart, so only its advice is a component's own.

use laros_diagnostics::Code;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, diag};

/// Files with `§` for a component's first parameter, or its only one.
const COMPONENTS: [&str; 5] = [
    "component Card(§) {\n  <p>a</p>\n}\nrecord R { string s }\n",
    "component Card(§, number n) { <p>@{n}</p> }\nnumber a = 1\n",
    "component Card(\n  §,\n  number n,\n) {\n  <p>@{n}</p>\n}\nnumber a = 1\n",
    "component Card(§) uses Cart { <p>a</p> }\nnumber a = 1\n",
    "component A() { <p>a</p> }\ncomponent Card(§) { <p>a</p> }",
];

/// Props taken apart, and the parameters they are in Laros.
#[rustfmt::skip]
const PROPS: [(&str, &str); 23] = [
    ("{ title }", "string title"),
    ("{title,label}", "string title, string label"),
    ("{ title = \"x\" }", "string title = \"x\""),
    ("{ title = \"x\", count = 1, }", "string title = \"x\", number count = 1"),
    ("{ count = -1, open = false }", "number count = -1, boolean open = false"),
    ("{ tags = [] }", "List<string> tags = []"),
    ("{\n  title,\n  count = 1,\n}", "string title, number count = 1"),
    ("{ title }: { title: string }", "string title"),
    ("{ title, count }: { title: string; count: number }", "string title, number count"),
    ("{ count, title }: { title: string, count: number }", "number count, string title"),
    ("{ title, note }: { title: string; note?: string }", "string title, string? note"),
    ("{ title, note }: { title: string; note: string | null }", "string title, string? note"),
    ("{ tags, open }: { tags: string[]; open: boolean }", "List<string> tags, boolean open"),
    ("{ title, count = 1 }: { title: string; count?: number }", "string title, number count = 1"),
    ("{\n  title,\n  count,\n}: {\n  title: string\n  count: number\n}", "string title, number count"),
    ("{ title, count } = {}", "string title, string count"),
    // A caller passes `title`, whatever the body calls it.
    ("{ title: heading }", "string title"),
    ("{ title: heading = \"x\" }", "string title = \"x\""),
    // Nothing in Laros takes the props that aren't named.
    ("{ title, ...rest }", "string title"),
    // "`Markup children` receives the content between the tags", and "a prop whose type returns
    // `void` is an event" (Declarations → Components, pages and layouts → Parameters).
    ("{ title, children }", "string title, Markup children"),
    ("{ title, onSave }", "string title, void onSave()"),
    ("{ title, children }: { title: string; children: React.ReactNode }", "string title, Markup children"),
    ("{ onSave }: { onSave: () => void }", "() => void onSave"),
];

/// The one error over `written`, which starts at `start`, in a component whose header is `header` up
/// to its `(`. Its message is one line, so of several lines it shows the brackets alone.
fn apart(start: usize, header: &str, written: &str, params: &str) -> Diag {
    let quoted = if written.contains('\n') {
        "{ … }"
    } else {
        written
    };
    diag(
        Code::S108,
        start..start + written.len(),
        written,
        &format!("`{quoted}` can't stand in for a parameter, which is a type and a name"),
        &format!("Write a parameter for each prop, like `{header}({params})`."),
    )
}

#[test]
fn props_taken_apart_are_one_error_that_writes_a_parameter_for_each() {
    let mut wrong = Vec::new();
    for file in COMPONENTS {
        for (written, params) in PROPS {
            wrong.extend(differs((Entry::File, file), written, "Point p", |start| {
                apart(start, "component Card", written, params)
            }));
        }
    }
    assert_none(&wrong, COMPONENTS.len() * PROPS.len());
}

/// A page takes the parts of its URL and a layout its `children`, as a component takes its props.
#[test]
fn the_props_of_a_page_or_a_layout_taken_apart_are_written_in_its_own_header() {
    let mut wrong = Vec::new();
    let files = [
        ("page Home", "page Home(§) {\n  <p>a</p>\n}\nnumber n = 1\n"),
        (
            "page Home",
            "export page Home(§) { <p>a</p> }\nnumber n = 1\n",
        ),
        (
            "layout Frame",
            "layout Frame(§) { <p>a</p> }\nnumber n = 1\n",
        ),
        (
            "layout Frame",
            "layout Frame(number n, §) { <p>a</p> }\nnumber n = 1\n",
        ),
    ];
    let props = [
        ("{ id }", "string id"),
        ("{ children }", "Markup children"),
        ("{ id = 1, children }", "number id = 1, Markup children"),
        (
            "{ children }: { children: React.ReactNode }",
            "Markup children",
        ),
    ];
    for (header, file) in files {
        for (written, params) in props {
            wrong.extend(differs((Entry::File, file), written, "Point p", |start| {
                apart(start, header, written, params)
            }));
        }
    }
    assert_none(&wrong, files.len() * props.len());
}

/// The items of a list are no props: a component's caller names each one it passes.
#[test]
fn a_list_taken_apart_in_a_component_has_the_advice_of_a_functions() {
    let mut wrong = Vec::new();
    let lists = ["[a, b]", "[a]", "[a, b]: string[]", "[a = 1, ...rest]"];
    for file in COMPONENTS {
        for written in lists {
            wrong.extend(differs((Entry::File, file), written, "Point p", |start| {
                list_apart(start, written)
            }));
        }
    }
    assert_none(&wrong, COMPONENTS.len() * lists.len());
}

fn list_apart(start: usize, written: &str) -> Diag {
    diag(
        Code::S108,
        start..start + written.len(),
        written,
        &format!("`{written}` can't stand in for a parameter, which is a type and a name"),
        "Write a type and a name, like `List<string> items`, and read its items in the body, like \
         `items[0]`.",
    )
}

/// The brackets left open end where the list does, so they are the one mistake: "one mistake gives
/// one message" (Compiler → 12. Diagnostics → What stops a flood of follow-on errors).
#[test]
fn brackets_left_open_among_a_components_parameters_are_part_of_the_one_error() {
    let mut wrong = Vec::new();
    let files = [
        "component Card(§ ) { <p>a</p> }\nnumber n = 1\n",
        "component Card(§) { <p>a</p> }\nnumber n = 1\n",
        "component Card(number a, §) {\n  <p>a</p>\n}\nnumber n = 1\n",
    ];
    let props = [
        ("{ title", "string title"),
        ("{ title, label", "string title, string label"),
        (
            "{ title = \"x\", count = 1",
            "string title = \"x\", number count = 1",
        ),
    ];
    let lists = ["[a, b", "[a"];
    for file in files {
        for (written, params) in props {
            wrong.extend(differs((Entry::File, file), written, "Point p", |start| {
                apart(start, "component Card", written, params)
            }));
        }
        for written in lists {
            wrong.extend(differs((Entry::File, file), written, "Point p", |start| {
                list_apart(start, written)
            }));
        }
    }
    assert_none(&wrong, files.len() * (props.len() + lists.len()));
}

/// The name is missing too, which is a mistake of its own at the `(`.
#[test]
fn a_component_with_no_name_whose_props_are_taken_apart_is_two_errors() {
    let input = concat!(
        "component ({ title = \"x\" }) { <p>@{title}</p> }\n",
        "component ([a, b]) { <p>@{a}</p> }\n",
        "component ({ title, ...rest }) { <p>@{title}</p> }\n",
        "component Card(string title) { <p>@{title}</p> }\n",
        "record R { string s }\n",
    );
    let no_name = |nth: usize| {
        let open = at(input, "component (", nth).end - 1;
        diag(
            Code::S020,
            open..open + 1,
            "(",
            "expected a name, found `(`",
            "Add a name here.",
        )
    };
    let start = |text: &str| at(input, text, 0).start;
    let default = "{ title = \"x\" }";
    let rest = "{ title, ...rest }";
    assert_parse(
        "nameless_components_whose_props_are_taken_apart",
        Entry::File,
        input,
        &[
            no_name(0),
            apart(
                start(default),
                "component Card",
                default,
                "string title = \"x\"",
            ),
            no_name(1),
            list_apart(start("[a, b]"), "[a, b]"),
            no_name(2),
            apart(start(rest), "component Card", rest, "string title"),
        ],
    );
}

#[test]
fn the_trees_of_props_taken_apart() {
    let input = concat!(
        "component Card({ title = \"x\", count }, number n) {\n",
        "  <p>@{title}</p>\n",
        "}\n",
        "component Open({ label ) { <p>@{label}</p> }\n",
        "record R { string s }\n",
    );
    let props = "{ title = \"x\", count }";
    let open = "{ label";
    assert_parse(
        "props_taken_apart",
        Entry::File,
        input,
        &[
            apart(
                at(input, props, 0).start,
                "component Card",
                props,
                "string title = \"x\", string count",
            ),
            apart(
                at(input, open, 0).start,
                "component Open",
                open,
                "string label",
            ),
        ],
    );
}
