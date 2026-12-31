//! `on:` takes a function with no parameter, or with the event. What it gives is dropped, unless it's a `Result`.
//! Which type of the browser an event has is in `packages::dom`.

use laros_diagnostics::messages::{T017, T026};

use crate::programs::{Around, Says, assert_rows_alone};

use super::mismatch;

const EDIT: Around = Around {
    path: "ui/edit.component.lr",
    item: "Edit",
    before: "\
union Trouble = Broken
function Result<number, Trouble> check(number n) { return if (n > 9) Err(Broken) else Ok(n) }
component Edit(number start) {
  mut number count = start
  function void save() { count = 0 }
  function void add(number by) { count += by }
  function void move(number from, number to) { count += to - from }
  function number total() {
    log.debug(\"Asked\")
    return count
  }
  function Result<number, Trouble> tryIt() { return check(count) }
",
    after: "\n}\n",
};

fn no_function(event: &str, found: &str) -> Vec<Says> {
    vec![T026::NotAFunction { event, found }.into()]
}

/// A function that takes or gives something else than a handler does.
fn other_function(found: &str) -> Vec<Says> {
    mismatch("() => void", found)
}

fn too_many_parameters(found: &str) -> Vec<Says> {
    vec![T026::HandlerParameters { found }.into()]
}

fn dropped_result() -> Vec<Says> {
    vec![T017::DroppedWithoutCaller {}.into()]
}

#[test]
fn a_handler_is_a_function_with_no_parameter_or_with_the_event() {
    assert_rows_alone(
        EDIT,
        &[
            (
                "<button on:click=@{() => count += 1}>a</button>",
                &["count: number", "1: number", "() => count += 1: () => void"],
            ),
            ("<button on:click=@{save}>a</button>", &["save: () => void"]),
            (
                "<button on:click=@{() => { save(); add(2) }}>a</button>",
                &[
                    "save(): void",
                    "2: number",
                    "add(2): void",
                    "() => { save(); add(2) }: () => void",
                ],
            ),
            (
                "<button on:click=@{() => move(1, 2)}>a</button>",
                &[
                    "1: number",
                    "2: number",
                    "move(1, 2): void",
                    "() => move(1, 2): () => void",
                ],
            ),
            // The value of the call is dropped.
            (
                "<button on:click=@{() => total()}>a</button>",
                &["total(): number", "() => total(): () => void"],
            ),
            (
                "<Window on:online=@{() => save()} />",
                &["save(): void", "() => save(): () => void"],
            ),
            (
                "<input on:input=@{(dom.InputEvent typed) => save()} />",
                &[
                    "save(): void",
                    "(dom.InputEvent typed) => save(): (dom.InputEvent) => void",
                ],
            ),
        ],
        vec![
            // Runs while the page is drawn, and not on the click.
            (
                "<button on:click=@{«save()»}>a</button>",
                no_function("on:click", "void"),
            ),
            (
                "<button on:click=@{«add(2)»}>a</button>",
                no_function("on:click", "void"),
            ),
            (
                "<button on:click=@{«count»}>a</button>",
                no_function("on:click", "number"),
            ),
            // The event is all that it gets.
            (
                "<button on:click=@{«(dom.MouseEvent e, number n) => add(n)»}>a</button>",
                too_many_parameters("2 values"),
            ),
            (
                "<button on:click=@{«(number a, number b) => count += a»}>a</button>",
                too_many_parameters("2 values"),
            ),
            // Nothing says which numbers.
            (
                "<button on:click=@{«add»}>a</button>",
                too_many_parameters("1 value"),
            ),
            (
                "<button on:click=@{«move»}>a</button>",
                too_many_parameters("2 values"),
            ),
        ],
    );
}

#[test]
fn a_handler_may_take_the_event() {
    assert_rows_alone(
        EDIT,
        &[
            (
                "<label>a <input on:keydown=@{(dom.KeyboardEvent e) => { save(); add(2) }} /></label>",
                &[
                    "save(): void",
                    "2: number",
                    "add(2): void",
                    "(dom.KeyboardEvent e) => { save(); add(2) }: (dom.KeyboardEvent) => void",
                ],
            ),
            (
                "function void typed(dom.KeyboardEvent e) { save() }\n<label>a <input on:keydown=@{typed} /></label>",
                &["save(): void", "typed: (dom.KeyboardEvent) => void"],
            ),
        ],
        vec![],
    );
}

#[test]
fn a_handler_drops_no_result() {
    assert_rows_alone(
        EDIT,
        &[(
            "<button on:click=@{() => { count = check(1).orBug(\"small\") }}>a</button>",
            &[
                "count: number",
                "1: number",
                "check(1): Result<number, Trouble>",
                "\"small\": string",
                "check(1).orBug(\"small\"): number",
                "() => { count = check(1).orBug(\"small\") }: () => void",
            ],
        )],
        vec![
            (
                "<button on:click=@{() => «check(1)»}>a</button>",
                dropped_result(),
            ),
            (
                "<button on:click=@{() => {\n  «check(1)»\n  save()\n}}>a</button>",
                dropped_result(),
            ),
            (
                "<button on:click=@{«tryIt»}>a</button>",
                other_function("() => Result<number, Trouble>"),
            ),
        ],
    );
}

/// "The value is dropped. A `Result` can't be dropped this way", and in a branch it isn't either.
#[test]
fn a_branch_of_a_handler_drops_no_result() {
    assert_rows_alone(
        EDIT,
        &[
            (
                "<button on:click=@{() => if (count > 0) total() else save()}>a</button>",
                &[
                    "count: number",
                    "0: number",
                    "count > 0: boolean",
                    "total(): number",
                    "save(): void",
                    "if (count > 0) total() else save(): void",
                    "() => if (count > 0) total() else save(): () => void",
                ],
            ),
            (
                "<button on:click=@{() => { if (count > 0) { total() } else { save() } }}>a</button>",
                &[
                    "count: number",
                    "0: number",
                    "count > 0: boolean",
                    "total(): number",
                    "save(): void",
                    "() => { if (count > 0) { total() } else { save() } }: () => void",
                ],
            ),
        ],
        vec![
            (
                "<button on:click=@{() => { if (count > 0) { «check(1)» } else { save() } }}>a</button>",
                dropped_result(),
            ),
            (
                "<button on:click=@{() => { if (count > 0) { save() } else { «check(1)» } }}>a</button>",
                dropped_result(),
            ),
            (
                "<button on:click=@{() => { if (count > 0) { if (count > 1) { «check(1)» } } }}>a</button>",
                dropped_result(),
            ),
            (
                "<button on:click=@{() => if (count > 0) «check(1)» else save()}>a</button>",
                dropped_result(),
            ),
            (
                "<button on:click=@{() => match (count) { 0 => «check(1)»; _ => save() }}>a</button>",
                dropped_result(),
            ),
        ],
    );
}

/// A call may do something, and a value alone does nothing.
#[test]
fn a_handler_that_only_names_a_value_has_an_error() {
    let unused = || vec![T017::UnusedValue { found: "number" }.into()];
    assert_rows_alone(
        EDIT,
        &[(
            "<button on:click=@{() => { total() }}>a</button>",
            &["total(): number", "() => { total() }: () => void"],
        )],
        vec![
            ("<button on:click=@{() => «count»}>a</button>", unused()),
            (
                "<button on:click=@{() => { «count + 1» }}>a</button>",
                unused(),
            ),
            (
                "<button on:click=@{() => if (count > 0) «count» else save()}>a</button>",
                unused(),
            ),
        ],
    );
}
