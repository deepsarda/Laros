//! "A component written as in React is one error, which stands for all of it. … What it holds is read
//! once it starts with that word, so nothing in it is a second error, and its name counts as declared"
//! (Language specification → Declarations → The order of parts). That's a function, or a `const`, `let` or
//! `var` with a lambda, whose name starts with an uppercase letter and whose body holds a tag. Which file it
//! stands in counts too, and `name_errors` has that.

use laros_diagnostics::{
    NoteId,
    messages::{S104, S106, S179},
    words::Place,
};

use crate::around::{assert_none, differs};
use crate::type_errors::no_return_type;
use crate::{Diag, Entry, assert_errors, assert_parse, at, check, diag, of_word};

/// The one error over all of `written`, a component that starts at `start`.
fn as_in_react(start: usize, written: &str) -> Diag {
    diag(S179::Component {}, start..start + written.len(), written)
}

/// The headers of a function.
const FUNCTIONS: [&str; 13] = [
    "function Card()",
    "function Card(props)",
    "function Card({ title })",
    "export function Card({ title })",
    "export default function Card({ title })",
    "async function Card({ title })",
    "export default async function Card({ title })",
    "function Card({\n  title,\n  count = 1,\n  ...rest\n})",
    "function Card({ title }: Props)",
    "function Card({ title, count }: { title: string; count?: number })",
    "function Card({ title }: { title: string }): React.ReactNode",
    "function Card(string title)",
    "export function Card<T extends Item>({ items }: Props<T>): JSX.Element",
];

/// The headers of a constant with a lambda, up to its `=>`.
const CONSTANTS: [&str; 8] = [
    "const Card = () =>",
    "const Card = ({ title }) =>",
    "let Card = ({ title }) =>",
    "var Card = ({ title }) =>",
    "export const Card = ({ title, count = 1 }) =>",
    "const Card = ({ title }: { title: string }) =>",
    "export const Card = <T extends { id: string }>({ rows }: Props<T>) =>",
    "const Card: React.FC<{ title: string; count?: number }> = ({ title, count }) =>",
];

/// A body in braces, with what React has in one.
const BLOCKS: [&str; 6] = [
    " { return <p>a</p> }",
    " {\n  return (\n    <p>a</p>\n  );\n}",
    " {\n  if (!title) return null\n  return <p>{title}</p>\n}",
    " {\n  const [open, setOpen] = useState(false);\n  return <b onClick={() => setOpen(!open)}>{open ? \"a\" : 'b'}</b>;\n}",
    " {\n  return (\n    <ul className=\"big\">\n      {/* all of them */}\n      {items.map((item) => (\n        <li key={item.id}>{item.title}</li>\n      ))}\n    </ul>\n  )\n}",
    " {\n  return <p>Don't &amp; {`a ${title}`}</p>\n}",
];

/// What a lambda has after its `=>` in place of a block.
const TAGS: [&str; 3] = [
    " <p>a</p>",
    " (\n  <p>a</p>\n)",
    " (\n  <div style={{ color: \"red\" }}>\n    <p>{title}</p>\n    <Row />\n  </div>\n)",
];

/// Files with `§` for a whole component.
const FILES: [&str; 4] = [
    "§\nrecord R { string s }\n",
    "import { a } from \"./a\"\n§\n",
    "component A() { <Card title=\"b\" /> }\n§\ncomponent B() { <Card /> }\n",
    "number n = 1\n\n§\n\nfunction void f() { g() }\n",
];

/// Asserts that each of `headers` with each of `bodies` is one error over all of it, and that the
/// declarations around it stay.
#[track_caller]
fn assert_one_error_over_all<'a>(headers: &[&str], bodies: impl Iterator<Item = &'a str> + Clone) {
    let mut wrong = Vec::new();
    let mut all = 0;
    for file in FILES {
        for header in headers {
            for body in bodies.clone() {
                let written = format!("{header}{body}");
                let right = "component Card() { <p>a</p> }";
                wrong.extend(differs((Entry::File, file), &written, right, |start| {
                    as_in_react(start, &written)
                }));
                all += 1;
            }
        }
    }
    assert_none(&wrong, all);
}

#[test]
fn a_function_that_holds_tags_is_one_error_over_all_of_it() {
    assert_one_error_over_all(&FUNCTIONS, BLOCKS.into_iter());
}

#[test]
fn a_constant_whose_lambda_holds_tags_is_one_error_over_all_of_it() {
    assert_one_error_over_all(&CONSTANTS, BLOCKS.into_iter().chain(TAGS));
}

/// Each is one node, with the name that it declares.
#[test]
fn the_trees_of_components_written_as_in_react() {
    let first = "export default function Card({ title }) {\n  return <p>{title}</p>\n}";
    let second = "const Row: React.FC<Props> = ({ label }) => <li>{label}</li>";
    let input = format!("{first}\n{second}\ncomponent Page2() {{ <Card title=\"a\" /> }}\n");
    assert_parse(
        "components_written_as_in_react",
        Entry::File,
        &input,
        &[as_in_react(0, first), as_in_react(first.len() + 1, second)],
    );
}

/// `export default Card` below its declaration shares what's declared there, so the line declares nothing.
#[test]
fn an_export_default_of_a_name_alone_is_one_error() {
    let mut wrong = Vec::new();
    let files = [
        "component Card(string title) { <p>@{title}</p> }\n§\n",
        "component Card() { <p>a</p> }\n\n§\nnumber n = 1\n",
        "§\ncomponent Card() { <p>a</p> }\n",
    ];
    let lines = ["export default Card", "export default Card;"];
    for file in files {
        for line in lines {
            wrong.extend(differs(
                (Entry::File, file),
                line,
                "number a = 1",
                |start| {
                    let words = start..start + "export default".len();
                    of_word("export default", Place::Declaration, words)
                },
            ));
        }
    }
    assert_none(&wrong, files.len() * lines.len());
}

/// `S106` at a function's name.
fn uppercase(input: &str, name: &str, right: &str) -> Diag {
    diag(
        S106::Lowercase {
            kind: NoteId::AFunction,
            right,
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
    assert_errors(
        Entry::File,
        input,
        &[
            uppercase(input, "Total", "total"),
            no_return_type(at(input, "Sum", 0).start, "Sum"),
            uppercase(input, "Below", "below"),
            uppercase(input, "Show", "show"),
        ],
    );
}

/// It gives something back, so nobody is sent to `void`.
#[test]
fn a_lowercase_function_with_no_type_that_returns_markup_gives_a_value_back() {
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
        }
    }
}

/// The quick fix swaps the two and writes nothing else, so there's none with a type that Laros writes in another
/// way.
#[test]
fn a_lowercase_function_with_a_type_of_reacts_after_it_is_one_error() {
    for (written, swapped) in [
        ("JSX.Element", Some("JSX.Element card()")),
        ("JSX.Element | null", None),
    ] {
        let input = format!("function card(): {written} {{ return <p>a</p> }}\nnumber n = 1\n");
        let after = format!(": {written}");
        let error = diag(S104::Function {}, at(&input, &after, 0), &after);
        let expected = match swapped {
            Some(swapped) => error.safe_over(at(&input, &format!("card(){after}"), 0), swapped),
            None => error,
        };
        assert_eq!(check(Entry::File, &input).diags, [expected], "{input}");
    }
}

/// The error at the name of `card`, which returns markup.
fn no_markup_type(input: &str) -> Diag {
    no_return_type(at(input, "card", 0).start, "card")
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
