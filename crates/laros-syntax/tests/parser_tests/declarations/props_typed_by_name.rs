//! "Where the props have a type by name, like `Props`, nothing is guessed, and the advice says to
//! take the types from there" (Language specification → Declarations → The order of parts): `…
//! title` stands for a prop whose type isn't known. A type that the same file declares, above or
//! below, is read, so the advice has its fields' own types.

use laros_diagnostics::{
    Arg, Message, NoteId,
    messages::{S108, S156, S175, S179},
};

use super::a_parameter_for_each;
use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The error over props taken apart. `from` is the type that its advice says theirs are in.
fn apart(start: usize, written: &str, right: &str, from: Option<&str>) -> Diag {
    diag(
        S108::Parameter {
            found: written,
            fix: a_parameter_for_each(&format!("component Card({right})"), from),
        },
        start..start + written.len(),
        written,
    )
}

/// The error over the header of a component as in React. `right` is the component's, and `from` is
/// what its advice says of the props' types.
fn as_in_react(start: usize, header: &str, right: &str, from: impl Into<Arg>) -> Diag {
    diag(
        S179 {
            name: "Card",
            kind: NoteId::AComponent,
            right,
            moved: from,
            rest: "",
        },
        start..start + header.len(),
        header,
    )
}

const FROM: Option<&str> = Some("Props");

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
                    |start| {
                        as_in_react(start, &header, &right, NoteId::EachTypeFrom.with(["Props"]))
                    },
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

/// A declaration of `Props`, and the error it has of its own: what it says, and its text.
struct Declared {
    written: &'static str,
    error: Option<(Says, &'static str)>,
}

type Says = fn() -> Message;

const RECORD: Declared = Declared {
    written: "record Props { string title; number? count; () => void onSave; List<string> tags }",
    error: None,
};

const INTERFACE: Declared = Declared {
    written: "interface Props { title: string; count?: number; onSave: () => void; tags: string[] }",
    error: Some((
        || {
            S175 {
                fix: NoteId::MakeItARecord,
            }
            .into()
        },
        "interface Props { title: string; count?: number; onSave: () => void; tags: string[] }",
    )),
};

const TYPE: Declared = Declared {
    written: "type Props = {\n  title: string;\n  count?: number;\n  onSave: () => void;\n  tags: string[];\n}",
    error: Some((
        || {
            let record = Arg::from("record Props { … }");
            let fix = NoteId::WriteOneLike.with([NoteId::ARecord.into(), record]);
            S156 { word: "type", fix }.into()
        },
        "type",
    )),
};

impl Declared {
    /// The errors of a file that has this declaration above `rest`, or below it, where `rest` has
    /// the one that `error` gives for its place.
    #[track_caller]
    fn assert_errors(&self, rest: &str, error: impl Fn(usize) -> Diag) {
        let own = |start: usize| {
            self.error
                .map(|(message, text)| {
                    let start = start + at(self.written, text, 0).start;
                    diag(message(), start..start + text.len(), text)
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
            let from = if all { None } else { FROM };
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
            let from = if all {
                Arg::from("")
            } else {
                NoteId::EachTypeFrom.with(["Props"])
            };
            for (header, body) in as_in_react_with(props, "Props") {
                declared.assert_errors(&format!("{header}{body}"), |start| {
                    as_in_react(start, &header, &right, from.clone())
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
    for (file, written, from) in [(alone, any, None), (below, generic, FROM)] {
        wrong.extend(differs((Entry::File, file), written, "Point p", |start| {
            apart(start, written, right, from)
        }));
    }
    let alone = "§\nnumber n = 1\n";
    let below = "record Props<T> { T title; number size }\n§\n";
    for (file, written, from) in [
        (alone, any, Arg::from("")),
        (below, generic, NoteId::EachTypeFrom.with(["Props"])),
    ] {
        let header = format!("function Card({written})");
        wrong.extend(differs(
            (Entry::File, file),
            &format!("{header} {{ return <p>a</p> }}"),
            "component Card(string title) { <p>a</p> }",
            |start| {
                as_in_react(
                    start,
                    &header,
                    &format!("component Card({right})"),
                    from.clone(),
                )
            },
        ));
    }
    assert_none(&wrong, 4);
}

/// The one parameter that takes all the props has their type's name, and the body reads its fields.
#[test]
fn a_component_as_in_react_that_reads_its_props_by_their_fields_names_each_it_reads() {
    let file = "function Card(props: Props) { return <p>@{props.title}</p> }";
    let header = "function Card(props: Props)";
    let error = |start: usize, title: &str, from: Arg| {
        diag(
            S179 {
                name: "Card",
                kind: NoteId::AComponent,
                right: format!("component Card({title})"),
                moved: from,
                rest: NoteId::AndThePropAlone.with(["title", "props"]),
            },
            start..start + header.len(),
            header,
        )
    };
    let input = format!("{file}\n");
    let expected = [error(0, "… title", NoteId::EachTypeFrom.with(["Props"]))];
    assert_eq!(check(Entry::File, &input).diags, expected);
    let input = format!("record Props {{ string title }}\n{file}\n");
    let expected = [error(
        at(&input, header, 0).start,
        "string title",
        Arg::from(""),
    )];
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
                S156 {
                    word: "type",
                    fix: NoteId::WriteOneLike
                        .with([Arg::from(NoteId::ARecord), Arg::from("record Props { … }")]),
                },
                0..4,
                "type",
            ),
            as_in_react(
                at(input, header, 0).start,
                header,
                "component Card(string title)",
                "",
            ),
            diag(
                S108::Parameter {
                    found: "{ label }: RowProps",
                    fix: NoteId::WriteAParameterForEachWithTypesFrom
                        .with(["component Row(… label)", "RowProps"]),
                },
                at(input, row, 0),
                row,
            ),
        ],
    );
}
