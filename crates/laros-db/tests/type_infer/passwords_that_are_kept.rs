//! "**A `Password` lives only where it's dropped soon**": in a form, a run of an action, a `derived`, or a function while
//! it runs. "Anything kept for an instance's whole life can't hold one" (Language specification → Declarations → mut,
//! rule 4). What a `local` or a `url` field says is in `what_has_no_written_form`.

use laros_diagnostics::messages::T043;

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

const BESIDE: &[(&str, &str)] = &[
    (
        "lib/sign-in.server.lr",
        "\
record SignIn { string name; Password password }
@public
expose function void signIn(SignIn input) { log.info(\"signed in\", name: input.name) }
",
    ),
    (
        "ui/picker.component.lr",
        "\
component Picker<T>(T pick()) {
  mut T? current = null
  <button on:click=@{() => current = pick()}>Pick</button>
}
component Shown<T>(T value) {
  derived T now = value
  <p>@{if (now == value) \"same\" else \"other\"}</p>
}
",
    ),
];

const COMPONENT: InProject<'static> = InProject {
    path: "ui/settings.component.lr",
    item: "Settings",
    before: "\
import { SignIn, signIn } from \"~/lib/sign-in.server\"
import { Picker, Shown } from \"./picker.component\"
function Password? typed() { return null }
component Settings(Form<SignIn, void> form, SignIn given) {",
    after: "  <p>Settings</p>\n}\n",
    beside: BESIDE,
    without_a_type: &[],
};

const PAGE: InProject<'static> = InProject {
    path: "routes/page.lr",
    item: "Home",
    before: "function Password? typed() { return null }\npage Home() {",
    ..COMPONENT
};

const STORE: InProject<'static> = InProject {
    path: "lib/vault.store.lr",
    item: "Vault",
    before: "\
record SignIn { string name; Password password }
function Password? typed() { return null }
store Vault {",
    after: "}\n",
    ..COMPONENT
};

fn kept(name: &'static str, what: &'static str, field: &'static str) -> Says {
    T043::Kept { name, what, field }.into()
}

#[test]
fn a_component_and_a_page_keep_no_password() {
    COMPONENT.assert_mistakes(vec![
        // Bound as the error says, to a field of a form.
        (
            "mut «Password?» pin = null",
            kept("pin", "state", "pin"),
            "<input type=\"password\" field=@{form.password} />",
        ),
        // Inside of a record, whose field the form has.
        (
            "mut «SignIn?» last = null",
            kept("last", "state", "password"),
            "mut string? last = null",
        ),
        (
            "«Password?» pin = typed()",
            kept(
                "pin",
                "a constant that stays as long as the component",
                "pin",
            ),
            "derived Password pin = form.password",
        ),
    ]);
    PAGE.assert_mistakes(vec![(
        "«Password?» pin = typed()",
        kept("pin", "a constant that stays as long as the page", "pin"),
        "derived Password? pin = typed()",
    )]);
}

/// A `derived` of a store is one of its fields, so it stays too.
#[test]
fn a_store_keeps_no_password_in_any_field() {
    let pin = || kept("pin", "a field of a store", "pin");
    STORE.assert_mistakes(vec![
        (
            "mut «Password?» pin = null",
            pin(),
            "mut string? pin = null",
        ),
        (
            "«Password?» pin = typed()",
            pin(),
            "function boolean isTyped() { return typed() != null }",
        ),
        (
            "derived «Password?» pin = typed()",
            pin(),
            "derived boolean isTyped = typed() != null",
        ),
    ]);
}

/// "The type is checked with its type arguments put in, so a generic component's state is checked at each use."
#[test]
fn a_generic_component_that_keeps_a_password_is_a_mistake_at_its_tag() {
    let kept = |what| T043::KeptByATag {
        component: "Picker",
        name: "current",
        param: "T",
        what,
    };
    COMPONENT.assert_mistakes(vec![
        (
            "<«Picker» pick=@{() => form.password} />",
            kept("a `Password`").into(),
            "<Picker pick=@{() => form.name} />",
        ),
        // `Shown` keeps nothing: it works its `T` out again from what it's given.
        (
            "<«Picker» pick=@{() => given} />",
            kept("a `SignIn` with a `Password`").into(),
            "<Shown value=@{form.password} />",
        ),
    ]);
}

#[test]
fn a_run_of_an_action_a_function_and_a_branch_may_have_a_password() {
    COMPONENT.assert_right(&[
        "Action<SignIn, void> save = action(signIn)\n<button on:click=@{() => save.run(given)}>Save</button>",
        "function boolean isTyped() {\n  mut Password? last = null\n  last = form.password\n  return last != null\n}",
        "if (form.name == \"\") {\n  Password now = form.password\n  <p>@{if (now == given.password) \"same\" else \"other\"}</p>\n}",
    ]);
    let server = InProject {
        path: "lib/check.server.lr",
        item: "isSame",
        before: "function boolean isSame(Password given, Password again) {",
        after: "}\n",
        ..COMPONENT
    };
    server.assert_right(&["mut Password last = given\nlast = again\nreturn last == given"]);
}
