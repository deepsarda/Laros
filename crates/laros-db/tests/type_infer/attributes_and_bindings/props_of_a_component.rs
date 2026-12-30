//! On a component, each attribute sets a prop, whatever its name, and its value has the prop's type.
//! `everyday_mistakes.rs` has the texts in quotes and the names alone.

use laros_diagnostics::messages::{T010, T017, T023, T026};

use crate::programs::{Around, assert_rows_alone};

use super::mismatch;

const SHOW: Around = Around {
    path: "ui/show.component.lr",
    item: "Show",
    before: "\
component Chip(string label = \"\", string? hint = null, number count = 0, boolean disabled = false) {
  <b>@{label}</b>
}
component Show(boolean open, boolean? maybe, string title, string? subtitle, number left) {
",
    after: "\n}\n",
};

#[test]
fn a_value_for_a_component_has_the_type_of_its_prop() {
    assert_rows_alone(
        SHOW,
        &[
            ("<Chip label=\"@{left} left\" />", &["left: number"]),
            (
                "<Chip label=@{title} hint=@{subtitle} />",
                &["title: string", "subtitle: string?"],
            ),
            ("<Chip disabled=@{open} />", &["open: boolean"]),
        ],
        vec![
            // Quotes around a value make a text of it.
            (
                "<Chip «count»=\"@{left}\" />",
                vec![
                    T023::PropIsNoText {
                        component: "Chip",
                        prop: "count",
                        expected: "number",
                    }
                    .into(),
                ],
            ),
            // `null` reaches the prop, and leaves out nothing as it does on an HTML element.
            (
                "<Chip disabled=@{«maybe»} />",
                mismatch("boolean", "boolean?"),
            ),
            (
                "<Chip label=@{«subtitle»} />",
                mismatch("string", "string?"),
            ),
        ],
    );
}

#[test]
fn an_event_of_a_component_has_the_parameters_that_the_component_gives_it() {
    let edit = Around {
        path: "ui/edit.component.lr",
        item: "Edit",
        before: "\
union Trouble = Broken
function Result<number, Trouble> check(number n) { return if (n > 9) Err(Broken) else Ok(n) }
component Picker(number value, void changed(number value)) {
  <button on:click=@{() => changed(value + 1)}>a</button>
}
component Board(void pick(string id), void moved(number from, number to)) {
  <button on:click=@{() => { pick(\"a\"); moved(1, 2) }}>a</button>
}
component Edit(number start) {
  mut number count = start
  function void save() { count = 0 }
  function void add(number by) { count += by }
  function void move(number from, number to) { count += to - from }
",
        after: "\n}\n",
    };
    assert_rows_alone(
        edit,
        &[
            (
                "<Picker value=@{1} on:changed=@{(number v) => count = v} />",
                &[
                    "1: number",
                    "count: number",
                    "v: number",
                    "(number v) => count = v: (number) => void",
                ],
            ),
            (
                "<Picker value=@{1} on:changed=@{add} />",
                &["1: number", "add: (number) => void"],
            ),
            (
                "<Board on:pick=@{(string id) => save()} />",
                &["save(): void", "(string id) => save(): (string) => void"],
            ),
            // Not only one value, as from the browser.
            (
                "<Board on:moved=@{(number from, number to) => add(to)} />",
                &[
                    "to: number",
                    "add(to): void",
                    "(number from, number to) => add(to): (number, number) => void",
                ],
            ),
            (
                "<Board on:moved=@{move} />",
                &["move: (number, number) => void"],
            ),
            // Nobody has to handle it.
            ("<Picker value=@{1} />", &["1: number"]),
        ],
        vec![
            (
                "<Picker value=@{1} on:changed=@{(string «v») => save()} />",
                vec![
                    T010::LambdaParam {
                        name: "v",
                        written: "string",
                        given: "number",
                    }
                    .into(),
                ],
            ),
            // The event is the component's own, and no "event or nothing" as on an element.
            (
                "<Board on:pick=@{«(string id, number n) => add(n)»} />",
                vec![
                    T010::LambdaParamCount {
                        found: "2 arguments",
                        given: "1 argument",
                    }
                    .into(),
                ],
            ),
            (
                "<Board on:pick=@{«move»} />",
                mismatch("(string) => void", "(number, number) => void"),
            ),
            (
                "<Picker value=@{1} on:changed=@{«add(1)»} />",
                vec![
                    T026::NotAFunction {
                        event: "on:changed",
                        found: "void",
                    }
                    .into(),
                ],
            ),
            (
                "<Picker value=@{1} on:changed=@{(number v) => «check(v)»} />",
                vec![T017::DroppedWithoutCaller {}.into()],
            ),
            (
                "<Picker value=@{1} «on:change»=@{add} />",
                vec![
                    T023::NearProp {
                        component: "Picker",
                        prop: "change",
                        near: "on:changed",
                    }
                    .into(),
                ],
            ),
        ],
    );
}
