//! "Any type with a text form may be used where a value arrives as text. … Where a name may appear several times, a
//! `List` or a `Set` of one is allowed too. … A `Money` has no text form (two parts)" (API reference → 5.2). A field of
//! a form takes a `Set`, a `Password` and files.

use laros_diagnostics::Arg;
use laros_diagnostics::messages::T042;

use crate::programs::{
    Program, Says, assert_no_row_is_wrong, types_of_all_expressions, wrong_errors,
};
use crate::rows_in_a_project::InProject;

use super::TYPES;

const SHOWN: InProject<'_> = InProject {
    path: "ui/shown.component.lr",
    item: "Shown",
    before: "\
import { Cart, ProductId, Shape, Show } from \"~/lib/types\"
component Shown() {",
    after: "  <p>Hi</p>\n}\n",
    beside: &[("lib/types.lr", TYPES)],
    without_a_type: &[],
};

fn text(what: &str, place: &str) -> Says {
    T042::Text { what, place }.into()
}

fn amount(place: &str) -> Says {
    T042::Amount { place }.into()
}

#[test]
fn a_url_field_takes_only_what_can_be_one_text_or_several() {
    const PLACE: &str = "a `url` field";
    SHOWN.assert_mistakes(vec![
        (
            "url mut «Cart?» got = null",
            text("`Cart?`", PLACE),
            "url mut ProductId? got = null",
        ),
        (
            "url mut «Money<Inr>?» got = null",
            amount(PLACE),
            "url mut Currency? got = null",
        ),
        (
            "url mut «Shape» got = Dot",
            text("`Shape`", PLACE),
            "url mut Show got = All",
        ),
        (
            "url mut «Map<string, string>» got = {}",
            text("`Map<string, string>`", PLACE),
            "url mut Set<Show> got = Set()",
        ),
        (
            "url mut «List<Cart>» got = []",
            text("`List<Cart>`", PLACE),
            "url mut List<ProductId> got = []",
        ),
        (
            "url mut «List<List<string>>» got = []",
            text("`List<List<string>>`", PLACE),
            "url mut List<string> got = []",
        ),
        (
            "url mut «Json?» got = null",
            text("`Json?`", PLACE),
            "url mut Link? got = null",
        ),
        (
            "url mut «Bytes?» got = null",
            text("`Bytes?`", PLACE),
            "url mut PlainDate? got = null",
        ),
        (
            "url mut «Password?» got = null",
            text("`Password?`", PLACE),
            "url mut string got = \"\"",
        ),
        (
            "url mut «(() => void)?» got = null",
            text("`(() => void)?`", PLACE),
            "url mut boolean got = false",
        ),
    ]);
}

/// A component with a form that sends an `Input` with these `fields`, where the form's function has a mark for each
/// error.
fn form(fields: &str, marks: usize) -> String {
    let (open, close) = ("«".repeat(marks), "»".repeat(marks));
    format!(
        "\
import {{ ProductId, Shape, Show }} from \"~/lib/types\"
record Input {{ {fields} }}
record Saved {{ string name }}
function Saved save(Input input) {{ return Saved {{ name: \"tea\" }} }}
component Asked() {{
  Form<Input, Saved> form = formFor({open}save{close})
  <form action=@{{form}}><button>Save</button></form>
}}
"
    )
}

fn asked(source: &str) -> Program<'_> {
    Program {
        path: "ui/asked.component.lr",
        item: "Asked",
        source,
        beside: &[("lib/types.lr", TYPES)],
    }
}

fn list_in_a_form(field: &str, item: &str) -> Says {
    let item = Arg::Ty(item.into());
    T042::ListInAForm { field, item }.into()
}

#[test]
fn a_form_takes_only_fields_that_a_person_can_fill_in() {
    let place = |field: &str| format!("the field `{field}` of a form");
    let rows: Vec<(&str, Vec<Says>, &str)> = vec![
        (
            "string name; Shape shape",
            vec![text("`Shape`", &place("shape"))],
            "string name; Show show",
        ),
        (
            "Money<Inr> price",
            vec![amount(&place("price"))],
            "string price",
        ),
        (
            "Money<Inr>? price",
            vec![amount(&place("price"))],
            "number? price",
        ),
        (
            "List<ProductId> products",
            vec![list_in_a_form("products", "ProductId")],
            "Set<ProductId> products",
        ),
        (
            "Map<string, string> tags",
            vec![text("`Map<string, string>`", &place("tags"))],
            "Set<string> tags",
        ),
        (
            "Regex pattern",
            vec![text("`Regex`", &place("pattern"))],
            "Pii<string> email; Password password",
        ),
        (
            "Set<Shape> shapes",
            vec![text("`Set<Shape>`", &place("shapes"))],
            "Set<Show> shows",
        ),
        (
            "Bytes photo",
            vec![text("`Bytes`", &place("photo"))],
            "Upload photo; Upload? second; List<Upload> others",
        ),
        (
            "() => void act",
            vec![text("A function", &place("act"))],
            "boolean isAgreed",
        ),
        // One error for each field.
        (
            "List<string> tags; string name; Money<Inr> price",
            vec![list_in_a_form("tags", "string"), amount(&place("price"))],
            "Set<string> tags; string name; string price",
        ),
    ];
    let mut wrong = Vec::new();
    for (fields, says, right) in &rows {
        let source = form(fields, says.len());
        wrong.extend(wrong_errors(asked(&source), says).map(|it| format!("{fields}\n{it}")));
        let source = form(right, 0);
        let errors = types_of_all_expressions(asked(&source)).err();
        wrong.extend(errors.map(|it| format!("{right}\n  is right, and has:\n{it}")));
    }
    assert_no_row_is_wrong(rows.len(), &wrong);
}
