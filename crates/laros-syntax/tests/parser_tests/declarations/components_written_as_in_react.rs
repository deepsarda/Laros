//! "A component written as in React is one error over its header, whose advice is the component's
//! header in Laros, with a parameter for each prop. … Its name isn't to be renamed, it lacks no
//! return type, and its `return` before the markup is part of the same error" (Language
//! specification → Declarations → The order of parts). That's a function, or a `const`, `let` or
//! `var` with a lambda, whose name starts with an uppercase letter and whose body gives markup.

use laros_diagnostics::{
    Arg, NoteId,
    messages::{S103, S104, S106, S156, S179},
};
use laros_syntax::SyntaxKind;

use super::lists_after_export::{EXPORT_WHERE_DECLARED, REMOVE_IT};
use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The one error over `header`, which starts at `start`. `right` is the header in Laros.
fn as_in_react(start: usize, header: &str, right: &str) -> Diag {
    let name = right
        .split_once("component ")
        .and_then(|(_, rest)| rest.split(['(', '<']).next())
        .expect("a component's header");
    diag(
        S179 {
            name,
            kind: NoteId::AComponent,
            right,
            moved: "",
            rest: "",
        },
        start..start + header.len(),
        header,
    )
}

/// The headers of a function, and the component's in Laros.
#[rustfmt::skip]
const FUNCTIONS: [(&str, &str); 16] = [
    ("function Card({ title })", "component Card(string title)"),
    ("export function Card({ title })", "component Card(string title)"),
    ("export default function Card({ title })", "component Card(string title)"),
    ("async function Card({ title })", "component Card(string title)"),
    ("export default async function Card({ title })", "component Card(string title)"),
    ("function Card()", "component Card()"),
    ("function Card({ title = \"x\", count = 1, open = false })", "component Card(string title = \"x\", number count = 1, boolean open = false)"),
    ("function Card({ title, children })", "component Card(string title, Markup children)"),
    ("function Card({ title, onSave })", "component Card(string title, void onSave())"),
    ("function Card({ title, ...rest })", "component Card(string title)"),
    ("function Card({\n  title,\n  count = 1,\n})", "component Card(string title, number count = 1)"),
    ("function Card({ title, count }: { title: string; count?: number })", "component Card(string title, number? count)"),
    ("function Card(props: { title: string; count?: number })", "component Card(string title, number? count)"),
    ("function Card({ title }: { title: string }): React.ReactNode", "component Card(string title)"),
    ("function Card(string title)", "component Card(string title)"),
    ("function Card({ title, note, tags }: {\n  title: string\n  note: string | null\n  tags: string[]\n})", "component Card(string title, string? note, List<string> tags)"),
];

/// What a function's body is around its markup, which is the component's in Laros too.
const FUNCTION_BODIES: [&str; 6] = [
    " { return <p>a</p> }",
    " {\n  return <p>a</p>;\n}",
    " {\n  return (\n    <p>a</p>\n  );\n}",
    " {\n  return (\n    <div>\n      <p>a</p>\n      <Row />\n    </div>\n  )\n}",
    " {\n  number b = 1\n  return <p>@{b}</p>\n}",
    " {\n  if (c) { return null }\n  return <p>a</p>\n}",
];

/// The headers of a constant with a lambda, up to its `=>`.
#[rustfmt::skip]
const CONSTANTS: [(&str, &str); 9] = [
    ("const Card = ({ title }) =>", "component Card(string title)"),
    ("let Card = ({ title }) =>", "component Card(string title)"),
    ("var Card = ({ title }) =>", "component Card(string title)"),
    ("export const Card = ({ title }) =>", "component Card(string title)"),
    ("const Card = () =>", "component Card()"),
    ("const Card = ({ title = \"x\", count = 1 }) =>", "component Card(string title = \"x\", number count = 1)"),
    ("const Card = ({ title, count }: { title: string; count: number }) =>", "component Card(string title, number count)"),
    ("const Card = (props: { title: string }) =>", "component Card(string title)"),
    ("const Card: React.FC<{ title: string; count?: number }> = ({ title, count }) =>", "component Card(string title, number? count)"),
];

/// What follows the `=>`: markup, or a block that returns it.
const LAMBDA_BODIES: [&str; 6] = [
    " <p>a</p>",
    " (\n  <p>a</p>\n)",
    " (\n  <div>\n    <p>a</p>\n    <Row />\n  </div>\n);",
    " { return <p>a</p> }",
    " {\n  return (\n    <p>a</p>\n  );\n};",
    " {\n  number b = 1\n  return <p>@{b}</p>\n}",
];

/// Files with `§` for a whole component.
const FILES: [&str; 4] = [
    "§\nrecord R { string s }\n",
    "import { a } from \"./a\"\n§\n",
    "component A() { <Card title=\"b\" /> }\n§\ncomponent B() { <Card /> }\n",
    "number n = 1\n\n§\n\nfunction void f() { g() }\n",
];

/// Asserts that each of `headers` with each of `bodies` is one error over the header, and that the
/// declarations around it stay. The advice has "never an `export`, since no file of components, pages or
/// layouts takes one", so it has none in a server file either.
#[track_caller]
fn assert_one_error_over_the_header(headers: &[(&str, &str)], bodies: &[&str]) {
    let mut wrong = Vec::new();
    for file in FILES {
        for (header, right) in headers {
            for body in bodies {
                for entry in [Entry::File, Entry::ServerFile] {
                    wrong.extend(differs(
                        (entry, file),
                        &format!("{header}{body}"),
                        &format!("{right} {{ <p>a</p> }}"),
                        |start| as_in_react(start, header, right),
                    ));
                }
            }
        }
    }
    assert_none(&wrong, FILES.len() * headers.len() * bodies.len() * 2);
}

#[test]
fn a_function_that_returns_markup_is_one_error_over_its_header() {
    assert_one_error_over_the_header(&FUNCTIONS, &FUNCTION_BODIES);
}

#[test]
fn a_constant_whose_lambda_gives_markup_is_one_error_over_its_header() {
    assert_one_error_over_the_header(&CONSTANTS, &LAMBDA_BODIES);
}

/// `export default Card` below its declaration shares what's declared there. "An import names the file that
/// declares what it takes", so the line says nothing, and in a server file `export` goes where it's declared.
#[test]
fn an_export_default_of_a_name_alone_is_one_error_that_says_to_remove_it() {
    let mut wrong = Vec::new();
    let files = [
        "component Card(string title) { <p>@{title}</p> }\n§\n",
        "component Card() { <p>a</p> }\n\n§\nnumber n = 1\n",
        "§\ncomponent Card() { <p>a</p> }\n",
    ];
    let lines = ["export default Card", "export default Card;"];
    for file in files {
        for line in lines {
            for (entry, fix) in [
                (Entry::File, REMOVE_IT),
                (Entry::ServerFile, EXPORT_WHERE_DECLARED),
            ] {
                wrong.extend(differs((entry, file), line, "number a = 1", |start| {
                    diag(
                        S156 {
                            word: "export default",
                            fix,
                        },
                        start..start + "export default".len(),
                        "export default",
                    )
                }));
            }
        }
    }
    assert_none(&wrong, files.len() * lines.len() * 2);
}

/// Each is a component of the file, with its name and its markup, so what's below reads as usual.
#[test]
fn the_trees_of_components_written_as_in_react() {
    let input = concat!(
        "export default function Card({ title }) {\n",
        "  return (\n",
        "    <p>@{title}</p>\n",
        "  );\n",
        "}\n",
        "const Row = ({ label }) => <li>@{label}</li>\n",
        "export const List2: React.FC<{ title: string }> = ({ title }) => {\n",
        "  return <ul><Row label=@{title} /></ul>;\n",
        "};\n",
        "component Page2() { <Card title=\"a\" /> }\n",
    );
    let error = |header: &str, right: &str| as_in_react(at(input, header, 0).start, header, right);
    let checked = assert_parse(
        "components_written_as_in_react",
        Entry::File,
        input,
        &[
            error(
                "export default function Card({ title })",
                "component Card(string title)",
            ),
            error("const Row = ({ label }) =>", "component Row(string label)"),
            error(
                "export const List2: React.FC<{ title: string }> = ({ title }) =>",
                "component List2(string title)",
            ),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::COMPONENT_DECL), 4);
}

/// `S103` at the name of a function that has no type before it and returns a number.
fn returns_a_number(input: &str, name: &str) -> Diag {
    diag(
        S103 {
            name,
            what: NoteId::ReturnType,
            fix: NoteId::WriteItBeforeTheName.with([format!("function number {name}()")]),
        },
        at(input, name, 0),
        name,
    )
}

/// `S106` at a function's name.
fn uppercase(input: &str, name: &str, right: &str) -> Diag {
    diag(
        S106 {
            kind: NoteId::FunctionNames,
            fix: NoteId::RenameTo.with([Arg::from(name), Arg::from(right)]),
        },
        at(input, name, 0),
        name,
    )
}

/// It "gives markup", or it's a function like any other, whose name has the wrong first letter. Where its
/// type is missing too, that's the one error of its line, and what it tells the reader to write "is valid
/// at that place" (docs/errors.md → What a message says), so it has the name as it must be.
#[test]
fn an_uppercase_function_that_gives_no_markup_is_no_component() {
    let input = concat!(
        "function number Total() { return 1 }\n",
        "function Sum() { return 1 }\n",
        "function number Below(number a, number b) { return if (a < b) a else b }\n",
        "function void Show() { log.info(\"<p>a</p>\") }\n",
        "component A() { <p>a</p> }\n",
    );
    assert_parse(
        "uppercase_functions_that_give_no_markup",
        Entry::File,
        input,
        &[
            uppercase(input, "Total", "total"),
            Diag {
                fix: "Write it before the name, like `function number sum()`.".to_owned(),
                ..returns_a_number(input, "Sum")
            },
            uppercase(input, "Below", "below"),
            uppercase(input, "Show", "show"),
        ],
    );
}

/// What it returns tells its type, so nobody is sent to `void`. The advice for `export default` has
/// that type too, and "what the advice already writes is no error of its own".
#[test]
fn a_lowercase_function_with_no_type_that_returns_markup_is_told_markup() {
    let bodies = [
        " { return <p>a</p> }",
        " {\n  return (\n    <p>a</p>\n  );\n}",
        " {\n  number b = 1\n  return <p>@{b}</p>\n}",
    ];
    for body in bodies {
        for parameters in ["()", "(string title)"] {
            let input = format!("function card{parameters}{body}\nnumber n = 1\n");
            let expected = [no_markup_type(&input)];
            assert_eq!(check(Entry::File, &input).diags, expected, "{input}");
            let input = format!("export default {input}");
            for (entry, instead) in [
                (Entry::File, "the declaration without it, like function"),
                (Entry::ServerFile, "`export` alone, like export function"),
            ] {
                let default = diag(
                    S156 {
                        word: "export default",
                        fix: format!("Write {instead} Markup card{parameters}."),
                    },
                    0.."export default".len(),
                    "export default",
                );
                assert_eq!(check(entry, &input).diags, [default], "{entry:?}: {input}");
            }
        }
    }
}

/// A type of React's isn't one of Laros, so the advice has what it is there.
#[test]
fn a_lowercase_function_with_a_type_of_reacts_after_it_is_told_markup() {
    for (written, right) in [
        ("JSX.Element", "Markup"),
        ("React.JSX.Element", "Markup"),
        ("ReactNode", "Markup"),
        ("React.ReactNode", "Markup"),
        ("React.ReactElement", "Markup"),
        ("JSX.Element | null", "Markup?"),
    ] {
        let input = format!("function card(): {written} {{ return <p>a</p> }}\nnumber n = 1\n");
        let after = format!(": {written}");
        let expected = [diag(
            S104 {
                found: &after,
                fix: NoteId::WriteType.with([format!("function {right} card")]),
            },
            at(&input, &after, 0),
            &after,
        )];
        assert_eq!(check(Entry::File, &input).diags, expected, "{input}");
    }
}

/// `S103` at the name of `card`, which returns markup.
fn no_markup_type(input: &str) -> Diag {
    diag(
        S103 {
            name: "card",
            what: NoteId::ReturnType,
            fix: NoteId::WriteItBeforeTheName.with(["function Markup card()"]),
        },
        at(input, "card", 0),
        "card",
    )
}

/// The first letter tells a component from a value, so a lowercase name keeps the errors it has.
#[test]
fn a_lowercase_function_that_gives_markup_is_no_component() {
    let input = concat!(
        "function Markup row(string label) { return <li>@{label}</li> }\n",
        "() => Markup cell = () => <td>a</td>\n",
        "component A() { <p>a</p> }\n",
    );
    assert_parse(
        "lowercase_functions_that_give_markup",
        Entry::File,
        input,
        &[],
    );
}
