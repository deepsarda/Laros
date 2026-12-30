//! "To declare an event, add a function prop that returns `void`. The parent handles it with `on:changed`" (Laros
//! tutorial → Components → Events; API reference → 12.5 Events). So a tag that writes the name alone has an error, and
//! `laros fix` puts the `on:` in front. A function prop that gives something back is no event, and has no `on:`.

use laros_db::{ItemId, infer};
use laros_diagnostics::messages::{S020, S078, T023, T026};

use crate::programs::{
    Program, Says, after_the_quick_fixes, assert_no_row_is_wrong, unmarked, wrong_errors,
};
use crate::rows_in_a_project::assert_files;
use crate::{item_key, make_db};

const PATH: &str = "ui/show.component.lr";

const COMPONENTS: &str = "\
component Chip(string title = \"\", void click(), void closed()) {
  <button type=\"button\" on:click=@{() => { click(); closed() }}>@{title}</button>
}
component Pick(void onPick(string id)) {
  <button type=\"button\" on:click=@{() => onPick(\"a\")}>x</button>
}
component Table<T>(List<T> rows, Markup row(T value), string format(number n), void picked(T value)) {
  <p>@{format(rows.length)}</p>
  derived T? first = rows[0]
  match (first) {
    null => nothing
    T value => <button type=\"button\" on:click=@{() => picked(value)}>@{row(value)}</button>
  }
}
component Menu(List<() => void> actions, () => void done) {
  <button type=\"button\" on:click=@{done}>@{actions.length}</button>
}
component Ask<T>(T value, Markup row(T value), ((T) => void)? onDone = null) {
  <button type=\"button\" on:click=@{() => {
    ((T) => void)? done = onDone
    if (done != null) { done(value) }
  }}>@{row(value)}</button>
}
component Pad(void key(string k), string label = \"\") {
  <input aria-label=@{label} on:keydown=@{(dom.KeyboardEvent e) => key(e.key)} />
}
function void save() { log.info(\"a\") }
";

/// The markup of a component that has the event `click` itself, with the components above it.
fn page(markup: &str) -> String {
    format!("{COMPONENTS}component Show(List<number> numbers, void click()) {{\n{markup}\n}}\n")
}

fn program(source: &str) -> Program<'_> {
    Program {
        path: PATH,
        item: "Show",
        source,
        beside: &[],
    }
}

fn without_on(component: &str, event: &str) -> Says {
    T023::EventWithoutOn { component, event }.into()
}

/// Whether `laros fix` makes every change by itself.
fn all_changes_are_safe(source: &str) -> bool {
    let db = make_db(&[(PATH, source)]);
    let item = ItemId::new(&db, item_key(&db, PATH, "Show"));
    let errors = &infer(&db, item).diagnostics;
    errors
        .iter()
        .filter_map(|it| it.edit.as_ref())
        .all(|it| it.safe)
}

/// Checks mistakes: a tag with its places marked, what's said there, and the tag that `laros fix` makes of it, with what's
/// still said there.
#[track_caller]
fn assert_mended(rows: Vec<(&str, Vec<Says>, &str, Vec<Says>)>) {
    let count = rows.len();
    let mut wrong = Vec::new();
    for (mistake, says, mended, says_after) in rows {
        let (before, after) = (page(mistake), page(mended));
        if let Some(difference) = wrong_errors(program(&before), &says) {
            wrong.push(format!("{mistake}\n{difference}"));
        }
        if let Some(difference) = wrong_errors(program(&after), &says_after) {
            wrong.push(format!("{mended}\n{difference}"));
        }
        let written = after_the_quick_fixes(program(&before));
        if written != unmarked(&after).0 {
            wrong.push(format!("{mistake}\n  is mended to:\n{written}"));
        }
        if !all_changes_are_safe(&unmarked(&before).0) {
            wrong.push(format!("{mistake}\n  has a change that isn't safe"));
        }
    }
    assert_no_row_is_wrong(count, &wrong);
}

#[test]
fn an_event_of_a_component_is_written_with_on() {
    assert_mended(vec![
        (
            "<Chip «click»=@{save} />",
            vec![without_on("Chip", "click")],
            "<Chip on:click=@{save} />",
            vec![],
        ),
        (
            "<Chip «click»=@{() => log.info(\"a\")} />",
            vec![without_on("Chip", "click")],
            "<Chip on:click=@{() => log.info(\"a\")} />",
            vec![],
        ),
        (
            "<Chip «click»=@{save} «closed»=@{save} title=\"a\" />",
            vec![without_on("Chip", "click"), without_on("Chip", "closed")],
            "<Chip on:click=@{save} on:closed=@{save} title=\"a\" />",
            vec![],
        ),
        // One has the `on:` already.
        (
            "<Chip on:click=@{save} «closed»=@{save} />",
            vec![without_on("Chip", "closed")],
            "<Chip on:click=@{save} on:closed=@{save} />",
            vec![],
        ),
        // A name as in React is the prop's name too, and stays all of it.
        (
            "<Pick «onPick»=@{(string id) => log.info(\"x\", id: id)} />",
            vec![without_on("Pick", "onPick")],
            "<Pick on:onPick=@{(string id) => log.info(\"x\", id: id)} />",
            vec![],
        ),
        // The type of the event is one that the tag decides.
        (
            "<Table rows=@{numbers} row=@{(number n) => <b>@{n}</b>} format=@{(number n) => \"a\"} «picked»=@{(number n) => log.info(\"x\", n: n)} />",
            vec![without_on("Table", "picked")],
            "<Table rows=@{numbers} row=@{(number n) => <b>@{n}</b>} format=@{(number n) => \"a\"} on:picked=@{(number n) => log.info(\"x\", n: n)} />",
            vec![],
        ),
        // The type of the prop is written with an arrow.
        (
            "<Menu actions=@{[save]} «done»=@{save} />",
            vec![without_on("Menu", "done")],
            "<Menu actions=@{[save]} on:done=@{save} />",
            vec![],
        ),
        (
            "<Modal open label=\"a\" «close»=@{save}>a</Modal>",
            vec![without_on("Modal", "close")],
            "<Modal open label=\"a\" on:close=@{save}>a</Modal>",
            vec![],
        ),
        // It hands its own event on.
        (
            "<Chip «click»=@{click} />",
            vec![without_on("Chip", "click")],
            "<Chip on:click=@{click} />",
            vec![],
        ),
    ]);
}

/// The value is a mistake of its own, and has the same error once the `on:` is there. A text in quotes, and no value at
/// all, have theirs at the name too.
#[test]
fn a_value_that_is_no_function_has_its_own_error_beside_it() {
    let no_function = |found: &str| -> Says {
        let event = "on:click";
        T026::NotAFunction { event, found }.into()
    };
    assert_mended(vec![
        (
            "<Chip «click»=@{«save()»} />",
            vec![without_on("Chip", "click"), no_function("void")],
            "<Chip on:click=@{«save()»} />",
            vec![no_function("void")],
        ),
        (
            "<Chip ««click»»=\"save()\" />",
            vec![without_on("Chip", "click"), no_function("string")],
            "<Chip «on:click»=\"save()\" />",
            vec![no_function("string")],
        ),
        (
            "<Chip ««click»» />",
            vec![without_on("Chip", "click"), no_function("boolean")],
            "<Chip «on:click» />",
            vec![no_function("boolean")],
        ),
    ]);
}

#[test]
fn what_is_no_event_stands_without_on() {
    let right = [
        // Functions that give something back, and a list of functions.
        "<Table rows=@{numbers} row=@{(number n) => <b>@{n}</b>} format=@{(number n) => \"a\"} />",
        "<Menu actions=@{[save, () => log.info(\"b\")]} on:done=@{save} />",
        // One that may be `null` is a prop like any other.
        "<Ask value=@{1} row=@{(number n) => <b>@{n}</b>} onDone=@{(number n) => log.info(\"x\", n: n)} />",
        // `key` on a tag says which row this is, also where the component has an event with that name.
        "<Pad key=@{1} label=\"a\" />",
        "<Pad on:key=@{(string k) => log.info(\"typed\", key: k)} label=\"a\" />",
        // Nobody has to handle an event.
        "<Chip title=\"a\" />",
    ];
    let wrong: Vec<String> = right
        .iter()
        .filter_map(|markup| {
            let difference = wrong_errors(program(&page(markup)), &[])?;
            Some(format!("{markup}\n{difference}"))
        })
        .collect();
    assert_no_row_is_wrong(right.len(), &wrong);
}

/// While both are half typed, neither the prop nor what stands in the tag has a name, and they aren't the same one.
#[test]
fn what_has_no_name_in_a_tag_is_not_the_event_without_a_name() {
    let kind = "parameter";
    let (component, event) = ("Chip", "click");
    assert_files(
        &[],
        vec![
            (
                PATH,
                "component Chip(() => void«») { <p>a</p> }\ncomponent B() { <Chip «(» /> }\n",
                vec![S020::NameAfterAType { kind }.into(), S078 {}.into()],
            ),
            (
                PATH,
                "\
component Chip(() => void click) { <button on:click=@{click}>a</button> }
component B() { <Chip «click»=@{() => { }} /> }
",
                vec![T023::EventWithoutOn { component, event }.into()],
            ),
            (
                PATH,
                "\
component Chip(() => void click) { <button on:click=@{click}>a</button> }
component B() { <Chip on:click=@{() => { }} /> }
",
                vec![],
            ),
        ],
    );
}
