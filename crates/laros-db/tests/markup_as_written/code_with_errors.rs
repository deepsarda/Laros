//! Markup in code that has another error. What only follows from that one is no misfit, and every other misfit stays.

use crate::shown::misfits_beside_an_error;

#[test]
fn a_misfit_never_only_follows_from_another_error() {
    let mut wrong = String::new();
    for (markup, expected) in [
        // A value of which nobody knows whether it's text or markup.
        ("<table>@{missing}</table>", &[][..]),
        ("<textarea>@{missing}</textarea>", &[]),
        ("<p>@{missing}<div>x</div></p>", &["Closed: <div>, by <p>"]),
        // A component that isn't there, or that's misspelled.
        ("<table><Missing /></table>", &[]),
        (
            "<table>\n    <Missing><td>x</td></Missing>\n    a\n  </table>",
            &[r#"Moved: " a", by <table>"#],
        ),
        // A closing tag too few, or too many.
        ("<div><p>a</div>", &[]),
        ("<div>a</p></div>", &[]),
        ("<ul><li>a</ul>", &[]),
        ("<table><tbody><tr><td>a</tr></tbody></table>", &[]),
        // Tags that are half typed.
        ("<table><tbody><tr</tbody></table>", &[]),
        ("<div><p>a</p><</div>", &[]),
        ("<div><p>a</p><span </div>", &[]),
        ("<select><option>a</option><opt</select>", &[]),
    ] {
        let found = misfits_beside_an_error(markup);
        if found != expected {
            wrong += &format!("{markup}\n  has {found:#?},\n  not {expected:#?}\n");
        }
    }
    assert!(wrong.is_empty(), "{wrong}");
}
