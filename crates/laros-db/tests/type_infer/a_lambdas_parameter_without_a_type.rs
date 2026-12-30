//! `users.map((u) => u.name)`: "every declaration names its type", a lambda's parameters too (Language specification →
//! Types). The error says "the one it needs, where the compiler knows it: `User u`, and `(User u)` for `u =>`. The quick
//! fix writes it" (Language specification → Declarations, the table of types and names written as in another language).

use laros_db::shown_diagnostics;
use laros_diagnostics::messages::{F034, S103};
use laros_diagnostics::{Message, NoteId};

use crate::lost_parts::{errors_in_the_project, unmarked};
use crate::programs::{assert_no_row_is_wrong, with_the_edits_of};
use crate::{fp, make_db, render_diags};

const LR: &str = "lib/a.lr";

const ABOVE: &str = "\
record User { string name; Pii<string> email }
record Post { List<string> tags }
function void each((string, number) => void f) { f(\"a\", 1) }
function void row((string, number, boolean) => void f) { f(\"a\", 1, true) }
";

fn known(name: &str, right: &str) -> Message {
    S103::KnownType { name, right }.into()
}

fn known_in_parentheses(name: &str, right: &str) -> Message {
    S103::KnownTypeInParentheses { name, right }.into()
}

fn known_types(names: &str, right: &str) -> Message {
    S103::KnownTypes { names, right }.into()
}

fn not_known(name: &str) -> Message {
    S103::VariableOrParameter { name }.into()
}

/// The first of `files`, with a mark around each place that `says` is about, once every quick fix is made that people
/// see there. An error if they see something else, or a fix that `laros fix` doesn't make by itself.
fn once_mended(files: &[(&str, &str)], says: &[Message]) -> Result<String, String> {
    let (path, marked) = files[0];
    let (text, expected) = unmarked(path, marked, says);
    let mut files = files.to_vec();
    files[0].1 = &text;
    let db = make_db(&files);
    let errors = shown_diagnostics(&db, db.laros_file(&fp(path)).expect("a Laros file"));
    let mut found = render_diags(&db, &errors);
    found.sort_by_key(|error| error.range.as_ref().map(|range| range.start));
    if found != expected {
        return Err(format!(
            "{marked}\n  has {found:#?}\n  and not {expected:#?}"
        ));
    }
    if errors.iter().flat_map(|it| &it.edit).any(|edit| !edit.safe) {
        return Err(format!("{marked}\n  has a change that isn't safe"));
    }
    Ok(with_the_edits_of(&db, text, &errors))
}

/// Checks a table: a file with its mistakes marked, what's said there, and the file that the quick fixes make of it, which
/// has no error of any stage. `above` stands in front of both.
#[track_caller]
fn assert_mended(path: &str, above: &str, rows: Vec<(&str, Vec<Message>, &str)>) {
    let count = rows.len();
    let mut wrong = Vec::new();
    for (row, says, right) in rows {
        let right = format!("{above}{right}\n");
        match once_mended(&[(path, &format!("{above}{row}\n"))], &says) {
            Ok(mended) if mended == right => {}
            Ok(mended) => wrong.push(format!("{row}\n  is mended to:\n{mended}")),
            Err(difference) => wrong.push(difference),
        }
        let left = errors_in_the_project(&[(path, &right)]);
        if !left.is_empty() {
            wrong.push(format!("{right}\n  is right, and has {left:#?}"));
        }
    }
    assert_no_row_is_wrong(count, &wrong);
}

#[test]
fn the_error_says_the_type_that_the_function_around_it_gives() {
    assert_mended(
        LR,
        ABOVE,
        vec![
            (
                "function List<string> names(List<User> users) { return users.map((«u») => u.name) }",
                vec![known("u", "User u")],
                "function List<string> names(List<User> users) { return users.map((User u) => u.name) }",
            ),
            (
                "function List<string> names(List<User> users) { return users.map(«u» => u.name) }",
                vec![known_in_parentheses("u", "(User u)")],
                "function List<string> names(List<User> users) { return users.map((User u) => u.name) }",
            ),
            (
                "function number total(List<number> xs) { return xs.reduce(0, («sum, x») => sum + x) }",
                vec![known_types("`sum` and `x`", "number sum, number x")],
                "function number total(List<number> xs) { return xs.reduce(0, (number sum, number x) => sum + x) }",
            ),
            // Those that have a type already stay as they are.
            (
                "function void show() { each((string a, «b») => log.info(\"a\", a: a, b: b)) }",
                vec![known("b", "number b")],
                "function void show() { each((string a, number b) => log.info(\"a\", a: a, b: b)) }",
            ),
            (
                "function void show() { row((«a, number b, c») => log.info(\"a\", a: a, b: b, c: c)) }",
                vec![known_types("`a` and `c`", "string a, boolean c")],
                "function void show() { row((string a, number b, boolean c) => log.info(\"a\", a: a, b: b, c: c)) }",
            ),
            (
                "function void show() {\n  each((\n    «a,\n    b»,\n  ) => log.info(\"a\", a: a, b: b))\n}",
                vec![known_types("`a` and `b`", "string a, number b")],
                "function void show() {\n  each((\n    string a,\n    number b,\n  ) => log.info(\"a\", a: a, b: b))\n}",
            ),
            (
                "function List<List<number>> lengths(List<Post> posts) {\n  return posts.map((«p») =>\n    p.tags.map((«t») => t.length))\n}",
                vec![known("p", "Post p"), known("t", "string t")],
                "function List<List<number>> lengths(List<Post> posts) {\n  return posts.map((Post p) =>\n    p.tags.map((string t) => t.length))\n}",
            ),
        ],
    );
}

#[test]
fn a_type_of_several_parts_is_written_whole() {
    assert_mended(
        LR,
        ABOVE,
        vec![
            (
                "function List<string> shown(List<string?> names) { return names.map((«n») => n ?? \"\") }",
                vec![known("n", "string? n")],
                "function List<string> shown(List<string?> names) { return names.map((string? n) => n ?? \"\") }",
            ),
            (
                "function List<Pii<number>> shown(List<Pii<string>> emails) { return emails.map((«e») => e.length) }",
                vec![known("e", "Pii<string> e")],
                "function List<Pii<number>> shown(List<Pii<string>> emails) { return emails.map((Pii<string> e) => e.length) }",
            ),
            (
                "function List<string> shown(Map<string, number> ages) { return ages.entries.map((«e») => e.key) }",
                vec![known("e", "MapEntry<string, number> e")],
                "function List<string> shown(Map<string, number> ages) { return ages.entries.map((MapEntry<string, number> e) => e.key) }",
            ),
            (
                "((number) => string) => string run = («f») => f(1)",
                vec![known("f", "(number) => string f")],
                "((number) => string) => string run = ((number) => string f) => f(1)",
            ),
        ],
    );
}

/// The type stands beside the lambda, in the body or in the header.
#[test]
fn a_constant_and_a_default_say_the_type_too() {
    assert_mended(
        LR,
        "",
        vec![
            (
                "(number) => string shown = «n» => \"@{n}\"",
                vec![known_in_parentheses("n", "(number n)")],
                "(number) => string shown = (number n) => \"@{n}\"",
            ),
            (
                "function number twice((number) => number f = («n») => n * 2) { return f(2) }",
                vec![known("n", "number n")],
                "function number twice((number) => number f = (number n) => n * 2) { return f(2) }",
            ),
        ],
    );
}

#[test]
fn a_handler_says_the_type_of_its_event() {
    let component =
        |button: &str| format!("component Send() {{\n  <button {button}>Send</button>\n}}");
    let wrong = component("on:click=@{(«e») => e.preventDefault()}");
    let right = component("on:click=@{(dom.PointerEvent e) => e.preventDefault()}");
    assert_mended(
        "ui/send.component.lr",
        "",
        vec![(&wrong, vec![known("e", "dom.PointerEvent e")], &right)],
    );
}

/// "A line shows one error" (`docs/errors.md`), so the second comes once the first is mended.
#[test]
fn two_lambdas_on_one_line_are_mended_one_after_the_other() {
    let file = |lambda: &str| {
        format!(
            "{ABOVE}function List<List<number>> lengths(List<Post> posts) {{ return posts.map({lambda}) }}\n"
        )
    };
    let steps = [
        ("(«p») => p.tags.map((t) => t.length)", known("p", "Post p")),
        (
            "(Post p) => p.tags.map((«t») => t.length)",
            known("t", "string t"),
        ),
        (
            "(Post p) => p.tags.map((string t) => t.length)",
            known("", ""),
        ),
    ];
    for [(wrong, says), (next, _)] in steps.array_windows() {
        let mended = once_mended(&[(LR, &file(wrong))], std::slice::from_ref(says));
        assert_eq!(mended, Ok(file(next).replace(['«', '»'], "")));
    }
    assert_eq!(errors_in_the_project(&[(LR, &file(steps[2].0))]), vec![]);
}

/// The next error is about the import, and its quick fix writes that.
#[test]
fn a_type_that_the_file_doesnt_import_is_written_and_then_imported() {
    let users = "record User { string name }\nfunction List<User> loadUsers() { return [] }\n";
    let beside = ("lib/users.lr", users);
    let shown = "function List<string> names() { return loadUsers().map((«u») => u.name) }\n";
    let import = "import { loadUsers } from \"./users\"\n\n";
    let file = format!("{import}{shown}");
    let mended = once_mended(&[(LR, &file), beside], &[known("u", "User u")]);
    let with_type = file.replace("«u»", "User u");
    assert_eq!(mended.as_ref(), Ok(&with_type));

    let marked = with_type.replace("(User u)", "(«User» u)");
    let import = NoteId::ImportFromFile.with(["lib/users.lr", "User", "~/lib/users"]);
    let (name, ways) = ("User", NoteId::Lines.with([import]));
    let says = [F034::InOtherFiles { name, ways }.into()];
    let imported = once_mended(&[(LR, &marked), beside], &says);
    let import = "import { User, loadUsers } from \"./users\"\n\n";
    let whole = format!("{import}{}", shown.replace("«u»", "User u"));
    assert_eq!(imported, Ok(whole.clone()));
    assert_eq!(errors_in_the_project(&[(LR, &whole), beside]), vec![]);
}

const BINDING: (&str, &str) = (
    "bindings/feed.ts",
    "\
export function rows(): { id: string }[] { return [] }
export function kinds(): (\"a\" | \"b\")[] { return [] }
export function each(run: (load: () => Promise<string>) => void): void {}
",
);

/// Nothing says the type, or Laros has no name for it. Then the error has an example, and no quick fix.
#[test]
fn where_the_type_isnt_known_or_has_no_name_the_error_has_an_example() {
    let import = "import { rows, kinds, each } from \"~/bindings/feed.ts\"\n";
    let rows = [
        "function void show() { log.info(\"a\", a: («x») => x) }",
        "function Result<List<string>, JsError> ids() { return Ok(rows()?.map((«r») => r.id)) }",
        "function Result<List<number>, JsError> sizes() { return Ok(kinds()?.map((«k») => k.length)) }",
        "function Result<void, JsError> all() { return each((«l») => log.info(\"a\")) }",
        // No lambda: what calls it can't say its type.
        "function number twice(«n») { return n * 2 }",
        "function number go() {\n  function number twice(«n») { return n * 2 }\n  return twice(1)\n}",
    ];
    let mut wrong = Vec::new();
    for row in rows {
        let file = format!("{import}{row}\n");
        let (_, name) = row.split_once('«').expect("a mark");
        let says = not_known(&name[..1]);
        match once_mended(&[(LR, &file), BINDING], &[says]) {
            Ok(mended) if mended == file.replace(['«', '»'], "") => {}
            Ok(mended) => wrong.push(format!("{row}\n  is changed to:\n{mended}")),
            Err(difference) => wrong.push(difference),
        }
    }
    assert_no_row_is_wrong(rows.len(), &wrong);
}
