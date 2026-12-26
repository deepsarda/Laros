//! The type that TypeScript writes after a value taken apart, as in `const { title }: Props = t`. It's "part
//! of the same mistake" (Language specification → Declarations → The order of parts), so the one error is at
//! the parts, and only their names count as declared. While the value isn't written yet, it's the same error.

use laros_diagnostics::{Message, messages::S108};
use laros_syntax::SyntaxKind;

use crate::around::{assert_none, differs};
use crate::correct_holes::left_open::assert_an_error;
use crate::{Diag, Entry, check, diag};

/// Where a value is declared, with `§` for the declaration.
const PLACES: [(Entry, &str); 2] = [
    (Entry::File, "§\nrecord R { string s }\n"),
    (
        Entry::File,
        "function void f() {\n  §\n  g()\n}\nrecord R { string s }\n",
    ),
];

/// The word, the parts with the names they declare, and what follows them.
const WRITTEN: [(&str, &str, &[&str], &str); 12] = [
    ("const", "{ title }", &["title"], ": Props = t"),
    (
        "const",
        "{ title, size: s }",
        &["title", "s"],
        ": { title: string; size?: number } = t",
    ),
    (
        "const",
        "{ title }",
        &["title"],
        ": {\n    title: string\n  } = t",
    ),
    (
        "let",
        "{ data }",
        &["data"],
        ": Result<{ id: string }> = await load()",
    ),
    (
        "var",
        "{ onClose }",
        &["onClose"],
        ": Props & { onClose: () => void } = t",
    ),
    (
        "const",
        "{ children }",
        &["children"],
        ": React.ComponentProps<typeof Button> = t",
    ),
    (
        "const",
        "[count, setCount]",
        &["count", "setCount"],
        ": [number, (n: number) => void] = useState(0)",
    ),
    // With no value yet.
    ("const", "{ title }", &["title"], ""),
    ("const", "{ title }", &["title"], ":"),
    ("const", "{ title }", &["title"], ": Props"),
    ("let", "{ data }", &["data"], ": Result<{ id: string }>"),
    ("const", "[a, b]", &["a", "b"], ": string[]"),
];

/// The one error of a value taken apart, over its `parts`, which start at `start`.
fn taken_apart(start: usize, parts: &str) -> Diag {
    let message: Message = if parts.starts_with('{') {
        S108::Braces {}.into()
    } else {
        S108::SquareBrackets {}.into()
    };
    diag(message, start..start + parts.len(), parts)
}

#[test]
fn a_type_after_the_parts_adds_no_error_and_no_name_to_theirs() {
    let mut wrong = Vec::new();
    for (entry, text) in PLACES {
        for (word, parts, names, behind) in WRITTEN {
            let written = format!("{word} {parts}{behind}");
            wrong.extend(differs((entry, text), &written, "number n = 1", |start| {
                taken_apart(start + word.len() + 1, parts)
            }));
            let start = text.find('§').expect("a place for the declaration");
            let input = text.replace('§', &written);
            let root = check(entry, &input).root();
            let declared: Vec<String> = root
                .descendants()
                .filter(|node| node.kind() == SyntaxKind::NAME_DEF)
                .filter(|node| {
                    (start..start + written.len()).contains(&node.text_range().start().into())
                })
                .map(|node| node.text().to_string())
                .collect();
            if declared != names {
                wrong.push(format!("{input:?}\n  declares {declared:?}"));
            }
        }
    }
    assert_none(&wrong, 2 * PLACES.len() * WRITTEN.len());
}

/// Where such a type ends can't be told, so what stands below it may be read as part of it.
#[test]
fn a_type_with_a_bracket_left_open_after_the_parts_has_an_error() {
    for line in [
        "const { title }: Props<",
        "const { title }: Props<{ title: string } = t",
        "const { title }: { title: string",
        "const { title }: { title: string = t",
        "const [a, b]",
    ] {
        for (entry, text) in PLACES {
            assert_an_error(entry, &text.replace('§', line));
        }
    }
}
