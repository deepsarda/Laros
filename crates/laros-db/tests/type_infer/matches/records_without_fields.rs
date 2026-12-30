//! "A bare name starting uppercase is a union case, or a record without fields, as in `Err(Gone)`" (Language
//! specification → Patterns, rule 1). It takes every value of the record's type, as its name makes one.

use crate::programs::{Around, Says, assert_rows};

use super::{left_out, never_matches, not_a_case};

const IN_SHOW: Around = Around {
    path: "lib/a.lr",
    item: "show",
    before: "\
record Full {}
record Closed { string until }
union SaveError = type Full | type Closed
function void show(
  Result<void, Gone> removed, Result<string, Full> saved, Result<string, SaveError> kept, Result<string, Closed> tried,
  Full full, Full? maybe, NotFound missing,
) {",
    after: "}\n",
};

#[test]
fn its_name_covers_every_value_of_its_type() {
    let right = [
        r#"string got = match (removed) {
  Ok(_)     => "removed"
  Err(Gone) => "gone"
}"#,
        r#"string got = match (saved) {
  Ok(name)  => name
  Err(Full) => "full"
}"#,
        r#"string got = match (full) { Full => "full" }"#,
        r#"string got = match (missing) { NotFound => "missing" }"#,
        r#"string got = match (maybe) {
  Full => "full"
  null => "nothing"
}"#,
        // One of a union with a record that has a field.
        r#"string got = match (kept) {
  Ok(name)        => name
  Err(Full)       => "full"
  Err(Closed now) => now.until
}"#,
    ];
    let without_errors: Vec<(&str, Vec<Says>)> = right.map(|row| (row, vec![])).into();
    assert_rows(IN_SHOW, &[], without_errors);
}

#[test]
fn what_its_name_leaves_out_and_what_it_leaves_nothing_of() {
    let wrong = vec![
        (
            r#"string got = «match (saved) { Err(Full) => "full" }»"#,
            vec![left_out("`Ok`", "Ok(value)")],
        ),
        (
            r#"string got = «match (maybe) { Full => "full" }»"#,
            vec![left_out("`null`", "null")],
        ),
        (
            r#"string got = match (full) {
  Full => "full"
  «_»    => "other"
}"#,
            vec![never_matches()],
        ),
    ];
    assert_rows(IN_SHOW, &[], wrong);
}

#[test]
fn the_name_of_another_record_is_an_error() {
    let wrong = vec![
        (
            r#"string got = match (removed) {
  Ok(_)       => "removed"
  Err(«Full») => "full"
}"#,
            vec![not_a_case("Full", "Gone")],
        ),
        (
            r#"string got = match (saved) {
  Ok(name)    => name
  Err(«Gone») => "gone"
}"#,
            vec![not_a_case("Gone", "Full")],
        ),
        (
            r#"string got = match (kept) {
  Ok(name)    => name
  Err(«Gone») => "gone"
  Err(_)      => "not saved"
}"#,
            vec![not_a_case("Gone", "SaveError")],
        ),
    ];
    assert_rows(IN_SHOW, &[], wrong);
}
