//! "A body with very many unknown names stops suggesting. After 1,000,000 comparisons with the
//! body's own names, the errors after that, in written order, name nothing. Each is still
//! reported" (Compiler → 12. Diagnostics → A nearest name, rule 4).

use crate::{Expected, assert_errors, unknown, unknown_or_text};

/// How many names the body `f` declares, and after how many unknown ones it has compared them
/// 1,000,000 times.
const DECLARED: usize = 1_000;
const COMPARED: usize = 1_000;

/// `count` declarations of names that nothing in these tests is near to.
fn far_away(count: usize) -> String {
    (0..count)
        .map(|n| format!("  number somethingFarAway{n} = {n}\n"))
        .collect()
}

/// Every error up to the millionth comparison has its suggestion, of the body's own names and of
/// the file's and the standard library's, and none after it has one: the next one neither. What's
/// after that in the file has them again.
#[test]
fn the_errors_after_a_million_comparisons_in_a_body_are_reported_with_no_suggestion() {
    let near = "  log.info(«wantd»)\n";
    let others = "  log.info(«totl»)\n  log.info(«mth».floor(1))\n";
    let file = [
        "function number total() { return 1 }\n",
        "function void f() {\n  number wanted = 1\n",
        &far_away(DECLARED - 1),
        others,
        &near.repeat(COMPARED - 2),
        // The millionth comparison is behind this one.
        near,
        others,
        "}\n",
        "function void g(number wanted) {\n",
        near,
        others,
        "}\n",
    ]
    .concat();
    let suggesting = [unknown("totl", Some("total")), unknown("mth", Some("math"))];
    let wanted = |count: usize| vec![unknown("wantd", Some("wanted")); count];
    let expected: Vec<Expected> = [
        &suggesting[..],
        &wanted(COMPARED - 2),
        &[
            unknown_or_text("wantd"),
            unknown_or_text("totl"),
            unknown("mth", None),
        ],
        &wanted(1),
        &suggesting,
    ]
    .concat();
    assert_errors(&[("lib/a.lr", &file)], &expected);
}

/// It's the names in scope that count: those of a function in the body, below its end, are no
/// longer compared with.
#[test]
fn a_name_that_is_out_of_scope_is_not_compared_with() {
    let file = [
        "function void f() {\n  function void inner() {\n",
        &far_away(DECLARED),
        "  }\n  number wanted = 1\n  inner()\n",
        &"  log.info(«wantd»)\n".repeat(COMPARED + 1),
        "}\n",
    ]
    .concat();
    let expected = vec![unknown("wantd", Some("wanted")); COMPARED + 1];
    assert_errors(&[("lib/a.lr", &file)], &expected);
}
