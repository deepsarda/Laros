//! A lambda's body, an arm's value and a branch are each an `Expression` (Language specification →
//! Expressions → Grammar; Patterns), so what follows the `}` of a map, a record's fields or a
//! `match` there belongs to it, as it does after any other value. An `if` that starts a statement
//! is an `IfStmt`, which ends at its last `}`.
//!
//! Each tree is written out: a node is `KIND[…]`, a token its text.

use laros_diagnostics::Code;
use laros_syntax::{SyntaxElement, SyntaxNode};

use crate::{Entry, at, check, diag};

/// The whole tree of `node` but its trivia, on one line.
fn shape(node: &SyntaxNode) -> String {
    let parts: Vec<String> = node
        .children_with_tokens()
        .filter_map(|element| match element {
            SyntaxElement::Node(node) => Some(shape(&node)),
            SyntaxElement::Token(token) if token.kind().is_trivia() => None,
            SyntaxElement::Token(token) => Some(token.text().to_owned()),
        })
        .collect();
    format!("{:?}[{}]", node.kind(), parts.join(" "))
}

/// Asserts that each text of a body, on its own, has no error and is one statement of that shape.
#[track_caller]
fn assert_one_statement(cases: &[(&str, &str)]) {
    for (input, expected) in cases {
        let checked = check(Entry::Body, input);
        assert_eq!(checked.diags, [], "{input:?}");
        assert_eq!(
            shape(&checked.root()),
            format!("SOURCE_FILE[{expected}]"),
            "{input:?}"
        );
    }
}

#[test]
fn a_lambdas_map_or_fields_go_on_after_their_brace() {
    assert_one_statement(&[
        (
            "x = () => { a: 1 }.b",
            "ASSIGN_STMT[PATH_EXPR[x] = LAMBDA_EXPR[PARAM_LIST[( )] => \
             FIELD_EXPR[BRACES_EXPR[{ RECORD_FIELD[NAME_REF[a] : LITERAL_EXPR[1]] }] . b]]]",
        ),
        (
            "x = (Todo t) => { \"id\": t.id }.size",
            "ASSIGN_STMT[PATH_EXPR[x] = LAMBDA_EXPR[PARAM_LIST[( PARAM[NAME_TYPE[Todo] NAME_DEF[t]] )] => \
             FIELD_EXPR[MAP_EXPR[{ MAP_ENTRY[STRING_EXPR[\" id \"] : FIELD_EXPR[PATH_EXPR[t] . id]] }] . size]]]",
        ),
        (
            "x = () => { \"a\": 1 } == y",
            "ASSIGN_STMT[PATH_EXPR[x] = LAMBDA_EXPR[PARAM_LIST[( )] => \
             BIN_EXPR[MAP_EXPR[{ MAP_ENTRY[STRING_EXPR[\" a \"] : LITERAL_EXPR[1]] }] == PATH_EXPR[y]]]]",
        ),
    ]);
}

#[test]
fn an_arms_fields_go_on_after_their_brace_and_the_next_arm_is_its_own() {
    assert_one_statement(&[(
        "x = match (s) { A => { a: 1 }.b; _ => 2 }",
        "ASSIGN_STMT[PATH_EXPR[x] = MATCH_EXPR[match ( PATH_EXPR[s] ) { \
         MATCH_ARM[CASE_PAT[A] => FIELD_EXPR[BRACES_EXPR[{ RECORD_FIELD[NAME_REF[a] : LITERAL_EXPR[1]] }] . b]] ; \
         MATCH_ARM[WILDCARD_PAT[_] => LITERAL_EXPR[2]] }]]",
    )]);
}

#[test]
fn a_branchs_fields_go_on_after_their_brace() {
    assert_one_statement(&[
        (
            "x = if (c) { a: 1 }.b else 2",
            "ASSIGN_STMT[PATH_EXPR[x] = IF_EXPR[if CONDITION[( PATH_EXPR[c] )] \
             FIELD_EXPR[BRACES_EXPR[{ RECORD_FIELD[NAME_REF[a] : LITERAL_EXPR[1]] }] . b] \
             ELSE_BRANCH[else LITERAL_EXPR[2]]]]",
        ),
        // The `.b` is the `else` branch's, and never the whole `if`'s.
        (
            "x = if (c) 1 else { a: 1 }.b",
            "ASSIGN_STMT[PATH_EXPR[x] = IF_EXPR[if CONDITION[( PATH_EXPR[c] )] LITERAL_EXPR[1] \
             ELSE_BRANCH[else FIELD_EXPR[BRACES_EXPR[{ RECORD_FIELD[NAME_REF[a] : LITERAL_EXPR[1]] }] . b]]]]",
        ),
    ]);
}

/// A `MatchExpr` is a `Primary` wherever it stands, and a `.` on the line below goes on with it.
#[test]
fn a_match_that_starts_a_statement_goes_on_after_its_brace() {
    let arms =
        "MATCH_ARM[CASE_PAT[A] => PATH_EXPR[f]] ; MATCH_ARM[WILDCARD_PAT[_] => PATH_EXPR[g]]";
    let call = format!(
        "EXPR_STMT[CALL_EXPR[FIELD_EXPR[MATCH_EXPR[match ( PATH_EXPR[s] ) {{ {arms} }}] . run] ARG_LIST[( )]]]"
    );
    assert_one_statement(&[
        ("match (s) { A => f; _ => g }.run()", &call),
        ("match (s) { A => f; _ => g }\n  .run()", &call),
    ]);

    let input = "component C() {\n  <p>@{match (s) { A => f; _ => g }.b}</p>\n}\n";
    let checked = check(Entry::File, input);
    assert_eq!(checked.diags, []);
    assert_eq!(
        shape(&checked.root()),
        format!(
            "SOURCE_FILE[COMPONENT_DECL[component NAME_DEF[C] PARAM_LIST[( )] BLOCK[{{ \
             EXPR_STMT[ELEMENT[START_TAG[< p >] CONTENT[INSERTION_EXPR[@{{ \
             EXPR_STMT[FIELD_EXPR[MATCH_EXPR[match ( PATH_EXPR[s] ) {{ {arms} }}] . b]] }}]] \
             END_TAG[</ p >]]] }}]]]"
        )
    );
}

/// `(` isn't a token that only continues, so the line break ends the `match` above it.
#[test]
fn a_match_above_a_value_in_parentheses_is_a_statement_of_its_own() {
    assert_one_statement(&[(
        "match (s) { A => f(); _ => g() }\n(b).c()",
        "EXPR_STMT[MATCH_EXPR[match ( PATH_EXPR[s] ) { \
         MATCH_ARM[CASE_PAT[A] => CALL_EXPR[PATH_EXPR[f] ARG_LIST[( )]]] ; \
         MATCH_ARM[WILDCARD_PAT[_] => CALL_EXPR[PATH_EXPR[g] ARG_LIST[( )]]] }]] \
         EXPR_STMT[CALL_EXPR[FIELD_EXPR[PAREN_EXPR[( PATH_EXPR[b] )] . c] ARG_LIST[( )]]]",
    )]);
}

#[test]
fn nothing_goes_on_after_an_if_statement() {
    let input = "if (a) { b } else { c }.d()";
    let checked = check(Entry::Body, input);
    assert_eq!(
        checked.diags,
        [diag(
            Code::S077,
            at(input, ".d()", 0),
            ".d()",
            "`.d()` can't start a statement",
            "Remove it, or complete the statement it belongs to.",
        )]
    );
    assert_eq!(
        shape(&checked.root()),
        "SOURCE_FILE[IF_STMT[if CONDITION[( PATH_EXPR[a] )] BLOCK[{ EXPR_STMT[PATH_EXPR[b]] }] \
         ELSE_BRANCH[else BLOCK[{ EXPR_STMT[PATH_EXPR[c]] }]]] ERROR[. d ( )]]"
    );
}

/// The `match` that a component's body shows is markup, which has no fields.
#[test]
fn nothing_goes_on_after_a_match_that_a_component_shows() {
    let input = "component C() {\n  match (s) { A => <p>a</p>; _ => <p>b</p> }.d\n}\n";
    let checked = check(Entry::File, input);
    assert_eq!(
        checked.diags,
        [diag(
            Code::S077,
            at(input, ".d", 0),
            ".d",
            "`.d` can't start a statement",
            "Remove it, or complete the statement it belongs to.",
        )]
    );
    let shown = |text: &str| format!("ELEMENT[START_TAG[< p >] CONTENT[{text}] END_TAG[</ p >]]");
    assert_eq!(
        shape(&checked.root()),
        format!(
            "SOURCE_FILE[COMPONENT_DECL[component NAME_DEF[C] PARAM_LIST[( )] BLOCK[{{ \
             EXPR_STMT[MATCH_EXPR[match ( PATH_EXPR[s] ) {{ MATCH_ARM[CASE_PAT[A] => {}] ; \
             MATCH_ARM[WILDCARD_PAT[_] => {}] }}]] ERROR[. d] }}]]]",
            shown("a"),
            shown("b")
        )
    );
}
