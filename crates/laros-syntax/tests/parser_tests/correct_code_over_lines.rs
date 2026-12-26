//! Correct code that goes on over the end of a line, where a wrong one lacks something: "a line break
//! after any other token, like `+`, `,`, `=` or `(`, continues the statement", a line that starts with a
//! `.` or an operator "continues the line above", and "inside `( )`, `[ ]` and the braces of a map
//! literal, a line break never ends a statement" (Language specification → Lexical structure →
//! Statements and line breaks). Nothing is missing there, so there's no error, and the tree is the one
//! of the text on one line.

use crate::around::assert_none;
use crate::reads_as::{shape, without_trivia};
use crate::{Entry, check};

/// Code with a `¦` wherever its line may break. Only inside brackets does a line that starts with a `-`,
/// `(`, `[` or `<` go on with the one above.
const STATEMENTS: [&str; 33] = [
    "save(¦a,¦ b¦)",
    "save(¦a,¦ b,¦)",
    "save(¦name:¦ a,¦ other:¦ f(¦b¦)¦)",
    "x =¦ save(¦a¦)¦.first(¦)¦?.name",
    "x = users¦.filter(¦(User u) =>¦ u.active¦)¦.map(¦(User u) =>¦ u.name¦)",
    "x.¦y.¦z(¦)",
    "return a¦.b¦ + c",
    "x =¦ [¦1,¦ 2,¦ 3¦]",
    "x = [¦\"tea\",¦ \"milk\",¦]",
    "x =¦ {¦ \"a\":¦ 1,¦ \"b\":¦ 2¦ }",
    "x = Todo {¦ a:¦ 1,¦ b:¦ 2¦ }",
    "number total =¦ price¦ +¦ shipping¦ *¦ 2",
    "x = a¦ ??¦ b¦ ??¦ c",
    "x = (¦a¦ -¦ b¦)",
    "x = [¦a¦ -¦ b,¦ -¦c¦]",
    "x = {¦ \"a\":¦ a¦ -¦ b¦ }",
    "save(¦a¦ <¦ b,¦ total:¦ a¦ -¦ b¦)",
    "x = (¦save¦(¦a¦)¦)",
    "x = (¦l¦[¦0¦]¦)",
    "if (¦a¦ -¦ b¦ >¦ l¦[¦0¦]¦)¦ {¦ save(¦)¦ }",
    "x = !¦a¦ &&¦ (¦b¦ ||¦ c¦)",
    "x = a¦ is¦ List<¦string¦>",
    "x = (¦number a,¦ number b¦)¦ =>¦ a +¦ b",
    "x = if (¦a¦) b¦ else¦ c",
    "if (¦a¦ &&¦ b¦)¦ {¦ save(¦)¦ }¦ else¦ {¦ stop(¦)¦ }",
    "while (¦a¦ <¦ b¦)¦ {¦ save(¦)¦ }",
    "for (¦Todo t¦ of¦ todos¦)¦ {¦ save(¦t¦)¦ }",
    "x = match (¦a¦)¦ {¦ 1 =>¦ b;¦ _ =>¦ c¦ }",
    "after(¦5s¦)¦ {¦ save(¦)¦ }",
    "Map<¦string,¦ List<¦number¦>¦> x =¦ a",
    "mut¦ number x¦ =¦ 1",
    "x¦ =¦ 1",
    "function¦ void¦ f(¦number a,¦ number b¦ =¦ 1¦)¦ {¦ save(¦)¦ }",
];

const DECLARATIONS: [&str; 12] = [
    "import¦ {¦ a,¦ b¦ }¦ from¦ \"~/a\"",
    "import {¦ a,¦ b,¦ }¦ from \"~/a\"",
    "import¦ a¦ from¦ \"~/a\"",
    "export¦ number x¦ =¦ 1¦ +¦ 2",
    "function¦ List<¦number¦>¦ f(¦number a,¦ number b,¦)¦ {¦ return a¦ }",
    "component¦ C(¦string a¦)¦ {¦ <p>a</p>¦ }",
    "record¦ R¦ {¦ string a,¦ number b¦ =¦ 1¦ }",
    "record R¦ {¦ string a¦ }",
    "union¦ U¦ =¦ A¦ |¦ B(¦number a¦)",
    "union U =¦ |¦ A¦ |¦ B",
    "newtype¦ Id(¦string¦)",
    "collection¦ Posts¦ from¦ \"a/*.md\"¦ {¦ string title¦ }",
];

const MARKUP: [&str; 18] = [
    "<p title=@{save(¦a,¦ b¦)}>a</p>",
    "<p title=@{a¦.b¦.c}>a</p>",
    "<p title=@{¦a¦ +¦ b¦}>a</p>",
    "<p on:click=@{¦(¦)¦ =>¦ save(¦a¦)¦}>a</p>",
    "<p>@{¦a¦.b¦ ??¦ c¦}</p>",
    "<p>@{save(¦a,¦ b¦)}</p>",
    // The lines below start with words or hold a tag, as the text below a hole left open does. The words
    // in a string or a lambda's parentheses, and the one after `raise`, are code.
    "<p>@{f(\"one two three four\")¦.g(¦<b>x</b>¦)}</p>",
    "<p title=@{f(\"one two three four\")¦.g(¦<b>x</b>¦)}>a</p>",
    "<p>@{f(\"one two three four\")¦ is¦ B¦ && g(¦<b>x</b>¦)}</p>",
    "<p>@{l.map(¦(¦ T t ¦) =>¦ t.name¦)¦.map(¦(T n) =>¦ <li>@{n}</li>¦)}</p>",
    "<p>@{raise a¦.b(¦<i>x</i>¦)}</p>",
    "<p>@{raise a >¦ f(¦<b>x</b>¦)}</p>",
    "<p>@{raise a >¦ b¦ +¦ \"@{\" @{c}\"}\"}</p>",
    "<p>@{if (¦a¦) f(\"one two\")¦ else¦ <b>x</b>}</p>",
    "<p>@{Todo first¦ =¦ l.at(¦0¦)¦\n f(¦first,¦ <b>x</b>¦)}</p>",
    "@if (¦a¦ &&¦ b¦)¦ {<p>a</p>}",
    "@for (¦Todo t¦ of¦ todos;¦ key¦ t.id¦)¦ {<p>a</p>}",
    "@match (¦a¦)¦ {¦ 1 =>¦ <p>a</p>;¦ _ =>¦ <p>b</p>¦ }",
];

const BREAKS: [&str; 6] = [
    "\n",
    "\n  ",
    "\n\n",
    "\r\n",
    " <!-- a note -->\n",
    "\n<!-- a note -->\n",
];

/// Asserts that each of `codes` has no error and the tree of its one-line form with a break at each `¦`
/// alone, and at all of them. `name` is the snapshot of those one-line forms and their trees.
#[track_caller]
fn assert_may_break(name: &str, entry: Entry, codes: &[&str]) {
    let one_line: Vec<String> = codes.iter().map(|code| code.replace('¦', "")).collect();
    assert_trees(name, entry, one_line.iter().map(String::as_str));
    let (mut wrong, mut count) = (Vec::new(), 0);
    for (code, one_line) in codes.iter().zip(&one_line) {
        let tree = without_trivia(&check(entry, one_line).root());
        let pieces: Vec<&str> = code.split('¦').collect();
        let mut texts: Vec<String> = BREAKS.map(|line| pieces.join(line)).to_vec();
        for at in 1..pieces.len() {
            let (before, behind) = (pieces[..at].concat(), pieces[at..].concat());
            texts.extend(BREAKS.map(|line| format!("{before}{line}{behind}")));
        }
        count += texts.len();
        for text in texts {
            let checked = check(entry, &text);
            if !checked.diags.is_empty() {
                wrong.push(format!("{text:?}\n  {:?}", checked.diags));
            } else if without_trivia(&checked.root()) != tree {
                wrong.push(format!("{text:?}\n  another tree than on one line"));
            }
        }
    }
    assert_none(&wrong, count);
}

/// Asserts that none of `texts` has an error, and compares each one's tree with the snapshot `name`.
#[track_caller]
fn assert_trees<'a>(name: &str, entry: Entry, texts: impl IntoIterator<Item = &'a str>) {
    let trees = texts.into_iter().map(|text| {
        let checked = check(entry, text);
        assert_eq!(checked.diags, [], "{text:?}");
        format!("{text:?}\n  {}\n", shape(&checked.root()))
    });
    let trees: String = trees.collect();
    insta::with_settings!({ snapshot_path => "../snapshots" }, {
        insta::assert_snapshot!(name, trees);
    });
}

#[test]
fn a_statement_that_goes_on_over_a_line_lacks_nothing() {
    assert_may_break("statements_over_lines", Entry::Body, &STATEMENTS);
}

#[test]
fn a_declaration_that_goes_on_over_a_line_lacks_nothing() {
    assert_may_break("declarations_over_lines", Entry::File, &DECLARATIONS);
}

#[test]
fn markup_that_goes_on_over_a_line_lacks_nothing() {
    assert_may_break("markup_over_lines", Entry::Content, &MARKUP);
}

/// Lines that end where a wrong one would lack something, and are whole.
#[test]
fn a_whole_line_above_another_lacks_nothing() {
    let statements = [
        "return\nnumber y = 2\n",
        "f()\n\n\n(a)\n",
        "a\nb\n",
        "x = a?\nnumber y = 2\n",
        "x = 5 % 2\nnumber y = 2\n",
        "x = 5pct\nnumber y = 2\n",
        "x = [\n]\nnumber y = 2\n",
        "x = \"a. \"\nnumber y = 2\n",
        "x = \"a +\"\nnumber y = 2\n",
        "x = a <!-- + -->\nnumber y = 2\n",
        "string x = \"f(a,\"\nnumber y = 2\n",
    ];
    assert_trees("whole_lines_of_a_body", Entry::Body, statements);
    let markup = [
        "<p>a.\nb</p>",
        "<p>a +\n(b</p>",
        "<p>a,</p>\n<p>f(a,</p>",
        "<input disabled />",
        "<p title>a</p>",
    ];
    assert_trees("whole_lines_of_a_page", Entry::Content, markup);
}

/// A `<` that compares two values opens nothing, and the one of a whole type is closed.
#[test]
fn a_less_than_sign_and_a_types_arguments_lack_nothing() {
    let codes = [
        "x = count < number",
        "x = a < b && c > d",
        "if (count < 1) { g() }",
        "if (a <b) { g() }",
        "while (list.length < max) { g() }",
        "f(a < b, c)",
        "f(a < b, c > d)",
        "x = [a < b, c]",
        "x = (a < b)",
        "x = f(a) < g(b)",
        "x = a is List<number>",
        "x = f<number>(a)",
        "x = f<number, string>(a)",
        "List<List<number>> x = a",
        "Map<string, List<List<number>>> x = a",
        "Map<\n  string,\n  number\n> x = a",
        "for (List<number> xs of l) { g(xs) }",
        "x = (List<number> xs) => xs",
    ];
    assert_trees("less_than_signs_and_type_arguments", Entry::Body, codes);
}
