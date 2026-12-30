//! "`post?.author` and `post.author` are the same path, so a test of one also holds for the other" (Language
//! specification → Expressions → is, rule 5). The `null` of `who?.plan` is that of `who`, so once a test has shown that
//! `who` is there, `who.plan` is a `Plan`, still without the cases that the test in front has ruled out.

use laros_diagnostics::BodyPart;
use laros_diagnostics::messages::{T010, T014, T025};

use super::VISITORS;
use super::what_is_recorded::left_of_matched_values;
use crate::narrowing::says;
use crate::programs::Says;
use crate::rows_in_a_project::InProject;

/// A row is a whole function `work`. The `plan` of a `Member` is always there, and the `next` one may be missing.
const MEMBERS: InProject<'static> = InProject {
    path: "lib/members.lr",
    before: "\
union Plan = Free | Pro(number seats) | Team(number seats, string owner)
record Member { string name; Plan plan; Plan? next; Pii<Plan> hidden }
record Club { Member lead; Member? second }
record User { Plan plan }
record Admin { Plan? plan }
union Account = type User | type Admin
record Person { string home }
record Guide { string home; number level }
record Bot { string maker }
union Author = type Person | type Guide | type Bot
record Post { Author author }
record Guest { string city }
union Speaker = type Author | type Guest
record Talk { Speaker speaker }",
    ..VISITORS
};

/// A row is what the component `Card` shows.
const CARD: InProject<'static> = InProject {
    path: "ui/card.component.lr",
    item: "Card",
    before: "\
union Plan = Free | Pro(number seats) | Team(number seats, string owner)
record Member { string name; Plan plan }
component Card(Member? who) {",
    after: "}\n",
    ..VISITORS
};

fn may_be_null_before(inner: &'static str, name: &'static str) -> Says {
    T014::NullableReceiver { inner, name }.into()
}

#[test]
fn the_null_of_a_field_goes_with_that_of_its_owner_and_the_cases_stay_ruled_out() {
    MEMBERS.assert_types(&[
        (
            "function number work(Member? who) {\n  if (who?.plan is Free) { return 0 }\n  if (who != null) { return who.plan.seats }\n  return 1\n}",
            &[
                "who: Member?",
                "who?.plan: Plan?",
                "who?.plan is Free: boolean",
                "0: number",
                "who: Member?",
                "null: Member?",
                "who != null: boolean",
                "who: Member",
                "who.plan: Plan",
                "who.plan.seats: number",
                "1: number",
            ],
        ),
        // A union of types, down to the one that's left.
        (
            "function number work(Post? post) {\n  if (post?.author is Bot || post == null) { return 0 }\n  if (post.author is Person) { return 1 }\n  return post.author.level\n}",
            &[
                "post: Post?",
                "post?.author: Author?",
                "post?.author is Bot: boolean",
                "post: Post?",
                "null: Post?",
                "post == null: boolean",
                "post?.author is Bot || post == null: boolean",
                "0: number",
                "post: Post",
                "post.author: Author",
                "post.author is Person: boolean",
                "1: number",
                "post: Post",
                "post.author: Guide",
                "post.author.level: number",
            ],
        ),
    ]);
    MEMBERS.assert_right(&[
        "function number work(Member? who) { return if (who?.plan is Free) 0 else if (who != null) who.plan.seats else 1 }",
        // Nothing says that `who` is there, so the `?.` stays.
        "function number work(Member? who) {\n  if (who?.plan is Free) { return 0 }\n  return who?.plan.seats ?? 1\n}",
    ]);
}

/// "A union inside the union counts by its own cases" (rule 4).
#[test]
fn a_union_inside_the_union_of_the_field_counts_by_its_own_cases() {
    MEMBERS.assert_types(&[(
        "function string work(Talk? talk) {\n  if (talk?.speaker is Guest || talk == null) { return \"\" }\n  return match (talk.speaker) { Person p => p.home; Guide g => g.home; Bot b => b.maker }\n}",
        &[
            "talk: Talk?",
            "talk?.speaker: Speaker?",
            "talk?.speaker is Guest: boolean",
            "talk: Talk?",
            "null: Talk?",
            "talk == null: boolean",
            "talk?.speaker is Guest || talk == null: boolean",
            "\"\": string",
            "talk: Talk",
            "talk.speaker: Author",
            "p: Person",
            "p.home: string",
            "g: Guide",
            "g.home: string",
            "b: Bot",
            "b.maker: string",
            "match (talk.speaker) { Person p => p.home; Guide g => g.home; Bot b => b.maker }: string",
        ],
    )]);
    MEMBERS.assert_kept(
        BodyPart::Block,
        left_of_matched_values,
        &[(
            "function string work(Talk? talk) {\n  if (talk?.speaker is Guest || talk?.speaker is Bot) { return \"\" }\n  if (talk == null) { return \"\" }\n  return match («talk.speaker») { Person p => p.home; Guide g => g.home }\n}",
            &["Person | Guide"],
        )],
    );
}

/// A member, a fit and a `match` ask for the same type, whichever test stands first.
#[test]
fn the_order_of_the_two_tests_makes_no_difference() {
    let guards = [
        "if (post?.author is Bot || post == null) { return \"\" }",
        "if (post?.author is Bot) { return \"\" }\n  if (post == null) { return \"\" }",
        "if (post == null || post.author is Bot) { return \"\" }",
        "if (post == null) { return \"\" }\n  if (post.author is Bot) { return \"\" }",
    ];
    let reads = [
        "return post.author.home",
        "Author one = post.author\n  return match (one) { Person p => p.home; Guide g => g.home; Bot b => b.maker }",
        "return match (post.author) { Person p => p.home; Guide g => g.home }",
    ];
    let rows = guards.iter().flat_map(|guard| {
        reads.map(|read| format!("function string work(Post? post) {{\n  {guard}\n  {read}\n}}"))
    });
    let rows: Vec<_> = rows.collect();
    MEMBERS.assert_right(&rows.iter().map(String::as_str).collect::<Vec<_>>());
}

#[test]
fn it_holds_in_markup() {
    CARD.assert_types(&[(
        "if (who?.plan is Free) { <p>Upgrade</p> }\n  else if (who != null) { <p>@{who.plan.seats} seats</p> }\n  else { <p>Sign in</p> }",
        &[
            "who: Member?",
            "who?.plan: Plan?",
            "who?.plan is Free: boolean",
            "who: Member?",
            "null: Member?",
            "who != null: boolean",
            "who: Member",
            "who.plan: Plan",
            "who.plan.seats: number",
        ],
    )]);
    CARD.assert_right(&[
        "if (who?.plan is Free) { <p>Upgrade</p> }\n  else if (who != null) {\n    match (who.plan) { Pro(seats) => <p>@{seats}</p>; Team(_, owner) => <p>@{owner}</p> }\n  }",
        // State, whose value can change while the page is open.
        "mut Member? own = who\n  if (own?.plan is Free) { <p>Upgrade</p> }\n  else if (own != null) { <p>@{own.plan.seats} seats</p> }\n  <button on:click=@{() => own = null}>Leave</button>",
    ]);
}

#[test]
fn a_field_that_may_be_null_in_one_case_is_there_in_the_other() {
    MEMBERS.assert_types(&[(
        "function number work(Account who) {\n  if (who.plan is Free) { return 0 }\n  return if (who is User) who.plan.seats else 1\n}",
        &[
            "who: Account",
            "who.plan: Plan?",
            "who.plan is Free: boolean",
            "0: number",
            "who: Account",
            "who is User: boolean",
            "who: User",
            "who.plan: Plan",
            "who.plan.seats: number",
            "1: number",
            "if (who is User) who.plan.seats else 1: number",
        ],
    )]);
    MEMBERS.assert_mistakes(vec![(
        "function number work(Account who) {\n  if (who.plan is Free) { return 0 }\n  return if (who is Admin) «who.plan.seats» else 1\n}",
        may_be_null_before("Plan", "seats"),
        "function number work(Account who) {\n  if (who.plan is Free) { return 0 }\n  return if (who is Admin) who.plan?.seats ?? 2 else 1\n}",
    )]);
}

#[test]
fn a_labeled_field_keeps_its_label_and_loses_the_null() {
    MEMBERS.assert_types(&[(
        "function Pii<number>? work(Member? who) {\n  if (who?.hidden is Free) { return null }\n  if (who == null) { return null }\n  return who.hidden.seats\n}",
        &[
            "who: Member?",
            "who?.hidden: Pii<Plan>?",
            "who?.hidden is Free: boolean",
            "null: Pii<number>?",
            "who: Member?",
            "null: Member?",
            "who == null: boolean",
            "null: Pii<number>?",
            "who: Member",
            "who.hidden: Pii<Plan>",
            "who.hidden.seats: Pii<number>",
        ],
    )]);
}

#[test]
fn each_step_in_front_has_its_own_null() {
    MEMBERS.assert_types(&[(
        "function number work(Club? club) {\n  if (club?.second?.plan is Free) { return 0 }\n  if (club?.second == null) { return 1 }\n  return club.second.plan.seats\n}",
        &[
            "club: Club?",
            "club?.second: Member?",
            "club?.second?.plan: Plan?",
            "club?.second?.plan is Free: boolean",
            "0: number",
            "club: Club?",
            "club?.second: Member?",
            "null: Member?",
            "club?.second == null: boolean",
            "1: number",
            "club: Club",
            "club.second: Member",
            "club.second.plan: Plan",
            "club.second.plan.seats: number",
        ],
    )]);
    MEMBERS.assert_right(&[
        // The step in the middle is always there.
        "function number work(Club? club) {\n  if (club?.lead.plan is Free) { return 0 }\n  if (club == null) { return 1 }\n  return club.lead.plan.seats\n}",
        // Only the first step is known to be there.
        "function number work(Club? club) {\n  if (club?.second?.plan is Free) { return 0 }\n  if (club == null) { return 1 }\n  return club.second?.plan.seats ?? 2\n}",
    ]);
    MEMBERS.assert_mistakes(vec![(
        "function number work(Club? club) {\n  if (club?.second?.plan is Free) { return 0 }\n  if (club == null) { return 1 }\n  return «club.second.plan».seats\n}",
        may_be_null_before("Member", "plan"),
        "function number work(Club? club) {\n  if (club?.second?.plan is Free) { return 0 }\n  if (club?.second == null) { return 1 }\n  return club.second.plan.seats\n}",
    )]);
}

/// The `null` of `who.next` is its own, and a test of `who` says nothing about it.
#[test]
fn a_field_that_may_be_null_itself_still_may() {
    MEMBERS.assert_mistakes(vec![
        (
            "function number work(Member? who) {\n  if (who?.next is Free) { return 0 }\n  if (who == null) { return 1 }\n  return «who.next.seats»\n}",
            may_be_null_before("Plan", "seats"),
            "function number work(Member? who) {\n  if (who?.next is Free) { return 0 }\n  if (who == null) { return 1 }\n  return who.next?.seats ?? 2\n}",
        ),
        (
            "function Plan? work(Member? who) {\n  if (who?.next is Free) { return null }\n  if (who == null) { return null }\n  Plan one = «who.next»\n  return one\n}",
            T010::MaybeNull { found: "Plan?" }.into(),
            "function Plan? work(Member? who) {\n  if (who?.next is Free) { return null }\n  if (who == null) { return null }\n  Plan? one = who.next\n  return one\n}",
        ),
        (
            "function number work(Member? who) {\n  if (who?.next is Free) { return 0 }\n  if (who == null) { return 1 }\n  return «match (who.next) { Pro(seats) => seats; Team(seats, _) => seats }»\n}",
            T025::LeftOut {
                cases: "`null`",
                example: "null",
            }
            .into(),
            "function number work(Member? who) {\n  if (who?.next is Free) { return 0 }\n  if (who == null) { return 1 }\n  return match (who.next) { null => 2; Pro(seats) => seats; Team(seats, _) => seats }\n}",
        ),
    ]);
}

/// The owner's own `null`, where no test has taken it away.
#[test]
fn a_test_of_the_field_alone_leaves_the_owners_null() {
    MEMBERS.assert_mistakes(vec![(
        "function number work(Member? who) {\n  if (who?.plan is Free) { return 0 }\n  return «who.plan».seats\n}",
        may_be_null_before("Member", "plan"),
        "function number work(Member? who) {\n  if (who?.plan is Free || who == null) { return 0 }\n  return who.plan.seats\n}",
    )]);
}

#[test]
fn a_matched_field_is_kept_with_its_cases_and_without_the_owners_null() {
    MEMBERS.assert_kept(
        BodyPart::Block,
        left_of_matched_values,
        &[
            (
                "function number work(Member? who) {\n  if (who?.plan is Free) { return 0 }\n  if (who == null) { return 1 }\n  return match («who.plan») { Pro(seats) => seats; Team(seats, _) => seats }\n}",
                &["Pro | Team"],
            ),
            // While the owner may be missing, its `null` is one of the cases.
            (
                "function number work(Member? who) {\n  if (who?.plan is Free) { return 0 }\n  return match («who?.plan») { null => 1; Pro(seats) => seats; Team(seats, _) => seats }\n}",
                &["null | Plan(Pro | Team)"],
            ),
            (
                "function number work(Account who) {\n  if (who.plan is Free) { return 0 }\n  return if (who is User) match («who.plan») { Pro(seats) => seats; Team(seats, _) => seats } else 1\n}",
                &["Pro | Team"],
            ),
        ],
    );
    CARD.assert_kept(
        BodyPart::Block,
        left_of_matched_values,
        &[(
            "if (who?.plan is Free) { <p>Upgrade</p> }\n  else if (who != null) {\n    match («who.plan») { Pro(seats) => <p>@{seats}</p>; Team(_, owner) => <p>@{owner}</p> }\n  }",
            &["Pro | Team"],
        )],
    );
}

/// A third test starts from what's left of the `Plan`.
#[test]
fn a_test_of_the_field_behind_both_says_nothing_about_null() {
    MEMBERS.assert_kept(
        BodyPart::Block,
        |db, types| says(&MEMBERS, db, types),
        &[(
            "function number work(Member? who) {\n  if («who?.plan is Free») { return 0 }\n  if («who == null») { return 1 }\n  if («who.plan is Pro») { return who.plan.seats }\n  return who.plan.owner.length\n}",
            &[
                "true: who.plan is Plan with Free left, who is Member; false: who.plan is Plan? with null | Plan(Pro | Team) left",
                "true: who is Member? with null left; false: who is Member",
                "true: who.plan is Plan with Pro left; false: who.plan is Plan with Team left",
            ],
        )],
    );
}
