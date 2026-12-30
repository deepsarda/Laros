//! A `match` in the default of a parameter, a prop or a field is checked like one in a body (Language specification →
//! Patterns → Exhaustiveness).

use crate::programs::{
    Program, Says, assert_no_row_is_wrong, types_of_all_expressions, wrong_errors,
};

use super::{TYPES, left_out, never_matches};

/// The file, the declaration to ask about, and the text, in which a row goes where `ROW` is.
type Place = (&'static str, &'static str, &'static str);

const PLACES: [Place; 6] = [
    ("lib/a.lr", "show", "function void show(ROW) {}"),
    (
        "lib/a.lr",
        "outer",
        "function void outer() { function void show(ROW) {} }",
    ),
    (
        "lib/a.lr",
        "show",
        "impl User { function void show(ROW) {} }",
    ),
    (
        "lib/a.lr",
        "show",
        "interface Shown { function void show(ROW) }",
    ),
    (
        "ui/card.component.lr",
        "Card",
        "component Card(ROW) { <p>a</p> }",
    ),
    ("lib/a.lr", "Card", "record Card { ROW }"),
];

#[test]
fn a_match_in_a_default_covers_every_value() {
    let right = [
        "Plan plan, number price = match (plan) { Free => 0; Pro | Team => 5 }",
        "Width width, number size = match (width) { number n => n; Auto => 0 }",
        "string? text, number length = match (text) { null => 0; t => t.length }",
    ];
    let mistakes: [(&str, Says); 4] = [
        (
            "Plan plan, number price = «match (plan) { Free => 0 }»",
            left_out("`Pro` and `Team`", "Pro"),
        ),
        (
            "Account who, string name = «match (who) { User u => u.name }»",
            left_out("`Admin`", "Admin(value)"),
        ),
        (
            "Plan plan, number price = match (plan) { Free => 0; «Free» => 1; Pro | Team => 5 }",
            never_matches(),
        ),
        // The value of an option that's written before it.
        (
            "Plan plan = Free, number price = «match (plan) { Free => 0; Pro => 5 }»",
            left_out("`Team`", "Team"),
        ),
    ];
    let mut wrong = Vec::new();
    for place in PLACES {
        for row in right {
            if let Err(errors) = types_of_all_expressions(program(place, &source(place, row))) {
                wrong.push(format!(
                    "{row} in {}\n  is right, and has:\n{errors}",
                    place.2
                ));
            }
        }
        for (row, says) in &mistakes {
            let says = std::slice::from_ref(says);
            if let Some(difference) = wrong_errors(program(place, &source(place, row)), says) {
                wrong.push(format!("{row} in {}\n{difference}", place.2));
            }
        }
    }
    assert_no_row_is_wrong(PLACES.len() * (right.len() + mistakes.len()), &wrong);
}

/// The fields of a record stand between `;`.
fn source((_, _, text): Place, row: &str) -> String {
    let row = if text.starts_with("record") {
        row.replacen(", ", "; ", 1)
    } else {
        row.to_owned()
    };
    format!("{TYPES}{}\n", text.replace("ROW", &row))
}

const fn program((path, item, _): Place, source: &str) -> Program<'_> {
    Program {
        path,
        item,
        source,
        beside: &[],
    }
}
