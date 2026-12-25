//! Choosing an example's parser entry from its first code.

use crate::entry::{Entry, choose_entry};

/// Each case with the entry it chose, so a failure shows every case at once.
fn chosen<'a>(cases: &[&'a str]) -> Vec<(&'a str, Entry)> {
    cases
        .iter()
        .map(|&code| (code, choose_entry(code)))
        .collect()
}

fn all(cases: &[&'static str], entry: Entry) -> Vec<(&'static str, Entry)> {
    cases.iter().map(|&code| (code, entry)).collect()
}

#[test]
fn a_markup_at_word_or_an_insertion_opens_content() {
    let cases = [
        "@if (tasks.length > 0) {\n  <h2>Your tasks</h2>\n}",
        "@else {\n  <p>None</p>\n}",
        "@for (Task task of tasks; key task.id) {\n}",
        "@match (asking.status) {\n}",
        "@catch (err, ctx) {\n}",
        "@{count} left",
    ];
    assert_eq!(chosen(&cases), all(&cases, Entry::Content));
}

#[test]
fn an_at_word_that_only_starts_with_a_markup_word_is_an_attribute() {
    // `@format` and `@matcher` aren't `@for` and `@match`: attributes, here on a body's
    // declaration.
    let cases = ["@format(\"x\") number n = 1", "@matcher\nnumber n = 1"];
    assert_eq!(chosen(&cases), all(&cases, Entry::Body));
}

#[test]
fn a_declaration_word_after_any_attributes_opens_a_file() {
    let cases = [
        "import { Banner } from \"~/ui/banner.component\"",
        "export function number twice(number n) { return n * 2 }",
        "expose function List<Post> listPosts() { ... }",
        "function string greet() { return \"hi\" }",
        "page Shop() { ... }",
        "record User { UserId id; string name }",
        "union Shape = Circle(number radius) | Rect(number width, number height)",
        "config {\n  env { }\n}",
        "test \"adds\" {\n}",
        "@public\nexpose function List<Post> listPosts() { ... }",
        "@writes(openai) @deadline(5m)\nexpose function Stream<string, AskError> ask(Question q) { … }",
    ];
    assert_eq!(chosen(&cases), all(&cases, Entry::File));
}

/// The parentheses of an attribute's arguments are the ones outside its strings: read as one, the
/// `(` here would hide the declaration, and the `)` would end the arguments too soon.
#[test]
fn a_paren_in_an_attributes_string_is_text() {
    let cases = [
        "@provides(\"a ( in a string\")\n\nfunction Viewer? current() { ... }",
        "@provides(\"a ) in a string\")\nfunction Viewer? current() { ... }",
        "@provides(\"an escaped \\\" then (\") function Viewer? current() { ... }",
        "@provides(\"an escaped \\\\\") function Viewer? current() { ... }",
        "@provides(named(\")\", (1)), \"(\") @public function Viewer? current() { ... }",
    ];
    assert_eq!(chosen(&cases), all(&cases, Entry::File));
}

#[test]
fn a_declaration_word_continued_as_a_setup_statement_or_an_attributed_value_is_a_body() {
    // The parser reads `page.title = …` and `test = 1` as statements, not declarations; an
    // attribute on a value with a modifier is on a body's declaration.
    let cases = [
        "page.title = \"Shop\"",
        "config(\"x\")",
        "test = 1",
        "tag[0]",
        "@keepAtSignOut local mut string? theme = null",
    ];
    assert_eq!(chosen(&cases), all(&cases, Entry::Body));
}

#[test]
fn leading_comments_blank_lines_and_nested_comments_are_skipped() {
    assert_eq!(
        chosen(&[
            "<!-- routes/shop/page.lr -->\n\npage Shop() {}",
            "\n  <!-- outer <!-- nested --> still the comment -->\nmut number count = 0",
            "<!-- outer <!-- nested --> page Hidden() {} -->\nmut number count = 0",
            "<!-- ünïcödé → a header -->\n@if (x) {\n}",
            "<!-- a --> <!-- b -->\ncoordination: Memory",
            "<!-- never closed",
            "",
        ]),
        vec![
            (
                "<!-- routes/shop/page.lr -->\n\npage Shop() {}",
                Entry::File
            ),
            (
                "\n  <!-- outer <!-- nested --> still the comment -->\nmut number count = 0",
                Entry::Body,
            ),
            (
                "<!-- outer <!-- nested --> page Hidden() {} -->\nmut number count = 0",
                Entry::Body,
            ),
            ("<!-- ünïcödé → a header -->\n@if (x) {\n}", Entry::Content),
            (
                "<!-- a --> <!-- b -->\ncoordination: Memory",
                Entry::ConfigEntries
            ),
            ("<!-- never closed", Entry::Body),
            ("", Entry::Body),
        ]
    );
}

#[test]
fn a_first_line_with_a_pattern_then_an_arrow_opens_match_arms() {
    let cases = [
        "Pending(p) => <p>Loading</p>\nDone(p) => <p>@{p.name}</p>",
        "User u  => u.username",
        "number n => n",
        "\"admin\" => \"Admin\"",
        "\"a = b\" => 1",
        "-1 => \"down one\"",
        "_ => ...",
        "Pro | Team => true",
        "Failed(App(NotFound)) => <NotFound />",
        "TitleError(Empty) => \"empty\"",
    ];
    assert_eq!(chosen(&cases), all(&cases, Entry::MatchArms));
}

#[test]
fn a_lambda_an_assigned_lambda_and_an_arrow_in_brackets_or_a_comment_are_no_arm() {
    let cases = [
        "(number n) => n * 2",
        "Handler h = (Event e) => e.x",
        "count += (number n) => n",
        "return (Task t) => t.id",
        "items.map((Item i) => check(i))",
        "List<number> doubled = [1, 2, 3].map((number n) => n * 2)",
        "Done <!-- a => b -->",
        "\"=>\"",
        "\"a \\\" => b\"",
    ];
    assert_eq!(chosen(&cases), all(&cases, Entry::Body));
}

#[test]
fn a_lowercase_name_then_a_colon_or_a_block_opens_config_entries() {
    let cases = [
        "coordination: Redis(env.coordinationRedisUrl)",
        "target : Node",
        "destinations {\n  weather: Destination { url: \"x\" }\n}",
        "versioning { window: 24h, revoked: [] }",
    ];
    assert_eq!(chosen(&cases), all(&cases, Entry::ConfigEntries));
}

#[test]
fn a_body_block_word_or_an_uppercase_name_before_a_brace_is_a_body() {
    let cases = [
        "effect {\n  log.info(\"x\")\n}",
        "head { title: \"Todos\" }",
        "style {\n  p { color: red }\n}",
        "Todo { id: 1, title: \"x\" }",
    ];
    assert_eq!(chosen(&cases), all(&cases, Entry::Body));
}

#[test]
fn statements_declarations_with_a_type_calls_and_tags_are_a_body() {
    let cases = [
        "mut number count = 0",
        "List<Task> tasks = []",
        "derived Async<List<Todo>> todos = listTodos()",
        "if (nickname != null) {\n}",
        "match (post) {\n  Done(p) => p\n}",
        "for (Task task of tasks) {\n}",
        "count = count + 1",
        "log.info(\"todos loaded\")",
        "<a href=\"/about\">About us</a>",
        "{\n  \"a\": 1\n}",
    ];
    assert_eq!(chosen(&cases), all(&cases, Entry::Body));
}

#[test]
fn a_typed_constant_first_is_a_file_when_an_unindented_line_declares_what_only_a_file_holds() {
    let cases = [
        concat!(
            "Stripe.Checkout.Session s = ...\n",
            "record CreatedBucket { Bucket bucket }\n",
            "CreatedBucket made = storage.createBucket(name)?",
        ),
        "string label = \"x\"\n\nimport { greet } from \"~/greetings\"",
        "page.title = \"Shop\"\n@public\nexpose function number f() { ... }",
    ];
    assert_eq!(chosen(&cases), all(&cases, Entry::File));
}

#[test]
fn a_file_word_indented_or_in_a_comment_string_or_bracket_or_a_function_keeps_a_body() {
    let cases = [
        "number rate = base() * 2\nfunction number base() { return 1 }",
        "<p>\n  page 2 of 3\n</p>",
        "number maxRetries = 3\n<!--\nrecord Hidden {}\n<!-- nested -->\n-->",
        // The end of the comment inside isn't the end of the one around it.
        "number maxRetries = 3\n<!-- <!-- nested -->\nrecord Hidden {}\n-->",
        "string s = \"\"\"\nrecord in a string\n\"\"\"",
        // Neither a lone `"` in it nor two of them end it.
        "string s = \"\"\"\nsay \"hi\nand \"\"\nrecord in a string\n\"\"\"",
        "number n = sum(\nrecord\n)",
        "mut number count = 0\ntest = 1",
    ];
    assert_eq!(chosen(&cases), all(&cases, Entry::Body));
}

/// A string and a comment hide only what's in them: a bracket or a quote there is text, and the
/// code after them is read again.
#[test]
fn a_file_word_after_a_string_or_a_comment_that_holds_a_bracket_or_a_quote_opens_a_file() {
    let cases = [
        "string s = \"{ ( [\"\nrecord Shown {}",
        "string s = \"an escaped \\\" then {\"\nrecord Shown {}",
        "string s = \"an escaped \\\\\"\nrecord Shown {}",
        "string s = \"\"\"\n{ \" (\n\"\"\"\nrecord Shown {}",
        "number n = 1 <!-- { \" <!-- ( --> \"\"\" -->\nrecord Shown {}",
        // A string left open ends at its line.
        "string s = \"open {\nrecord Shown {}",
        "number n = sum(\n1\n)\nrecord Shown {}",
    ];
    assert_eq!(chosen(&cases), all(&cases, Entry::File));
}

/// `\"` is an escape in a `"""` string too (Language specification → Lexical structure → Strings),
/// so the three quotes of `\"""` don't end it.
#[test]
fn an_escaped_quote_before_two_more_doesnt_end_a_string_that_spans_lines() {
    let cases = ["string s = \"\"\"\n\\\"\"\"\nrecord in a string\n\"\"\""];
    assert_eq!(chosen(&cases), all(&cases, Entry::Body));
}

/// A string's `@{ }` holds code, whose own strings don't end the one around it. JavaScript's `${ }` does too, in
/// an example of what's wrong.
#[test]
fn a_string_in_a_strings_insertion_doesnt_end_the_string_around_it() {
    let cases = [
        "string s = \"@{label(\"{\")}\"\nrecord Shown {}",
        "string s = \"${label(\"{\")}\"\nrecord Shown {}",
    ];
    assert_eq!(chosen(&cases), all(&cases, Entry::File));
}

#[test]
fn a_declaration_word_then_a_colon_is_a_config_entry() {
    let cases = ["theme: Dark", "session: Cookie"];
    assert_eq!(chosen(&cases), all(&cases, Entry::ConfigEntries));
}
