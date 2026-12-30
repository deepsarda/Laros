//! An `await` stands only in the value of a `derived`, in a component, a page or a layout, and never in
//! a lambda (Language specification → Expressions → await, rule 1). In a function of a file's top level,
//! in an `impl` and in a test nothing has to say that a call is waited for (Calls, rule 6).

use laros_diagnostics::messages::{S205, S208};

use crate::{Expected, assert_errors, error};

const POSTS: (&str, &str) = (
    "lib/posts.server.lr",
    r#"record Post { string title }

@public
expose function Post getPost(string slug) { return Post { title: slug } }

@public
expose function number getRate(string slug) { return slug.length }

@public
expose function void addTodo(string text) { log.info(text) }
"#,
);
const IMPORT: &str = "import { Post, addTodo, getPost, getRate } from \"~/lib/posts.server\"\n";

/// The variable `line` needs a `derived` in front, which the quick fix writes. Its value may not be what
/// was wanted, since a `derived` follows what it reads.
fn needs_derived(line: &str) -> Expected {
    error(S205::Variable { line })
        .inserting("derived ", line)
        .that_some_mean()
}

/// No quick fix knows whether the value is to be shown or the call is to run in a handler.
fn anywhere_else() -> Expected {
    error(S205::AnywhereElse {})
}

/// The quick fix takes the word out, and the blank behind it.
fn not_needed() -> Expected {
    error(S205::NotNeeded {}).rewritten_with(" ", "")
}

#[test]
fn a_constant_of_a_component_a_page_or_a_layout_becomes_a_derived() {
    for (path, header) in [
        ("ui/title.component.lr", "component Title(string slug)"),
        ("routes/blog/[slug]/page.lr", "page Blog(string slug)"),
        ("routes/blog/[slug]/layout.lr", "layout Blog(string slug)"),
    ] {
        println!("{header}");
        let file = format!(
            "{IMPORT}\n{header} {{\n  Post post = «await» getPost(slug)\n  <h1>@{{post.title}}</h1>\n}}\n"
        );
        let expected = needs_derived("Post post = await getPost(slug)");
        assert_errors(&[(path, &file), POSTS], &[expected]);
    }
}

#[test]
fn an_await_in_the_middle_of_a_constants_value_makes_it_a_derived_too() {
    for (marked, line) in [
        (
            "number rate = 1 + («await» getRate(slug)) * 2",
            "number rate = 1 + (await getRate(slug)) * 2",
        ),
        (
            "string title = («await» getPost(slug)).title.trim()",
            "string title = (await getPost(slug)).title.trim()",
        ),
    ] {
        println!("{line}");
        let file = format!("{IMPORT}\ncomponent A(string slug) {{\n  {marked}\n  <p>a</p>\n}}\n");
        let files = [("ui/a.component.lr", file.as_str()), POSTS];
        assert_errors(&files, &[needs_derived(line)]);
    }
}

#[test]
fn an_await_anywhere_else_in_a_component_has_both_ways_out_and_no_quick_fix() {
    for line in [
        "function void add() { «await» addTodo(slug) }",
        "effect { «await» addTodo(slug) }",
        "after(3s) { «await» addTodo(slug) }",
        "mut Post post = «await» getPost(slug)",
        "derived List<Post> posts = slugs.map((string one) => «await» getPost(one))",
        "List<Post> posts = slugs.map((string one) => «await» getPost(one))",
        "<button on:click=@{() => { «await» addTodo(slug) }}>Add</button>",
        "<button on:click=@{() => «await» addTodo(slug)}>Add</button>",
        "<h1>@{(«await» getPost(slug)).title}</h1>",
        "<h1 title=@{(«await» getPost(slug)).title}>a</h1>",
        "<div>@if ((«await» getRate(slug)) > 1) { <p>b</p> }</div>",
    ] {
        println!("{line}");
        // A `derived` above takes nothing below it along.
        let file = format!(
            "{IMPORT}\ncomponent A(string slug, List<string> slugs) {{\n  \
             derived number rate = await getRate(slug)\n  {line}\n  <p>@rate</p>\n}}\n"
        );
        assert_errors(&[("ui/a.component.lr", &file), POSTS], &[anywhere_else()]);
    }
}

/// "A store can't `await`" (Declarations → Stores, rule 5), so no `derived` helps there. It keeps the read, and the
/// markup that shows it has a `match`.
#[test]
fn an_await_in_a_store_has_no_quick_fix() {
    let in_a_store = || error(S205::InAStore {});
    for (line, expected) in [
        ("derived Async<Post> post = getPost(\"tea\")", vec![]),
        ("Async<Post> post = getPost(\"tea\")", vec![]),
        (
            "derived Post post = «await» getPost(\"tea\")",
            vec![in_a_store()],
        ),
        ("Post post = «await» getPost(\"tea\")", vec![in_a_store()]),
        (
            "function void add() { «await» addTodo(\"tea\") }",
            vec![anywhere_else()],
        ),
    ] {
        println!("{line}");
        let file = format!("{IMPORT}\nstore Shop {{\n  mut number count = 0\n  {line}\n}}\n");
        assert_errors(&[("ui/shop.store.lr", &file), POSTS], &expected);
    }
}

#[test]
fn an_await_where_each_call_is_waited_for_is_taken_out() {
    for (path, code) in [
        (
            "lib/a.server.lr",
            "function string f(string slug) {\n  Post post = «await» getPost(slug)\n  return post.title\n}",
        ),
        (
            "lib/a.server.lr",
            "function List<Post> f(List<string> slugs) {\n  \
             return slugs.map((string one) => «await» getPost(one))\n}",
        ),
        (
            "lib/a.server.lr",
            "record A { string slug }\nimpl A {\n  \
             function Post f() { return «await» getPost(self.slug) }\n}",
        ),
        (
            "lib/a.lr",
            "function Post f(string slug) { return «await» getPost(slug) }",
        ),
        (
            "lib/a.test.lr",
            "test \"a rate\" {\n  assert «await» getRate(\"tea\") == Ok(3)\n}",
        ),
        (
            "lib/a.test.lr",
            "function void f() { «await» addTodo(\"tea\") }",
        ),
    ] {
        println!("{code}");
        let file = format!("{IMPORT}\n{code}\n");
        assert_errors(&[(path, &file), POSTS], &[not_needed()]);
    }
}

/// In a component the same variable is right, so the `derived` has the one error, and its `await` none, on a line of its
/// own too. What stands below it has its own.
#[test]
fn a_derived_in_a_function_has_no_second_error_at_its_await() {
    let not_in_a_function = || error(S208::NotInAFunction { word: "derived" });
    let slip = "«derived» Post post = await getPost(slug)";
    let right = "derived Post post = await getPost(slug)";
    // A line has only its first error, so these two lines could have two.
    let on_two_lines = "«derived» Post post =\n    await getPost(slug)";
    let in_a_file = |line: &str| {
        format!("function string f(string slug) {{\n  {line}\n  return post.title\n}}")
    };
    let below = "Post other = «await» getPost(slug)";
    let in_a_component = |inside: &str| {
        format!(
            "component A(string slug) {{\n  function void add() {{\n    {inside}\n  }}\n  <p>a</p>\n}}"
        )
    };
    for (path, code, expected) in [
        ("lib/a.lr", in_a_file(slip), vec![not_in_a_function()]),
        (
            "lib/a.server.lr",
            in_a_file(slip),
            vec![not_in_a_function()],
        ),
        (
            "lib/a.lr",
            in_a_file(on_two_lines),
            vec![not_in_a_function()],
        ),
        (
            "ui/a.component.lr",
            in_a_component(on_two_lines),
            vec![not_in_a_function()],
        ),
        // Each call there is waited for, so an ordinary variable needs no `await`.
        (
            "lib/a.lr",
            in_a_file(&format!("{slip}\n  {below}")),
            vec![not_in_a_function(), not_needed()],
        ),
        (
            "lib/a.lr",
            in_a_file(&format!("{below}\n  {slip}")),
            vec![not_needed(), not_in_a_function()],
        ),
        (
            "ui/a.component.lr",
            in_a_component(slip),
            vec![not_in_a_function()],
        ),
        (
            "ui/a.component.lr",
            in_a_component(&format!("{slip}\n    {below}")),
            vec![not_in_a_function(), anywhere_else()],
        ),
        (
            "ui/a.component.lr",
            format!("component A(string slug) {{\n  effect {{ {slip} }}\n  <p>a</p>\n}}"),
            vec![not_in_a_function()],
        ),
        (
            "ui/a.component.lr",
            format!("component A(string slug) {{\n  {right}\n  <p>@{{post.title}}</p>\n}}"),
            vec![],
        ),
    ] {
        println!("{code}");
        let file = format!("{IMPORT}\n{code}\n");
        assert_errors(&[(path, &file), POSTS], &expected);
    }
}

/// Each declaration of a file has its own answer, whatever stands above it.
#[test]
fn an_await_goes_by_the_declaration_it_stands_in() {
    let file = format!(
        "{IMPORT}\n{}",
        r#"function Post first(string slug) { return «await» getPost(slug) }

component A(string slug) {
  Post post = «await» getPost(slug)
  derived Post other = await getPost(slug)
  <p>@{post.title} @{other.title} @{first(slug).title}</p>
}

function Post second(string slug) { return «await» getPost(slug) }

component B(string slug) {
  function void add() { «await» addTodo(slug) }
  <button on:click=@{add}>Add</button>
}
"#
    );
    assert_errors(
        &[("ui/a.component.lr", &file), POSTS],
        &[
            not_needed(),
            needs_derived("Post post = await getPost(slug)"),
            not_needed(),
            anywhere_else(),
        ],
    );
}
