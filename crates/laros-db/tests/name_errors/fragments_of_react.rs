//! "`Fragment` | nothing: write its children by themselves" (API reference → 3.10 JavaScript globals
//! and what replaces them).

use laros_diagnostics::Code;

use crate::{Expected, assert_errors, assert_no_errors, error, unknown};

const COMPONENT: &str = "components/a.component.lr";

fn no_fragment() -> Expected {
    error(
        Code::F008,
        "Laros has no `Fragment`",
        "Use what's inside it by itself: markup holds any number of children side by side.",
    )
}

#[test]
fn a_fragment_is_one_error_over_the_whole_element() {
    for markup in [
        "«<Fragment><p>a</p><p>b</p></Fragment>»",
        "«<Fragment key=\"a\"><p>a</p></Fragment>»",
        "«<Fragment />»",
        "«<Fragment></Fragment>»",
        "<div>«<Fragment><p>a</p></Fragment>»</div>",
        "if (a) { «<Fragment><p>a</p></Fragment>» }",
        "<div>@if (a) { «<Fragment><p>a</p></Fragment>» }</div>",
        "<ul>@for (string x of xs; key x) { «<Fragment key=@{x}><li>@{x}</li></Fragment>» }</ul>",
    ] {
        println!("{markup}");
        let file = format!("component C(boolean a, List<string> xs) {{ {markup} }}\n");
        assert_errors(&[(COMPONENT, &file)], &[no_fragment()]);
    }
}

#[test]
fn a_fragment_in_a_fragment_is_an_error_each_and_so_is_an_unknown_name_in_it() {
    let file =
        "component C() { «<Fragment><p>@{«wrong1»}</p>«<Fragment>a</Fragment>»</Fragment>» }\n";
    assert_errors(
        &[(COMPONENT, file)],
        &[no_fragment(), unknown("wrong1", None), no_fragment()],
    );
}

/// "One that your file declares or imports is yours."
#[test]
fn a_fragment_that_the_file_declares_or_imports_is_its_own() {
    let own = "component Fragment(Markup children) { <div>@{children}</div> }\n";
    let uses = "component C() { <Fragment><p>a</p></Fragment> }\n";
    assert_no_errors(&[(COMPONENT, &format!("{own}{uses}"))]);
    assert_no_errors(&[
        (
            COMPONENT,
            &format!("import {{ Fragment }} from \"./b.component\"\n{uses}"),
        ),
        ("components/b.component.lr", own),
    ]);
}

/// A name near it isn't told to be one, since that would be an error again.
#[test]
fn a_component_with_a_name_near_it_is_unknown_with_no_other_offered() {
    let file = "component C() { «<Fragmnt><p>a</p></Fragmnt>» }\n";
    assert_errors(&[(COMPONENT, file)], &[unknown("Fragmnt", None)]);
}
