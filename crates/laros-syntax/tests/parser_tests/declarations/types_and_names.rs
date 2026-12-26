//! The type and the name of a parameter, a field and a constant (Language specification →
//! Declarations: `Param = Type identifier …`, `ValueDecl = [ ValueKind ] Type identifier "="
//! Expression`; Types → Records: `FieldDecl`). Each mistake in one is one error, and the
//! declaration keeps what's right in it.

use laros_diagnostics::{
    Arg, Message, NoteId,
    messages::{S100, S102, S103, S104, S105, S106, S107, S108, S153},
};

use super::missing_before;
use crate::reads_as::without_trivia;
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// `S102`: the `void` that ends `before` is the type of `name`.
fn void_type(input: &str, before: &str, name: &str) -> Diag {
    let end = at(input, &format!("{before} {name}"), 0).start + before.len();
    diag(S102 { name }, end - "void".len()..end, "void")
}

/// `S103`: the name `at` has no type before it, or, for a function, no `return type`.
fn no_type(input: &str, at: std::ops::Range<usize>, what: impl Into<Arg>, example: &str) -> Diag {
    let name = &input[at.clone()];
    diag(
        S103 {
            name,
            what,
            fix: NoteId::WriteItBeforeTheName.with([example]),
        },
        at,
        name,
    )
}

/// `S104`: `written` has its type after its name, and `right` is Laros's order.
fn type_after(input: &str, written: &str, nth: usize, right: &str) -> Diag {
    diag(
        S104 {
            found: written,
            fix: NoteId::WriteType.with([right]),
        },
        at(input, written, nth),
        written,
    )
}

/// `S107`: `written` stands where a name goes and can't be one.
fn no_name(input: &str, context: &str, written: &str, why: impl Into<Arg>) -> Diag {
    let end = at(input, context, 0).end;
    diag(
        S107 {
            found: written,
            why,
        },
        end - written.len()..end,
        written,
    )
}

/// "A variable, a field or a parameter can't have it, because there would be nothing to put in
/// it" (Types → void and never). It's written as a return type, and as a type argument.
#[test]
fn a_parameter_or_a_field_of_type_void_is_one_error() {
    let input = concat!(
        "function void f(void a, number n) { }\n",
        "record R { void b; number n }\n",
        "union U = C(void c) | D\n",
        "tag T(void d)\n",
        "collection P from \"x/*.md\" { void e }\n",
        "component C(void f) { <p>a</p> }\n",
        "function void ok(void done(number n), () => void go, Result<void, E> r) { }\n",
        "record Ok { Async<void> a; () => void b }\n",
    );
    assert_parse(
        "void_as_the_type_of_a_parameter_or_a_field",
        Entry::File,
        input,
        &[
            void_type(input, "f(void", "a"),
            void_type(input, "record R { void", "b"),
            void_type(input, "C(void", "c"),
            void_type(input, "T(void", "d"),
            void_type(input, "\"x/*.md\" { void", "e"),
            void_type(input, "component C(void", "f"),
        ],
    );
}

/// "A variable … can't have it": a value of a file, of a store or of a body, `mut` or not.
#[test]
fn a_value_of_type_void_is_one_error() {
    let input = concat!(
        "void h = 1\n",
        "store S {\n  void i = 1\n  mut void j = 2\n  number n = 3\n}\n",
        "component C() {\n  derived void k = 1\n  <p>a</p>\n}\n",
        "function void f() {\n  void l = g()\n  mut void m = 1\n  l()\n}\n",
        "function void g() { }\n",
    );
    assert_parse(
        "void_as_the_type_of_a_value",
        Entry::File,
        input,
        &["h", "i", "j", "k", "l", "m"].map(|name| void_type(input, "void", name)),
    );
}

/// A lambda's parameter is a parameter like any other: "every parameter is a type and a name"
/// (Expressions → Lambdas).
#[test]
fn a_lambdas_parameter_of_type_void_is_one_error() {
    let input = "function void f() {\n  xs.map((void a) => 1)\n  xs.map((number b) => 1)\n}\n";
    assert_parse(
        "void_as_the_type_of_a_lambdas_parameter",
        Entry::File,
        input,
        &[void_type(input, "map((void", "a")],
    );
}

#[test]
fn a_parameter_a_field_or_a_function_with_no_type_is_one_error_at_its_name() {
    let input = concat!(
        "function f() { }\n",
        "function void g(a, string b,\n  c,\n  d = 1) { }\n",
        "record R { e; string b;\n  f = 1 }\n",
        "component C(title) { <p>a</p> }\n",
        "union U = One(g) | Two(string b)\n",
        "tag T(id)\n",
        "impl R { function h() { } }\n",
        "interface N { function i() }\n",
        "function j<T>(T x) requires Viewer { }\n",
        "function void ok(string a, number n = 1) { }\n",
    );
    let after = |before: &str, name: &str| {
        let start = at(input, before, 0).end;
        assert_eq!(&input[start..start + name.len()], name);
        start..start + name.len()
    };
    let untyped = |before: &str, name: &str| {
        no_type(
            input,
            after(before, name),
            NoteId::Type,
            &format!("string {name}"),
        )
    };
    let unreturned = |before: &str, name: &str| {
        let example = format!("function void {name}()");
        no_type(input, after(before, name), NoteId::ReturnType, &example)
    };
    assert_parse(
        "names_with_no_type",
        Entry::File,
        input,
        &[
            unreturned("function ", "f"),
            untyped("g(", "a"),
            untyped("string b,\n  ", "c"),
            untyped("c,\n  ", "d"),
            untyped("record R { ", "e"),
            untyped("string b;\n  ", "f"),
            untyped("component C(", "title"),
            untyped("One(", "g"),
            untyped("tag T(", "id"),
            unreturned("impl R { function ", "h"),
            unreturned("interface N { function ", "i"),
            unreturned("i() }\nfunction ", "j"),
        ],
    );
}

#[test]
fn a_stores_value_with_no_type_is_one_error_at_its_name() {
    let input = "store S {\n  mut a = 3\n  derived b = a\n  number ok = 1\n}\n";
    assert_parse(
        "store_values_with_no_type",
        Entry::File,
        input,
        &[
            no_type(input, at(input, "a", 0), NoteId::Type, "mut number a"),
            no_type(input, at(input, "b", 0), NoteId::Type, "derived … b"),
        ],
    );
}

#[test]
fn a_type_after_its_name_is_one_error_over_both() {
    let input = concat!(
        "function void f(\n",
        "  title: string,\n",
        "  note?: string,\n",
        "  tags: List<string>,\n",
        "  on: (number) => void,\n",
        ") { }\n",
        "component C(size: number) { <p>a</p> }\n",
        "record R { name: string;\n  more?: string; string ok }\n",
        "union U = One(x: number)\n",
        "tag T(id: string)\n",
        "count: number = 3\n",
        "store S { total: number = 3 }\n",
        "function void ok(string title, string? note, List<string> tags, (number) => void on) { }\n",
    );
    assert_parse(
        "types_after_their_names",
        Entry::File,
        input,
        &[
            type_after(input, "title: string", 0, "string title"),
            type_after(input, "note?: string", 0, "string? note"),
            type_after(input, "tags: List<string>", 0, "List<string> tags"),
            type_after(input, "on: (number) => void", 0, "(number) => void on"),
            type_after(input, "size: number", 0, "number size"),
            type_after(input, "name: string", 0, "string name"),
            type_after(input, "more?: string", 0, "string? more"),
            type_after(input, "x: number", 0, "number x"),
            type_after(input, "id: string", 0, "string id"),
            type_after(input, "count: number", 0, "number count"),
            type_after(input, "total: number", 0, "number total"),
        ],
    );
}

/// The `?` after a name says that it may be left out, so it's the type's in Laros. A function's
/// type takes one only in parentheses of its own: without them, the `?` would be its result's.
#[test]
fn an_optional_function_after_its_name_is_written_in_parentheses() {
    let input = concat!(
        "function void f(y?: (number) => void) { }\n",
        "function void g(string x, on?: (number, string) => number?, () => void ok) { }\n",
        "record R { done?: () => void; string id }\n",
        "function void h(((number) => void)? fine = null) { }\n",
    );
    assert_parse(
        "optional_functions_after_their_names",
        Entry::File,
        input,
        &[
            type_after(input, "y?: (number) => void", 0, "((number) => void)? y"),
            type_after(
                input,
                "on?: (number, string) => number?",
                0,
                "((number, string) => number?)? on",
            ),
            type_after(input, "done?: () => void", 0, "(() => void)? done"),
        ],
    );
}

/// The return type stands before the name (Declarations → Functions, rule 1), so one after the
/// parameters is the function's one mistake.
#[test]
fn a_return_type_after_the_parameters_is_one_error() {
    let input = concat!(
        "function f(): void { }\n",
        "function g(string a): List<number> { return [1] }\n",
        "function List<number> ok(string a) { return [1] }\n",
    );
    assert_parse(
        "return_types_after_the_parameters",
        Entry::File,
        input,
        &[
            type_after(input, ": void", 0, "function void f"),
            type_after(input, ": List<number>", 0, "function List<number> g"),
        ],
    );
}

/// "A declaration below an unfinished one is kept whole" (Compiler → 10. The front end → The parser →
/// Recovery). The missing body has an error of its own, on the name's line.
#[test]
fn a_return_type_that_breaks_off_ends_above_the_next_declaration() {
    let below = "record R { string s }\n";
    for unfinished in [": A |", ": A &"] {
        let input = format!("function f(\n){unfinished}\n{below}");
        let refused = if unfinished == ": A &" {
            diag(
                S153 {
                    found: "A &",
                    why: NoteId::NoTypeOutOfAnother,
                    fix: NoteId::DeclareRecordWithItsFields,
                },
                at(&input, unfinished, 0),
                unfinished,
            )
        } else {
            type_after(&input, unfinished, 0, "function … f")
        };
        let no_body = diag(S100 { name: "f" }, at(&input, "f", 1), "f");
        let checked = check(Entry::File, &input);
        assert_eq!(checked.diags, [no_body, refused], "{input:?}");
        let record = check(Entry::File, below).root().last_child();
        assert_eq!(
            checked
                .root()
                .last_child()
                .map(|node| without_trivia(&node)),
            record.map(|node| without_trivia(&node)),
            "{input:?}"
        );
    }
}

#[test]
fn more_than_one_question_mark_after_a_type_is_one_error_at_the_marks() {
    let input = concat!(
        "string?? a = null\n",
        "record R { number??? b }\n",
        "function List<string>?? f(\n  User?? c,\n  List<string??> d) { return null }\n",
        "string? ok = null\n",
        "((number) => void)? fine = null\n",
    );
    let marks = |message: Message, written: &str| {
        let range = at(input, written, 0);
        let marks = written.trim_start_matches(|c| c != '?');
        diag(message, range.end - marks.len()..range.end, marks)
    };
    assert_parse(
        "too_many_question_marks",
        Entry::File,
        input,
        &[
            marks(
                S105 {
                    found: "string??",
                    right: "string",
                }
                .into(),
                "string??",
            ),
            marks(
                S105 {
                    found: "number???",
                    right: "number",
                }
                .into(),
                "number???",
            ),
            marks(
                S105 {
                    found: "List<string>??",
                    right: "List<string>",
                }
                .into(),
                "List<string>??",
            ),
            marks(
                S105 {
                    found: "User??",
                    right: "User",
                }
                .into(),
                "User??",
            ),
            {
                let inner = at(input, "<string??", 0);
                diag(
                    S105 {
                        found: "string??",
                        right: "string",
                    },
                    inner.end - 2..inner.end,
                    "??",
                )
            },
        ],
    );
}

/// A value's name starts with a lowercase letter or `_` (Language specification → Lexical structure
/// → Names, rule 5).
#[test]
fn a_constant_with_an_uppercase_name_is_one_error_that_writes_it_in_lowercase() {
    let input = concat!(
        "number Limit = 3\n",
        "string API_KEY = \"a\"\n",
        "List<string> URLBase = []\n",
        "function void f() { number Count = 1 }\n",
        "number limit = 3\n",
        "number _x = 3\n",
        "number x_Y1 = 3\n",
    );
    let uppercase = |name: &str, right: &str| {
        diag(
            S106 {
                kind: NoteId::ConstantNames,
                fix: NoteId::RenameTo.with([Arg::from(name), Arg::from(right)]),
            },
            at(input, name, 0),
            name,
        )
    };
    assert_parse(
        "constants_with_uppercase_names",
        Entry::File,
        input,
        &[
            uppercase("Limit", "limit"),
            uppercase("API_KEY", "apiKey"),
            uppercase("URLBase", "urlBase"),
            uppercase("Count", "count"),
        ],
    );
}

/// A name can't start with a digit, and `_` alone is the wildcard (Language specification → Lexical
/// structure → Names, rules 1 and 2).
#[test]
fn a_wildcard_or_a_number_where_a_name_goes_is_one_error() {
    let input = concat!(
        "function void _() { }\n",
        "number _ = 1\n",
        "record R { string _;\n  string 1a; string ok }\n",
        "function void f(string _,\n  string 2b, string _ok) { }\n",
        "record 3d { string a }\n",
        "component 4c() { <p>a</p> }\n",
        "tag 5e(string a)\n",
        "record A1_b { string a1 }\n",
    );
    assert_parse(
        "what_is_no_name_where_one_goes",
        Entry::File,
        input,
        &[
            no_name(input, "function void _", "_", NoteId::TheWildcard),
            no_name(input, "number _", "_", NoteId::TheWildcard),
            no_name(input, "record R { string _", "_", NoteId::TheWildcard),
            no_name(input, "string 1a", "1a", NoteId::StartsWithADigit),
            no_name(input, "f(string _", "_", NoteId::TheWildcard),
            no_name(input, "string 2b", "2b", NoteId::StartsWithADigit),
            no_name(input, "record 3d", "3d", NoteId::StartsWithADigit),
            no_name(input, "component 4c", "4c", NoteId::StartsWithADigit),
            no_name(input, "tag 5e", "5e", NoteId::StartsWithADigit),
        ],
    );
}

#[test]
fn a_parameter_taken_apart_in_braces_is_one_error_over_what_stands_for_it() {
    let input = concat!(
        "function void f({ a, b }) { }\n",
        "function void g({ c }: Props) { }\n",
        "function void h(string ok, { d = 1 }) { }\n",
        "component C({ title }) { <p>a</p> }\n",
        "component Ok(Props props) { <p>@{props.title}</p> }\n",
    );
    let apart = |written: &str, fix: Arg| {
        diag(
            S108::Parameter {
                found: written,
                fix,
            },
            at(input, written, 0),
            written,
        )
    };
    assert_parse(
        "parameters_taken_apart",
        Entry::File,
        input,
        &[
            apart("{ a, b }", Arg::from(NoteId::ReadFieldsInTheBody)),
            apart("{ c }: Props", Arg::from(NoteId::ReadFieldsInTheBody)),
            apart("{ d = 1 }", Arg::from(NoteId::ReadFieldsInTheBody)),
            apart(
                "{ title }",
                NoteId::WriteAParameterForEach.with(["component C(string title)"]),
            ),
        ],
    );
}

/// `TypeArgs = "<" List1(TypeArg) ">"`: the brackets hold one type at least.
#[test]
fn type_arguments_with_no_type_in_them_are_one_error_and_the_declaration_stays() {
    let input = concat!(
        "List<> a = b\n",
        "function Map<> f() { g() }\n",
        "record R { string s }\n",
    );
    assert_parse(
        "type_arguments_with_no_type_in_them",
        Entry::File,
        input,
        &[
            missing_before(input, "a type", ">", 0),
            missing_before(input, "a type", ">", 1),
        ],
    );
}
