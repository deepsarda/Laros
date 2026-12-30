//! What the matched value is inside an arm: the case that the arm names, one of those it names, or what the arms above it
//! have left.

use crate::a_visitor_who_may_be_missing::FOR_ANYONE;
use crate::rows_in_a_project::InProject;

use super::WORK;

#[test]
fn in_an_arm_for_one_case_the_matched_value_is_that_case() {
    let user = &["who: User", "greet(who): void"];
    WORK.assert_types_both_ways(&[
        // With its name alone, with a `_` and with a name for the value.
        (
            [
                "match (who) { User => { § }; Admin | Guest => {} }",
                "if (who is User) { § }",
            ],
            "greet(who)",
            user,
        ),
        (
            [
                "match (who) { User(_) => { § }; Admin | Guest => {} }",
                "if (who is User) { § }",
            ],
            "greet(who)",
            user,
        ),
        (
            [
                "match (who) { User u => { § }; Admin | Guest => {} }",
                "if (who is User) { § }",
            ],
            "greet(who)",
            user,
        ),
        // The last arm, and an arm that is a value.
        (
            [
                "match (who) { User => {}; Guest => {}; Admin => { § } }",
                "if (who is Admin) { § }",
            ],
            "List<string> all = who.permissions",
            &["who: Admin", "who.permissions: List<string>"],
        ),
        (
            [
                "string? phone = match (who) { User => §; Admin | Guest => null }",
                "string? phone = if (who is User) § else null",
            ],
            "who.phone.trim()",
            &["who: User", "who.phone: string", "who.phone.trim(): string"],
        ),
        // A value that may be missing.
        (
            [
                "match (maybe) { User => { § }; null | Admin | Guest => {} }",
                "if (maybe is User) { § }",
            ],
            "greet(maybe)",
            &["maybe: User", "greet(maybe): void"],
        ),
        // One of several types beside `null`, and a type with an argument.
        (
            [
                "match (price) { Money<Currency> sum => { § }; OnRequest => {} }",
                "if (price is Money<Currency>) { § }",
            ],
            "Money<Currency> same = price",
            &["price: Money<Currency>"],
        ),
    ]);
}

/// A new case has no type of its own, so the value keeps the union's, and "you read that case's fields by name".
#[test]
fn in_an_arm_for_a_new_case_its_fields_can_be_read_from_the_matched_value() {
    let seats = &["plan: Plan", "plan.seats: number"];
    WORK.assert_types_both_ways(&[
        (
            [
                "match (plan) { Pro => { § }; Free | Team => {} }",
                "if (plan is Pro) { § }",
            ],
            "number seats = plan.seats",
            seats,
        ),
        (
            [
                "match (plan) { Pro(own) => { § }; Free | Team => {} }",
                "if (plan is Pro) { § }",
            ],
            "number seats = plan.seats",
            seats,
        ),
        // An arm that takes only a part of the case is in that case all the same.
        (
            [
                "match (plan) { Pro(1) => { § }; Free | Pro | Team => {} }",
                "if (plan is Pro) { § }",
            ],
            "number seats = plan.seats",
            seats,
        ),
        (
            [
                "match (plan) { Team(_, \"Asha\") => { § }; Free | Pro | Team => {} }",
                "if (plan is Team) { § }",
            ],
            "string owner = plan.owner",
            &["plan: Plan", "plan.owner: string"],
        ),
        (
            [
                "match (entry) { Invited(name, _) => { § }; User | Blocked => {} }",
                "if (entry is Invited) { § }",
            ],
            "string by = entry.by",
            &["entry: Entry", "entry.by: string"],
        ),
        (
            [
                "match (page) { Full(_, _) => { § }; Partial | Empty => {} }",
                "if (page is Full) { § }",
            ],
            "User? first = page.items.first",
            &[
                "page: Page<User>",
                "page.items: List<User>",
                "page.items.first: User?",
            ],
        ),
    ]);
}

#[test]
fn in_an_arm_for_several_cases_those_are_left() {
    // An `Admin` has a text for its level, and may have no phone.
    let of_a_user_or_a_guest = &[
        "who: Visitor",
        "who.level: number",
        "who: Visitor",
        "who.phone: string",
    ];
    let level_and_phone = "number level = who.level\nstring phone = who.phone";
    WORK.assert_types_both_ways(&[
        (
            [
                "match (who) { User | Guest => { § }; Admin => {} }",
                "if (who is User || who is Guest) { § }",
            ],
            level_and_phone,
            of_a_user_or_a_guest,
        ),
        (
            [
                "match (who) { User(_) | Guest(_) => { § }; Admin => {} }",
                "if (who is User || who is Guest) { § }",
            ],
            level_and_phone,
            of_a_user_or_a_guest,
        ),
        (
            [
                "match (who) { Admin | Guest => { § }; User => {} }",
                "if (who is Admin || who is Guest) { § }",
            ],
            "string? phone = who.phone",
            &["who: Visitor", "who.phone: string?"],
        ),
        (
            [
                "match (plan) { Pro(own) | Team(own, _) => { § }; Free => {} }",
                "if (plan is Pro || plan is Team) { § }",
            ],
            "number seats = plan.seats",
            &["plan: Plan", "plan.seats: number"],
        ),
        // The `null` is one of them and "only adds the `?`", or it's gone.
        (
            [
                "match (maybe) { null | Guest => { § }; User | Admin => {} }",
                "if (maybe == null || maybe is Guest) { § }",
            ],
            "string? city = maybe?.city",
            &["maybe: Guest?", "maybe?.city: string?"],
        ),
        (
            [
                "match (maybe) { User | Admin => { § }; null | Guest => {} }",
                "if (maybe is User || maybe is Admin) { § }",
            ],
            "string name = maybe.name",
            &["maybe: Visitor", "maybe.name: string"],
        ),
        (
            [
                "match (choice) { Pro | Team => { § }; null | Free => {} }",
                "if (choice is Pro || choice is Team) { § }",
            ],
            "number seats = choice.seats",
            &["choice: Plan", "choice.seats: number"],
        ),
    ]);
}

/// "A test reaches as far as a fit does", and "a union inside the union counts by its own cases".
#[test]
fn an_arm_reaches_into_a_union_inside_the_union() {
    WORK.assert_types_both_ways(&[
        (
            [
                "match (actor) { User => { § }; Admin | Guest => {} }",
                "if (actor is User) { § }",
            ],
            "greet(actor)",
            &["actor: User", "greet(actor): void"],
        ),
        (
            [
                "match (actor) { Account(User) => { § }; Account(Admin) | Guest => {} }",
                "if (actor is Account) { § }",
            ],
            "string name = actor.name",
            &["actor: Account", "actor.name: string"],
        ),
        (
            [
                "match (actor) { Account => { § }; Guest => {} }",
                "if (actor is Account) { § }",
            ],
            "Account same = actor\nstring name = actor.name",
            &["actor: Account", "actor: Account", "actor.name: string"],
        ),
        (
            [
                "match (actor) { User | Guest => { § }; Admin => {} }",
                "if (actor is User || actor is Guest) { § }",
            ],
            "number level = actor.level",
            &["actor: Actor", "actor.level: number"],
        ),
    ]);
}

#[test]
fn an_arm_below_null_has_a_value() {
    let length = &["text: string", "text.length: number"];
    WORK.assert_types_both_ways(&[
        (
            [
                "match (text) { null => {}; _ => { § } }",
                "if (text != null) { § }",
            ],
            "number length = text.length",
            length,
        ),
        (
            [
                "match (text) { null => {}; value => { § } }",
                "if (text != null) { § }",
            ],
            "number length = text.length",
            length,
        ),
        (
            [
                "match (maybe) { null => {}; one => { § } }",
                "if (maybe != null) { § }",
            ],
            "Visitor same = maybe\nstring id = maybe.id",
            &["maybe: Visitor", "maybe: Visitor", "maybe.id: string"],
        ),
        // A text isn't `null`, and what isn't that text may be.
        (
            [
                "match (text) { \"a\" => { § }; _ => {} }",
                "if (text == \"a\") { § }",
            ],
            "number length = text.length",
            length,
        ),
        (
            [
                "match (text) { \"a\" | \"b\" => { § }; _ => {} }",
                "if (text == \"a\" || text == \"b\") { § }",
            ],
            "number length = text.length",
            length,
        ),
        (
            [
                "match (text) { \"a\" => {}; _ => { § } }",
                "if (text != \"a\") { § }",
            ],
            "string shown = match (text) { null => \"none\"; value => value }",
            &[
                "text: string?",
                "\"none\": string",
                "value: string",
                "match (text) { null => \"none\"; value => value }: string",
            ],
        ),
        // The value keeps its label.
        (
            [
                "match (secret) { null => {}; _ => { § } }",
                "if (secret != null) { § }",
            ],
            "Pii<string> same = secret",
            &["secret: Pii<string>"],
        ),
        // Below the text, only the `null` is left, so the type stays the same.
        (
            [
                "string shown = match (text) { string value => value; _ => § }",
                "string shown = if (text is string) text else §",
            ],
            "text ?? \"none\"",
            &[
                "text: string?",
                "\"none\": string",
                "text ?? \"none\": string",
            ],
        ),
    ]);
}

/// "Naming one of the platform's cases never asks for another", so a `_` may stand below some of them, and has the others.
#[test]
fn an_arm_below_some_cases_of_a_union_of_the_platform_has_the_others() {
    WORK.assert_types_both_ways(&[
        (
            [
                "match (waiting) { Loading | Offline | Queued => {}; _ => { § } }",
                "if (!(waiting is Loading || waiting is Offline || waiting is Queued)) { § }",
            ],
            "number attempt = waiting.attempt",
            &["waiting: WaitReason", "waiting.attempt: number"],
        ),
        // Only the first attempt is gone.
        (
            [
                "match (waiting) { Retrying(1) => {}; _ => { § } }",
                "if (waiting != Retrying(1)) { § }",
            ],
            "number attempt = match (waiting) { Retrying(again) => again; _ => 0 }",
            &[
                "waiting: WaitReason",
                "again: number",
                "0: number",
                "match (waiting) { Retrying(again) => again; _ => 0 }: number",
            ],
        ),
    ]);
}

/// "Only a name or a field path narrows."
#[test]
fn an_arm_says_it_of_a_field_too_and_of_each_step_in_front_of_a_question_mark() {
    WORK.assert_types_both_ways(&[
        (
            [
                "match (post.author) { User => { § }; Admin | Guest => {} }",
                "if (post.author is User) { § }",
            ],
            "greet(post.author)",
            &[
                "post: Post",
                "post.author: User",
                "greet(post.author): void",
            ],
        ),
        (
            [
                "match (found?.author) { null => {}; _ => { § } }",
                "if (found?.author != null) { § }",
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
        (
            [
                "match (found?.author) { User => { § }; null | Admin | Guest => {} }",
                "if (found?.author is User) { § }",
            ],
            "greet(found.author)",
            &[
                "found: Post",
                "found.author: User",
                "greet(found.author): void",
            ],
        ),
        // Where the author is `null`, there may be no post.
        (
            [
                "match (found?.author) { null => { § }; _ => {} }",
                "if (found?.author == null) { § }",
            ],
            "string? title = found?.title",
            &["found: Post?", "found?.title: string?"],
        ),
    ]);
}

#[test]
fn an_arm_says_it_of_the_visitor_and_of_self() {
    FOR_ANYONE.assert_types_both_ways(&[
        (
            [
                "match (Viewer) { null => {}; _ => { § } }",
                "if (Viewer != null) { § }",
            ],
            "string name = nameOf(Viewer)",
            &["Viewer: Viewer", "nameOf(Viewer): string"],
        ),
        (
            [
                "match (Viewer) { null => { return }; _ => {} }\n§",
                "if (Viewer == null) { return }\n§",
            ],
            "string name = nameOf(Viewer)",
            &["Viewer: Viewer", "nameOf(Viewer): string"],
        ),
    ]);
    let in_an_impl = InProject {
        before: "\
record User { string name }
record Guest { string city }
union Visitor = type User | type Guest
impl Visitor {",
        after: "}\n",
        ..WORK
    };
    in_an_impl.assert_types_both_ways(&[(
        [
            "function string work() { return match (self) { User => §; Guest => self.city } }",
            "function string work() { return if (self is User) § else self.city }",
        ],
        "self.name",
        &["self: User", "self.name: string"],
    )]);
}

/// What a test or another `match` has ruled out stays so.
#[test]
fn an_arm_adds_to_what_the_tests_around_it_have_said() {
    WORK.assert_types_both_ways(&[
        (
            [
                "if (who is Guest) { return }\nmatch (who) { User | Admin => { § } }",
                "if (who is Guest) { return }\nif (who is User || who is Admin) { § }",
            ],
            "string name = who.name",
            &["who: Visitor", "who.name: string"],
        ),
        (
            [
                "match (who) { Guest => {}; User | Admin => { match (who) { User => {}; Admin => { § } } } }",
                "if (who is User || who is Admin) { if (who is Admin) { § } }",
            ],
            "List<string> all = who.permissions",
            &["who: Admin", "who.permissions: List<string>"],
        ),
        (
            [
                "match (maybe) { null => {}; _ => { match (maybe) { Guest => { § }; User | Admin => {} } } }",
                "if (maybe != null) { if (maybe is Guest) { § } }",
            ],
            "string city = maybe.city",
            &["maybe: Guest", "maybe.city: string"],
        ),
    ]);
}
