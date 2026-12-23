//! "What stands after it is still read, so it adds none" (Language specification → Declarations →
//! Components, pages and layouts, rule 8, on a `return` in the body of a component, a page or a
//! layout): the names in the markup are looked up as ever, and the body with the advice followed has
//! no error.

use laros_diagnostics::Code;

use crate::advice_put_into_the_program::{Advised, assert_advice_works};
use crate::{Expected, assert_errors, error, unknown};

const COMPONENT: &str = "components/a.component.lr";

fn no_return(whose: &str) -> Expected {
    error(
        Code::S180,
        &format!("{whose}'s body has no `return`: its markup stands in it"),
        "Remove `return`.",
    )
    .rewritten_as("")
}

#[test]
fn the_names_in_a_returned_markup_are_looked_up() {
    for (whose, path, file) in [
        (
            "a component",
            COMPONENT,
            "component A(string s) {\n  number n = 1\n  «return» <p title=@{s}>@{n} @{«wrong1»}</p>\n}\n",
        ),
        (
            "a component",
            COMPONENT,
            "component A(boolean b) {\n  if (b) {\n    string s = \"a\"\n    «return» (\n      <p>@{s} @{«wrong1»}</p>\n    );\n  }\n}\n",
        ),
        (
            "a page",
            "routes/page.lr",
            "page Home() {\n  number n = 1\n  «return» <p>@{n} @{«wrong1»}</p>\n}\n",
        ),
        (
            "a layout",
            "routes/layout.lr",
            "layout Frame(Markup children) { «return» <main>@{children} @{«wrong1»}</main> }\n",
        ),
    ] {
        println!("{file}");
        assert_errors(
            &[(path, file)],
            &[no_return(whose), unknown("wrong1", None)],
        );
    }
}

#[test]
fn what_the_error_of_a_return_in_a_body_of_markup_says_to_write_works() {
    let place = (
        COMPONENT,
        "component A(string s, boolean open) {\n  §\n}\ncomponent B() { <A s=\"a\" open=@{true} /> }\n",
    );
    let row = |written, advice, followed| Advised {
        place,
        written,
        advice,
        followed,
    };
    let around = "if (…) { <p>…</p> }";
    assert_advice_works(&[
        row("return <p>@{s}@{open}</p>", "return", "<p>@{s}@{open}</p>"),
        row(
            "return (\n    <p>@{s}@{open}</p>\n  );",
            "return",
            "(\n    <p>@{s}@{open}</p>\n  );",
        ),
        row(
            "if (open) { return <p>@{s}</p> }\n  <b>@{s}</b>",
            "return",
            "if (open) { <p>@{s}</p> } else {\n    <b>@{s}</b>\n  }",
        ),
        row(
            "if (open) return <p>@{s}</p>",
            "{ <p>…</p> }",
            "if (open) { <p>@{s}</p> }",
        ),
        row(
            "if (!open) { return null }\n  <p>@{s}</p>",
            around,
            "if (open) { <p>@{s}</p> }",
        ),
        row(
            "if (!open) {\n    return null;\n  }\n  <p>@{s}</p>",
            around,
            "if (open) {\n    <p>@{s}</p>\n  }",
        ),
    ]);
}
