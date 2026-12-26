//! Correct Laros that looks like a mistake from another language has no error: a comparison beside
//! brackets, a word that's an operator elsewhere, a lambda that assigns, a map after an arrow. Each
//! value stands in every place where one can, since a check for another language's code reads ahead
//! from the place, and may take the wrong one for that language's.
//!
//! No error isn't enough: the value has to be read as one value, and everything around it as it's
//! read around a plain name.

use laros_syntax::SyntaxNode;

use crate::around::{around, assert_none, holds_whole};
use crate::{Entry, check};

/// Places in a function's body, each a statement or two with `§` where the value stands.
const IN_CODE: [&str; 46] = [
    "g(§)",
    "g(1, §)",
    "g(§, 1)",
    "g(a: §)",
    "g(a: §, b: 1)",
    "g(b: 1, a: §)",
    "g(\n    §,\n    1,\n  )",
    "x = §",
    "T x = §",
    "mut T x = §",
    "x = [§]",
    "x = [§, 1]",
    "x = [\n    1,\n    §,\n  ]",
    "x = { \"k\": § }",
    "x = { \"k\": §, \"l\": 1 }",
    "x = Todo { v: § }",
    "x = Todo { v: §, w: 1 }",
    "x = Todo {\n    v: §\n    w: 1\n  }",
    "return §",
    "x = (§)",
    "x = if (c) § else 1",
    "x = if (c) 1 else §",
    "x = match (c) { 1 => §; _ => 2 }",
    "x = match (c) {\n    1 => §\n    _ => 2\n  }",
    "x = match (c) {\n    1 => 2\n    _ => §\n  }",
    "x = l.map((T t) => §)",
    "x = l.map((T t) => { § })",
    "x = l.map((T t) => {\n    y = 1\n    §\n  })",
    "x = f(§).b",
    "x = f(§)?",
    "x[g(§)] = 1",
    "x = \"a @{g(§)} b\"",
    "if (g(§)) { h() }",
    "while (g(§)) { h() }",
    "for (T t of g(§)) { h() }",
    "x = a ?? g(§)",
    "x += g(§)",
    "h(() => g(§))",
    "h(() => x = §)",
    "h(() => { x = § })",
    "h(() => { x = §; y = 1 })",
    "effect { h(§) }",
    "after(1s) { h(§) }",
    "x = Ok(§)",
    "raise g(§)",
    "x = a && g(§) || b",
];

/// Places in a component's body.
const IN_MARKUP: [&str; 11] = [
    "<A a=@{§} />",
    "<A a=@{§} b=\"x\">t</A>",
    "<p>@{§}</p>",
    "<p>a @{g(§)} b > c</p>",
    "<p class=\"a @{g(§)} b\">c</p>",
    "<A on:click=@{() => g(§)} />",
    "<A on:click=@{() => { g(§) }}>x</A>",
    "<i>@if (g(§)) { <p>a</p> }</i>",
    "<i>@for (T t of g(§); key t.id) { <p>a</p> }</i>",
    "<i>@match (g(§)) { 1 => <p>a</p>; _ => <p>b</p> }</i>",
    "<i>\n    a > b @{g(§)}, c = d\n    @match (g(l)) { 1 => <p>a</p>; _ => <p>b</p> }\n  </i>",
];

/// What's wrong with `value` in the `§` of `place`, whose text around it is `plain` when a name
/// stands there, if anything.
fn wrong_with(entry: Entry, place: &str, value: &str, plain: &[String]) -> Option<String> {
    let start = place.find('§').expect("a place for the value");
    let input = place.replacen('§', value, 1);
    let checked = check(entry, &input);
    if !checked.diags.is_empty() {
        return Some(format!("{input:?}\n  {:?}", checked.diags));
    }
    let root = checked.root();
    if around(&root, &(start..start + value.len())) != plain {
        return Some(format!("{input:?}\n  another tree around it"));
    }
    (!is_one_value(&root, start, value)).then(|| format!("{input:?}\n  not one value"))
}

/// Whether one node holds all of `value`, which starts at `start`, and nothing more.
fn is_one_value(root: &SyntaxNode, start: usize, value: &str) -> bool {
    let same = |node: &SyntaxNode| usize::from(node.text_range().start()) == start;
    holds_whole(root, value)
        && root
            .descendants()
            .any(|node| same(&node) && node.text() == value)
}

/// Asserts that each of `values` has no error in any place, and is read there as one value.
#[track_caller]
pub(super) fn assert_no_error_anywhere(values: &[&str]) {
    assert_no_error_where(values, |_| true);
}

/// The same, for what reads otherwise where a statement starts.
#[track_caller]
fn assert_no_error_inside_a_statement(values: &[&str]) {
    assert_no_error_where(values, |place| {
        !["{ §", "\n    §\n  })"]
            .iter()
            .any(|start| place.contains(start))
    });
}

/// The same, in each place that `is_one` takes.
#[track_caller]
pub(super) fn assert_no_error_where(values: &[&str], is_one: impl Fn(&str) -> bool) {
    let code = IN_CODE.map(|place| format!("function void f() {{\n  {place}\n  zz()\n}}\n"));
    let markup = IN_MARKUP.map(|place| format!("component C() {{\n  {place}\n  <b>z</b>\n}}\n"));
    let mut wrong = Vec::new();
    let places: Vec<&String> = code.iter().chain(&markup).filter(|p| is_one(p)).collect();
    for place in &places {
        let start = place.find('§').expect("a place for the value");
        let named = check(Entry::File, &place.replacen('§', "v", 1));
        assert_eq!(named.diags, [], "{place:?}");
        let plain = around(&named.root(), &(start..start + 1));
        wrong.extend(
            values
                .iter()
                .filter_map(|value| wrong_with(Entry::File, place, value, &plain)),
        );
    }
    assert_none(&wrong, values.len() * places.len());
}

/// `{ title: "a" }` after a name is a record, and alone it's a map: neither is JavaScript's object
/// or a block.
#[test]
fn records_maps_and_lists_have_no_error() {
    assert_no_error_anywhere(&[
        "Todo { title: \"a\" }",
        "Todo { title: \"a\", done: true }",
        "Todo { title: a, done: a < b }",
        "Todo {}",
        "ui.Todo { title: \"a\" }",
        "Todo { a: Todo { b: 1 }, c: [Todo { d: 2 }] }",
        "Todo { title: \"a\" }.title",
        "{ \"a\": 1 }",
        "{ a: 1 }",
        "{ a: 1, b: 2 }",
        "{ (a): 1 }",
        "{ 1: 2 }",
        "{ a.b: 1 }",
        "{ \"a\": b == c }",
        "{}",
        "[]",
        "[1, 2]",
        "[[1], [2, 3]]",
        "[a < b, c > d]",
    ]);
}

/// `a < b, c > (d)` could be type arguments, `a -1` an argument apart, `a > b` a tag's end.
#[test]
fn comparisons_and_sums_beside_brackets_have_no_error() {
    assert_no_error_anywhere(&[
        "a < b",
        "a > b",
        "a<b",
        "a>b",
        "a < b && c > d",
        "a<b && c>d",
        "(a < b)",
        "(a) > (b)",
        "a < (b)",
        "a[0] < b",
        "a - 1 > b",
        "a -1",
        "a - -b",
        "a >= b",
        "a <= b",
        "a == b",
        "a != b || c",
        "a == !b",
        "a > b == c < d",
        "!a",
        "!!a",
        "!(a < b)",
        "a + b * c",
        "a / b",
        "a % b",
        "1 - a",
        "l[a] - l[b]",
    ]);
}

/// A line that starts with a `-` "could subtract from the line above or start a new value", so there
/// alone it's an error (Lexical structure → Statements and line breaks).
#[test]
fn a_minus_sign_before_a_value_has_no_error() {
    assert_no_error_inside_a_statement(&["-a", "-(-a)", "- -a", "-a - -b", "-1"]);
}

/// The Laros forms that the errors of `and`, `in`, `instanceof` and a mixed `??` tell to write.
#[test]
fn the_laros_form_of_each_operator_in_words_has_no_error() {
    assert_no_error_anywhere(&[
        "a is Todo",
        "a is List<Todo>",
        "a is Plan.Free",
        "!(a is Todo) && b",
        "a is Todo || a is Tag",
        "(a is Todo) == b",
        "l.has(a)",
        "!l.has(a)",
        "\"abc\".includes(a)",
        "a?.b",
        "a?.b ?? c",
        "a ?? b ?? c",
        "(a ?? b) && c",
        "a ?? (b || c)",
        "a == null",
        "a != null && b",
    ]);
}

/// A lambda's body may assign, be braces with statements or be a map, and its parameters have the
/// types that JavaScript's go without.
#[test]
fn lambdas_have_no_error() {
    assert_no_error_anywhere(&[
        "() => a",
        "() => {}",
        "() => x = 1",
        "() => { x = 1 }",
        "() => x += 1",
        "() => { x = 1; y = 2 }",
        "() => { \"a\": 1 }",
        "() => { a: 1 }",
        "(number n) => n",
        "(number n) => n * 2",
        "(number n) => n > 1",
        "(number n) => n >= 1",
        "(number n) => { n }",
        "(number n) => x = n",
        "(number n) => Todo { v: n }",
        "(number n, string s) => g(n, s)",
        "(Todo t) => t.done",
        "(List<Todo> t) => t",
        "(Todo? t) => t",
        "(ui.Todo t) => t",
        "((number) => number h) => h(1)",
        "() => () => 1",
        "() => g(() => 1)",
        "() => if (a) b else c",
    ]);
}

#[test]
fn calls_with_named_arguments_have_no_error() {
    assert_no_error_anywhere(&[
        "g(a: 1)",
        "g(a: 1, b: 2)",
        "g(a: a)",
        "g(a: a < b, b: c > d)",
        "g(a: a == b)",
        "g(a: () => x = 1)",
        "g(a: { \"a\": 1 })",
        "g(a: if (b) 1 else 2)",
        "g(a: b?.c, d: 1)",
        "f(a)(b)",
        "a.b.c(d)[0]",
        "a.map((T t2) => t2).b",
        "Set<string>()",
        "Set(\"a\")",
        "Map<string, List<number>>()",
        "List<List<List<number>>>()",
        "List.range(0, n)",
    ]);
}

/// "None of the words is a keyword, so a value or a function of yours may have the name" (Language
/// specification → Lexical structure → Operators and punctuation).
#[test]
fn names_that_are_operators_or_keywords_elsewhere_have_no_error() {
    assert_no_error_anywhere(&[
        "new",
        "not",
        "in",
        "and",
        "or",
        "as",
        "of",
        "let",
        "instanceof",
        "typeof(a)",
        "not(a)",
        "in(a)",
        "new.a",
        "a.new",
        "a.not(b)",
        "a.in",
        "a.delete",
        "a.switch(b)",
        "new < of",
        "in - 1",
        "this2",
        "self.a",
    ]);
}

/// "At the start of a statement, an `if` is an `IfStmt`", which has braces (Statements).
#[test]
fn an_if_without_braces_as_a_value_has_no_error() {
    assert_no_error_inside_a_statement(&[
        "if (a) b else c",
        "if (a) b else if (c) d else e",
        "if (a) -b else [c]",
    ]);
}

#[test]
fn an_if_with_braces_a_match_and_a_raise_as_a_value_have_no_error() {
    assert_no_error_anywhere(&[
        "if (a < b) { 1 } else { 2 }",
        "match (a) { 1 => 2; _ => 3 }",
        "match (a) { 1 | 2 => 3; _ => 4 }",
        "match (a) { Ok(b) => b; Err(c) => 0 }",
        "raise a",
        "notFound",
        "await a",
    ]);
}

/// Another language's code in a text is text.
#[test]
fn literals_have_no_error() {
    assert_no_error_anywhere(&[
        "\"a = b\"",
        "\"new Todo()\"",
        "\"a === b ? c++ : !d\"",
        "\"it's a and b // c\"",
        "\"@{a}\"",
        "\"@{a > b}\"",
        "\"@{if (a) b else c}\"",
        "10MB",
        "5m",
        "18pct",
        "5 per 1m",
        "null",
        "true",
        "1.5",
        "(a)",
        "((a))",
    ]);
    // A hole in a string on one line ends on that line.
    assert_no_error_where(&["\"\"\"\n  a\n  \"\"\""], |place| {
        !place.contains("\"a @{")
    });
}
