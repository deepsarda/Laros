//! What stands after `is`: "a type, or a union case written without its fields" (Language
//! specification → Expressions → is, rule 1). Which of a union's cases it is waits for the
//! tested value's type, so a capitalized name that's no type in scope is no error here, whatever
//! its spelling. Anything that can only be a type and names none is the error of an unknown type.

use laros_diagnostics::Code;

use crate::resolve::whole_file::{Found, no_type_named, resolve_whole_file};

/// A function that returns `plan is <target>`: the target starts at line 4, column 18.
fn test_against(target: &str) -> String {
    format!(
        concat!(
            "record Order {{ string id }}\n",
            "union Plan = Free | Pro\n",
            "function boolean f(Plan plan, number? n) {{\n",
            "  return plan is {}\n",
            "}}\n",
        ),
        target
    )
}

/// Asserts the errors of a test against `target`, and its names: what the lines around it write,
/// then `names`.
fn assert_target(target: &str, errors: &[Found], names: &[&str]) {
    let file = resolve_whole_file("a.lr", &test_against(target));
    assert_eq!(file.errors, errors, "{target}");
    let around = [
        "1:16 string = std string",
        "3:10 boolean = std boolean",
        "3:20 Plan = union Plan",
        "3:31 number = std number",
        "4:10 plan = local 3:25",
    ];
    assert_eq!(file.names, [&around, names].concat(), "{target}");
}

#[test]
fn a_capitalized_name_that_is_no_type_waits_for_the_tested_values_type() {
    for case in ["Free", "Fre", "Date"] {
        let name = format!("4:18 {case} = a case, by the value's type");
        assert_target(case, &[], &[&name]);
    }
}

#[test]
fn a_type_in_scope_is_that_type() {
    assert_target("Order", &[], &["4:18 Order = record Order"]);
    assert_target("string", &[], &["4:18 string = std string"]);
    assert_target(
        "List<Order>",
        &[],
        &["4:18 List = std List", "4:23 Order = record Order"],
    );
}

/// `Plan.Free` names the union, whose cases type checking knows.
#[test]
fn a_case_written_with_its_union_resolves_to_the_union() {
    assert_target("Plan.Free", &[], &["4:18 Plan.Free = union Plan"]);
}

/// A case starts uppercase and has no `?` and no type arguments, so each of these is a type.
#[test]
fn a_name_that_can_be_no_case_and_no_type_is_an_unknown_type() {
    for (target, name) in [
        ("free", "free"),
        ("Free?", "Free"),
        ("Free<string>", "Free"),
    ] {
        let after: &[&str] = match target {
            "Free<string>" => &["4:23 string = std string"],
            _ => &[],
        };
        let unknown = format!("4:18 {name} = unknown");
        let text = target.trim_end_matches('?');
        assert_target(
            target,
            &[no_type_named("4:18", text, name, None)],
            &[&[unknown.as_str()], after].concat(),
        );
    }
    assert_target(
        "List<Fre>",
        &[no_type_named("4:23", "Fre", "Fre", None)],
        &["4:18 List = std List", "4:23 Fre = unknown"],
    );
}

/// The first part of a dotted name that names nothing is taken for a module (Types → Writing
/// types, rule 6).
#[test]
fn an_unknown_first_part_of_a_dotted_name_is_the_error_at_that_part() {
    assert_target(
        "Plna.Free",
        &[Found {
            code: Code::F036,
            at: String::from("4:18"),
            text: String::from("Plna"),
            message: String::from("no module named Plna is imported"),
            fix: String::from("Check the spelling, or import it: import * as Plna from \"…\"."),
        }],
        &["4:18 Plna.Free = unknown"],
    );
}
