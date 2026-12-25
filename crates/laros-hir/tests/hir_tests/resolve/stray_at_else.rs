//! An `@else` with no `@if`'s block before it is one error, `S026`, and an error node: "an error
//! node is transparent. Each part it holds becomes nodes and links as usual" (Compiler → 4. Error
//! nodes, rule 1). So the block it stands before is code of the body still, whose names resolve,
//! and a wrong one is an error of its own.

use laros_diagnostics::Code;
use laros_hir::FileKind;

use crate::resolve::resolve_first_item;
use crate::resolve::whole_file::{Found, not_declared, resolve_whole_file};

/// `S026` at the `@else` at `at`.
fn no_if_to_continue(at: &str) -> Found {
    Found {
        code: Code::S026,
        at: String::from(at),
        text: String::from("@else"),
        message: String::from(
            "this @else doesn't follow an @if block, so there's nothing for it to continue",
        ),
        fix: String::from(
            "Write `else` after the closing } of an @if, with no text between them. To show the text \"@else\", write `\\@else`.",
        ),
    }
}

/// Asserts the errors of the component `C`, whose one prop is `x` and whose body is `markup`, at
/// line 2 and column 3, and the names `markup` writes.
fn assert_markup(markup: &str, errors: &[Found], names: &[&str]) {
    let src = format!("component C(string x) {{\n  {markup}\n}}\n");
    let file = resolve_whole_file("components/c.component.lr", &src);
    assert_eq!(file.errors, errors, "{src}");
    let prop: &[&str] = &["1:13 string = std string"];
    assert_eq!(file.names, [prop, names].concat(), "{src}");
}

#[test]
fn the_block_after_a_stray_at_else_is_code_whose_names_resolve() {
    assert_markup(
        "<div>@else { <p>@{nope}</p> }</div>",
        &[no_if_to_continue("2:8"), not_declared("2:21", "nope")],
        &["2:21 nope = unknown"],
    );
    // After text, and where white space is the text's own.
    assert_markup(
        "<pre>hi @else { <b>@{x} @{nope}</b> } there</pre>",
        &[no_if_to_continue("2:11"), not_declared("2:29", "nope")],
        &["2:24 x = local 1:20", "2:29 nope = unknown"],
    );
}

#[test]
fn a_declaration_in_the_block_after_a_stray_at_else_is_in_scope_there_alone() {
    assert_markup(
        "<div>@else { string city = x; <p>@{city}</p> } @{city}</div>",
        &[no_if_to_continue("2:8"), not_declared("2:52", "city")],
        &[
            "2:16 string = std string",
            "2:30 x = local 1:20",
            "2:38 city = local 2:23",
            "2:52 city = unknown",
        ],
    );
}

#[test]
fn a_stray_at_else_inside_anothers_block_is_an_error_of_its_own() {
    assert_markup(
        "<p>@else {\n    <i>@else { nope }</i> }</p>",
        &[
            no_if_to_continue("2:6"),
            no_if_to_continue("3:8"),
            not_declared("3:16", "nope"),
        ],
        &["3:16 nope = unknown"],
    );
}

/// What follows an `@else if` with nothing to continue is text, its braces and names included.
#[test]
fn what_follows_a_stray_at_else_if_is_text_and_names_nothing() {
    assert_markup(
        "<p>hi @else if (nope) { nope }</p>",
        &[no_if_to_continue("2:9")],
        &[],
    );
}

/// The whole body: the block is the `<div>`'s one child, as a block of statements, and holds the
/// `<p>`.
#[test]
fn the_block_after_a_stray_at_else_is_a_child_of_the_element_around_it() {
    let (body, _) = resolve_first_item(
        "components/c.component.lr",
        FileKind::Component,
        "component C() {\n  <div>@else { <p>@{nope}</p> }</div>\n}\n",
        true,
    );
    assert_eq!(
        body.dump(),
        concat!(
            "root: b1\n",
            "blocks:\n",
            "  b0: Block { stmts: [Idx(0)], role: Markup }\n",
            "  b1: Block { stmts: [Idx(2)], role: Markup }\n",
            "stmts:\n",
            "  s0: Markup(Idx(0))\n",
            "  s1: Expr(Idx(1))\n",
            "  s2: Markup(Idx(1))\n",
            "exprs:\n",
            "  e0: Path(Path { segments: [Name(\"nope\")] })\n",
            "  e1: Block(Idx(0))\n",
            "elements:\n",
            "  el0: Element { tag: Name(\"p\"), is_component: false, self_closing: false, attrs: [], children: [Insertion(Idx(0))] }\n",
            "  el1: Element { tag: Name(\"div\"), is_component: false, self_closing: false, attrs: [], children: [Stmt(Idx(1))] }\n",
        )
    );
}
