//! Two words TypeScript writes before a declaration. Laros has neither: a function that waits
//! needs no `async`, and a file shares each name by its own, never one as its `default`. Each is
//! one error at the word, and the declaration after it is read whole. Neither word is a keyword,
//! so anywhere else they're names (Language specification → Declarations → The order of parts).

use laros_diagnostics::{Arg, NoteId, messages::S156};

use super::lists_after_export::{EXPORT_WHERE_DECLARED, REMOVE_IT};
use crate::reads_as::assert_reads_as;
use crate::{Diag, EXPORTS, Entry, assert_parse, at, diag};

/// The error at the `nth` `async` of the input, before the function written `like`.
fn no_async(input: &str, nth: usize, like: &str) -> Diag {
    diag(
        S156 {
            word: "async",
            fix: NoteId::WriteOneLike
                .with([Arg::from(NoteId::TheFunctionWithoutIt), Arg::from(like)]),
        },
        at(input, "async", nth),
        "async",
    )
}

/// The error at the `nth` `export default` of the input, with what to write there. Only an advice for a
/// server, client or worker file has an `export` (Modules → What a module shares, rule 2).
fn no_default(input: &str, nth: usize, like: &str) -> Diag {
    let instead = if like.starts_with("export ") {
        "`export` alone"
    } else {
        "the declaration without it"
    };
    no_default_but(input, nth, &format!("Write {instead}, like {like}."))
}

/// The same error, with `fix` as its whole advice.
fn no_default_but(input: &str, nth: usize, fix: &str) -> Diag {
    diag(
        S156 {
            word: "export default",
            fix,
        },
        at(input, "export default", nth),
        "export default",
    )
}

#[test]
fn async_beside_function_is_one_error_and_the_function_stays() {
    let input = concat!(
        "async function void a() { }\n",
        "export async function void b(number n) { }\n",
        "@public\n",
        "expose async function void c() { }\n",
        "function async void d() { }\n",
        "store S { async function void e() { }; mut number n = 1 }\n",
        "interface N { async function void g(); function void h() }\n",
        "impl N for S { async function void i() { } }\n",
        "function void j() { }\n",
    );
    assert_parse(
        "async_beside_function",
        Entry::File,
        input,
        &["a", "b", "c", "d", "e", "g", "i"]
            .iter()
            .enumerate()
            .map(|(nth, name)| no_async(input, nth, &format!("function void {name}()")))
            .collect::<Vec<_>>(),
    );
}

#[test]
fn async_before_a_function_in_a_body_is_the_same_error() {
    let input = concat!(
        "function void f() {\n",
        "  async function void a() { }\n",
        "  a()\n",
        "}\n",
        "component C() {\n",
        "  async function void b() { }\n",
        "  <p>a</p>\n",
        "}\n",
    );
    assert_parse(
        "async_before_a_function_in_a_body",
        Entry::File,
        input,
        &[
            no_async(input, 0, "function void a()"),
            no_async(input, 1, "function void b()"),
        ],
    );
}

/// "What the advice already writes is no error of its own", so a type of TypeScript's that the fix
/// has in Laros's words is part of the one mistake.
#[test]
fn async_before_a_function_with_a_typescript_type_is_one_error_that_writes_the_type_of_laros() {
    let input = "async function int[] f() { return [] }\nrecord R { string s }\n";
    assert_parse(
        "async_before_a_function_with_a_typescript_type",
        Entry::File,
        input,
        &[no_async(input, 0, "function List<number> f()")],
    );
}

/// The fix repeats the function's own type, with a type of another language's name in Laros's.
#[test]
fn async_before_a_function_with_a_return_type_shows_that_type_in_its_fix() {
    for (function, like) in [
        ("function int load() { }", "function number load()"),
        (
            "function List<string> names() { }",
            "function List<string> names()",
        ),
    ] {
        let meant = format!("{function}\nrecord R {{ string s }}\n");
        let input = format!("async {meant}");
        assert_reads_as(
            Entry::File,
            &input,
            &meant,
            &["async"],
            &[no_async(&input, 0, like)],
        );
    }
}

#[test]
fn async_is_a_name_anywhere_else() {
    assert_parse(
        "async_as_a_name",
        Entry::File,
        concat!(
            "function void async() { }\n",
            "record R { string async }\n",
            "function number f(R r, void done(number async)) {\n",
            "  number async = 1\n",
            "  async = async + r.async\n",
            "  async\n",
            "  function void g() { }\n",
            "  return async\n",
            "}\n",
        ),
        &[],
    );
}

/// The return type that `b` lacks is in the advice already. For the `d` that's declared elsewhere the
/// advice is nothing in a file that takes no `export`, "`export` where each name is declared" in one that
/// does, as for `export { d }` (Declarations → The order of parts).
#[test]
fn export_default_is_one_error_and_what_it_exports_stays() {
    let input = concat!(
        "export default function void a() { }\n",
        "export default function b() { }\n",
        "export default 3\n",
        "export default { c: 1 }\n",
        "export default d\n",
        "export function void e() { }\n",
    );
    let value = "string title = \"Home\"";
    let declarations = ["function void a()", "function void b()", value, value];
    for (name, (entry, export), of_a_name) in [
        ("export_default", EXPORTS[0], REMOVE_IT),
        (
            "export_default_in_a_server_file",
            EXPORTS[1],
            EXPORT_WHERE_DECLARED,
        ),
    ] {
        let mut expected: Vec<Diag> = declarations
            .iter()
            .enumerate()
            .map(|(nth, declaration)| no_default(input, nth, &format!("{export}{declaration}")))
            .collect();
        expected.push(no_default_but(input, declarations.len(), of_a_name));
        assert_parse(name, entry, input, &expected);
    }
}

/// The words that start a declaration are names everywhere else (Lexical structure → Contextual
/// keywords), so one by itself is what's exported, and the start of nothing: `const config = …` above
/// `export default config`.
#[test]
fn export_default_of_a_name_like_a_declaration_word_is_one_error_and_what_stands_below_stays() {
    let words = [
        "component",
        "page",
        "layout",
        "store",
        "record",
        "union",
        "newtype",
        "interface",
        "impl",
        "collection",
        "tag",
        "session",
        "cookie",
        "metric",
        "config",
        "tokens",
        "theme",
        "test",
        "messages",
    ];
    // The last stands above a declaration, and each other one above the next `export default`.
    let mut input = String::new();
    for (nth, word) in words.iter().enumerate() {
        let end = if nth % 2 == 0 { "" } else { ";" };
        input.push_str(&format!("export default {word}{end}\n"));
    }
    input.push_str("record R { string s }\n");
    for (name, entry, fix) in [
        (
            "export_default_of_declaration_words",
            Entry::File,
            REMOVE_IT,
        ),
        (
            "export_default_of_declaration_words_in_a_server_file",
            Entry::ServerFile,
            EXPORT_WHERE_DECLARED,
        ),
    ] {
        let expected: Vec<Diag> = (0..words.len())
            .map(|nth| no_default_but(&input, nth, fix))
            .collect();
        assert_parse(name, entry, &input, &expected);
    }
}

/// `export default async function` holds two mistakes, and a line shows one: "the earliest on the line"
/// (docs/errors.md → One error for a line). Each word goes on its own, so each has its error recorded.
#[test]
fn export_default_before_an_async_function_is_the_error_of_export_default() {
    let input = "export default async function void a() { }\nrecord R { string s }\n";
    for (name, (entry, export)) in [
        ("export_default_before_an_async_function", EXPORTS[0]),
        (
            "export_default_before_an_async_function_in_a_server_file",
            EXPORTS[1],
        ),
    ] {
        let default = no_default(input, 0, &format!("{export}function void a()"));
        let checked = assert_parse(name, entry, input, std::slice::from_ref(&default));
        assert_eq!(
            checked.found,
            [default, no_async(input, 0, "function void a()")]
        );
    }
}

#[test]
fn default_is_a_name_anywhere_else() {
    assert_parse(
        "default_as_a_name",
        Entry::File,
        concat!(
            "import { default as chart } from \"chart.js\"\n",
            "export number default = 1\n",
            "record R { string default }\n",
            "function void f(R r) { log.info(r.default); log.info(default) }\n",
        ),
        &[],
    );
}
