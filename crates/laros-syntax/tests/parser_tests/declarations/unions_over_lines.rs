//! A union over several lines, in every way its lines may be broken: "each member of a long union
//! can start a line" (Language specification → Lexical structure → Statements and line breaks,
//! rule 2), a line break after `=` or `|` "continues the statement" (rule 1), and "a line that
//! holds only attributes never ends a statement".

use crate::reads_as::{assert_goes_on, without_trivia};
use crate::{Entry, assert_parse, check};

/// Every form a member has but the ones that start with `type` (`UnionMember = { Attribute } (
/// "type" BaseType | PlainMember | CaseDecl )`, Types → Unions).
const MEMBERS: [&str; 9] = [
    "Small",
    "Circle(number radius)",
    "Rect(number width, number height)",
    "number",
    "List<string>",
    "stripe.Event",
    "page.Kind",
    "@status(402) OverQuota",
    "@named(\"free\") Free(string code)",
];

/// Members that start with `type`, a name anywhere else than before a member.
const TYPE_MEMBERS: [&str; 5] = [
    "type User",
    "type List<User>",
    "type stripe.Event",
    "type string",
    "@named(\"guest\") type Guest",
];

/// Asserts that a union of `member` and a second one, with a line break at any one place where a
/// line may end or start, is the union on one line.
#[track_caller]
fn assert_goes_on_at_each_bar(member: &str, another: &str) {
    for (first, second) in [
        ("union A".to_owned(), format!("= {member} | {another}")),
        ("union A =".to_owned(), format!("{member} | {another}")),
        ("union A =".to_owned(), format!("| {member} | {another}")),
        ("union A = |".to_owned(), format!("{member} | {another}")),
        (format!("union A = {member}"), format!("| {another}")),
        (format!("union A = {member} |"), another.to_owned()),
    ] {
        assert_goes_on(Entry::File, &first, &second);
    }
}

#[test]
fn a_line_may_break_before_and_after_the_equals_sign_and_each_bar() {
    for member in MEMBERS {
        for another in MEMBERS {
            assert_goes_on_at_each_bar(member, another);
        }
    }
}

#[test]
fn a_member_that_starts_with_type_may_start_a_line() {
    for member in TYPE_MEMBERS {
        for another in MEMBERS.into_iter().chain(TYPE_MEMBERS) {
            assert_goes_on_at_each_bar(member, another);
            assert_goes_on_at_each_bar(another, member);
        }
    }
}

/// Each member on a line of its own, with the bar at the line's end, at the next one's start, and
/// with notes and empty lines between.
#[test]
fn a_union_of_type_members_with_each_on_its_line_is_the_union_on_one_line() {
    let one_line = check(
        Entry::File,
        "union Account = type User | type Guest | Closed\nend()\n",
    );
    assert_eq!(one_line.diags, []);
    for lines in [
        "union Account =\n  type User |\n  type Guest |\n  Closed\nend()\n",
        "union Account =\r\n  type User |\r\n  type Guest |\r\n  Closed\r\nend()\r\n",
        "union Account =\n  type User\n  | type Guest\n  | Closed\nend()\n",
        "union Account = type User |\n  type Guest |\n  Closed\nend()\n",
        "union Account =\n  <!-- signed in -->\n  type User |  <!-- not -->\n\n  type Guest |\n\n  \
         <!-- gone -->\n\n  Closed\nend()\n",
    ] {
        let checked = check(Entry::File, lines);
        assert_eq!(checked.diags, [], "{lines:?}");
        assert_eq!(
            without_trivia(&checked.root()),
            without_trivia(&one_line.root()),
            "{lines:?}"
        );
    }
}

#[test]
fn members_of_every_kind_stand_on_lines_of_their_own() {
    assert_parse(
        "unions_over_lines",
        Entry::File,
        concat!(
            "union Account = type User | type Guest | Closed\n",
            "union Shape =\n",
            "  | Circle(number radius)\n",
            "  | Rect(\n",
            "      number width,\n",
            "      number height,\n",
            "    )\n",
            "  | Empty\n",
            "  | type Picture\n",
            "  | type List<Point>\n",
            "  | stripe.Event\n",
            "  | List<string>\n",
            "  | number\n",
            "union Plan =\n",
            "  @status(402) OverQuota |\n",
            "  @named(\"free\")\n",
            "  Free(string code) |\n",
            "  @named(\"team\") type Team\n",
            "union State =   <!-- of a job -->\n",
            "  <!-- not started -->\n",
            "  | Waiting\n",
            "\n",
            "  | Running(number percent)   <!-- 0 to 100 -->\n",
            "\n",
            "  <!-- over -->\n",
            "\n",
            "  | @named(\"done\")\n",
            "    type Result\n",
            "union Pair<\n",
            "  A,\n",
            "  B,\n",
            ">\n",
            "  = type A\n",
            "  | type B\n",
            "record Below { string s }\n",
        ),
        &[],
    );
}
