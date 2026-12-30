//! The code table's H rows — Markup and accessibility.
//!
//! One link of the chain `code/mod.rs` calls `define_codes!` through: this file's rows are
//! appended to the rows before them, in table order, and handed to the next macro named.

macro_rules! markup_codes {
    ($next:ident $(, $rest:ident)* ; $($rows:tt)*) => {
        $next! {
            $($rest),* ;
            $($rows)*
            H002 {
                meaning: "an <img> has no alt (useAltText)",
                severity: Error,
                lint: "useAltText",
                explain: "Every `<img>`, `<Image>`, and imported SVG must carry an `alt` attribute (`alt=\"\"` for decorative images).",
            }
            H003 {
                meaning: "an element, a text or a component inside of an element that can't hold it, like a `<div>` in a `<p>`",
                severity: Error,
                explain: "A browser reads the HTML that Laros sends and builds the page from it. Some elements can't stand in others: a `<p>` holds only text and small things like a `<span>`, a link holds no other link, and a table shows only what's in its cells. A browser says nothing about that. It ends the outer element early or moves the inner one, so the page would be another one than you wrote. It counts through components too: what a component shows has to fit where you use it.",
            }
            H004 {
                meaning: "a part of a table or of a drawing with no `<table>` or `<svg>` around it",
                severity: Error,
                explain: "A `<tr>`, a `<td>` and the other parts of a table only work with a `<table>` around them, and the shapes of a drawing, like a `<circle>`, only in an `<svg>`. Anywhere else, a browser leaves out the tag or doesn't show it. A component can start with a `<tr>` or a `<circle>`, as long as it's used in the right place.",
            }
            H005 {
                meaning: "rows, cells or columns of a table without the `<tbody>`, `<tr>` or `<colgroup>` that goes around them",
                severity: Error,
                explain: "In a table, rows go in a `<tbody>`, a `<thead>` or a `<tfoot>`, cells in a `<tr>`, and columns in a `<colgroup>`. When one of these is missing, a browser adds it. So the page has an element that isn't in your code, and Laros couldn't find its way in it. Write the element yourself. `laros fix` can write a `<tbody>` for you.",
            }
            H006 {
                meaning: "a tag that a browser drops, or makes something else of, wherever it stands",
                severity: Error,
                explain: "A few tags mean something else in a browser than what they look like: `<image>` is another word for `<img>`, and a `<head>` in the middle of a page is left out.",
            }
        }
    };
}
