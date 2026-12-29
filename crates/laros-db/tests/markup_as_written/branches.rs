//! Mistakes in a branch. Every branch counts, since each of them is shown some time.

use crate::finished_page::assert_rows;
use crate::shown::misfits_of;

#[test]
fn a_mistake_in_each_branch_is_found_in_each() {
    assert_rows(&[
        (
            "<p>@if (b) { <div>a</div> } else { <ul></ul> }</p>",
            &["Closed: <div>, by <p>", "Closed: <ul>, by <p>"],
            "<p>@if (b) { <span>a</span> } else { <i></i> }</p>",
        ),
        (
            r#"<p>@if (b) { <div class="a"></div> } else if (x == "") { <div class="b"></div> } else { <div class="c"></div> }</p>"#,
            &[
                r#"Closed: <div class="a">, by <p>"#,
                r#"Closed: <div class="b">, by <p>"#,
                r#"Closed: <div class="c">, by <p>"#,
            ],
            r#"<div>@if (b) { <div class="a"></div> } else if (x == "") { <div class="b"></div> } else { <div class="c"></div> }</div>"#,
        ),
        (
            "<table><tbody>@match (mode) { Dark => <p>a</p>; Light => { <b>b</b> } }</tbody></table>",
            &["Moved: <p>, by <table>", "Moved: <b>, by <table>"],
            "<table><tbody>@match (mode) { Dark => <tr><td>a</td></tr>; Light => { <tr><td>b</td></tr> } }</tbody></table>",
        ),
    ]);
}

#[test]
fn a_mistake_in_one_branch_leaves_the_others_alone() {
    assert_rows(&[
        (
            "<p>@if (b) { <div>a</div> } else { <span>b</span> } <b>c</b></p>",
            &["Closed: <div>, by <p>"],
            "<p>@if (b) { <i>a</i> } else { <span>b</span> } <b>c</b></p>",
        ),
        (
            "<p>@if (b) { <span>a</span> } else { <div>b</div> } <b>c</b></p>",
            &["Closed: <div>, by <p>"],
            "<p>@if (b) { <span>a</span> } <b>c</b></p>",
        ),
        (
            "<ul><li>@match (mode) { Dark => <span>a</span>; Light => <li>b</li> }</li><li>c</li></ul>",
            &["Closed: <li>, by <li>"],
            "<ul>@match (mode) { Dark => <li>a</li>; Light => <li>b</li> }<li>c</li></ul>",
        ),
        // Two branches further in.
        (
            "<p>@if (b) { if (x == \"\") { <i>a</i> } else { <hr /> } }</p>",
            &["Closed: <hr />, by <p>"],
            "<p>@if (b) { if (x == \"\") { <i>a</i> } else { <br /> } }</p>",
        ),
    ]);
}

#[test]
fn a_row_of_a_loop_is_checked_once() {
    assert_rows(&[
        (
            "<table>@for (string s of xs; key s) { <tr><td>@{s}</td></tr> }</table>",
            &["Added tbody: <tr>, by <table>"],
            "<table><tbody>@for (string s of xs; key s) { <tr><td>@{s}</td></tr> }</tbody></table>",
        ),
        (
            "<p>@for (string s of xs; key s) { <div>@{s}</div>; <span>@{s}</span> }</p>",
            &["Closed: <div>, by <p>"],
            "<p>@for (string s of xs; key s) { <b>@{s}</b>; <span>@{s}</span> }</p>",
        ),
    ]);
}

/// A browser makes one `<tbody>` for all rows of a page, whichever branch they come from.
#[test]
fn rows_of_several_branches_directly_in_a_table_are_one_mistake() {
    assert_rows(&[(
        r#"<table>@if (b) { <tr class="a"></tr> } else { <tr class="b"></tr> } @for (string s of xs; key s) { <tr class="c"></tr> }</table>"#,
        &[r#"Added tbody: <tr class="a"> + <tr class="b"> + <tr class="c">, by <table>"#],
        r#"<table><tbody>@if (b) { <tr class="a"></tr> } else { <tr class="b"></tr> } @for (string s of xs; key s) { <tr class="c"></tr> }</tbody></table>"#,
    )]);
}

/// Branches of a component's own content. What each shows stands in the elements that it needs itself.
#[test]
fn the_branches_at_the_top_of_a_component_need_not_stand_in_the_same_place() {
    assert_rows(&[(
        "if (b) { <tr><p>a</p></tr> } else { <div><td>b</td></div> }",
        &["Moved: <p>, by <tr>", "Dropped: <td>, by <div>"],
        "if (b) { <tr><td>a</td></tr> } else { <div>b</div> }",
    )]);
}

/// An `if` and a `match` that give a value, on a line of code or in `@{ }`, and markup without its own `@`.
#[test]
fn a_branch_that_gives_a_value_is_checked_too() {
    for (mistake, expected, right) in [
        (
            "<p>@{if (b) <div>a</div> else <ul></ul>}</p>",
            &["Closed: <div>, by <p>", "Closed: <ul>, by <p>"][..],
            "<p>@{if (b) <span>a</span> else children}</p>",
        ),
        (
            "<p>@{match (mode) { Dark => <span>a</span>; Light => <div>b</div> }}</p>",
            &["Closed: <div>, by <p>"],
            "<p>@{match (mode) { Dark => <span>a</span>; Light => <b>b</b> }}</p>",
        ),
        (
            "<table>@{if (b) x else \"none\"}</table>",
            &["Moved: @{x} + @{\"none\"}, by <table>"],
            "<table>@{if (b) children else nothing}</table>",
        ),
        (
            "match (mode) {\n    Dark => <p><div>a</div></p>\n    Light => <p>b</p>\n  }",
            &["Closed: <div>, by <p>"],
            "match (mode) {\n    Dark => <p>a</p>\n    Light => <p>b</p>\n  }",
        ),
    ] {
        assert_eq!(misfits_of(mistake), expected, "{mistake}");
        assert_eq!(misfits_of(right), Vec::<String>::new(), "{right}");
    }
}

/// A `<Boundary>` writes no element, so its content and its fallback stand in the element around it.
#[test]
fn the_content_and_the_fallback_of_a_boundary_stand_in_the_element_around_it() {
    for (mistake, expected, right) in [
        (
            "<p><Boundary><div>a</div>@catch (err, ctx) { <ul></ul> }</Boundary></p>",
            &["Closed: <div>, by <p>", "Closed: <ul>, by <p>"][..],
            "<div><Boundary><div>a</div>@catch (err, ctx) { <ul></ul> }</Boundary></div>",
        ),
        (
            "<table><tbody><Boundary>@{children}@catch (err, ctx) { <p>@{ctx.errorId}</p> }</Boundary></tbody></table>",
            &["Moved: <p>, by <table>"],
            "<table><tbody><Boundary>@{children}@catch (err, ctx) { <tr><td>@{ctx.errorId}</td></tr> }</Boundary></tbody></table>",
        ),
    ] {
        assert_eq!(misfits_of(mistake), expected, "{mistake}");
        assert_eq!(misfits_of(right), Vec::<String>::new(), "{right}");
    }
}
