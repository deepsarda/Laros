//! A union's member that holds a function: `union Lazy = type () => string | Loaded(string text)`.
//! `UnionMember = { Attribute } ( "type" BaseType | PlainMember | CaseDecl )`, and a function's type
//! is a `BaseType` (Language specification → Types → Unions, and Writing types). So a `|` after its
//! result starts the next member, and joins no types. One in brackets is no member's, so it's
//! TypeScript's and an error there as anywhere else.

use laros_diagnostics::{
    Arg, NoteId,
    messages::{S152, S153},
};
use laros_syntax::SyntaxKind;

use crate::around::{assert_none, differs};
use crate::{Checked, Diag, Entry, assert_parse, check, diag};

/// Functions by their type, with every kind of result.
const FUNCTIONS: [&str; 16] = [
    "() => string",
    "() => number?",
    "() => List<number>",
    "() => Async<number>",
    "() => void",
    "() => () => string",
    "() => Todo",
    "() => stripe.Event",
    "() => Map<string, List<number>>",
    "() => (string)",
    "() => ((number) => void)?",
    "(string) => string",
    "(string, List<number>) => boolean",
    "(() => string) => void",
    "(() => string)",
    "((() => string)?) => Todo?",
];

/// Members of every other kind, which may stand on either side of one.
const OTHERS: [&str; 8] = [
    "Nothing",
    "Loaded(string text)",
    "number",
    "List<string>",
    "stripe.Event",
    "type Todo",
    "type (string) => string",
    "@named(\"later\") type () => number",
];

/// The text of each member in the tree.
fn members(checked: &Checked) -> Vec<String> {
    checked
        .root()
        .descendants()
        .filter(|node| node.kind() == SyntaxKind::UNION_MEMBER)
        .map(|node| node.text().to_string())
        .collect()
}

/// What's wrong with a union of the members `written`, if anything: it has an error, or its members
/// are others, or the record below it isn't one.
fn reads_otherwise(input: &str, written: &[&str]) -> Option<String> {
    let checked = check(Entry::File, input);
    let found = members(&checked);
    let is_right = checked.diags.is_empty()
        && found == written
        && checked.count(SyntaxKind::UNION_DECL) == 1
        && checked.count(SyntaxKind::RECORD_DECL) == 1;
    (!is_right).then(|| format!("{input:?}\n  {found:?}\n  {:?}", checked.diags))
}

#[test]
fn a_bar_after_a_functions_result_starts_the_next_member() {
    let mut wrong = Vec::new();
    for function in FUNCTIONS {
        let function = format!("type {function}");
        for other in OTHERS {
            for written in [
                vec![function.as_str()],
                vec![&function, other],
                vec![other, &function],
                vec![other, &function, "Gone"],
                vec![&function, &function],
            ] {
                let line = written.join(" | ");
                let lines = written.join("\n  | ");
                for input in [
                    format!("union Lazy = {line}\nrecord R {{ string s }}\n"),
                    format!("export union Lazy<T> = | {line}\nrecord R {{ string s }}\n"),
                    format!("union Lazy =\n  | {lines}\nrecord R {{ string s }}\n"),
                    format!("record R {{ string s }}\nunion Lazy = {line}"),
                ] {
                    wrong.extend(reads_otherwise(&input, &written));
                }
            }
        }
    }
    assert_none(&wrong, FUNCTIONS.len() * OTHERS.len() * 5 * 4);
}

/// Each name after the first `|` is a member of its own: a type, or a case of the union's.
#[test]
fn a_function_with_several_members_after_it_leaves_each_of_them_whole() {
    let input = concat!(
        "union Lazy = type () => string | number | Nothing\n",
        "union Loader =\n",
        "  | type () => Async<number>\n",
        "  | type (string) => string\n",
        "  | Loaded(string text)\n",
        "union Named = @named(\"text\") type () => number? | Closed\n",
        "record R { string s }\n",
    );
    let checked = assert_parse("unions_of_function_types", Entry::File, input, &[]);
    assert_eq!(
        members(&checked),
        [
            "type () => string",
            "number",
            "Nothing",
            "type () => Async<number>",
            "type (string) => string",
            "Loaded(string text)",
            "@named(\"text\") type () => number?",
            "Closed",
        ]
    );
}

/// Types joined with a `|` where one goes, at `start`: the error is over `whole`, and `right` is what
/// to write there once `Value` is declared.
fn joined(start: usize, whole: &str, right: &str) -> Diag {
    diag(
        S153 {
            found: "string | number",
            why: NoteId::PipesJoinTypesInUnions,
            fix: NoteId::DeclareItLike
                .with([Arg::from("union Value = string | number"), Arg::from(right)]),
        },
        start..start + whole.len(),
        whole,
    )
}

/// In the brackets of a type, and in a case's own fields, a `|` starts no member of the union, and
/// outside a union it joins types after a function's result too.
#[test]
fn a_bar_that_starts_no_member_is_still_an_error_over_the_types_it_joins() {
    let mut wrong = Vec::new();
    let places = [
        "union Lazy = type () => List<§> | Nothing\nrecord R { string s }\n",
        "union Lazy = type (§) => string | Nothing\nrecord R { string s }\n",
        "union Lazy = type (string, §) => string | Nothing\nrecord R { string s }\n",
        "union Lazy = type () => (§) | Nothing\nrecord R { string s }\n",
        "union Lazy = type () => () => List<§> | Nothing\nrecord R { string s }\n",
        "union Lazy =\n  | Nothing\n  | type () => Map<string, §>\n  | number\nrecord R { string s }\n",
        "union Lazy = Nothing(() => § f) | Gone\nrecord R { string s }\n",
        "union Lazy = type () => string | Nothing(number n, () => § f)\nrecord R { string s }\n",
        "function void g(() => § f) { h() }\nrecord R { string s }\n",
        "function () => § g() { return h }\nrecord R { string s }\n",
        "record Row { () => § f; string s }\nnumber n = 1\n",
        "newtype N(() => §)\nnumber n = 1\n",
    ];
    for text in places {
        wrong.extend(differs(
            (Entry::File, text),
            "string | number",
            "Value",
            |start| joined(start, "string | number", "Value"),
        ));
    }
    assert_none(&wrong, places.len());
}

/// "The declaration written as in another language" is the one mistake, and its types are part of it.
#[test]
fn a_newtype_of_a_function_whose_result_joins_types_is_one_error_over_all_of_it() {
    let input = "newtype N = () => string | number\nrecord R { string s }\n";
    assert_parse(
        "newtype_of_a_function_whose_result_joins_types",
        Entry::File,
        input,
        &[joined(
            0,
            "newtype N = () => string | number",
            "newtype N(() => Value)",
        )],
    );
}

/// `string[]` is TypeScript's wherever it stands, and ends before the `|` that starts a member.
#[test]
fn a_list_with_brackets_in_a_function_type_is_one_error_and_every_member_stays() {
    let mut wrong = Vec::new();
    let unions = [
        "union Lazy = type () => § | Nothing\nrecord R { string s }\n",
        "union Lazy = type (§) => string | Nothing\nrecord R { string s }\n",
        "union Lazy =\n  | number\n  | type () => §\n  | Loaded(string text)\nrecord R { string s }\n",
        "union Lazy = type () => () => § | Nothing\nrecord R { string s }\n",
        "union Lazy = type § | Nothing\nrecord R { string s }\n",
        "union Lazy = Nothing | type § | type () => string\nrecord R { string s }\n",
        "union Lazy = type () => § | type () => string\nrecord R { string s }\n",
        "union Lazy = type () => § | type User\nrecord R { string s }\n",
        "union Lazy = type () => § | @named(\"a\") type User\nrecord R { string s }\n",
    ];
    for text in unions {
        wrong.extend(differs(
            (Entry::File, text),
            "string[]",
            "List<string>",
            |start| {
                diag(
                    S152 {
                        found: "string[]",
                        fix: NoteId::WriteType.with(["List<string>"]),
                    },
                    start..start + "string[]".len(),
                    "string[]",
                )
            },
        ));
    }
    assert_none(&wrong, unions.len());
}
