//! Code nested more than 1,000 levels deep is one error at the first construct over the
//! limit, and that construct is one error node up to its matching close
//! (Language specification → Lexical structure → Source text; Compiler → 10. The front end →
//! The parser → Recovery, "Nesting stops at 1,000 levels"). An element's level opens at its `<`.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use super::on_small_stack;
use crate::{Checked, Diag, Entry, check, diag};

fn too_deep(at: usize, text: &str) -> Diag {
    diag(
        Code::S019,
        at..at + text.len(),
        text,
        "this code nests more than 1,000 levels deep, counting brackets, blocks and elements together",
        "Move part of it into a function or a component of its own.",
    )
}

/// Asserts the error nodes, in source order, hold exactly `subtrees`.
fn assert_error_nodes(checked: &Checked, subtrees: &[String]) {
    let errors: Vec<String> = checked
        .root()
        .descendants()
        .filter(|n| n.kind() == SyntaxKind::ERROR)
        .map(|n| n.text().to_string())
        .collect();
    assert_eq!(errors, subtrees);
}

/// Asserts the one error node holds exactly `subtree`.
fn assert_one_error_node(checked: &Checked, subtree: &str) {
    assert_error_nodes(checked, &[subtree.to_owned()]);
}

#[test]
fn the_1001st_paren_is_the_one_error() {
    on_small_stack(|| {
        let input = format!("number x = {}1{}\n", "(".repeat(1_005), ")".repeat(1_005));
        let checked = check(Entry::Body, &input);
        let at = "number x = ".len() + 1_000;
        assert_eq!(checked.diags, [too_deep(at, "(")]);
        assert_one_error_node(&checked, &format!("{}1{}", "(".repeat(5), ")".repeat(5)));
        assert_eq!(checked.count(SyntaxKind::PAREN_EXPR), 1_000);
    });
}

#[test]
fn a_300_level_generic_type_is_well_within_the_limit() {
    on_small_stack(|| {
        let input = format!("{}number{} x = null\n", "Box<".repeat(300), ">".repeat(300));
        let checked = check(Entry::Body, &input);
        assert_eq!(checked.diags, []);
        assert_eq!(checked.count(SyntaxKind::TYPE_ARG_LIST), 300);
    });
}

#[test]
fn an_insertion_inside_1000_elements_is_the_one_error_and_content_resumes_after_it() {
    on_small_stack(|| {
        let input = format!(
            "{}@{{ {{ a }} @{{ b }} }}after{}",
            "<div>".repeat(1_000),
            "</div>".repeat(1_000)
        );
        let checked = check(Entry::Content, &input);
        assert_eq!(checked.diags, [too_deep(5_000, "@{")]);
        assert_one_error_node(&checked, "@{ { a } @{ b } }");
        let error = checked
            .root()
            .descendants()
            .find(|n| n.kind() == SyntaxKind::ERROR)
            .unwrap();
        let after = error
            .next_sibling_or_token()
            .expect("text after the insertion");
        assert_eq!(after.kind(), SyntaxKind::MARKUP_TEXT);
        assert_eq!(after.as_token().unwrap().text(), "after");
        assert_eq!(checked.count(SyntaxKind::ELEMENT), 1_000);
    });
}

#[test]
fn a_string_brace_in_an_over_deep_insertion_is_text_not_a_close() {
    on_small_stack(|| {
        let input = format!(
            "{}@{{ \"}}\" }}after{}",
            "<div>".repeat(1_000),
            "</div>".repeat(1_000)
        );
        let checked = check(Entry::Content, &input);
        assert_eq!(checked.diags, [too_deep(5_000, "@{")]);
        assert_one_error_node(&checked, "@{ \"}\" }");
        assert_eq!(checked.count(SyntaxKind::ELEMENT), 1_000);
    });
}

#[test]
fn an_attribute_insertion_on_the_1000th_element_is_over_the_limit() {
    on_small_stack(|| {
        let input = format!(
            "{}<div title=\"pre@{{ (1) }}post\" />{}",
            "<div>".repeat(999),
            "</div>".repeat(999)
        );
        let checked = check(Entry::Content, &input);
        let at = 999 * "<div>".len() + "<div title=\"pre".len();
        assert_eq!(checked.diags, [too_deep(at, "@{")]);
        assert_one_error_node(&checked, "@{ (1) }");
        let attr = checked
            .root()
            .descendants()
            .find(|n| n.kind() == SyntaxKind::TAG_ATTRIBUTE)
            .expect("the title attribute");
        assert_eq!(attr.text(), "title=\"pre@{ (1) }post\"");
        // Attribute text resumes after the error node.
        let error = attr
            .descendants()
            .find(|n| n.kind() == SyntaxKind::ERROR)
            .expect("the error node inside the attribute");
        let post = error
            .next_sibling_or_token()
            .expect("text after the insertion");
        assert_eq!(post.kind(), SyntaxKind::ATTR_TEXT);
        assert_eq!(post.as_token().unwrap().text(), "post");
    });
}

#[test]
fn the_1001st_record_literal_brace_is_the_one_error() {
    on_small_stack(|| {
        let input = format!("v = {}1{}\n", "A { x: ".repeat(1_005), " }".repeat(1_005));
        let checked = check(Entry::Body, &input);
        let at = "v = ".len() + 1_000 * "A { x: ".len() + "A ".len();
        assert_eq!(checked.diags, [too_deep(at, "{")]);
        assert_one_error_node(
            &checked,
            &format!("{{ x: {}1{}", "A { x: ".repeat(4), " }".repeat(5)),
        );
    });
}

#[test]
fn the_1001st_interpolation_is_the_one_error_and_its_strings_stay_strings() {
    on_small_stack(|| {
        let input = format!(
            "s = {}\"ok\"{}\n",
            "\"${".repeat(1_005),
            "}\"".repeat(1_005)
        );
        let checked = check(Entry::Body, &input);
        let at = "s = ".len() + 1_000 * "\"${".len() + 1;
        assert_eq!(checked.diags, [too_deep(at, "${")]);
        assert_one_error_node(
            &checked,
            &format!("${{{}\"ok\"{}}}", "\"${".repeat(4), "}\"".repeat(4)),
        );
    });
}

#[test]
fn the_1001st_match_paren_is_the_one_error() {
    on_small_stack(|| {
        let open = "match (x) { _ => ";
        let input = format!("m = {}1{}\n", open.repeat(1_005), " }".repeat(1_005));
        let checked = check(Entry::Body, &input);
        let at = "m = ".len() + 1_000 * open.len() + "match ".len();
        assert_eq!(checked.diags, [too_deep(at, "(")]);
        // The `(` and the `{` of the 1,001st match both open level 1,001: each is wrapped
        // whole, and the limit is reported once.
        assert_error_nodes(
            &checked,
            &[
                "(x)".to_owned(),
                format!("{{ _ => {}1{}", open.repeat(4), " }".repeat(5)),
            ],
        );
    });
}

#[test]
fn the_1001st_match_in_a_markup_match_chain_is_the_one_error() {
    on_small_stack(|| {
        let open = "match (x) { _ => ";
        let input = format!(
            "@{open}{}<p>ok</p>{}",
            open.repeat(1_004),
            " }".repeat(1_005)
        );
        let checked = check(Entry::Content, &input);
        let at = 1 + 1_000 * open.len() + "match ".len();
        assert_eq!(checked.diags, [too_deep(at, "(")]);
        assert_error_nodes(
            &checked,
            &[
                "(x)".to_owned(),
                format!("{{ _ => {}<p>ok</p>{}", open.repeat(4), " }".repeat(5)),
            ],
        );
    });
}

#[test]
fn an_over_deep_element_is_one_error_node_up_to_its_matching_close_tag() {
    on_small_stack(|| {
        let input = format!(
            "component D(string s) {{\n{}@{{s}}{}\n}}\n",
            "<div>".repeat(1_005),
            "</div>".repeat(1_005)
        );
        let checked = check(Entry::File, &input);
        let at = "component D(string s) {\n".len() + 999 * "<div>".len();
        assert_eq!(checked.diags, [too_deep(at, "<")]);
        assert_one_error_node(
            &checked,
            &format!("{}@{{s}}{}", "<div>".repeat(6), "</div>".repeat(6)),
        );
        assert_eq!(checked.count(SyntaxKind::ELEMENT), 999);
    });
}

#[test]
fn nested_at_braces_in_code_are_each_an_error_until_the_limit() {
    on_small_stack(|| {
        let open = "@{\n";
        let input = format!("{}1{}", open.repeat(1_005), " }".repeat(1_005));
        let checked = check(Entry::Body, &input);
        let mut expected: Vec<Diag> = (0..1_000)
            .map(|i| i * open.len())
            .map(|start| {
                diag(
                    Code::S062,
                    start..start + 2,
                    "@{",
                    "this place is code already, so @{ } isn't needed here",
                    "Write the expression directly without `@{ }`.",
                )
            })
            .collect();
        expected.push(too_deep(1_000 * open.len(), "@{"));
        assert_eq!(checked.diags, expected);
    });
}

/// The spec's own case: "A `List<List<…>>` 1,001 levels deep: the nesting error, at its
/// 1,001st `<`". The `<` of a list of type arguments opens a level like any bracket, and the
/// innermost list, from that `<` to its `>`, is the error node.
#[test]
fn a_list_of_lists_1001_deep_is_the_one_error_at_its_1001st_angle() {
    on_small_stack(|| {
        let input = format!(
            "{}number{} x = null\n",
            "List<".repeat(1_001),
            ">".repeat(1_001)
        );
        let checked = check(Entry::Body, &input);
        let at = 1_000 * "List<".len() + "List".len();
        assert_eq!(checked.diags, [too_deep(at, "<")]);
        assert_one_error_node(&checked, "<number>");
        assert_eq!(checked.count(SyntaxKind::TYPE_ARG_LIST), 1_000);
    });
}

#[test]
fn the_1001st_list_bracket_is_the_one_error() {
    on_small_stack(|| {
        let input = format!("x = {}1{}\n", "[".repeat(1_005), "]".repeat(1_005));
        let checked = check(Entry::Body, &input);
        let at = "x = ".len() + 1_000;
        assert_eq!(checked.diags, [too_deep(at, "[")]);
        assert_one_error_node(&checked, &format!("{}1{}", "[".repeat(5), "]".repeat(5)));
        assert_eq!(checked.count(SyntaxKind::LIST_EXPR), 1_000);
    });
}

#[test]
fn the_1001st_call_argument_list_is_the_one_error() {
    on_small_stack(|| {
        let input = format!("x = {}1{}\n", "f(".repeat(1_005), ")".repeat(1_005));
        let checked = check(Entry::Body, &input);
        let at = "x = ".len() + 1_000 * "f(".len() + "f".len();
        assert_eq!(checked.diags, [too_deep(at, "(")]);
        assert_one_error_node(&checked, &format!("({}1{}", "f(".repeat(4), ")".repeat(5)));
        assert_eq!(checked.count(SyntaxKind::ARG_LIST), 1_000);
    });
}

/// A block's `{` opens a level too. Inside a `[`, each `match (x) { _ => { … } }` opens its `(`
/// and its arms' `{` one level deeper and its arm's block one more, so the 500th match's arm
/// block is the 1,001st level: the one error is at that block's `{`, and the block, to its `}`,
/// is the error node; the arms' list around it still closes.
#[test]
fn the_1001st_level_at_a_blocks_brace_is_the_one_error() {
    on_small_stack(|| {
        let open = "match (x) { _ => { ";
        let input = format!("y = [{}1{}]\n", open.repeat(500), " } }".repeat(500));
        let checked = check(Entry::Body, &input);
        let at = "y = [".len() + 499 * open.len() + "match (x) { _ => ".len();
        assert_eq!(checked.diags, [too_deep(at, "{")]);
        assert_one_error_node(&checked, "{ 1 }");
        assert_eq!(checked.count(SyntaxKind::MATCH_EXPR), 500);
    });
}
