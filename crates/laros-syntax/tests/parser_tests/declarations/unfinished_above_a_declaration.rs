//! A declaration still being typed above one that's whole. "A declaration below an unfinished one is
//! kept whole, with its attributes, and where something other than a value is missing, the error is
//! at the first token of what's below" (Compiler → 10. The front end → The parser → Recovery, rule
//! 3). Every header may break between any two of its words, so a word that a declaration starts with
//! is never the name or the type the line above still lacks.

use laros_diagnostics::Code;

use crate::reads_as::{assert_goes_on, outline};
use crate::{Diag, Entry, at, check, diag};

const RECORD: &str = "record R { string s }\n";

/// A declaration's words, what it lacks after them, and the nodes it has, each with its names and
/// keywords.
type Unfinished = (&'static str, &'static str, &'static [&'static str]);

/// Headers that lack the name or the type that comes next.
const NO_NAME_OR_TYPE: [Unfinished; 18] = [
    ("record", "a name", &["RECORD_DECL record"]),
    ("newtype", "a name", &["NEWTYPE_DECL newtype"]),
    ("union", "a name", &["UNION_DECL union"]),
    ("tag", "a name", &["TAG_DECL tag"]),
    ("store", "a name", &["STORE_DECL store"]),
    ("theme", "a name", &["THEME_DECL theme"]),
    ("component", "a name", &["COMPONENT_DECL component"]),
    ("page", "a name", &["PAGE_DECL page"]),
    ("layout", "a name", &["LAYOUT_DECL layout"]),
    ("interface", "a name", &["INTERFACE_DECL interface"]),
    ("collection", "a name", &["COLLECTION_DECL collection"]),
    ("cookie", "a type", &["COOKIE_DECL cookie"]),
    ("metric", "a type", &["METRIC_DECL metric"]),
    ("session", "a type", &["SESSION_DECL session"]),
    ("function", "a type", &["FUNCTION_DECL function"]),
    ("impl", "a type", &["IMPL_DECL impl"]),
    (
        "impl A for",
        "a type",
        &["IMPL_DECL impl for", "  NAME_TYPE A"],
    ),
    (
        "function T f<T>(T x) where",
        "a name",
        &[
            "FUNCTION_DECL function",
            "  NAME_TYPE T",
            "  NAME_DEF f",
            "  TYPE_PARAM_LIST < >",
            "    TYPE_PARAM",
            "      NAME_DEF T",
            "  PARAM_LIST",
            "    PARAM",
            "      NAME_TYPE T",
            "      NAME_DEF x",
            "  CLAUSE where",
        ],
    ),
];

/// Headers that have their type and lack the name after it.
const NO_NAME_AFTER_THE_TYPE: [Unfinished; 3] = [
    (
        "cookie Theme",
        "a name",
        &["COOKIE_DECL cookie", "  NAME_TYPE Theme"],
    ),
    (
        "metric Counter",
        "a name",
        &["METRIC_DECL metric", "  NAME_TYPE Counter"],
    ),
    (
        "function void",
        "a name",
        &["FUNCTION_DECL function", "  NAME_TYPE void"],
    ),
];

/// Headers that lack something else, which no declaration's word can be.
const NOTHING_A_WORD_CAN_BE: [Unfinished; 4] = [
    (
        "collection Posts",
        "`from`",
        &["COLLECTION_DECL collection", "  NAME_DEF Posts"],
    ),
    (
        "collection Posts from",
        "a content path string",
        &["COLLECTION_DECL collection from", "  NAME_DEF Posts"],
    ),
    ("test", "a test name string", &["TEST_DECL test"]),
    (
        "newtype Id",
        "`(`",
        &["NEWTYPE_DECL newtype", "  NAME_DEF Id"],
    ),
];

fn lines_of(entry: Entry, input: &str) -> Vec<String> {
    outline(&check(entry, input).root())
        .iter()
        .map(|line| line.trim_end().to_owned())
        .collect()
}

/// Asserts that `unfinished` above `below` has exactly the errors `expected`: that its nodes are
/// `nodes`, that its error nodes hold `skipped`, and that `below` has the nodes it has alone.
#[track_caller]
fn assert_above(
    entry: Entry,
    (unfinished, below): (&str, &str),
    expected: impl Fn(&str) -> Vec<Diag>,
    nodes: &[&str],
    skipped: &[&str],
) {
    let input = format!("{unfinished}\n{below}");
    let checked = check(entry, &input);
    assert_eq!(checked.diags, expected(&input), "{input:?}");

    assert_eq!(check(entry, below).diags, [], "{below:?}");
    let mut wanted = lines_of(entry, below);
    wanted.splice(1..1, nodes.iter().map(|node| format!("  {node}")));
    assert_eq!(lines_of(entry, &input), wanted, "{input:?}");

    let errors: Vec<String> = checked
        .root()
        .descendants()
        .filter(|node| node.kind() == laros_syntax::SyntaxKind::ERROR)
        .map(|node| node.text().to_string())
        .collect();
    assert_eq!(errors, skipped, "error nodes of {input:?}");
}

/// The error at `found`, the first token of the text that starts at `below`, where `item` goes.
fn missing_above(below: usize, item: &str, found: &str) -> Diag {
    diag(
        Code::S020,
        below..below + found.len(),
        found,
        &format!("expected {item}, found `{found}`"),
        &format!("Add {item} here."),
    )
}

/// Asserts that each of `headers` above `below`, whose first token is `found`, is one error there.
#[track_caller]
fn assert_one_error_at_what_is_below(headers: &[Unfinished], below: &str, found: &str) {
    for (unfinished, item, nodes) in headers {
        let error = missing_above(unfinished.len() + 1, item, found);
        assert_above(
            Entry::File,
            (unfinished, below),
            |_| vec![error.clone()],
            nodes,
            &[],
        );
    }
}

#[test]
fn a_header_with_no_name_or_type_yet_is_one_error_and_the_record_below_is_whole() {
    assert_one_error_at_what_is_below(&NO_NAME_OR_TYPE, RECORD, "record");
}

#[test]
fn a_header_with_its_type_and_no_name_yet_is_one_error_and_the_record_below_is_whole() {
    assert_one_error_at_what_is_below(&NO_NAME_AFTER_THE_TYPE, RECORD, "record");
}

#[test]
fn a_header_that_lacks_something_else_is_one_error_and_the_record_below_is_whole() {
    assert_one_error_at_what_is_below(&NOTHING_A_WORD_CAN_BE, RECORD, "record");
}

/// What stands before the word below, an attribute or an `export`, is the first token of what's
/// below, and stays with it.
#[test]
fn a_declaration_below_an_unfinished_one_keeps_its_attributes_and_its_export() {
    for (below, found) in [
        ("@title(\"a\")\npage P() { <p>a</p> }\n", "@"),
        ("@title(\"a\") @fresh(10m) page P() { <p>a</p> }\n", "@"),
        ("export record R { string s }\n", "export"),
    ] {
        assert_one_error_at_what_is_below(&NO_NAME_OR_TYPE, below, found);
        assert_one_error_at_what_is_below(&NO_NAME_AFTER_THE_TYPE, below, found);
        assert_one_error_at_what_is_below(&NOTHING_A_WORD_CAN_BE, below, found);
    }
}

/// A value starts with a type, and a type on the line below is the value's.
#[test]
fn a_value_below_an_unfinished_declaration_keeps_its_type_and_its_name() {
    for (below, found) in [
        ("string name = \"a\"\n", "string"),
        ("export string name = \"a\"\n", "export"),
        ("Post first = all()\n", "Post"),
        ("List<string> names = all()\n", "List"),
        ("Map<string, number> m = all()\n", "Map"),
    ] {
        assert_one_error_at_what_is_below(&NO_NAME_OR_TYPE, below, found);
        assert_one_error_at_what_is_below(&NO_NAME_AFTER_THE_TYPE, below, found);
        assert_one_error_at_what_is_below(&NOTHING_A_WORD_CAN_BE, below, found);
    }
}

/// `async` is a mistake of its own, so there are two.
#[test]
fn an_async_function_with_no_type_yet_is_two_errors_and_the_record_below_is_whole() {
    assert_above(
        Entry::File,
        ("async function", RECORD),
        |input| {
            vec![
                diag(
                    Code::S156,
                    0..5,
                    "async",
                    "Laros has no `async`",
                    "Write the function without it: one that waits needs no word for it, like \
                     function void load().",
                ),
                missing_above(input.len() - RECORD.len(), "a type", "record"),
            ]
        },
        &["FUNCTION_DECL function"],
        &["async"],
    );
}

/// It shares nothing, so all of its line is the mistake, and only that line.
#[test]
fn an_export_star_is_one_error_and_the_declaration_below_is_whole() {
    for below in [
        RECORD,
        "export record R { string s }\n",
        "@title(\"a\")\npage P() { <p>a</p> }\n",
    ] {
        assert_above(
            Entry::File,
            ("export *", below),
            |_| {
                vec![diag(
                    Code::S156,
                    0..8,
                    "export *",
                    "Laros has no `export *`",
                    "Write `export` where each name is declared, like export string title = \
                     \"Home\".",
                )]
            },
            &[],
            &["export *"],
        );
    }
}

/// "A reserved word used as a member name, directly after `.`" is a name, but not one that starts
/// the declaration on the next line.
#[test]
fn a_dot_with_no_name_after_it_is_one_error_and_the_declaration_below_is_whole() {
    let value: &[&str] = &[
        "VALUE_DECL =",
        "  NAME_TYPE string",
        "  NAME_DEF s",
        "  FIELD_EXPR .",
        "    PATH_EXPR a",
    ];
    let union: &[&str] = &[
        "UNION_DECL union =",
        "  NAME_DEF A",
        "  UNION_MEMBER",
        "    NAME_TYPE stripe .",
    ];
    for (unfinished, item, nodes) in [
        ("string s = a.", "a member name", value),
        ("union A = stripe.", "a type name", union),
    ] {
        for (below, found) in [
            (RECORD, "record"),
            ("export record R { string s }\n", "export"),
            ("@title(\"a\")\npage P() { <p>a</p> }\n", "@"),
            ("function void f() { g() }\n", "function"),
            ("number n = 1\n", "number"),
        ] {
            assert_one_error_at_what_is_below(&[(unfinished, item, nodes)], below, found);
        }
    }
}

/// The same between the statements of a body.
#[test]
fn a_dot_with_no_name_after_it_in_a_body_is_one_error_and_the_line_below_is_whole() {
    let field: &[&str] = &["EXPR_STMT", "  FIELD_EXPR .", "    PATH_EXPR a"];
    let call: &[&str] = &[
        "EXPR_STMT",
        "  FIELD_EXPR .",
        "    CALL_EXPR",
        "      PATH_EXPR a",
        "      ARG_LIST",
    ];
    for (unfinished, nodes) in [("a.", field), ("a().", call)] {
        for (below, found) in [
            ("number n = 1\nuse(n)\n", "number"),
            ("mut string s = \"x\"\n", "mut"),
        ] {
            let error = missing_above(unfinished.len() + 1, "a member name", found);
            assert_above(
                Entry::Body,
                (unfinished, below),
                |_| vec![error.clone()],
                nodes,
                &[],
            );
        }
    }
}

/// One lowercase word after `cookie` is its name, whatever stands below.
#[test]
fn a_cookie_of_one_lowercase_word_is_one_error_that_asks_for_its_type() {
    for below in [RECORD, "string name = \"a\"\n", "\nstring name = \"a\"\n"] {
        assert_above(
            Entry::File,
            ("cookie last", below),
            |input| {
                vec![diag(
                    Code::S103,
                    at(input, "last", 0),
                    "last",
                    "`last` has no type",
                    "Write it before the name, like `string last`.",
                )]
            },
            &["COOKIE_DECL cookie", "  NAME_DEF last"],
            &[],
        );
    }
}

#[test]
fn a_newtype_with_its_type_and_no_parentheses_is_one_error_over_it() {
    assert_above(
        Entry::File,
        ("newtype Id string", RECORD),
        |input| {
            let error = diag(
                Code::S178,
                at(input, "newtype Id string", 0),
                "newtype Id string",
                "a newtype's base type goes in parentheses",
                "Write `newtype Id(string)`.",
            );
            vec![error.safe("newtype Id(string)")]
        },
        &[
            "NEWTYPE_DECL newtype",
            "  NAME_DEF Id",
            "  NAME_TYPE string",
        ],
        &[],
    );
}

/// `<p>` on the line below a type isn't its type arguments: markup can't stand at the top level.
#[test]
fn markup_below_a_type_is_an_error_of_its_own_line() {
    assert_above(
        Entry::File,
        ("session User\n<p>a</p>", RECORD),
        |input| {
            vec![diag(
                Code::S072,
                at(input, "<", 0),
                "<",
                "a file's top level holds declarations and setup statements, so `<` can't stand here",
                "Move it into the component or function that uses it.",
            )]
        },
        &["SESSION_DECL session", "  NAME_TYPE User"],
        &["<p>a</p>"],
    );
}

/// The valid side: a name that starts no declaration, on the line below the word or the dot it
/// follows, is that word's.
#[test]
fn a_name_that_starts_no_declaration_goes_on_with_the_line_above() {
    for (first, second) in [
        ("record", "Plan { string a }"),
        ("union", "Plan = Free | Pro"),
        ("store", "Cart { mut number n = 0 }"),
        ("component", "Card(string a) { <p>a</p> }"),
        ("cookie", "string theme"),
        ("cookie Theme", "theme"),
        ("metric Counter", "visits"),
        ("function", "void f() { g() }"),
        ("function void", "f() { g() }"),
        ("function void", "f<T>(T a) { g(a) }"),
        ("function List<string>", "f<T>(T a) { g(a) }"),
        ("impl A for", "B { function void f() { } }"),
        ("a.", "use(b)"),
        ("a().", "use(b)"),
        ("string s = a.", "use(b)"),
        ("union A = stripe.", "Event | Other"),
    ] {
        assert_goes_on(Entry::File, first, second);
    }
}

/// A declaration's word is a name wherever it starts no declaration: with nothing after it, or
/// with what only a name has.
#[test]
fn a_declarations_word_that_starts_none_is_the_name_the_line_above_lacks() {
    for (first, second) in [
        ("cookie string", "page"),
        ("function void", "page() { g() }"),
        ("string s = a.", "record"),
        ("string s = a.", "record.id"),
        ("string s = a.", "page(b)"),
        ("a.", "record(b)"),
    ] {
        assert_goes_on(Entry::File, first, second);
    }
    for (first, second) in [("a.", "use(b)"), ("a().", "use(b)"), ("a.", "record(b)")] {
        assert_goes_on(Entry::Body, first, second);
    }
}
