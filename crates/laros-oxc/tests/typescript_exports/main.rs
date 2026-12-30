//! What `read_typescript` says a TypeScript file exports (Language specification → Modules → Binding files): the
//! whole answer for each text, or the line at which the text is broken.

mod both_of_two_types;
mod broken;
mod classes;
mod deep_and_large;
mod exports;
mod objects_and_functions;
mod same_answer;
mod shown;
mod tuples;
mod whole_files;
mod worked_out;
mod written_types;

/// Compares the whole answer for the text of each row with the one behind it, and reports each row that differs.
fn check(rows: &[(&str, &str)]) {
    let mut wrong = String::new();
    for (text, expected) in rows {
        let answer = shown::exports_of(text);
        if answer != *expected {
            wrong.push_str(&format!(
                "--- the text\n{text}\n--- should be\n{expected}\n--- is\n{answer}\n"
            ));
        }
    }
    assert!(wrong.is_empty(), "{wrong}");
}
