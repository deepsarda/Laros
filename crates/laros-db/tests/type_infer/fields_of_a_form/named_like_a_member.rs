//! "A field can't share a name with the form's own members … `form.status` would mean two things" (API reference →
//! 11.1 Forms). A form and a draft each have names of their own.

use laros_diagnostics::messages::T015;

use crate::programs::{Program, Says, assert_no_row_is_wrong, wrong_errors};

const OF_A_FORM: [&str; 6] = ["edited", "status", "submit", "reset", "retry", "optimistic"];
const OF_A_DRAFT: [&str; 7] = [
    "edited",
    "value",
    "conflict",
    "submit",
    "discard",
    "keepMine",
    "takeServer",
];

/// What makes each of them from an `Order`, marked where a name of its fields is wrong, and what makes neither.
const FORM: &str = "Form<Order, string> form = formFor(«send»)";
const DRAFT: &str = "derived Async<Draft<Order>> draft = draftOf(«order»)";
const ACTION: &str = "Action<Order, string> sending = action(send)";

fn own_name(what: &'static str, field: &'static str) -> Says {
    let names = match what {
        "form" => &OF_A_FORM[..],
        _ => &OF_A_DRAFT[..],
    };
    let names: Vec<String> = names.iter().map(|name| format!("`{name}`")).collect();
    T015::OwnNameOfForm {
        record: "Order",
        field,
        what,
        own: names.join(", "),
    }
    .into()
}

/// Checks a component with `made` in it, where an `Order` has a field for each of `names`.
#[track_caller]
fn assert_says(rows: Vec<(&[&str], &str, Vec<Says>)>) {
    let count = rows.len();
    let mut wrong = Vec::new();
    for (names, made, says) in rows {
        let fields: String = names
            .iter()
            .map(|name| format!("string {name}; "))
            .collect();
        let server = format!(
            "\
record Order {{ {fields}string note }}
@public
expose function Order getOrder() {{ return panic(\"no order\") }}
@public
expose function string send(Order order) {{ return order.note }}
"
        );
        let source = format!(
            "\
import {{ Order, getOrder, send }} from \"~/orders.server\"
component Shown() {{
  derived Async<Order> order = getOrder()
  {made}
  <p>Hello</p>
}}
"
        );
        let program = Program {
            path: "ui/shown.component.lr",
            item: "Shown",
            source: &source,
            beside: &[("orders.server.lr", &server)],
        };
        if let Some(difference) = wrong_errors(program, &says) {
            wrong.push(format!("{names:?}: {made}\n{difference}"));
        }
    }
    assert_no_row_is_wrong(count, &wrong);
}

#[test]
fn a_field_cannot_have_the_name_of_a_member_of_its_form_or_draft() {
    let of_a_form = OF_A_FORM.each_ref().map(|name| {
        let names = std::slice::from_ref(name);
        (names, FORM, vec![own_name("form", name)])
    });
    let of_a_draft = OF_A_DRAFT.each_ref().map(|name| {
        let names = std::slice::from_ref(name);
        (names, DRAFT, vec![own_name("draft", name)])
    });
    assert_says(of_a_form.into_iter().chain(of_a_draft).collect());
}

#[test]
fn each_field_with_such_a_name_has_an_error() {
    assert_says(vec![
        (
            &["reset", "title", "status"],
            "Form<Order, string> form = formFor(««send»»)",
            vec![own_name("form", "reset"), own_name("form", "status")],
        ),
        (
            &["reset"],
            "Form<Order, string> form = formFor(label: \"Sending\", f: «send»)",
            vec![own_name("form", "reset")],
        ),
    ]);
}

#[test]
fn the_same_record_is_right_where_nothing_has_such_a_member() {
    let [form, draft] = [FORM, DRAFT].map(|made| made.replace(['«', '»'], ""));
    let read = format!("{form}\n  <p>@{{form.value}} and @{{form.error}}</p>");
    assert_says(vec![
        (&OF_A_FORM, ACTION, vec![]),
        // The names of a draft in a form, and the other way round.
        (
            &["value", "conflict", "discard", "keepMine", "takeServer"],
            &form,
            vec![],
        ),
        // Each is a field like any other there, and no word of another language.
        (&["value", "error"], &read, vec![]),
        (&["status", "reset", "retry", "optimistic"], &draft, vec![]),
        (&["orderStatus"], &form, vec![]),
        (&["orderValue"], &draft, vec![]),
    ]);
}
