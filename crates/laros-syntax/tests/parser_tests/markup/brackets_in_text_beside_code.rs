//! "Braces are ordinary text" (Language specification → Markup → Text, rule 1), and so is every
//! other bracket a page shows: none opens or closes one of the code's. So text with a bracket in it
//! reads as a word there would, whatever code stands above it, and a brace too many in the code is
//! that one error, whatever the text around it shows.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::around::assert_none;
use crate::reads_as::{assert_reads_as, without_trivia};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// What a page may show, each with a bracket that has no other, or one of the wrong kind.
const BRACKETS: [&str; 14] = [
    "}", "{", "]", "[", ")", "(", "}}", "}{", "} ) ]", "( [ {", "(]", "} =>", "]: x", "}) => {",
];

/// Valid programs, with `§` in text of a page. The `match` and the type of a function have a `=>`
/// each, which is where an arm's brace may be one too many.
const PROGRAMS: [&str; 14] = [
    // The type of a function below a `match`, and the text below it.
    "component C() {\n  match (s) {\n    A => a()\n  }\n  mount () => void l = f\n  <p>§</p>\n}\n",
    "component C() {\n  match (s) {\n    A => a()\n  }\n  derived () => void l = f\n  <p>§</p>\n}\n",
    "component C() {\n  match (s) {\n    A => a()\n  }\n  source () => void l = f\n  <p>§</p>\n}\n",
    // Above it, in another component, and in both.
    "component C() {\n  <p>§</p>\n  match (s) {\n    A => a()\n  }\n  mount () => void l = f\n}\n",
    "component C() {\n  match (s) {\n    A => a()\n  }\n  mount () => void l = f\n}\ncomponent D() {\n  <p>§</p>\n}\n",
    "component D() {\n  <p>§</p>\n}\ncomponent C() {\n  match (s) {\n    A => a()\n  }\n  mount () => void l = f\n  <b>§</b>\n}\n",
    // Markup that an arm holds.
    "component C() {\n  match (s) {\n    A => <p>§</p>\n    B => { <b>§</b> }\n  }\n  mount () => void l = f\n}\n",
    // Text that goes on after code, on the same line.
    "component C() {\n  <p>@{ match (s) { A => b }} c => §</p>\n}\n",
    "component C(List<Row> rows) {\n  <ul>@for (Row r of rows; key r.id) { match (s) { A => b }} c => §</ul>\n}\n",
    "component C() {\n  <p class=\"@{match (s) { A => b }} c => §\">x</p>\n}\n",
    // Markup in brackets of the code.
    "component C() {\n  derived List<Markup> l = ([<p>§: x</p>])\n}\n",
    "component C() {\n  derived Map<string, Markup> l = ({ \"a\": <p>§ => x</p> })\n}\n",
    "component C() {\n  derived List<Markup> l = ([if (a) <p>§ => x</p> else <b>§: y</b>])\n}\n",
    "component C() {\n  mount Markup m = f(() => { return <p>§</p> })\n  g(<p>§, b: c</p>, 1)\n}\n",
];

#[test]
fn a_bracket_in_text_reads_as_a_word_there_does() {
    let mut wrong = Vec::new();
    for program in PROGRAMS {
        let input = format!("{}number n = 1\n", program.replace('§', "zz"));
        let meant = check(Entry::File, &input);
        assert_eq!(meant.diags, [], "{input:?}");
        for bracket in BRACKETS {
            let input = format!("{}number n = 1\n", program.replace('§', bracket));
            let checked = check(Entry::File, &input);
            let expected: Vec<String> = without_trivia(&meant.root())
                .iter()
                .map(|line| line.replace("zz", bracket))
                .collect();
            let same = without_trivia(&checked.root()) == expected;
            if !checked.diags.is_empty() || !same {
                let tree = if same { "" } else { "\n  another tree" };
                wrong.push(format!("{input:?}{tree}\n  {:?}", checked.diags));
            }
        }
    }
    assert_none(&wrong, PROGRAMS.len() * BRACKETS.len());
}

#[test]
fn the_tree_of_braces_in_text_below_and_after_a_match() {
    let input = concat!(
        "component C() {\n",
        "  match (s) {\n",
        "    A => a()\n",
        "  }\n",
        "  mount () => void l = f\n",
        "  <p>}</p>\n",
        "}\n",
        "component D() {\n",
        "  <p class=\"@{match (s) { A => b }} c => }}\">@{ match (s) { A => b }} c => }}</p>\n",
        "}\n",
    );
    let checked = assert_parse(
        "braces_in_text_below_and_after_a_match",
        Entry::File,
        input,
        &[],
    );
    assert_eq!(checked.count(SyntaxKind::MATCH_ARM), 3);
}

/// The error at the `}` right after `arm`.
fn one_too_many(input: &str, arm: &str, nth: usize) -> Diag {
    let end = at(input, &format!("{arm} }}"), nth).end;
    diag(
        Code::S148,
        end - 1..end,
        "}",
        "this `}` is one too many",
        "Remove it.",
    )
}

/// "An extra one is skipped, and the text after it is read as if it weren't there" (Compiler → 10.
/// The front end → The parser → Recovery, rule 2). `¤` is that brace, and `§` stands in text.
#[test]
fn a_brace_too_many_after_an_arm_is_one_error_beside_text_with_brackets() {
    let programs = [
        "component C() {\n  match (s) {\n    A => a()¤\n    B => b()\n  }\n  <p>§</p>\n}\n",
        "component C() {\n  <p>§</p>\n  match (s) {\n    A => a()¤\n    B => b()\n  }\n}\n",
        "component C() {\n  match (s) {\n    A => a()¤\n    B => b()\n  }\n}\ncomponent D() {\n  <p>§</p>\n}\n",
        "component D() {\n  <p>§</p>\n}\ncomponent C() {\n  match (s) {\n    A => a()¤\n    B => b()\n  }\n}\n",
        "component C(List<Row> rows) {\n  <ul>@for (Row r of rows; key r.id) {\n    match (s) {\n      A => a()¤\n      B => b()\n    }\n    <li>x§</li>\n  }</ul>\n}\n",
        "component C() {\n  <div>@if (a) {\n    match (s) {\n      A => a()¤\n      B => b()\n    }\n  } else {\n    <b>§</b>\n  }</div>\n}\n",
        "component C() {\n  <p>@{\n    match (s) {\n      A => a()¤\n      B => b()\n    }\n  } x § y</p>\n}\n",
        "component C() {\n  <button on:click=@{() => {\n    match (s) {\n      A => a()¤\n      B => b()\n    }\n  }}>x §</button>\n}\n",
    ];
    for program in programs {
        for bracket in ["x", "}", "{", ")", "]", "}}", "} =>"] {
            let text = format!("{}number n = 1\n", program.replace('§', bracket));
            let broken = text.replace('¤', " }");
            let expected = one_too_many(&broken, "a()", 0);
            assert_reads_as(
                Entry::File,
                &broken,
                &text.replace('¤', ""),
                &["}"],
                &[expected],
            );
        }
    }
}

/// Each is a mistake of its own, and the text between them is none.
#[test]
fn a_brace_too_many_in_each_of_two_matches_is_an_error_at_each() {
    let text = concat!(
        "component C() {\n",
        "  match (s) {\n    A => a()¤\n    B => b()\n  }\n",
        "  <p>}</p>\n",
        "  match (t) {\n    A => a()¤\n    B => b()\n  }\n",
        "  <p>{</p>\n",
        "}\n",
    );
    let broken = text.replace('¤', " }");
    let expected = [
        one_too_many(&broken, "a()", 0),
        one_too_many(&broken, "a()", 1),
    ];
    let meant = text.replace('¤', "");
    assert_reads_as(Entry::File, &broken, &meant, &["}", "}"], &expected);
}

/// "A function takes a block as a lambda, between its parentheses" (Language specification →
/// Statements → Statements of other languages). A `,` or a `:` that the page shows ends no argument
/// before it, so the advice has the markup whole.
#[test]
fn a_comma_and_a_colon_in_text_part_no_arguments_in_the_advice_for_a_block() {
    for markup in [
        "<p>Hi, name: Ada</p>",
        "<p>a, b</p>",
        "<p>}, )</p>",
        "<p>(</p>",
    ] {
        let input = format!("g({markup}) {{ save() }}\ny = 2\n");
        let start = format!("g({markup}) ").len();
        let expected = diag(
            Code::S159,
            start..start + 1,
            "{",
            "Laros has no `g(…) { … }`",
            &format!("Pass the block as a lambda: `g({markup}, () => {{ save() }})`."),
        );
        assert_eq!(check(Entry::Body, &input).diags, [expected], "{input:?}");
    }
}
