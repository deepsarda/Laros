//! `const add = (a: number, b: number) => a + b`, and with `let`, `var` or `async`: "one error over
//! the header, with the whole header in Laros. A return type that isn't written, and that the value
//! doesn't tell, is `…`" (Language specification → Declarations → The order of parts).

use laros_diagnostics::Code;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, diag};

/// What's written after the name, as its header and its body, the header in Laros up to its `)` with
/// `f` as its name, and the whole function there.
type Row = (&'static str, &'static str, &'static str, &'static str);

/// The return type comes from what's written after the `)`.
const WRITTEN_TYPES: [Row; 7] = [
    (
        "(a: number, b: number): number =>",
        "a + b",
        "number f(number a, number b)",
        "function number f(number a, number b) { return a + b }",
    ),
    (
        "async (id: string): Promise<User> =>",
        "{ return get(id) }",
        "User f(string id)",
        "function User f(string id) { return get(id) }",
    ),
    (
        "(): void =>",
        "{ g() }",
        "void f()",
        "function void f() { g() }",
    ),
    (
        "async (): Promise<void> =>",
        "{ await g() }",
        "void f()",
        "function void f() { g() }",
    ),
    (
        "(a: Todo[]): Todo | null =>",
        "first(a)",
        "Todo? f(List<Todo> a)",
        "function Todo? f(List<Todo> a) { return first(a) }",
    ),
    (
        "<T>(a: T): T =>",
        "a",
        "T f<T>(T a)",
        "function T f<T>(T a) { return a }",
    ),
    (
        "(a: JSX.Element, b: React.ReactNode): JSX.Element =>",
        "a",
        "Markup f(Markup a, Markup b)",
        "function Markup f(Markup a, Markup b) { return a }",
    ),
];

/// It comes from the value, where that tells it.
const TYPES_FROM_THE_VALUE: [Row; 20] = [
    (
        "(a: number, b: number) =>",
        "a + b",
        "number f(number a, number b)",
        "function number f(number a, number b) { return a + b }",
    ),
    // Every operand is a number, by its parameter's type or as it's written.
    (
        "(a: number, b: number) =>",
        "a * b",
        "number f(number a, number b)",
        "function number f(number a, number b) { return a * b }",
    ),
    (
        "(a?: number) =>",
        "a + 1",
        "number f(number? a)",
        "function number f(number? a) { return 1 }",
    ),
    (
        "async (a: number) =>",
        "a",
        "number f(number a)",
        "function number f(number a) { return a }",
    ),
    (
        "(a: number) =>",
        "{ return a }",
        "number f(number a)",
        "function number f(number a) { return a }",
    ),
    (
        "(a: number) =>",
        "{\n  if (a > 1) { return \"x\" }\n  return \"y\"\n}",
        "string f(number a)",
        "function string f(number a) {\n  if (a > 1) { return \"x\" }\n  return \"y\"\n}",
    ),
    (
        "(a: string, b: string) =>",
        "a + b",
        "string f(string a, string b)",
        "function string f(string a, string b) { return a }",
    ),
    (
        "(a: number) =>",
        "\"n\" + a",
        "string f(number a)",
        "function string f(number a) { return \"n${a}\" }",
    ),
    (
        "() =>",
        "true",
        "boolean f()",
        "function boolean f() { return true }",
    ),
    (
        "(a: number) =>",
        "a > 1",
        "boolean f(number a)",
        "function boolean f(number a) { return a > 1 }",
    ),
    (
        "(a: boolean) =>",
        "!a",
        "boolean f(boolean a)",
        "function boolean f(boolean a) { return !a }",
    ),
    (
        "() =>",
        "-1",
        "number f()",
        "function number f() { return -1 }",
    ),
    (
        "() =>",
        "[1, 2]",
        "List<number> f()",
        "function List<number> f() { return [1, 2] }",
    ),
    (
        "(a: string) =>",
        "<li>@{a}</li>",
        "Markup f(string a)",
        "function Markup f(string a) { return <li>@{a}</li> }",
    ),
    ("() =>", "{ g() }", "void f()", "function void f() { g() }"),
    (
        "async () =>",
        "{ g() }",
        "void f()",
        "function void f() { g() }",
    ),
    ("() =>", "{}", "void f()", "function void f() {}"),
    (
        "(a: number = 1) =>",
        "a",
        "number f(number a = 1)",
        "function number f(number a = 1) { return a }",
    ),
    (
        "(...xs: number[]) =>",
        "{ g(xs) }",
        "void f(List<number> xs)",
        "function void f(List<number> xs) { g(xs) }",
    ),
    // `any` tells no type, and the value does.
    (
        "(): any =>",
        "1",
        "number f()",
        "function number f() { return 1 }",
    ),
];

/// Nothing tells it, or the type of a parameter, so nobody is sent to a type that's a guess.
const NOTHING_TELLS: [Row; 16] = [
    ("() =>", "save()", "… f()", "function void f() { save() }"),
    (
        "(a: number) =>",
        "g(a)",
        "… f(number a)",
        "function number f(number a) { return g(a) }",
    ),
    (
        "(a: Todo) =>",
        "a.title",
        "… f(Todo a)",
        "function string f(Todo a) { return a.title }",
    ),
    (
        "a =>",
        "a + 1",
        "… f(… a)",
        "function number f(number a) { return a + 1 }",
    ),
    (
        "async a =>",
        "a",
        "… f(… a)",
        "function number f(number a) { return a }",
    ),
    (
        "(a, b) =>",
        "a + b",
        "… f(… a, … b)",
        "function number f(number a, number b) { return a + b }",
    ),
    // Two numbers, or a length of time and a number.
    (
        "(a, b) =>",
        "a * b",
        "… f(… a, … b)",
        "function number f(number a, number b) { return a * b }",
    ),
    (
        "() =>",
        "null",
        "… f()",
        "function string? f() { return null }",
    ),
    (
        "(a: any, b: number) =>",
        "a",
        "… f(… a, number b)",
        "function string f(string a, number b) { return a }",
    ),
    (
        "(a: any): any =>",
        "a",
        "… f(… a)",
        "function string f(string a) { return a }",
    ),
    (
        "({ id }: User) =>",
        "id",
        "… f(User user)",
        "function string f(User user) { return user.id }",
    ),
    // `_` is a parameter that isn't read, so it has no name to put behind the type.
    (
        "_ =>",
        "{ g() }",
        "void f(…)",
        "function void f(string a) { g() }",
    ),
    (
        "async _ =>",
        "{ g() }",
        "void f(…)",
        "function void f(string a) { g() }",
    ),
    (
        "_ =>",
        "1",
        "number f(…)",
        "function number f(string a) { return 1 }",
    ),
    (
        "(_) =>",
        "1",
        "number f(…)",
        "function number f(string a) { return 1 }",
    ),
    (
        "(_, a: number) =>",
        "a",
        "number f(…, number a)",
        "function number f(string b, number a) { return a }",
    ),
];

/// Where a function may stand.
const PLACES: [(Entry, &str); 7] = [
    (Entry::File, "§\nrecord R { string s }\n"),
    (Entry::File, "number n = 1\n§\n\nnumber m = 2"),
    (Entry::File, "store S {\n  §\n  mut number n = 1\n}\n"),
    (
        Entry::File,
        "component A() {\n  §\n  <p>a</p>\n}\nrecord R { string s }\n",
    ),
    (Entry::Body, "§\ny = 2\n"),
    (Entry::Body, "if (a) { § }\ny = 2\n"),
    (Entry::Body, "f(() => {\n  §\n  g()\n})\n"),
];

/// The one error over a header that starts with `word`, whose function in Laros has `like`.
fn no_word(start: usize, header: &str, word: &str, like: &str) -> Diag {
    diag(
        Code::S156,
        start..start + header.len(),
        header,
        &format!("Laros has no `{word}`"),
        &format!("Write a function, like function {like} {{ … }}."),
    )
}

#[track_caller]
fn assert_one_error_over_the_header(table: &[Row]) {
    let words = ["const", "let", "var"];
    let mut wrong = Vec::new();
    for place in PLACES {
        for word in words {
            for (parameters, body, like, right) in table {
                let header = format!("{word} f = {parameters}");
                wrong.extend(differs(
                    place,
                    &format!("{header} {body}"),
                    right,
                    |start| no_word(start, &header, word, like),
                ));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * words.len() * table.len());
}

#[test]
fn a_written_return_type_is_in_the_advice_in_the_words_of_laros() {
    assert_one_error_over_the_header(&WRITTEN_TYPES);
}

#[test]
fn a_return_type_that_the_value_tells_is_in_the_advice() {
    assert_one_error_over_the_header(&TYPES_FROM_THE_VALUE);
}

#[test]
fn a_type_that_nothing_tells_is_an_ellipsis_and_no_guess() {
    assert_one_error_over_the_header(&NOTHING_TELLS);
}

/// `function` in the value's place is the same function, with its name on the left.
#[test]
fn a_function_with_no_arrow_as_the_value_is_the_same_error() {
    let table: [Row; 3] = [
        (
            "function (a: number)",
            "{ return a }",
            "number f(number a)",
            "function number f(number a) { return a }",
        ),
        (
            "async function ()",
            "{ g() }",
            "void f()",
            "function void f() { g() }",
        ),
        (
            "function named(a: string)",
            "{ return a }",
            "string f(string a)",
            "function string f(string a) { return a }",
        ),
    ];
    assert_one_error_over_the_header(&table);
}

/// The advice writes the name with a lowercase letter already, so the name adds no error of its own.
#[test]
fn a_name_with_an_uppercase_letter_is_lowercase_in_the_advice_and_no_second_error() {
    let mut wrong = Vec::new();
    let rows = [
        (
            "const Fn = () =>",
            " { g() }",
            "void fn()",
            "function void fn() { g() }",
        ),
        (
            "const Total = (a: number) =>",
            " a",
            "number total(number a)",
            "function number total(number a) { return a }",
        ),
        (
            "const Handler: (a: string) => void = (a) =>",
            " { g(a) }",
            "void handler(string a)",
            "function void handler(string a) { g(a) }",
        ),
    ];
    for place in PLACES {
        for (header, body, like, right) in rows {
            wrong.extend(differs(place, &format!("{header}{body}"), right, |start| {
                no_word(start, header, "const", like)
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * rows.len());
}

/// The type of the function may stand before the `=` too, as in `const add: (a: number) => number`.
#[test]
fn the_type_of_an_arrow_function_before_its_equals_sign_is_part_of_the_header() {
    let mut wrong = Vec::new();
    for place in PLACES {
        let header = "const f: (a: number) => number = a =>";
        let right = "function number f(number a) { return a }";
        wrong.extend(differs(place, &format!("{header} a"), right, |start| {
            no_word(start, header, "const", "number f(number a)")
        }));
    }
    assert_none(&wrong, PLACES.len());
}

#[test]
fn the_trees_of_arrow_functions_with_a_name() {
    let input = concat!(
        "export const add = (a: number, b: number) => a + b\n",
        "const load = async (\n",
        "  id: string,\n",
        "): Promise<User> => {\n",
        "  return get(id)\n",
        "};\n",
        "component A() {\n",
        "  const close = () => { open = false }\n",
        "  <button on:click=@{close}>a</button>\n",
        "}\n",
        "number n = 1\n",
    );
    let error =
        |header: &str, like: &str| no_word(at(input, header, 0).start, header, "const", like);
    assert_parse(
        "arrow_functions_with_a_name",
        Entry::File,
        input,
        &[
            error(
                "const add = (a: number, b: number) =>",
                "number add(number a, number b)",
            ),
            error(
                "const load = async (\n  id: string,\n): Promise<User> =>",
                "User load(string id)",
            ),
            error("const close = () =>", "void close()"),
        ],
    );
}

/// An arrow with a type before its name is Laros's own, so nothing here is an error.
#[test]
fn a_lambda_with_its_type_before_the_name_is_valid() {
    assert_parse(
        "lambdas_with_their_type_before_the_name",
        Entry::File,
        concat!(
            "(number, number) => number add = (number a, number b) => a + b\n",
            "() => void run = () => { g() }\n",
            "component A() {\n",
            "  () => void close = () => { open = false }\n",
            "  <button on:click=@{close}>a</button>\n",
            "}\n",
        ),
        &[],
    );
}
