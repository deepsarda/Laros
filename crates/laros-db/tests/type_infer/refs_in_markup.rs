//! `ref=@{box}` takes the name of a `ref` that the component declares (Language specification → Declarations → ref, mount
//! and effect; API reference → 12.2 What a body declares).

use laros_diagnostics::Message;
use laros_diagnostics::messages::{F007, T026};

use crate::clauses::assert_errors_beside;

const COMPONENT: &str = "ui/search.component.lr";

#[track_caller]
fn assert_errors(rows: Vec<(&'static str, Vec<Message>)>) {
    let rows = rows
        .into_iter()
        .map(|(program, says)| (COMPONENT, program, says));
    assert_errors_beside(&[], |_| String::new(), rows.collect());
}

fn no_ref() -> Vec<Message> {
    vec![T026::NotARef {}.into()]
}

#[test]
fn it_takes_nothing_but_a_ref() {
    assert_errors(vec![
        (
            "component Search() {\n  mut string box = \"\"\n  <button on:click=@{() => box = \"a\"}>@{box}</button>\n  <input «ref»=@{box} />\n}",
            no_ref(),
        ),
        (
            "component Search(List<string> names) { <input «ref»=@{names} /> }",
            no_ref(),
        ),
        // As in Vue.
        (
            "component Search() {\n  ref dom.HTMLInputElement box\n  effect { box.focus() }\n  <input «ref»=\"box\" />\n}",
            no_ref(),
        ),
        ("component Search() { <input «ref» /> }", no_ref()),
        ("component Search() { <input «ref»=@{null} /> }", no_ref()),
        // As in React.
        (
            "component Search() { <input «ref»=@{(dom.HTMLInputElement box) => box.focus()} /> }",
            no_ref(),
        ),
        (
            "component Search() {\n  <input «ref»=@{\"box\"} />\n}",
            no_ref(),
        ),
        // The name of a state that holds an element is none either.
        (
            "\
component Search() {
  mut dom.HTMLInputElement? box = null
  <input «ref»=@{box} on:focus=@{() => log.info(\"seen\", empty: box == null)} />
}",
            no_ref(),
        ),
    ]);
}

#[test]
fn a_ref_of_the_component_is_right() {
    assert_errors(vec![
        (
            "component Search() {\n  ref dom.HTMLInputElement box\n  effect { box.focus() }\n  <input ref=@{box} />\n}",
            vec![],
        ),
        // Its element can be missing.
        (
            "\
component Search() {
  mut boolean open = false
  ref dom.HTMLInputElement? box
  effect { box?.focus() }
  <button on:click=@{() => open = true}>Search</button>
  if (open) { <input ref=@{box} /> }
}",
            vec![],
        ),
        (
            "component Search() {\n  ref dom.HTMLDivElement end\n  effect { end.scrollIntoView() }\n  <div ref=@{end}></div>\n}",
            vec![],
        ),
    ]);
}

/// The mistake is in the name.
#[test]
fn an_unknown_name_is_one_error() {
    assert_errors(vec![(
        "component Search() { <input ref=@{«box»} /> }",
        vec![F007::UnknownOrAText { name: "box" }.into()],
    )]);
}
