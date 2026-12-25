//! "Where the props have a type by name, like `Props`, nothing is guessed, and the advice says to
//! take the types from there" (Language specification → Declarations → The order of parts): `…
//! title` stands for a prop whose type isn't known. A type that the same file declares, above or
//! below, is read, so the advice has its fields' own types.

use laros_diagnostics::Code;

use super::HAS_FIELDS;
use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The error over props taken apart. `from` is what its advice says of their types.
fn apart(start: usize, written: &str, right: &str, from: &str) -> Diag {
    diag(
        Code::S108,
        start..start + written.len(),
        written,
        &format!("`{written}` can't stand in for a parameter, which is a type and a name"),
        &format!("Write a parameter for each prop, like `component Card({right})`{from}."),
    )
}

/// The error over the header of a component as in React. `right` is the component's, and `from` is
/// what its advice says of the props' types.
fn as_in_react(start: usize, header: &str, right: &str, from: &str) -> Diag {
    diag(
        Code::S179,
        start..start + header.len(),
        header,
        "`Card` is a component, written as in React",
        &format!("Write `{right} {{ … }}`, with {from}its markup in the body and no `return`."),
    )
}

const FROM: &str = ", with its type from `Props`";
const EACH_FROM: &str = "each prop's type from `Props`, ";

/// Props whose type the file doesn't declare, and what each is in a component's list.
#[rustfmt::skip]
const UNKNOWN: [(&str, &str, &str); 8] = [
    ("{ title }", "Props", "… title"),
    ("{ title, size = 2 }", "Props", "… title, number size = 2"),
    ("{ title, label }", "Props", "… title, … label"),
    // What a name tells is no guess: a component takes its content as `Markup children`.
    ("{ title, children }", "Props", "… title, Markup children"),
    ("{ title, onSave }", "Props", "… title, void onSave()"),
    ("{ title: heading }", "Props", "… title"),
    ("{ title, ...rest }", "Props", "… title"),
    ("{ title }", "Props<string>", "… title"),
];

#[test]
fn props_whose_type_is_declared_nowhere_in_the_file_are_not_given_a_type() {
    let mut wrong = Vec::new();
    let files = [
        "component Card(§) {\n  <p>a</p>\n}\nrecord R { string title }\n",
        "component Card(§, number n) { <p>@{n}</p> }\nnumber a = 1\n",
        "import { Props } from \"./props\"\ncomponent Card(§) { <p>a</p> }\n",
    ];
    for file in files {
        for (props, ty, right) in UNKNOWN {
            for after in ["", " | null"] {
                let written = format!("{props}: {ty}{after}");
                wrong.extend(differs((Entry::File, file), &written, "Point p", |start| {
                    apart(start, &written, right, FROM)
                }));
            }
        }
    }
    assert_none(&wrong, 2 * files.len() * UNKNOWN.len());
}

#[test]
fn a_component_as_in_react_whose_props_are_declared_nowhere_in_the_file_gives_them_no_type() {
    let mut wrong = Vec::new();
    let files = [
        "§\nrecord R { string title }\n",
        "import { Props } from \"./props\"\n§\ncomponent B() { <Card title=\"b\" /> }\n",
    ];
    for file in files {
        for (props, ty, right) in UNKNOWN {
            for (header, body) in as_in_react_with(props, ty) {
                let right = format!("component Card({right})");
                wrong.extend(differs(
                    (Entry::File, file),
                    &format!("{header}{body}"),
                    "component Card(string title) { <p>a</p> }",
                    |start| as_in_react(start, &header, &right, EACH_FROM),
                ));
            }
        }
    }
    assert_none(&wrong, 5 * files.len() * UNKNOWN.len());
}

/// The headers of `Card` that take `props` of the type `ty`, each with a body.
fn as_in_react_with(props: &str, ty: &str) -> [(String, &'static str); 5] {
    [
        (
            format!("function Card({props}: {ty})"),
            " { return <p>a</p> }",
        ),
        (
            format!("function Card({props}: {ty}): JSX.Element"),
            " {\n  return (\n    <p>a</p>\n  );\n}",
        ),
        (format!("const Card = ({props}: {ty}) =>"), " <p>a</p>"),
        (
            format!("const Card: React.FC<{ty}> = ({props}) =>"),
            " (\n  <p>a</p>\n);",
        ),
        (
            format!("const Card: FC<{ty}> = ({props}) =>"),
            " { return <p>a</p> }",
        ),
    ]
}

/// A declaration of `Props`, and the error it has of its own, by its code, its text, what it says and what
/// to do.
struct Declared {
    written: &'static str,
    error: Option<(Code, &'static str, &'static str, &'static str)>,
}

const RECORD: Declared = Declared {
    written: "record Props { string title; number? count; () => void onSave; List<string> tags }",
    error: None,
};

const INTERFACE: Declared = Declared {
    written: "interface Props { title: string; count?: number; onSave: () => void; tags: string[] }",
    error: Some((
        Code::S175,
        "interface Props { title: string; count?: number; onSave: () => void; tags: string[] }",
        HAS_FIELDS,
        "Make it a `record`, for example: `record User { string name }`.",
    )),
};

const TYPE: Declared = Declared {
    written: "type Props = {\n  title: string;\n  count?: number;\n  onSave: () => void;\n  tags: string[];\n}",
    error: Some((
        Code::S156,
        "type",
        "Laros has no `type`",
        "Write a record, like record Props { … }.",
    )),
};

impl Declared {
    /// The errors of a file that has this declaration above `rest`, or below it, where `rest` has
    /// the one that `error` gives for its place.
    #[track_caller]
    fn assert_errors(&self, rest: &str, error: impl Fn(usize) -> Diag) {
        let own = |start: usize| {
            self.error
                .map(|(code, text, message, fix)| {
                    let start = start + at(self.written, text, 0).start;
                    diag(code, start..start + text.len(), text, message, fix)
                })
                .into_iter()
        };
        let above = format!("{}\n{rest}\n", self.written);
        let expected: Vec<_> = own(0).chain([error(self.written.len() + 1)]).collect();
        assert_eq!(check(Entry::File, &above).diags, expected, "{above}");
        let below = format!("{rest}\n{}\n", self.written);
        let expected: Vec<_> = [error(0)].into_iter().chain(own(rest.len() + 1)).collect();
        assert_eq!(check(Entry::File, &below).diags, expected, "{below}");
    }
}

/// Props that the declarations above have, and one that they don't, `note`.
#[rustfmt::skip]
const KNOWN: [(&str, &str, bool); 8] = [
    ("{ title }", "string title", true),
    ("{ count, title }", "number? count, string title", true),
    ("{ tags, onSave }", "List<string> tags, () => void onSave", true),
    ("{ title = \"x\", tags }", "string title = \"x\", List<string> tags", true),
    ("{ title: heading, ...rest }", "string title", true),
    ("{ title, children }", "string title, Markup children", true),
    ("{ title, note }", "string title, … note", false),
    ("{ note, size = 2 }", "… note, number size = 2", false),
];

#[test]
fn props_whose_type_the_file_declares_have_the_types_of_its_fields() {
    for declared in [RECORD, INTERFACE, TYPE] {
        for (props, right, all) in KNOWN {
            let written = format!("{props}: Props");
            let from = if all { "" } else { FROM };
            declared.assert_errors(
                &format!("component Card({written}) {{ <p>a</p> }}"),
                |start| apart(start + "component Card(".len(), &written, right, from),
            );
        }
    }
}

#[test]
fn a_component_as_in_react_whose_props_the_file_declares_has_the_types_of_its_fields() {
    for declared in [RECORD, INTERFACE, TYPE] {
        for (props, right, all) in KNOWN {
            let right = format!("component Card({right})");
            let from = if all { "" } else { EACH_FROM };
            for (header, body) in as_in_react_with(props, "Props") {
                declared.assert_errors(&format!("{header}{body}"), |start| {
                    as_in_react(start, &header, &right, from)
                });
            }
        }
    }
}

/// `any` tells no type, and neither does a type parameter that the props' own type is given.
#[test]
fn a_prop_whose_declared_type_tells_none_is_not_given_one() {
    let mut wrong = Vec::new();
    let any = "{ title, size }: { title: any; size: number }";
    let generic = "{ title, size }: Props<string>";
    let right = "… title, number size";
    let alone = "component Card(§) { <p>a</p> }\nnumber n = 1\n";
    let below = "record Props<T> { T title; number size }\ncomponent Card(§) { <p>a</p> }\n";
    for (file, written, from) in [(alone, any, ""), (below, generic, FROM)] {
        wrong.extend(differs((Entry::File, file), written, "Point p", |start| {
            apart(start, written, right, from)
        }));
    }
    let alone = "§\nnumber n = 1\n";
    let below = "record Props<T> { T title; number size }\n§\n";
    for (file, written, from) in [(alone, any, ""), (below, generic, EACH_FROM)] {
        let header = format!("function Card({written})");
        wrong.extend(differs(
            (Entry::File, file),
            &format!("{header} {{ return <p>a</p> }}"),
            "component Card(string title) { <p>a</p> }",
            |start| as_in_react(start, &header, &format!("component Card({right})"), from),
        ));
    }
    assert_none(&wrong, 4);
}

/// The one parameter that takes all the props has their type's name, and the body reads its fields.
#[test]
fn a_component_as_in_react_that_reads_its_props_by_their_fields_names_each_it_reads() {
    let file = "function Card(props: Props) { return <p>@{props.title}</p> }";
    let header = "function Card(props: Props)";
    let error = |start: usize, title: &str, from: &str| {
        diag(
            Code::S179,
            start..start + header.len(),
            header,
            "`Card` is a component, written as in React",
            &format!(
                "Write `component Card({title}) {{ … }}`, with {from}its markup in the body and no `return`, and `title` for `props.title`."
            ),
        )
    };
    let input = format!("{file}\n");
    let expected = [error(0, "… title", EACH_FROM)];
    assert_eq!(check(Entry::File, &input).diags, expected);
    let input = format!("record Props {{ string title }}\n{file}\n");
    let expected = [error(at(&input, header, 0).start, "string title", "")];
    assert_eq!(check(Entry::File, &input).diags, expected);
}

#[test]
fn the_trees_of_props_typed_by_name() {
    let input = concat!(
        "type Props = { title: string }\n",
        "function Card({ title }: Props) { return <p>@{title}</p> }\n",
        "component Row({ label }: RowProps) { <p>@{label}</p> }\n",
        "record R { string s }\n",
    );
    let header = "function Card({ title }: Props)";
    let row = "{ label }: RowProps";
    assert_parse(
        "props_typed_by_name",
        Entry::File,
        input,
        &[
            diag(
                Code::S156,
                0..4,
                "type",
                "Laros has no `type`",
                "Write a record, like record Props { … }.",
            ),
            as_in_react(
                at(input, header, 0).start,
                header,
                "component Card(string title)",
                "",
            ),
            diag(
                Code::S108,
                at(input, row, 0),
                row,
                "`{ label }: RowProps` can't stand in for a parameter, which is a type and a name",
                "Write a parameter for each prop, like `component Row(… label)`, with its type from `RowProps`.",
            ),
        ],
    );
}
