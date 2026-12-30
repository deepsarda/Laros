//! "A type of your own never has a dot" (Language specification → Types → Writing types, rule 6), whatever stands behind
//! it: a type that has a name of its own, or a name that's no type at all.

use laros_diagnostics::Message;
use laros_diagnostics::messages::T002;

use super::{a_case, assert_lines};

fn alone(name: &str, of: &str) -> Message {
    T002::Alone { name, of }.into()
}

fn nothing_in_it(name: &str, of: &str) -> Message {
    T002::NothingInIt { name, of }.into()
}

/// Each `line` with the `written` type for its `HERE`, which has the error, and with each of the `right` ones.
#[track_caller]
fn assert_mended(rows: &[(&str, &str, Message, &[&str])]) {
    let rows = rows.iter().flat_map(|(line, written, says, right)| {
        let wrong = line.replace("HERE", &format!("«{written}»"));
        let right = right.iter().map(|ty| (line.replace("HERE", ty), vec![]));
        std::iter::once((wrong, vec![says.clone()])).chain(right)
    });
    assert_lines(rows.collect());
}

#[test]
fn a_type_with_a_name_of_its_own_stands_alone() {
    let arm = "function string show(PayError pay) { return match (pay) { HERE o => \"a\"; LoadError l => \"b\" } }";
    assert_mended(&[
        (
            "function void show(Money<HERE> price) { log.info(\"seen\") }",
            "Currency.Usd",
            alone("Usd", "Currency"),
            &["Usd", "Currency"],
        ),
        (
            "function void show(HERE o) { log.info(\"seen\") }",
            "PayError.OrderError",
            alone("OrderError", "PayError"),
            &["OrderError", "PayError"],
        ),
        (
            arm,
            "PayError.OrderError",
            alone("OrderError", "PayError"),
            &["OrderError"],
        ),
    ]);
}

#[test]
fn a_name_that_is_no_type_leaves_the_type_in_front_of_it() {
    let user = "record User { string name }\nfunction void show(HERE x) { log.info(\"seen\") }";
    let show = "function void show(HERE x) { log.info(\"seen\") }";
    assert_mended(&[
        // The type of a field, as `User["name"]` in TypeScript.
        (
            user,
            "User.name",
            nothing_in_it("name", "User"),
            &["User", "string"],
        ),
        (
            user,
            "User.Name",
            nothing_in_it("Name", "User"),
            &["User", "string"],
        ),
        (
            show,
            "NotFound.Page",
            nothing_in_it("Page", "NotFound"),
            &["NotFound"],
        ),
        (
            show,
            "List.Item",
            nothing_in_it("Item", "List"),
            &["List<string>", "string"],
        ),
        (
            "function void show(Money<HERE> price) { log.info(\"seen\") }",
            "Currency.Nope",
            nothing_in_it("Nope", "Currency"),
            &["Currency"],
        ),
    ]);
}

/// What stands behind the dot is looked up in the declaration that's being read.
#[test]
fn a_declaration_may_name_itself_in_front_of_the_dot() {
    assert_mended(&[
        (
            "union Tree = Leaf | Node(HERE left)",
            "Tree.Leaf",
            a_case("Tree.Leaf", "Tree"),
            &["Tree"],
        ),
        (
            "record User { string name }\nunion Pair = type User | Two(HERE one)",
            "Pair.User",
            alone("User", "Pair"),
            &["User", "Pair"],
        ),
        (
            "record Node { HERE? next }",
            "Node.Next",
            nothing_in_it("Next", "Node"),
            &["Node"],
        ),
    ]);
}
