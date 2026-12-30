//! An event of a component is a prop that returns `void`, and `on:` has that prop's name (API reference → 12.5
//! Events). Whoever comes from React calls the prop `onSave`, and from Vue and Svelte, people know that a component
//! passes a `click` on by itself.

use laros_diagnostics::messages::T023;

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

const IN_SHOW: InProject<'static> = InProject {
    path: "ui/show.component.lr",
    item: "Show",
    before: "\
component Editor(string title, void onSave(string text), void closed()) {
  <button on:click=@{() => onSave(title)}>Save</button>
  <button on:click=@{() => closed()}>Close</button>
}
component Chip(string label, void click(), void save(string text)) {
  <button on:click=@{() => { click(); save(label) }}>@{label}</button>
}
component Show(string title) {",
    after: "}\n",
    beside: &[],
    without_a_type: &[],
};

const COMPONENT: &str = "Editor";

#[test]
fn on_has_the_name_of_the_prop_also_where_that_starts_with_on() {
    let calls_it_on_save = || -> Says {
        T023::EventIsCalled {
            component: COMPONENT,
            event: "save",
            prop: "onSave",
        }
        .into()
    };
    IN_SHOW.assert_mistakes(vec![
        (
            r#"<Editor title="a" «on:save»=@{(string text) => log.info(text)} />"#,
            calls_it_on_save(),
            r#"<Editor title="a" on:onSave=@{(string text) => log.info(text)} />"#,
        ),
        // Nearly the name of the event, which it has only by React's custom.
        (
            r#"<Editor title="a" «on:svae»=@{(string text) => log.info(text)} />"#,
            calls_it_on_save(),
            r#"<Chip label="a" on:save=@{(string text) => log.info(text)} />"#,
        ),
    ]);
}

#[test]
fn an_event_of_the_browser_reaches_no_component_without_a_prop_for_it() {
    let not_passed_on = |event: &str| -> Says {
        T023::NotPassedOn {
            component: COMPONENT,
            event,
        }
        .into()
    };
    let unknown = T023::UnknownProp {
        component: COMPONENT,
        prop: "archived",
    };
    IN_SHOW.assert_mistakes(vec![
        (
            r#"<Editor title="a" «on:click»=@{() => log.info("a")} />"#,
            not_passed_on("click"),
            // This one declares a prop with that name.
            r#"<Chip label="a" on:click=@{() => log.info("a")} />"#,
        ),
        (
            r#"<Editor title="a" «on:keydown»=@{() => log.info("a")} />"#,
            not_passed_on("keydown"),
            r#"<div on:keydown=@{() => log.info("a")}><Editor title="a" /></div>"#,
        ),
        // No browser has an event with this name.
        (
            r#"<Editor title="a" «on:archived»=@{() => log.info("a")} />"#,
            unknown.into(),
            r#"<Editor title="a" on:closed=@{() => log.info("a")} />"#,
        ),
    ]);
}

#[test]
fn a_misspelled_event_is_mended_and_stays_an_event() {
    let near = |component: &str, prop: &str, near: &str| -> Says {
        T023::NearProp {
            component,
            prop,
            near,
        }
        .into()
    };
    IN_SHOW.assert_mended(vec![
        (
            r#"<Chip label="a" «on:clik»=@{() => log.info("a")} />"#,
            near("Chip", "clik", "click"),
            r#"<Chip label="a" on:click=@{() => log.info("a")} />"#,
        ),
        // A browser has a `close` too, but this component's event is nearly called that.
        (
            r#"<Editor title="a" «on:close»=@{() => log.info("a")} />"#,
            near("Editor", "close", "closed"),
            r#"<Editor title="a" on:closed=@{() => log.info("a")} />"#,
        ),
    ]);
}
