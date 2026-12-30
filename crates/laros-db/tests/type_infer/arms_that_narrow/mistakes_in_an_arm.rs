//! What's wrong in an arm: the same as behind the test with `is`, and only once.

use laros_diagnostics::messages::{T010, T012, T014, T025};

use super::{WORK, not_in_every_case};

#[test]
fn a_mistake_in_an_arm_is_the_one_behind_the_same_test() {
    let guest_or_admin = [
        "match (who) { Admin | Guest => { § }; User => {} }",
        "if (who is Admin || who is Guest) { § }",
    ];
    let user_or_admin = [
        "match (who) { User | Admin => { § }; Guest => {} }",
        "if (who is User || who is Admin) { § }",
    ];
    WORK.assert_mistakes_both_ways(vec![
        (
            [
                "match (who) { User => { § }; Admin | Guest => {} }",
                "if (who is User) { § }",
            ],
            "string city = «who.city»",
            T014::NoSuchMember {
                ty: "User",
                name: "city",
            }
            .into(),
        ),
        (
            guest_or_admin,
            "string name = «who.name»",
            not_in_every_case("Visitor", "name", "Guest", ("who", "Admin")),
        ),
        (
            guest_or_admin,
            "number level = «who.level»",
            T014::FieldOfTwoTypes {
                r#type: "Visitor",
                name: "level",
                first: "string",
                case: "Admin",
                second: "number",
                other: "Guest",
                value: "who",
            }
            .into(),
        ),
        // "A value with cases ruled out still has its union's type."
        (
            user_or_admin,
            "Account account = «who»",
            T010::UnionForUnion {
                found: "Visitor",
                expected: "Account",
                value: "who",
            }
            .into(),
        ),
        // A `match` in the arm.
        (
            user_or_admin,
            "string name = «match (who) { User u => u.name }»",
            T025::LeftOut {
                cases: "`Admin`",
                example: "Admin(value)",
            }
            .into(),
        ),
        (
            user_or_admin,
            "string name = match (who) { User u => u.name; Admin a => a.name; «Guest g» => g.city }",
            T025::NeverMatches {}.into(),
        ),
        // Nothing is left but the `null`, or a case without fields.
        (
            ["match (text) { null => { § }; _ => {} }", "if (text == null) { § }"],
            "number length = «text.length»",
            T014::NullableReceiver {
                inner: "string",
                name: "length",
            }
            .into(),
        ),
        (
            [
                "match (plan) { Free => { § }; Pro | Team => {} }",
                "if (plan is Free) { § }",
            ],
            "number seats = «plan.seats»",
            T014::NoSuchMember {
                ty: "Free",
                name: "seats",
            }
            .into(),
        ),
    ]);
}

/// The arm has its one error, and nothing is said about the matched value because of it: neither in that arm nor in
/// another one.
#[test]
fn an_arm_with_an_error_has_only_that_one() {
    let gust = || {
        T012::NotMemberNear {
            target: "Gust",
            found: "Visitor",
            near: "Guest",
        }
        .into()
    };
    WORK.assert_mistakes_both_ways(vec![
        (
            [
                "match (who) { «Gust» => { § }; User | Admin => {} }",
                "if («who is Gust») { § }",
            ],
            "string city = who.city",
            gust(),
        ),
        (
            [
                "match (who) { «Gust» => {}; User => { § }; Admin => {} }",
                "if («who is Gust») {} else if (who is User) { § }",
            ],
            "greet(who)",
            gust(),
        ),
        // Nobody knows what's left below it.
        (
            [
                "match (waiting) { «Offlin» | Loading | Queued => {}; _ => { § } }",
                "if («waiting is Offlin» || waiting is Loading || waiting is Queued) {} else { § }",
            ],
            "number attempt = waiting.attempt",
            T012::NotMemberNear {
                target: "Offlin",
                found: "WaitReason",
                near: "Offline",
            }
            .into(),
        ),
        (
            [
                "match (who) { User => { string city = «who.city» }; Admin => { § }; Guest => {} }",
                "if (who is User) { string city = «who.city» } else if (who is Admin) { § }",
            ],
            "List<string> all = who.permissions",
            T014::NoSuchMember {
                ty: "User",
                name: "city",
            }
            .into(),
        ),
    ]);
}
