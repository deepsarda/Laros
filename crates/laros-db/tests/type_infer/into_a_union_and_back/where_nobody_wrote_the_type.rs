//! A value that enters a union only because the values beside it are of that union: "it's the one type among their own
//! types that every one fits" (Language specification → Types → The expected type, rule 3). The code for it is the same
//! as where the type is written, so "each spot where a value enters a union is a conversion the emitter must write".

use laros_diagnostics::BodyPart;

use crate::rows_in_a_project::InProject;

use super::ways;

/// Nothing gives the type of a value before a `.`, inside `match (…)` and on a side of `==`.
const IN_SHOW: InProject<'static> = InProject {
    path: "lib/a.lr",
    item: "show",
    before: "\
record User { string name }
record Admin { string name }
record Guest { string name }
union Account = type User | type Admin
union Actor = type Account | type Guest
function T either<T>(T first, T second) { return first }
function void show(User user, User? perhaps, Admin admin, Account who, Account? maybe, Actor actor, List<User> users, List<User?> some, Set<User> team, boolean yes) {",
    after: "}\n",
    beside: &[],
    without_a_type: &[],
};

fn assert_ways(rows: &[(&str, &[&str])]) {
    IN_SHOW.assert_kept(BodyPart::Block, ways, rows);
}

#[test]
fn a_value_in_a_list_or_a_map_goes_into_the_union_of_the_others() {
    assert_ways(&[
        ("number n = [«user», who].length", &["into Account.User"]),
        ("number n = [who, «admin»].length", &["into Account.Admin"]),
        (
            "number n = [«perhaps», maybe, null, «admin»].length",
            &[
                "into Account.User, behind a test for null",
                "into Account.Admin",
            ],
        ),
        (
            "number n = [«user», actor].length",
            &["into Actor.Account, Account.User"],
        ),
        (
            "number n = { \"a\": «user», \"b\": who }.length",
            &["into Account.User"],
        ),
        (
            "number n = [«user», who].map((Account a) => 1).length",
            &["into Account.User"],
        ),
        // Each has the type already, or only gets a `?`.
        ("number n = [who, maybe].length", &[]),
        ("number n = [user, perhaps].length", &[]),
    ]);
}

#[test]
fn a_value_of_one_branch_goes_into_the_union_of_the_other() {
    assert_ways(&[
        (
            "number n = match (if (yes) «user» else who) {\n    User u => 1\n    Admin a => 2\n  }",
            &["into Account.User"],
        ),
        // The value of the braces is what goes in.
        (
            "number n = [if (yes) «{ user }» else { who }].length",
            &["into Account.User"],
        ),
        (
            "number n = [match (yes) {\n    true => who\n    false => «admin»\n  }].length",
            &["into Account.Admin"],
        ),
        ("number n = [if (yes) who else maybe].length", &[]),
    ]);
}

#[test]
fn both_sides_of_a_question_mark_question_mark_go_into_one_union() {
    assert_ways(&[
        (
            "number n = [«perhaps» ?? who].length",
            &["into Account.User, behind a test for null"],
        ),
        (
            "number n = [maybe ?? «user»].length",
            &["into Account.User"],
        ),
        ("number n = [maybe ?? who].length", &[]),
        ("number n = [perhaps ?? user].length", &[]),
    ]);
}

/// "`who == asha`, with `who` an `Account` and `asha` a `User`, compiles: a `User` fits an `Account`" (Language
/// specification → Expressions → Comparison and equality).
#[test]
fn a_side_of_a_comparison_goes_into_the_union_of_the_other() {
    assert_ways(&[
        ("boolean same = who == «user»", &["into Account.User"]),
        ("boolean other = «user» != who", &["into Account.User"]),
        ("boolean same = maybe == «user»", &["into Account.User"]),
        (
            "boolean same = maybe == «perhaps»",
            &["into Account.User, behind a test for null"],
        ),
        ("boolean same = maybe == who", &[]),
        ("boolean same = perhaps == user", &[]),
        ("boolean none = maybe == null", &[]),
        // What a test made a `User` is read out of its union, and goes into it again.
        (
            "if (who is User) { boolean same = maybe == ««who»» }",
            &["into Account.User", "out of Account.User"],
        ),
    ]);
}

#[test]
fn a_value_that_a_lambda_gives_goes_into_the_union_of_its_others() {
    assert_ways(&[
        (
            "number n = users.map((User u) => if (yes) «u» else who).length",
            &["into Account.User"],
        ),
        (
            "number n = users.map((User u) => {\n    if (yes) { return «u» }\n    return who\n  }).length",
            &["into Account.User"],
        ),
        (
            "number n = users.map((User u) => {\n    if (yes) { return who }\n    «u»\n  }).length",
            &["into Account.User"],
        ),
        (
            "Account last = users.reduce(who, (Account before, User u) => «u»)",
            &["into Account.User"],
        ),
        (
            "number n = users.map((User u) => {\n    if (yes) { return u }\n    return user\n  }).length",
            &[],
        ),
    ]);
}

/// "Where several arguments give one type parameter, it's the one type among theirs that every one fits" (rule 2).
#[test]
fn an_argument_goes_into_the_union_that_another_one_gives() {
    assert_ways(&[
        (
            "number n = [either(«user», who)].length",
            &["into Account.User"],
        ),
        (
            "number n = [either(who, «admin»)].length",
            &["into Account.Admin"],
        ),
        ("number n = Set(«user», who).length", &["into Account.User"]),
        ("number n = [either(who, who)].length", &[]),
    ]);
}

/// Each choice puts its own values into its own type, and goes into the type around it as a whole.
#[test]
fn a_choice_inside_another_one_goes_in_as_a_whole() {
    assert_ways(&[
        (
            "number n = [«user», «if (yes) who else «admin»», actor].length",
            &[
                "into Actor.Account, Account.User",
                "into Actor.Account",
                "into Account.Admin",
            ],
        ),
        // An `if` on the last line of a block gives its values to what's around the block.
        (
            "number n = [match (yes) {\n    true => {\n      if (who == maybe) { «user» } else { «who» }\n    }\n    false => actor\n  }].length",
            &["into Actor.Account, Account.User", "into Actor.Account"],
        ),
    ]);
}

/// The list stays as it is, and each item goes in on its way into the variable.
#[test]
fn the_items_of_a_loop_go_into_the_union_of_its_variable() {
    let one_by_one = "what it holds into Account.User";
    assert_ways(&[
        ("for (Account a of «users») {}", &[one_by_one]),
        ("for (Account? a of «users») {}", &[one_by_one]),
        ("for (Account a of «team») {}", &[one_by_one]),
        (
            "for (Account? a of «some») {}",
            &["what it holds into Account.User, behind a test for null"],
        ),
        (
            "for (Actor a of «users») {}",
            &["what it holds into Actor.Account, Account.User"],
        ),
        // A list that's written there is a list of accounts.
        (
            "for (Account a of [«user», «admin»]) {}",
            &["into Account.User", "into Account.Admin"],
        ),
        ("for (User u of users) {}", &[]),
        ("for (User? u of users) {}", &[]),
    ]);
}

const PEOPLE: [(&str, &str); 2] = [
    (
        "lib/people.lr",
        "\
record User { string id; string name }
record Admin { string id; string name }
union Account = type User | type Admin
function string idOf(Account who) {
  return match (who) {
    User u => u.id
    Admin a => a.id
  }
}
",
    ),
    (
        "routes/people.server.lr",
        "\
import { User, Account } from \"~/lib/people\"
@public
expose function User getUser() { return todo() }
@public
expose function Account getAccount() { return todo() }
",
    ),
];

const ON_A_PAGE: InProject<'static> = InProject {
    path: "ui/people.component.lr",
    item: "People",
    before: "\
import { User, Account, idOf } from \"~/lib/people\"
import { getUser, getAccount } from \"~/routes/people.server\"
component People(List<User> users) {",
    after: "}\n",
    beside: &PEOPLE,
    without_a_type: &[],
};

/// The key is worked out from the variable, so it takes an account too.
#[test]
fn the_items_of_a_loop_in_markup_go_into_the_union_of_its_variable() {
    ON_A_PAGE.assert_kept(
        BodyPart::Block,
        ways,
        &[
            (
                "<ul>@for (Account a of «users»; key idOf(a)) { <li>a</li> }</ul>",
                &["what it holds into Account.User"],
            ),
            (
                "<ul>@for (User u of users; key idOf(«u»)) { <li>a</li> }</ul>",
                &["into Account.User"],
            ),
        ],
    );
}

/// What the calls give is read out of what each one answers, so it goes in there and not where the call stands.
#[test]
fn what_calls_that_start_together_give_goes_into_the_union_of_one_of_them() {
    let on_the_server = InProject {
        path: "routes/a.server.lr",
        item: "work",
        before: "\
import { User, Account } from \"~/lib/people\"
import { getUser, getAccount } from \"~/routes/people.server\"
@public
expose function number work() {",
        after: "}\n",
        beside: &PEOPLE,
        without_a_type: &[],
    };
    on_the_server.assert_kept(
        BodyPart::Block,
        ways,
        &[
            (
                "return Async.settled(«getUser()», getAccount()).length",
                &["what it holds into Account.User"],
            ),
            ("return Async.settled(getUser(), getUser()).length", &[]),
            // A call that has its `?` gives the value itself.
            (
                "return Async.all(«getUser()?», getAccount()?).length",
                &["into Account.User"],
            ),
        ],
    );
    ON_A_PAGE.assert_kept(
        BodyPart::Block,
        ways,
        &[
            (
                "Async<List<Account>> both = Async.all(«getUser()», getAccount())\n  <p>a</p>",
                &["what it holds into Account.User"],
            ),
            (
                "Async<List<User>> both = Async.all(getUser(), getUser())\n  <p>a</p>",
                &[],
            ),
        ],
    );
}
