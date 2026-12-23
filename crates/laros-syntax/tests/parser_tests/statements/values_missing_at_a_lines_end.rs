//! "A value missing at a line's end is one error there, after the `=` or the operator, when the
//! next line starts a declaration or a statement: `number x =` above `number y = 2` doesn't take
//! `number` as its value" (Compiler → 10. The front end → The parser → Recovery, item 3).

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::reads_as::outline;
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The error right after `written`, which ends the first line of `input`.
fn missing_after(input: &str, written: &str) -> Diag {
    let end = input.find('\n').expect("two lines");
    assert!(input[..end].ends_with(written), "{input:?}");
    diag(
        Code::S065,
        end..end,
        "",
        &format!("a value is missing after `{written}`"),
        &format!("Write the value, or remove the `{written}`."),
    )
}

#[test]
fn a_value_missing_above_a_statement_is_one_error_and_the_statement_stays() {
    for (name, input, written) in [
        (
            "equals_sign_above_a_declaration",
            "number x =\nnumber y = 2\n",
            "=",
        ),
        ("equals_sign_above_a_return", "x =\nreturn\n", "="),
        ("equals_sign_above_an_assignment", "s =\nt = 2\n", "="),
        (
            "plus_above_a_declaration",
            "x = price +\nnumber y = 2\n",
            "+",
        ),
        (
            "times_above_a_declaration",
            "x = price *\nList<string> y = []\n",
            "*",
        ),
        ("and_above_a_while", "x = a &&\nwhile (b) { c() }\n", "&&"),
        ("or_above_a_for", "x = a ||\nfor (T t of l) { c() }\n", "||"),
        ("nullish_above_a_break", "x = a ??\nbreak\n", "??"),
        (
            "comparison_above_a_mut",
            "x = a ==\nmut number z = 1\n",
            "==",
        ),
        ("not_above_a_return", "x = !\nreturn a\n", "!"),
        (
            "else_above_a_declaration",
            "x = if (a) 1 else\nnumber y = 2\n",
            "else",
        ),
        ("return_with_a_plus", "return a +\nnumber y = 2\n", "+"),
    ] {
        assert_parse(name, Entry::Body, input, &[missing_after(input, written)]);
    }
}

/// A test's `assert` and `provide` are words that take a value too.
#[test]
fn an_assert_or_a_provide_with_no_value_is_one_error_and_the_statement_below_stays() {
    for (name, first, second, statement) in [
        (
            "provide_with_no_value",
            "provide",
            "assert a() == 2",
            SyntaxKind::ASSERT_STMT,
        ),
        (
            "assert_with_no_value",
            "assert",
            "provide viewer()",
            SyntaxKind::PROVIDE_STMT,
        ),
    ] {
        let input = format!("test \"t\" {{\n  {first}\n  {second}\n}}\n");
        let end = at(&input, first, 0).end;
        let expected = [diag(
            Code::S065,
            end..end,
            "",
            &format!("a value is missing after `{first}`"),
            &format!("Write the value, or remove the `{first}`."),
        )];
        let checked = assert_parse(name, Entry::File, &input, &expected);
        assert_eq!(checked.count(statement), 1, "{input:?}");
    }
}

#[test]
fn a_value_missing_above_a_declaration_of_the_file_is_one_error_and_the_declaration_stays() {
    for (name, input, written) in [
        (
            "constant_with_no_value_above_a_record",
            "number x =\nrecord R { string s }\n",
            "=",
        ),
        (
            "constant_with_no_right_side_above_a_function",
            "number x = 1 +\nfunction void f() { }\n",
            "+",
        ),
        (
            "constant_with_no_right_side_above_a_constant",
            "number x = 1 -\nnumber y = 2\n",
            "-",
        ),
    ] {
        assert_parse(name, Entry::File, input, &[missing_after(input, written)]);
    }
}

/// Asserts that a value missing at the end of `line` is one error there, and that the line below
/// reads as it does alone, for each of `below`.
fn assert_each_line_below_stays(entry: Entry, line: &str, below: &[&str]) {
    let written = line.rsplit(' ').next().expect("an operator");
    let mut wrong = Vec::new();
    for text in below {
        let alone = check(entry, text);
        assert_eq!(alone.diags, [], "{text:?}");
        let input = format!("{line}\n{text}");
        let broken = check(entry, &input);
        // The first line's nodes, which hold only `line`, then the nodes of the lines below.
        let nodes: Vec<_> = broken.root().children().collect();
        let own = nodes.first().map(|node| node.text().to_string());
        let rest: Vec<_> = nodes.iter().skip(1).map(outline).collect();
        let expected: Vec<_> = alone.root().children().map(|node| outline(&node)).collect();
        if broken.diags != [missing_after(&input, written)]
            || own.as_deref() != Some(line)
            || rest != expected
        {
            wrong.push(format!("{input:?}\n  {:?}\n  {rest:?}", broken.diags));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} of {}:\n{}",
        wrong.len(),
        below.len(),
        wrong.join("\n")
    );
}

/// Each form of `DeclarationBody` a file holds (Language specification → Declarations → The
/// order of parts), and what may stand before one.
const DECLARATIONS_OF_A_FILE: [&str; 26] = [
    "function void f() { g() }\n",
    "record R { string s }\n",
    "union U = A | B(number n)\n",
    "newtype Id(string)\n",
    "interface I { function void f() }\n",
    "impl R { function void f() { } }\n",
    "impl I for R { function void f() { } }\n",
    "component C() { <p>a</p> }\n",
    "page P() { <p>a</p> }\n",
    "layout L() { <p>a</p> }\n",
    "store s { mut number n = 0 }\n",
    "tag T(string id)\n",
    "tag T\n",
    "session User\n",
    "cookie Currency currency\n",
    "collection posts from \"content/*.md\" { string title }\n",
    "tokens { color { ink: \"#111\" } }\n",
    "theme Dark { color { ink: \"#eee\" } }\n",
    "config { port: 1 }\n",
    "metric Counter<Labels> checkouts\n",
    "test \"a\" { b() }\n",
    "export number y = 2\n",
    "expose function number f() { return 1 }\n",
    "@public expose function number f() { return 1 }\n",
    "@maxAge(30d, renew: 1d)\nsession User\n",
    "List<Id> ids = []\n",
];

#[test]
fn every_declaration_below_a_constant_with_no_value_stays() {
    assert_each_line_below_stays(Entry::File, "number x =", &DECLARATIONS_OF_A_FILE);
}

#[test]
fn every_declaration_below_a_constant_with_no_right_side_stays() {
    assert_each_line_below_stays(Entry::File, "number x = 1 +", &DECLARATIONS_OF_A_FILE);
}

/// Each declaration and statement of a body that starts with a word of its own (Language
/// specification → Statements).
#[test]
fn every_statement_of_a_body_below_a_line_with_no_right_side_stays() {
    assert_each_line_below_stays(
        Entry::Body,
        "x = 1 +",
        &[
            "mut number y = 2\n",
            "derived number y = a + 1\n",
            "source number y = a()\n",
            "url mut string? q\n",
            "local mut number y = 2\n",
            "ref Element e\n",
            "mount Chart c = Chart(e) cleanup { c.destroy() }\n",
            "effect { a() }\n",
            "function void g() { a() }\n",
            "for (T t of l) { a() }\n",
            "while (a) { b() }\n",
            "return\n",
            "return a\n",
            "break\n",
            "continue\n",
        ],
    );
}

/// A declaration's word is a name where no declaration follows it (Language specification →
/// Lexical structure → Keywords), so a line that starts with one may be the value.
#[test]
fn a_name_spelled_like_a_declarations_word_is_the_value_on_the_line_below() {
    let words = [
        "page",
        "record",
        "union",
        "component",
        "layout",
        "store",
        "test",
        "tag",
        "cookie",
        "session",
        "impl",
        "interface",
        "metric",
        "theme",
    ];
    for word in words {
        for value in [
            word.to_owned(),
            format!("{word} + 2"),
            format!("{word}(1)"),
            format!("{word}.a"),
            format!("{word}[0]"),
        ] {
            for line in ["number x =", "number x = 1 +"] {
                let input = format!("{line}\n{value}\nnumber y = 2\n");
                let split = check(Entry::File, &input);
                assert_eq!(split.diags, [], "{input:?}");
                let whole = check(Entry::File, &input.replacen('\n', " ", 1));
                assert_eq!(whole.diags, [], "{input:?}");
                assert_eq!(outline(&split.root()), outline(&whole.root()), "{input:?}");
            }
        }
    }
}

/// The value may stand on the line below, whatever it starts with.
#[test]
fn a_value_on_the_line_below_is_the_value() {
    let input = concat!(
        "x =\n  1 +\n  b\n",
        "x = a &&\n  c()\n",
        "x = a ??\n  if (b) 1 else 2\n",
        "x =\n  match (a) { _ => 1 }\n",
        "number y =\n  -1\n",
        "number z =\n1 + 2\n",
    );
    assert_parse("values_on_the_line_below", Entry::Body, input, &[]);
}

/// The word on the line below is a mistake of its own, which writes that line's type.
#[test]
fn a_value_missing_above_a_const_is_one_error_beside_the_consts() {
    let input = "x = 1 +\nconst y = 2\nb()\n";
    assert_parse(
        "plus_above_a_const",
        Entry::Body,
        input,
        &[
            missing_after(input, "+"),
            diag(
                Code::S156,
                at(input, "const", 0),
                "const",
                "Laros has no `const`",
                "Write a type, like number y = 2.",
            ),
        ],
    );
}

/// The name after a `.` is missing the same way, and what the line below starts with isn't it.
#[test]
fn a_members_name_missing_above_a_statement_is_one_error_and_the_statement_stays() {
    for (name, input, found) in [
        (
            "dot_above_a_declaration",
            "x = a.\nnumber y = 2\nz()\n",
            "number",
        ),
        ("dot_above_an_if", "x = a.b.\nif (b) { c() }\nz()\n", "if"),
        (
            "question_mark_and_dot_above_a_return",
            "x = a?.\nreturn b\nz()\n",
            "return",
        ),
    ] {
        let expected = [diag(
            Code::S020,
            at(input, found, 0),
            found,
            &format!("expected a member name, found `{found}`"),
            "Add a member name here.",
        )];
        let checked = assert_parse(name, Entry::Body, input, &expected);
        assert_eq!(checked.count(SyntaxKind::ERROR), 0, "{input:?}");
        assert_eq!(checked.root().children().count(), 3, "{input:?}");
    }
}
