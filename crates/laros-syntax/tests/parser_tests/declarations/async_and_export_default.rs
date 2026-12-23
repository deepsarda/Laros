//! Two words TypeScript writes before a declaration. Laros has neither: a function that waits
//! needs no `async`, and a file shares each name by its own, never one as its `default`. Each is
//! one error at the word, and the declaration after it is read whole. Neither word is a keyword,
//! so anywhere else they're names (Language specification → Declarations → The order of parts).

use laros_diagnostics::Code;

use crate::reads_as::assert_reads_as;
use crate::{Diag, Entry, assert_parse, at, diag};

/// The error at the `nth` `async` of the input, before the function written `like`.
fn no_async(input: &str, nth: usize, like: &str) -> Diag {
    diag(
        Code::S156,
        at(input, "async", nth),
        "async",
        "Laros has no `async`",
        &format!(
            "Write the function without it: one that waits needs no word for it, like {like}."
        ),
    )
}

/// The error at the `nth` `export default` of the input, with what to write there.
fn no_default(input: &str, nth: usize, like: &str) -> Diag {
    diag(
        Code::S156,
        at(input, "export default", nth),
        "export default",
        "Laros has no `export default`",
        &format!("Write `export` alone, like {like}."),
    )
}

fn no_return_type(input: &str, name: &str) -> Diag {
    let start = at(input, &format!("{name}("), 0).start;
    diag(
        Code::S103,
        start..start + name.len(),
        name,
        &format!("`{name}` has no return type"),
        &format!("Write it before the name, like `function void {name}()`."),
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

/// The return type stays where it is when `async` goes, so its own mistake has its own error, and
/// the first one's fix doesn't repeat it.
#[test]
fn async_before_a_function_with_a_typescript_type_is_two_errors() {
    let input = "async function int[] f() { return [] }\nrecord R { string s }\n";
    assert_parse(
        "async_before_a_function_with_a_typescript_type",
        Entry::File,
        input,
        &[
            no_async(input, 0, "function List<number> f()"),
            diag(
                Code::S152,
                at(input, "int[]", 0),
                "int[]",
                "`int[]` is how TypeScript writes this type",
                "Write `List<number>`.",
            ),
        ],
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
    let value = "export string title = \"Home\"";
    assert_parse(
        "export_default",
        Entry::File,
        input,
        &[
            no_default(input, 0, "export function void a()"),
            no_default(input, 1, "export function void b()"),
            no_return_type(input, "b"),
            no_default(input, 2, value),
            no_default(input, 3, value),
            no_default(input, 4, value),
        ],
    );
}

/// `export default async function` holds two mistakes, as `export default class` does.
#[test]
fn export_default_before_another_foreign_word_is_two_errors() {
    let input = concat!(
        "export default async function void a() { }\n",
        "export default class K { }\n",
    );
    assert_parse(
        "export_default_before_a_foreign_word",
        Entry::File,
        input,
        &[
            no_default(input, 0, "export function void a()"),
            no_async(input, 0, "function void a()"),
            no_default(input, 1, "export string title = \"Home\""),
            diag(
                Code::S156,
                at(input, "class", 0),
                "class",
                "Laros has no `class`",
                "Write a record, like record K { … } for its data, and impl K { … } for its \
                 methods.",
            ),
        ],
    );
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
