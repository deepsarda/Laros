//! A type as TypeScript writes it, `string[]` or `string | null`, is one error over the type that
//! writes it as Laros does, wherever a type goes, and the name after it stays (Language
//! specification → Types → Writing types). A value's own type is in
//! `declarations_of_other_languages`.

use laros_diagnostics::{
    Arg, NoteId,
    messages::{S104, S105, S152, S156},
};
use laros_syntax::{SyntaxKind, SyntaxNode};

use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The error over the `nth` `written` of the input, with the type to write.
fn typescript(input: &str, written: &str, nth: usize, right: &str) -> Diag {
    diag(
        S152 {
            found: written,
            fix: NoteId::WriteType.with([right]),
        },
        at(input, written, nth),
        written,
    )
}

/// The error over `written`, a `name: type`.
fn type_after(input: &str, written: &str, right: &str) -> Diag {
    diag(
        S104 {
            found: written,
            fix: NoteId::WriteType.with([right]),
        },
        at(input, written, 0),
        written,
    )
}

/// The error at the `nth` `const`, whose fix writes the type and the name after it.
fn no_const(input: &str, nth: usize, right: &str) -> Diag {
    diag(
        S156 {
            word: "const",
            fix: NoteId::WriteOneLike.with([Arg::from(NoteId::AType), Arg::from(right)]),
        },
        at(input, "const", nth),
        "const",
    )
}

#[test]
fn a_parameters_type_is_one_error() {
    let input = concat!(
        "function void a(string[] a, number n) { }\n",
        "function void b(boolean | null a,\n  List<number[]> b) { }\n",
        "function void c(Date[][] a,\n  User[]? b,\n  Row? [] c) { }\n",
        "function void d(void done(Item[] a, number b)) { }\n",
        "function void e(Id[] a = [], number? b = null) { }\n",
        "component C(Post[] a) { <p>a</p> }\n",
    );
    assert_parse(
        "typescript_types_of_parameters",
        Entry::File,
        input,
        &[
            typescript(input, "string[]", 0, "List<string>"),
            typescript(input, "boolean | null", 0, "boolean?"),
            typescript(input, "number[]", 0, "List<number>"),
            // Laros has no `Date` either, so writing it in the list would be the next error.
            diag(
                S152 {
                    found: "Date[][]",
                    fix: NoteId::WriteAndUse.with([
                        Arg::from("List<List<…>>"),
                        Arg::from("Date"),
                        Arg::from(NoteId::UseTime),
                    ]),
                },
                at(input, "Date[][]", 0),
                "Date[][]",
            ),
            typescript(input, "User[]?", 0, "List<User>?"),
            typescript(input, "Row? []", 0, "List<Row?>"),
            typescript(input, "Item[]", 0, "List<Item>"),
            typescript(input, "Id[]", 0, "List<Id>"),
            typescript(input, "Post[]", 0, "List<Post>"),
        ],
    );
}

#[test]
fn a_fields_type_is_one_error() {
    let input = concat!(
        "record R { string[] a;\n  number | null b; string ok }\n",
        "union U = One(User[] a, number b) |\n  Two(Row | null c)\n",
        "tag T(Item[] a, number b)\n",
        "collection P from \"x/*.md\" { Post[] a; number b }\n",
        "config { env { Id[] a; string b } }\n",
    );
    assert_parse(
        "typescript_types_of_fields",
        Entry::File,
        input,
        &[
            typescript(input, "string[]", 0, "List<string>"),
            typescript(input, "number | null", 0, "number?"),
            typescript(input, "User[]", 0, "List<User>"),
            typescript(input, "Row | null", 0, "Row?"),
            typescript(input, "Item[]", 0, "List<Item>"),
            typescript(input, "Post[]", 0, "List<Post>"),
            // A list has no text form, so it's no type of a variable.
            diag(
                S152 {
                    found: "Id[]",
                    fix: NoteId::WriteTypeWithTextForm.with(["string"]),
                },
                at(input, "Id[]", 0),
                "Id[]",
            ),
        ],
    );
}

#[test]
fn a_return_type_or_the_type_a_declaration_names_is_one_error() {
    let input = concat!(
        "function string[] a() { return [] }\n",
        "function number | null b() { return null }\n",
        "interface N { function User[] c() }\n",
        "function List<string> d() { return [] }\n",
        "newtype Ids(Id[])\n",
    );
    assert_parse(
        "typescript_types_a_function_returns",
        Entry::File,
        input,
        &[
            typescript(input, "string[]", 0, "List<string>"),
            typescript(input, "number | null", 0, "number?"),
            typescript(input, "User[]", 0, "List<User>"),
            typescript(input, "Id[]", 0, "List<Id>"),
        ],
    );
}

/// The type after the name is the mistake, and its own form is written right in the same fix.
#[test]
fn a_type_after_its_name_is_one_error_whatever_its_form() {
    let input = concat!(
        "function void a(b: string[],\n  c: string | null,\n  d?: number) { }\n",
        "record R { e: User[];\n  g: number | null; string ok }\n",
    );
    assert_parse(
        "typescript_types_after_their_names",
        Entry::File,
        input,
        &[
            type_after(input, "b: string[]", "List<string> b"),
            type_after(input, "c: string | null", "string? c"),
            type_after(input, "d?: number", "number? d"),
            type_after(input, "e: User[]", "List<User> e"),
            type_after(input, "g: number | null", "number? g"),
        ],
    );
}

#[test]
fn the_type_of_a_loops_variable_is_one_error() {
    let input = "for (string[] row of rows) {\n  save(row)\n}\n";
    assert_parse(
        "typescript_type_of_a_loops_variable",
        Entry::Body,
        input,
        &[typescript(input, "string[]", 0, "List<string>")],
    );
}

#[test]
fn a_lambda_parameters_type_is_one_error() {
    let input = concat!(
        "rows.map((string[] a) => a)\n",
        "rows.map((User | null b, number c) => b)\n",
        "rows.map((List<string> a) => a)\n",
    );
    assert_parse(
        "typescript_types_of_lambda_parameters",
        Entry::Body,
        input,
        &[
            typescript(input, "string[]", 0, "List<string>"),
            typescript(input, "User | null", 0, "User?"),
        ],
    );
}

/// "A type's name from another language gets Laros's own name for it", like `number` for `int` and
/// `List<T>` for `Array<T>` (Declarations → Scope). A fix that wrote the name as it stands would
/// only lead to the next error.
#[test]
fn the_fix_never_writes_another_languages_name_for_a_type() {
    let input = concat!(
        "function void f(int[] a,\n  b: int,\n  c: Array<int>,\n  const int d,\n  int?? e) { }\n",
        "function void g(float | null a,\n",
        "  b?: bool,\n  c: Array<Array<Boolean>>,\n  String[] d) { }\n",
        "function void h(Map<string, int>[] a,\n",
        "  List<Number[]> b,\n  const Array<String> c) { }\n",
        "record R { string s }\n",
    );
    assert_parse(
        "types_named_as_in_other_languages",
        Entry::File,
        input,
        &[
            typescript(input, "int[]", 0, "List<number>"),
            type_after(input, "b: int", "number b"),
            type_after(input, "c: Array<int>", "List<number> c"),
            no_const(input, 0, "number d"),
            diag(
                S105 {
                    found: "int??",
                    right: "number",
                },
                at(input, "??", 0),
                "??",
            ),
            typescript(input, "float | null", 0, "number?"),
            type_after(input, "b?: bool", "boolean? b"),
            type_after(input, "c: Array<Array<Boolean>>", "List<List<boolean>> c"),
            typescript(input, "String[]", 0, "List<string>"),
            typescript(input, "Map<string, int>[]", 0, "List<Map<string, number>>"),
            typescript(input, "Number[]", 0, "List<number>"),
            no_const(input, 1, "List<string> c"),
        ],
    );
}

/// The fix writes the type too, so its brackets are no second error.
#[test]
fn a_const_before_a_parameter_or_a_field_is_one_error_that_writes_its_type_too() {
    let input = concat!(
        "function void f(const string[] a) { }\n",
        "record Q { const string[] a; string ok }\n",
        "component C(const string[] a) { <p>b</p> }\n",
        "tag T(const string[] a)\n",
        "union U = One(const string[] a)\n",
        "record R { string s }\n",
    );
    assert_parse(
        "const_before_parameters_and_fields",
        Entry::File,
        input,
        &[0, 1, 2, 3, 4].map(|nth| no_const(input, nth, "List<string> a")),
    );
}

/// `int` starts a constant's type here as it does in `int c = null`, and the form around it is the
/// mistake, as it is in a parameter's. The name and the value stay, and the type is an error node,
/// so its name isn't looked up as well.
#[test]
fn a_constants_type_has_the_error_of_its_form_though_its_name_is_another_languages() {
    let marks = "int?? c = null";
    let after = "b: Array<int> = []";
    for (written, expected, errors, name, value) in [
        (
            marks,
            diag(
                S105 {
                    found: "int??",
                    right: "number",
                },
                at(marks, "??", 0),
                "??",
            ),
            &["int??"][..],
            "c",
            (SyntaxKind::NULL_EXPR, "null"),
        ),
        (
            after,
            type_after(after, "b: Array<int>", "List<number> b"),
            &[":", "Array<int>"],
            "b",
            (SyntaxKind::LIST_EXPR, "[]"),
        ),
    ] {
        let input = format!("{written}\nnumber ok = 1\n");
        let checked = check(Entry::File, &input);
        assert_eq!(checked.diags, [expected], "{input:?}");
        let items: Vec<SyntaxNode> = checked.root().children().collect();
        let [constant, below] = &items[..] else {
            panic!("two constants in {input:?}: {items:?}");
        };
        assert_eq!(constant.kind(), SyntaxKind::VALUE_DECL, "{input:?}");
        assert_eq!(constant.text().to_string(), written);
        let (refused, kept): (Vec<_>, Vec<_>) = constant
            .children()
            .map(|node| (node.kind(), node.text().to_string()))
            .partition(|(kind, _)| *kind == SyntaxKind::ERROR);
        let refused: Vec<String> = refused.into_iter().map(|(_, text)| text).collect();
        assert_eq!(refused, errors, "{input:?}");
        let kept: Vec<(SyntaxKind, &str)> = kept
            .iter()
            .map(|(kind, text)| (*kind, text.as_str()))
            .collect();
        assert_eq!(kept, [(SyntaxKind::NAME_DEF, name), value], "{input:?}");
        assert_eq!(below.kind(), SyntaxKind::VALUE_DECL, "{input:?}");
        assert_eq!(below.text().to_string(), "number ok = 1");
    }
}
