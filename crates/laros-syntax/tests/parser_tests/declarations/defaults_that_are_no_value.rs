//! A default of `null`, `undefined`, `nil` or `None`: TypeScript, Kotlin, Python and others let a value
//! of any type be left out so, while in Laros "only a nullable type accepts `null`", and "there's no
//! `undefined`" (Language specification → Types → Nullable types, rules 1 and 4). So the advice for such
//! a parameter or field is `string? a = null`, with a single `?` whatever the type says already, since
//! `string??` is an error (rule 2). "What the advice already writes is no error of its own"
//! (Declarations, below its table of declarations written as in TypeScript).

use laros_diagnostics::{
    Arg, NoteId,
    messages::{S104, S156},
};

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// A name and its type, and Laros's type for one that may be missing.
const NULLABLE: [(&str, &str); 14] = [
    ("a: string", "string?"),
    ("a?: string", "string?"),
    ("a: string?", "string?"),
    ("a: string | null", "string?"),
    ("a: string | undefined", "string?"),
    ("a: null | string", "string?"),
    ("a: string | null | undefined", "string?"),
    ("a: String?", "string?"),
    ("a: int", "number?"),
    ("a: bool", "boolean?"),
    ("a: string[]", "List<string>?"),
    ("a: Map<string, User> | null", "Map<string, User>?"),
    ("a: () => void", "(() => void)?"),
    ("a: React.ReactNode", "Markup?"),
];

/// As in Python, whose `None` Laros reads as a name, so the advice has the `null` too.
const OF_PYTHON: [(&str, &str); 12] = [
    ("a: str", "string?"),
    ("a: int", "number?"),
    ("a: bool", "boolean?"),
    ("a: Optional[str]", "string?"),
    ("a: Optional[User]", "User?"),
    ("a: str | None", "string?"),
    ("a: None | str", "string?"),
    ("a: User | None", "User?"),
    ("a: str?", "string?"),
    // None of Laros's own types for several values has cases.
    ("a: List<User>", "List<User>?"),
    ("a: Map<string, User>", "Map<string, User>?"),
    ("a: Set<User>?", "Set<User>?"),
];

/// Where a parameter or a field may have a default.
const PLACES: [(Entry, &str); 12] = [
    (
        Entry::File,
        "function void f(§) { g() }\nrecord Below { string s }\n",
    ),
    (
        Entry::File,
        "function void f(number n, §, string s = \"b\") { g() }\nrecord Below { string s }\n",
    ),
    (
        Entry::File,
        "record R { string s }\nimpl R {\n  function void f(§) { g() }\n}\n",
    ),
    (
        Entry::File,
        "interface I {\n  function void f(§)\n}\nnumber n = 1\n",
    ),
    (
        Entry::File,
        "component A(§) { <p>a</p> }\nrecord Below { string s }\n",
    ),
    (
        Entry::File,
        "component A(\n  string s,\n  §,\n) { <p>a</p> }\n",
    ),
    (Entry::File, "page A(§) { <p>a</p> }\n"),
    (Entry::File, "record R { § }\nrecord Below { string s }\n"),
    (
        Entry::File,
        "record R {\n  string s\n  §\n  number n = 1\n}\n",
    ),
    (Entry::File, "§\nrecord Below { string s }\n"),
    (Entry::Body, "§\nx = 1\n"),
    (Entry::File, "component A() {\n  §\n  <p>a</p>\n}\n"),
];

/// The error over a type after its name, whose advice is `right`.
fn in_typescripts_order(start: usize, written: &str, right: &str) -> Diag {
    diag(
        S104 {
            found: written,
            fix: NoteId::WriteType.with([right]),
        },
        start..start + written.len(),
        written,
    )
}

/// The `= null` behind it is Laros's already, and an `undefined` there has the error of its name.
#[test]
fn a_type_after_a_name_with_a_default_of_null_is_told_as_nullable() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for (written, ty) in NULLABLE {
            for none in ["null", "undefined"] {
                let right = format!("{ty} a");
                let whole = format!("{written} = {none}");
                wrong.extend(differs(
                    place,
                    &whole,
                    &format!("{right} = null"),
                    |start| in_typescripts_order(start, written, &right),
                ));
            }
        }
    }
    assert_none(&wrong, 2 * PLACES.len() * NULLABLE.len());
}

#[test]
fn a_type_after_a_name_with_a_default_of_none_is_told_with_a_null() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for (written, ty) in OF_PYTHON {
            let right = format!("{ty} a = null");
            let whole = format!("{written} = None");
            wrong.extend(differs(place, &whole, &right, |start| {
                in_typescripts_order(start, written, &right)
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * OF_PYTHON.len());
}

/// `None` may be a case of the program's own: `union Choice = None | Some`. So with a type of the
/// program's that says nothing of a missing value, it stays what it is. A default that is a value leaves
/// the type as it's written, too.
#[test]
fn a_default_that_may_be_a_value_makes_no_type_nullable() {
    let mut wrong = Vec::new();
    let rows = [
        ("a: Choice", "None", "Choice a"),
        ("a: string", "\"b\"", "string a"),
        ("a: int", "1", "number a"),
        ("a: string", "none", "string a"),
        ("a: string | null", "\"b\"", "string? a"),
        ("a: string[]", "[]", "List<string> a"),
    ];
    for place in PLACES {
        for (written, value, right) in rows {
            let whole = format!("{written} = {value}");
            wrong.extend(differs(
                place,
                &whole,
                &format!("{right} = {value}"),
                |start| in_typescripts_order(start, written, right),
            ));
        }
    }
    assert_none(&wrong, PLACES.len() * rows.len());
}

/// Where the file declares a `None` or imports one, it's that one, whatever the type before it.
#[test]
fn a_none_of_the_files_own_is_no_missing_value() {
    let owns = [
        "union Choice = None | Some",
        "record None { string s }",
        "import { None } from \"./b\"",
    ];
    let mut wrong = Vec::new();
    for own in owns {
        let field = format!("{own}\nrecord R {{ § }}\n");
        let param = format!("{own}\nfunction void f(§) {{ g() }}\n");
        for place in [&field, &param] {
            for (ty, laros) in [("str", "string"), ("Choice", "Choice"), ("int", "number")] {
                let written = format!("a: {ty}");
                let right = format!("{laros} a");
                wrong.extend(differs(
                    (Entry::File, place),
                    &format!("{written} = None"),
                    &format!("{right} = None"),
                    |start| in_typescripts_order(start, &written, &right),
                ));
            }
        }
    }
    assert_none(&wrong, 6 * owns.len());
}

/// A function of another language, its words, and the header it has in Laros.
const FUNCTIONS: [(&str, &str, &str); 22] = [
    (
        "const f = (a: string = null) => { return a }",
        "const",
        "string? f(string? a = null)",
    ),
    (
        "const f = (a: string = undefined) => a",
        "const",
        "string? f(string? a = null)",
    ),
    (
        "const f = (a: string | null = null) => a",
        "const",
        "string? f(string? a = null)",
    ),
    (
        "const f = (a: string | undefined = undefined) => a",
        "const",
        "string? f(string? a = null)",
    ),
    (
        "const f = (a?: string = null) => a",
        "const",
        "string? f(string? a = null)",
    ),
    ("const f = (a = null) => a", "const", "…? f(…? a = null)"),
    (
        "const f = (a: () => void = null) => { g() }",
        "const",
        "void f((() => void)? a = null)",
    ),
    (
        "const f = (a: string = \"b\") => a",
        "const",
        "string f(string a = \"b\")",
    ),
    (
        "const f = (a: string[] = null, b: int = 1) => a",
        "const",
        "List<string>? f(List<string>? a = null, number b = 1)",
    ),
    (
        "const f = async (a: string = undefined) => a",
        "const",
        "string? f(string? a = null)",
    ),
    (
        "const f = function (a: string = null) { return a }",
        "const",
        "string? f(string? a = null)",
    ),
    (
        "let f = (a: string = null) => a",
        "let",
        "string? f(string? a = null)",
    ),
    (
        "func f(a: String? = nil) { return a }",
        "func",
        "string? f(string? a = null)",
    ),
    (
        "func f(a: String? = nil) -> String? { return a }",
        "func",
        "string? f(string? a = null)",
    ),
    (
        "fun f(a: String? = null) { return a }",
        "fun",
        "string? f(string? a = null)",
    ),
    (
        "fun f(a: String = null, b: Int = 1) { }",
        "fun",
        "void f(string? a = null, number b = 1)",
    ),
    (
        "def f(a: str = None) { return a }",
        "def",
        "string? f(string? a = null)",
    ),
    (
        "def f(a: Optional[str] = None) -> str { return a }",
        "def",
        "string f(string? a = null)",
    ),
    (
        "def f(a: str | None = None) -> str | None { return a }",
        "def",
        "string? f(string? a = null)",
    ),
    (
        "async def f(a: str = None) { return a }",
        "async def",
        "string? f(string? a = null)",
    ),
    (
        "def f(a: int, b: str = None, c: User | None = None) { }",
        "def",
        "void f(number a, string? b = null, User? c = null)",
    ),
    ("def f(a = None) { return a }", "def", "… f(…? a = null)"),
];

#[test]
fn a_function_of_another_language_has_nullable_parameters_in_its_header() {
    let places = [
        "§\nrecord Below { string s }\n",
        "number n = 1\n\n§\n\nfunction void g() { h() }\n",
        "record R { string s }\nimpl R {\n  §\n  function void g() { h() }\n}\n",
    ];
    let mut wrong = Vec::new();
    for place in places {
        for (written, word, header) in FUNCTIONS {
            if place.contains("impl") && matches!(word, "const" | "let") {
                continue; // A value isn't a member.
            }
            let right = "function void other() { h() }";
            wrong.extend(differs((Entry::File, place), written, right, |start| {
                diag(
                    S156 {
                        word,
                        fix: NoteId::WriteOneLike.with([
                            Arg::from(NoteId::AFunction),
                            Arg::from(format!("function {header} {{ … }}")),
                        ]),
                    },
                    start..start + word.len(),
                    word,
                )
            }));
        }
    }
    assert_none(&wrong, places.len() * FUNCTIONS.len());
}

/// A constant or a variable of another language, its word, and what it is in Laros.
const VALUES: [(&str, &str, &str); 10] = [
    ("const a: string = null", "const", "string? a = null"),
    ("const a: string = undefined", "const", "string? a = null"),
    ("const a: string | null = null", "const", "string? a = null"),
    ("let a: string = null", "let", "mut string? a = null"),
    (
        "let a: string | undefined = undefined",
        "let",
        "mut string? a = null",
    ),
    ("var a: String? = nil", "var", "mut string? a = null"),
    ("var a: Int? = null", "var", "mut number? a = null"),
    ("let a: str = None", "let", "mut string? a = null"),
    ("let a: Optional[str] = None", "let", "mut string? a = null"),
    ("const a: string = \"b\"", "const", "string a = \"b\""),
];

#[test]
fn a_variable_of_another_language_that_holds_nothing_is_nullable() {
    let places = [
        (Entry::Body, "§\nx = 1\n"),
        (
            Entry::File,
            "function void f() {\n  §\n  g(a)\n}\nrecord Below { string s }\n",
        ),
        (Entry::File, "component A() {\n  §\n  <p>@{a}</p>\n}\n"),
    ];
    let mut wrong = Vec::new();
    for place in places {
        for (written, word, right) in VALUES {
            wrong.extend(differs(place, written, right, |start| {
                diag(
                    S156 {
                        word,
                        fix: NoteId::WriteOneLike
                            .with([Arg::from(NoteId::AType), Arg::from(right)]),
                    },
                    start..start + word.len(),
                    word,
                )
            }));
        }
    }
    assert_none(&wrong, places.len() * VALUES.len());
}

/// The fields of a class and of a dataclass, whose `:` starts a block in Python, each on its line.
#[test]
fn the_trees_of_python_functions_and_fields_with_a_default_of_none() {
    let input = concat!(
        "async def load(a: str = None):\n",
        "    return a\n",
        "record R {\n",
        "  name: str = None\n",
        "  User? owner = null\n",
        "}\n",
        "title: Optional[str] = None\n",
    );
    let order = |written: &str, right: &str| {
        in_typescripts_order(at(input, written, 0).start, written, right)
    };
    assert_parse(
        "python_defaults_of_none",
        Entry::File,
        input,
        &[
            diag(
                S156 {
                    word: "async def",
                    fix: NoteId::WriteOneLike.with([
                        Arg::from(NoteId::AFunction),
                        Arg::from("function … load(string? a = null) { … }"),
                    ]),
                },
                at(input, "async def", 0),
                "async def",
            ),
            order("name: str", "string? name = null"),
            order("title: Optional[str]", "string? title = null"),
        ],
    );
}

/// Each field of a class is told as anywhere else, below the one error of the class.
#[test]
fn each_field_of_a_python_class_that_holds_none_is_told_in_laros() {
    let fields = [
        ("name: str", "string? name = null"),
        ("note: Optional[str]", "string? note = null"),
        ("owner: User | None", "User? owner = null"),
    ];
    for (above, header) in [
        ("", "class A:"),
        ("", "class A(BaseModel):"),
        ("@dataclass\n", "class A:"),
    ] {
        let mut input = format!("{above}{header}\n    \"\"\"What it is.\"\"\"\n");
        let mut expected = vec![diag(
            S156 {
                word: "class",
                fix: NoteId::WriteOneLike.with([
                    Arg::from(NoteId::ARecord),
                    Arg::from("record A { … } for its data, and impl A { … } for its methods"),
                ]),
            },
            above.len()..above.len() + "class".len(),
            "class",
        )];
        for (written, right) in fields {
            input.push_str("    ");
            expected.push(in_typescripts_order(input.len(), written, right));
            input.push_str(&format!("{written} = None\n"));
        }
        assert_eq!(check(Entry::File, &input).diags, expected, "{input:?}");
    }
}

/// The same in Laros, with every type that may be missing, in each place.
#[test]
fn a_nullable_type_with_a_default_of_null_has_no_error() {
    let types = NULLABLE.map(|(_, ty)| ty);
    for (entry, place) in PLACES {
        for ty in types
            .into_iter()
            .chain(["User?", "ui.Todo?", "((number) => string?)?"])
        {
            for value in ["null", "b", "if (b) null else c"] {
                let input = place.replace('§', &format!("{ty} a = {value}"));
                assert_eq!(check(entry, &input).diags, [], "{input:?}");
            }
        }
        for whole in [
            "Choice a = None",
            "Choice? a = None",
            "number a = undefined2",
            "string a = nil",
        ] {
            let input = place.replace('§', whole);
            assert_eq!(check(entry, &input).diags, [], "{input:?}");
        }
    }
}
