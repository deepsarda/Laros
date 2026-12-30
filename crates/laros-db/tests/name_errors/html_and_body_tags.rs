//! "Only the root layout may write `<html>` and `<body>`, to put attributes on them" (Language specification → Markup →
//! Elements, rule 11; API reference → 13.2, `<html>` and `<body>` in the root layout).

use laros_diagnostics::messages::T029;

use crate::{Expected, assert_errors, assert_no_errors, error};

fn only_the_root_layout(tag: &str) -> Expected {
    error(T029::OnlyInTheRootLayout { tag })
}

#[test]
fn any_file_but_the_root_layout_is_an_error() {
    let rows: [(&str, &str, &[&str]); 5] = [
        (
            "routes/(app)/layout.lr",
            "layout App(Markup children) {\n  <«html» class=\"app\">\n    <«body»>@{children}</body>\n  </html>\n}\n",
            &["html", "body"],
        ),
        (
            "routes/(app)/layout.lr",
            "layout App(Markup children) { <«body» class=\"app\">@{children}</body> }\n",
            &["body"],
        ),
        (
            "routes/shop/layout.lr",
            "layout Shop(Markup children) { <«body» class=\"shop\">@{children}</body> }\n",
            &["body"],
        ),
        // As in a file of HTML.
        (
            "routes/page.lr",
            "page Home() {\n  <«html»>\n    <«body»><h1>Hello</h1></body>\n  </html>\n}\n",
            &["html", "body"],
        ),
        (
            "ui/shell.component.lr",
            "component Shell(Markup children) { <«body»>@{children}</body> }\n",
            &["body"],
        ),
    ];
    for (path, file, tags) in rows {
        println!("{path}\n{file}");
        let errors: Vec<Expected> = tags.iter().copied().map(only_the_root_layout).collect();
        assert_errors(&[(path, file)], &errors);
    }
}

#[test]
fn the_root_layout_may_write_them() {
    for file in [
        "layout Root(Markup children) {\n  <html class=\"app\">\n    <body>@{children}</body>\n  </html>\n}\n",
        "\
layout Root(Markup children) {
  @keepAtSignOut local mut string? theme = null
  <html data-theme=@{theme}>
    <body class:dark=@{theme == \"dark\"}>
      <button on:click=@{() => theme = \"dark\"}>Dark</button>
      <main>@{children}</main>
    </body>
  </html>
}
",
        // The runtime writes them.
        "layout Root(Markup children) { <main>@{children}</main> }\n",
    ] {
        println!("{file}");
        assert_no_errors(&[("routes/layout.lr", file)]);
    }
    // The words alone are nothing special.
    assert_no_errors(&[(
        "ui/note.component.lr",
        "component Note(string body, string html) { <p title=\"body\">&lt;html&gt; @{body} @{html}</p> }\n",
    )]);
}
