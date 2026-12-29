//! Which edits of a component give the same shape. When it's the same, nothing is checked again.

use crate::shown::shapes_in;

const COMPONENT: &str = r#"component Card(string name, string text, Markup children, List<string> tags, boolean open) {
  mut number count = 0
  <article class="card">
    <h2>@{name}</h2>
    <p>Hello <b>you</b> <i>there</i></p>
    @if (open) { <p>@{text}</p> } else { <hr /> }
    @for (string tag of tags; key tag) { <span>@{tag}</span> }
    <input name="a" />
    <button on:click=@{() => count += 1}>Add</button>
    @{children}
  </article>
  style { .card { color: red; } }
}
"#;

/// Checks whether each edit, a text of the component and what it becomes, gives the same shape.
#[track_caller]
fn assert_edits(gives_the_same: bool, edits: &[(&str, &str)]) {
    let path = "components/card.component.lr";
    let before = shapes_in(&[(path, COMPONENT)]);
    assert_eq!(before.len(), 1);
    let mut wrong = String::new();
    for (from, to) in edits {
        assert_eq!(COMPONENT.matches(from).count(), 1, "{from}");
        let after = shapes_in(&[(path, &COMPONENT.replace(from, to))]);
        if (after == before) != gives_the_same {
            wrong += &format!("{from}\n  became\n{to}\n");
        }
    }
    assert!(wrong.is_empty(), "{wrong}");
}

#[test]
fn an_edit_that_changes_no_parse_gives_the_same_shape() {
    assert_edits(
        true,
        &[
            // Comments, and the space around them.
            ("component Card", "<!-- A card. -->\ncomponent Card"),
            ("  mut number", "\n  <!-- How often. -->\n\n  mut number"),
            ("<b>you</b>", "<!-- Who? --><b>you</b>"),
            ("    <h2>", "    <!-- The name. -->\n    <h2>"),
            ("    <h2>", "\n\n        <h2>"),
            // Attributes.
            (r#"class="card""#, r#"class="card wide""#),
            (r#"class="card""#, r#"id="first" class="card""#),
            (r#" class="card""#, ""),
            (r#"name="a""#, r#"name="b" value=@{text}"#),
            // Texts, and the values in them.
            ("Hello ", "Good morning, "),
            ("Add", "Add one"),
            ("@{name}", "@{text}"),
            ("</b> <i>", "</b>\n    <i>"),
            // Code: a longer handler, a constant and a `derived` value above everything, another condition.
            (
                "count += 1",
                "{\n      count += 1\n      if (count > 9) { count = 0 }\n    }",
            ),
            (
                "  mut number",
                "  number most = 9\n  derived string all = \"@{name} @{text}\"\n  mut number",
            ),
            ("@if (open)", "@if (!open && count > 1)"),
            (
                "(string tag of tags; key tag) { <span>@{tag}</span> }",
                "(string label of tags; key \"@{label}!\") { <span>@{label}</span> }",
            ),
            ("boolean open", "boolean open, number most = 9"),
            // The style.
            ("color: red", "color: blue; margin: 0"),
        ],
    );
}

#[test]
fn an_edit_that_can_change_a_parse_gives_another_shape() {
    assert_edits(
        false,
        &[
            ("<h2>@{name}</h2>", "<h3>@{name}</h3>"),
            ("<b>you</b>", "<strong>you</strong>"),
            ("<b>you</b>", "you"),
            ("<b>you</b>", "<b></b>"),
            ("</b> <i>", "</b><i>"),
            ("</b> <i>", "</b>, <i>"),
            (r#"name="a""#, r#"name="a" type="hidden""#),
            ("@{children}", "@{text}"),
            ("@{children}", ""),
            ("<h2>@{name}</h2>", "<h2>Name</h2>"),
            ("<h2>@{name}</h2>", "@{children}"),
            ("<hr />", "<br />"),
            (" else { <hr /> }", ""),
            (
                "@if (open) { <p>@{text}</p> } else { <hr /> }",
                "<p>@{text}</p><hr />",
            ),
            ("    <input name=\"a\" />\n", ""),
            ("  style", "  <hr />\n  style"),
        ],
    );
}
