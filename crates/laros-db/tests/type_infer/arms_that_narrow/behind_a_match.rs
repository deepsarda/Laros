//! "Behind the `match`, the cases whose arms always leave are ruled out, as they are behind an `if`."

use laros_diagnostics::messages::{T012, T014, T025};

use super::{WORK, guest_has_no_name};

#[test]
fn a_case_whose_arm_leaves_is_gone_behind_the_match() {
    let name = &["who: Visitor", "who.name: string"];
    let permissions = &["who: Admin", "who.permissions: List<string>"];
    WORK.assert_types_both_ways(&[
        (
            [
                "match (who) { Guest => { return }; User | Admin => {} }\n§",
                "if (who is Guest) { return }\n§",
            ],
            "string name = who.name",
            name,
        ),
        // The last one that's left, behind two arms that leave and behind one for both.
        (
            [
                "match (who) { Guest => { return }; User => { return }; Admin => {} }\n§",
                "if (who is Guest || who is User) { return }\n§",
            ],
            "List<string> all = who.permissions",
            permissions,
        ),
        (
            [
                "match (who) { Admin => {}; User | Guest => { return } }\n§",
                "if (who is User || who is Guest) { return }\n§",
            ],
            "List<string> all = who.permissions",
            permissions,
        ),
        (
            [
                "match (plan) { Free => { return }; Pro(own) => {}; Team(own, _) => {} }\n§",
                "if (plan is Free) { return }\n§",
            ],
            "number seats = plan.seats",
            &["plan: Plan", "plan.seats: number"],
        ),
        // In a union inside the union.
        (
            [
                "match (actor) { User => { return }; Admin => {}; Guest => { return } }\n§",
                "if (actor is User || actor is Guest) { return }\n§",
            ],
            "List<string> all = actor.permissions",
            &["actor: Admin", "actor.permissions: List<string>"],
        ),
        // A field.
        (
            [
                "match (post.author) { Guest => { return }; User | Admin => {} }\n§",
                "if (post.author is Guest) { return }\n§",
            ],
            "string name = post.author.name",
            &[
                "post: Post",
                "post.author: Visitor",
                "post.author.name: string",
            ],
        ),
    ]);
}

#[test]
fn a_null_whose_arm_leaves_is_gone_behind_the_match() {
    let length = &["text: string", "text.length: number"];
    WORK.assert_types_both_ways(&[
        (
            [
                "match (text) { null => { return }; _ => {} }\n§",
                "if (text == null) { return }\n§",
            ],
            "number length = text.length",
            length,
        ),
        (
            [
                "match (text) { null => { return }; value => { log.info(\"seen\", value: value) } }\n§",
                "if (text == null) { return }\n§",
            ],
            "number length = text.length",
            length,
        ),
        (
            [
                "match (maybe) { null | Guest => { return }; User | Admin => {} }\n§",
                "if (maybe == null || maybe is Guest) { return }\n§",
            ],
            "string name = maybe.name",
            &["maybe: Visitor", "maybe.name: string"],
        ),
        (
            [
                "match (found?.author) { null => { return }; _ => {} }\n§",
                "if (found?.author == null) { return }\n§",
            ],
            "string title = found.title\nstring id = found.author.id",
            &[
                "found: Post",
                "found.title: string",
                "found: Post",
                "found.author: Visitor",
                "found.author.id: string",
            ],
        ),
    ]);
}

/// "With `return`, `raise`, `notFound`, `break`, `continue` or a panic", on each way through the arm.
#[test]
fn an_arm_can_leave_in_each_way_that_a_branch_can() {
    let name = &["who: Visitor", "who.name: string"];
    let of_a_loop = &["one: Visitor", "one.name: string"];
    WORK.assert_types_both_ways(&[
        (
            [
                "match (who) { Guest => panic(\"a guest\"); User | Admin => {} }\n§",
                "if (who is Guest) { panic(\"a guest\") }\n§",
            ],
            "string name = who.name",
            name,
        ),
        (
            [
                "match (who) { Guest => { if (isOpen) { return } else { panic(\"a guest\") } }; User | Admin => {} }\n§",
                "if (who is Guest) { if (isOpen) { return } else { panic(\"a guest\") } }\n§",
            ],
            "string name = who.name",
            name,
        ),
        (
            [
                "for (Visitor one of everyone) {\n  match (one) { Guest => { continue }; User | Admin => {} }\n  §\n}",
                "for (Visitor one of everyone) {\n  if (one is Guest) { continue }\n  §\n}",
            ],
            "string name = one.name",
            of_a_loop,
        ),
        (
            [
                "for (Visitor one of everyone) {\n  match (one) { Guest => { break }; User | Admin => {} }\n  §\n}",
                "for (Visitor one of everyone) {\n  if (one is Guest) { break }\n  §\n}",
            ],
            "string name = one.name",
            of_a_loop,
        ),
        // A `match` that gives a value.
        (
            [
                "string shown = match (who) { Guest => { return }; User u => u.name; Admin a => a.level }\n§",
                "string shown = if (who is Guest) { return } else { who.name }\n§",
            ],
            "string name = who.name",
            name,
        ),
        // The first arm has nothing but a `null`, whose type the others decide, so it's worked out behind them.
        (
            [
                "log.info(\"seen\", seats: match (choice) { null => null; Free => { return }; Pro(own) => own; Team(own, _) => own })\n§",
                "if (choice is Free) { return }\n§",
            ],
            "number? seats = choice?.seats",
            &["choice: Plan?", "choice?.seats: number?"],
        ),
    ]);
}

/// `Guest => return` leaves as `Guest => { return }` does.
#[test]
fn an_arm_that_leaves_needs_no_braces() {
    let of_a_loop = &["one: Visitor", "one.name: string"];
    WORK.assert_types_both_ways(&[
        (
            [
                "match (who) { Guest => return; User | Admin => {} }\n§",
                "match (who) { Guest => { return }; User | Admin => {} }\n§",
            ],
            "string name = who.name",
            &["who: Visitor", "who.name: string"],
        ),
        (
            [
                "match (text) {\n  null =>\n    return\n  _ => {}\n}\n§",
                "match (text) { null => { return }; _ => {} }\n§",
            ],
            "number length = text.length",
            &["text: string", "text.length: number"],
        ),
        (
            [
                "for (Visitor one of everyone) {\n  match (one) { Guest => continue; User | Admin => {} }\n  §\n}",
                "for (Visitor one of everyone) {\n  match (one) { Guest => { continue }; User | Admin => {} }\n  §\n}",
            ],
            "string name = one.name",
            of_a_loop,
        ),
        (
            [
                "for (Visitor one of everyone) {\n  match (one) { Guest => break; User | Admin => {} }\n  §\n}",
                "for (Visitor one of everyone) {\n  match (one) { Guest => { break }; User | Admin => {} }\n  §\n}",
            ],
            "string name = one.name",
            of_a_loop,
        ),
    ]);
    WORK.assert_mistakes_both_ways(vec![(
        [
            "mut number guests = 0\nmatch (who) { Guest => guests += 1; User | Admin => {} }\n§",
            "mut number guests = 0\nmatch (who) { Guest => { guests += 1 }; User | Admin => {} }\n§",
        ],
        "string name = «who.name»",
        guest_has_no_name("who"),
    )]);
}

/// Two arms may share a case. It's gone only once nothing that goes on can have it.
#[test]
fn an_arm_that_takes_a_part_of_a_case_rules_it_out_only_with_the_others_of_that_case() {
    WORK.assert_types_both_ways(&[
        (
            [
                "match (plan) { Free => { return }; Pro(1) => { return }; Pro(_) => { return }; Team => {} }\n§",
                "if (plan is Free || plan is Pro) { return }\n§",
            ],
            "string owner = plan.owner",
            &["plan: Plan", "plan.owner: string"],
        ),
        (
            [
                "match (plan) { Free => { return }; Pro(1) => { return }; Pro | Team => {} }\n§",
                "if (plan is Free) { return }\n§",
            ],
            "number seats = match (plan) { Pro(own) => own; Team(own, _) => own }",
            &[
                "plan: Plan",
                "own: number",
                "own: number",
                "match (plan) { Pro(own) => own; Team(own, _) => own }: number",
            ],
        ),
    ]);
    WORK.assert_mistakes_both_ways(vec![
        (
            [
                "match (plan) { Pro(1) => { return }; Free | Pro | Team => {} }\n§",
                "if (plan == Pro(1)) { return }\n§",
            ],
            "number seats = «match (plan) { Free => 0; Team(own, _) => own }»",
            T025::LeftOut {
                cases: "`Pro`",
                example: "Pro(seats)",
            }
            .into(),
        ),
        // A text is a part of what isn't `null`.
        (
            [
                "match (text) { \"a\" => { return }; _ => {} }\n§",
                "if (text == \"a\") { return }\n§",
            ],
            "number length = «text.length»",
            T014::NullableReceiver {
                inner: "string",
                name: "length",
            }
            .into(),
        ),
    ]);
}

#[test]
fn a_match_behind_it_needs_no_arm_for_a_case_that_is_gone() {
    let guest_leaves = [
        "match (who) { Guest => { return }; User | Admin => {} }\n§",
        "if (who is Guest) { return }\n§",
    ];
    WORK.assert_types_both_ways(&[(
        guest_leaves,
        "string shown = match (who) { User u => u.name; Admin => who.level }",
        &[
            "who: Visitor",
            "u: User",
            "u.name: string",
            "who: Admin",
            "who.level: string",
            "match (who) { User u => u.name; Admin => who.level }: string",
        ],
    )]);
    WORK.assert_mistakes_both_ways(vec![
        (
            guest_leaves,
            "string shown = «match (who) { User u => u.name }»",
            T025::LeftOut {
                cases: "`Admin`",
                example: "Admin(value)",
            }
            .into(),
        ),
        (
            guest_leaves,
            "string shown = match (who) { User u => u.name; Admin a => a.level; «Guest g» => g.city }",
            T025::NeverMatches {}.into(),
        ),
    ]);
}

#[test]
fn a_case_whose_arm_goes_on_is_still_there_behind_the_match() {
    WORK.assert_mistakes_both_ways(vec![
        (
            [
                "match (who) { Guest => { log.info(\"a guest\") }; User | Admin => {} }\n§",
                "if (who is Guest) { log.info(\"a guest\") }\n§",
            ],
            "string name = «who.name»",
            guest_has_no_name("who"),
        ),
        // It leaves on one of its ways only.
        (
            [
                "match (who) { Guest => { if (isOpen) { return } }; User | Admin => {} }\n§",
                "if (who is Guest) { if (isOpen) { return } }\n§",
            ],
            "string name = «who.name»",
            guest_has_no_name("who"),
        ),
        // The whole `match` stands on one of the ways here.
        (
            [
                "if (isOpen) { match (who) { Guest => { return }; User | Admin => {} } }\n§",
                "if (isOpen) { if (who is Guest) { return } }\n§",
            ],
            "string name = «who.name»",
            guest_has_no_name("who"),
        ),
        // Another value was matched.
        (
            [
                "match (other) { Guest => { return }; User | Admin => {} }\n§",
                "if (other is Guest) { return }\n§",
            ],
            "string name = «who.name»",
            guest_has_no_name("who"),
        ),
    ]);
}

/// Nobody knows what the arm would have taken, so the code behind it has no second error.
#[test]
fn an_arm_with_an_error_that_leaves_makes_no_error_behind_the_match() {
    WORK.assert_mistakes_both_ways(vec![(
        [
            "match (who) { «Gust» => { return }; User | Admin => {} }\n§",
            "if («who is Gust») { return }\n§",
        ],
        "string name = who.name",
        T012::NotMemberNear {
            target: "Gust",
            found: "Visitor",
            near: "Guest",
        }
        .into(),
    )]);
}
