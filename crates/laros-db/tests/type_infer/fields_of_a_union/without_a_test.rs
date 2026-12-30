//! What can be read right away, with its type, and what a test changes about that.

use laros_db::LarosDb;
use laros_diagnostics::BodyPart;
use laros_diagnostics::messages::{T010, T014, T015};
use laros_hir::ExprId;
use laros_types::{BodyTypes, MemberRef};

use super::{UNIONS, not_in_every_case, says_where};
use crate::rows_in_a_project::InProject;

#[test]
fn a_field_that_every_case_has_is_read_without_a_test() {
    UNIONS.assert_types(&[
        // All cases are types, all are new ones, and one of each.
        (
            "function string work(Account who) { return who.name }",
            &["who: Account", "who.name: string"],
        ),
        (
            "function string work(Question q) { return q.text }",
            &["q: Question", "q.text: string"],
        ),
        (
            "function string work(Entry entry) { return entry.name }",
            &["entry: Entry", "entry.name: string"],
        ),
        // A member that's a union itself has what each of its own cases has.
        (
            "function string work(Actor actor) { return actor.id }",
            &["actor: Actor", "actor.id: string"],
        ),
        (
            "function List<number> work(List<Account> all) { return all.map((Account a) => a.tags.length) }",
            &[
                "all: List<Account>",
                "a: Account",
                "a.tags: List<string>",
                "a.tags.length: number",
                "(Account a) => a.tags.length: (Account) => number",
                "all.map((Account a) => a.tags.length): List<number>",
            ],
        ),
    ]);
}

#[test]
fn a_field_that_may_be_null_in_some_of_the_cases_may_be_null() {
    UNIONS.assert_types(&[
        // The `?` is in the first case, and in the second one, where it's behind a label.
        (
            "function string? work(Account who) { return who.phone }",
            &["who: Account", "who.phone: string?"],
        ),
        (
            "function Pii<string>? work(Account who) { return who.email }",
            &["who: Account", "who.email: Pii<string>?"],
        ),
        // In both of them.
        (
            "function string? work(Entry entry) { return entry.phone }",
            &["entry: Entry", "entry.phone: string?"],
        ),
    ]);
    UNIONS.assert_mistakes(vec![(
        "function string work(Account who) { return «who.phone» }",
        T010::MaybeNull { found: "string?" }.into(),
        "function string work(Account who) { return who.phone ?? \"none\" }",
    )]);
}

/// "A method of the union with the same name wins."
#[test]
fn a_method_of_the_union_wins_over_a_field() {
    let with_a_method = InProject {
        before: "\
record User { string name; string id }
record Admin { string name; string id }
union Account = type User | type Admin
impl Account {
  function number name() { return self.id.length }
}",
        ..UNIONS
    };
    with_a_method.assert_types(&[
        (
            "function number work(Account who) { return who.name() }",
            &["who: Account", "who.name(): number"],
        ),
        (
            "function void work(Account who) { () => number held = who.name }",
            &["who: Account", "who.name: () => number"],
        ),
        // Behind a test it's the member, which has the field.
        (
            "function string work(Account who) { return if (who is User) who.name else \"\" }",
            &[
                "who: Account",
                "who is User: boolean",
                "who: User",
                "who.name: string",
                "\"\": string",
                "if (who is User) who.name else \"\": string",
            ],
        ),
    ]);
    // Without that method, it's the field.
    UNIONS.assert_mistakes(vec![(
        "function string work(Account who) { return «who.name()» }",
        T015::NotCallable { found: "string" }.into(),
        "function string work(Account who) { return who.name }",
    )]);
}

#[test]
fn a_method_of_the_union_reads_such_a_field_of_self() {
    let in_an_impl = InProject {
        before: "\
union Question = Choice(string text, List<string> options) | YesNo(string text)
impl Question {",
        after: "}",
        ..UNIONS
    };
    in_an_impl.assert_types(&[(
        "function string work() { return self.text }",
        &["self: Question", "self.text: string"],
    )]);
}

#[test]
fn a_generic_union_gives_the_field_with_its_type_arguments() {
    UNIONS.assert_types(&[
        (
            "function List<User> work(Page<User> page) { return page.items }",
            &["page: Page<User>", "page.items: List<User>"],
        ),
        (
            "function List<T> work<T>(Page<T> page) { return page.items }",
            &["page: Page<T>", "page.items: List<T>"],
        ),
        (
            "function string work(Found<User> found) { return found.id }",
            &["found: Found<User>", "found.id: string"],
        ),
    ]);
    UNIONS.assert_mistakes(vec![(
        "function number work(Page<User> page) { return «page.total» }",
        not_in_every_case("Page<User>", "total", "Partial", ("page", "Full")),
        "function number work(Page<User> page) { return if (page is Full) page.total else page.items.length }",
    )]);
}

/// "A label sticks through everything" (Types → Labels, rule 1).
#[test]
fn a_field_of_personal_data_has_its_label() {
    UNIONS.assert_types(&[
        (
            "function Pii<string> work(Pii<Account> who) { return who.name }",
            &["who: Pii<Account>", "who.name: Pii<string>"],
        ),
        // The field of a new case, which stands in the case itself.
        (
            "function Pii<string> work(Pii<Question> q) { return q.text }",
            &["q: Pii<Question>", "q.text: Pii<string>"],
        ),
        // One label, and the `?` outside.
        (
            "function Pii<string>? work(Pii<Account> who) { return who.phone }",
            &["who: Pii<Account>", "who.phone: Pii<string>?"],
        ),
        (
            "function Pii<string>? work(Pii<Account> who) { return who.email }",
            &["who: Pii<Account>", "who.email: Pii<string>?"],
        ),
    ]);
    UNIONS.assert_mistakes(vec![(
        "function string work(Pii<Account> who) { return «who.name» }",
        T010::LabelNeedsReveal { inner: "string" }.into(),
        "function string work(Pii<Account> who) { return who.name.reveal(\"shown to its owner\") }",
    )]);
}

#[test]
fn a_union_that_may_be_null_needs_a_question_mark_or_a_test() {
    UNIONS.assert_types(&[
        (
            "function string? work(Account? who) { return who?.name }",
            &["who: Account?", "who?.name: string?"],
        ),
        // One `?` for both.
        (
            "function string? work(Account? who) { return who?.phone }",
            &["who: Account?", "who?.phone: string?"],
        ),
        (
            "function string work(Account? who) { return if (who != null) who.name else \"\" }",
            &[
                "who: Account?",
                "null: Account?",
                "who != null: boolean",
                "who: Account",
                "who.name: string",
                "\"\": string",
                "if (who != null) who.name else \"\": string",
            ],
        ),
    ]);
    UNIONS.assert_mistakes(vec![(
        "function string? work(Account? who) { return «who.name» }",
        T014::NullableReceiver {
            inner: "Account",
            name: "name",
        }
        .into(),
        "function string? work(Account? who) { return who?.name }",
    )]);
}

#[test]
fn a_test_of_such_a_field_counts_for_the_code_behind_it() {
    UNIONS.assert_types(&[(
        "function string work(Account who) { return if (who.phone != null) who.phone else \"\" }",
        &[
            "who: Account",
            "who.phone: string?",
            "null: string?",
            "who.phone != null: boolean",
            "who: Account",
            "who.phone: string",
            "\"\": string",
            "if (who.phone != null) who.phone else \"\": string",
        ],
    )]);
    // Another test, of the case, takes nothing from it.
    UNIONS.assert_right(&[
        "function string work(Account who) {\n  if (who.phone == null) { return \"\" }\n  return if (who is User) who.phone else who.phone\n}",
    ]);
    UNIONS.assert_mistakes(vec![(
        "function string work(Account who, Account other) {\n  mut Account own = who\n  if (own.phone == null) { return \"\" }\n  own = other\n  return «own.phone»\n}",
        T010::MaybeNull { found: "string?" }.into(),
        "function string work(Account who, Account other) {\n  mut Account own = who\n  if (own.phone == null) { return \"\" }\n  return own.phone\n}",
    )]);
}

/// What stands behind a test is the field of that one case, with the type that it has there.
#[test]
fn a_test_gives_the_field_of_its_case() {
    UNIONS.assert_types(&[
        (
            "function string work(Account who) { return if (who is Admin) who.phone else \"\" }",
            &[
                "who: Account",
                "who is Admin: boolean",
                "who: Admin",
                "who.phone: string",
                "\"\": string",
                "if (who is Admin) who.phone else \"\": string",
            ],
        ),
        (
            "function number work(Account who) { return if (who is User) who.level else who.level.length }",
            &[
                "who: Account",
                "who is User: boolean",
                "who: User",
                "who.level: number",
                "who: Admin",
                "who.level: string",
                "who.level.length: number",
                "if (who is User) who.level else who.level.length: number",
            ],
        ),
    ]);
}

/// Which field each name behind a dot is, for the code that's made from it.
pub(crate) fn fields(_: &LarosDb, types: &BodyTypes) -> Vec<(ExprId, String)> {
    let fields = types.members.iter().map(|(id, member)| {
        let says = if let MemberRef::Field { owner, index } = member {
            format!("field {index} of {}", owner.name())
        } else if let MemberRef::CaseField {
            union_def,
            case_index,
            field_index,
        } = member
        {
            format!(
                "field {field_index} of case {case_index} of {}",
                union_def.name()
            )
        } else if let MemberRef::FieldOfEveryCase {
            union_def,
            name,
            stands,
        } = member
        {
            let (name, stands) = (name.as_str(), says_where(*stands));
            format!("{name} of every {}, {stands}", union_def.name())
        } else {
            panic!("no field: {member:?}")
        };
        (*id, says)
    });
    fields.collect()
}

#[test]
fn a_read_is_kept_with_the_union_or_with_the_one_case_that_a_test_found() {
    UNIONS.assert_kept(
        BodyPart::Block,
        fields,
        &[
            (
                "function string work(Account who) { return if (who is Admin) «who.name» else «who.name» }",
                &["field 2 of Admin", "field 1 of User"],
            ),
            (
                "function string work(Order order) { return if (order is Paid) «order.id» else «order.id» }",
                &["field 1 of case 0 of Order", "field 1 of case 1 of Order"],
            ),
            // Without a test. A member that's a union itself has the field in the value of its own case.
            (
                "function List<string> work(Account who, Question q, Entry entry, Actor actor) { return [«who.name», «q.text», «entry.name», «actor.id»] }",
                &[
                    "name of every Account, in its value",
                    "text of every Question, in the case",
                    "name of every Entry, by the tag",
                    "id of every Actor, by the tag",
                ],
            ),
        ],
    );
}

/// Inside of a `Rec<number>` is a `Rec<List<number>>`, and so on without an end, so nobody can look at all of its cases.
/// The first thread of a program has 1 MiB on Windows, and a test's has more.
#[test]
fn a_field_of_a_union_that_holds_a_bigger_one_of_itself_is_read_and_copied() {
    let on_a_small_stack = |code: &str| {
        let source = format!("union Rec<T> = type Rec<List<T>> | Leaf(string n)\n{code}");
        std::thread::Builder::new()
            .stack_size(1 << 20)
            .spawn(move || UNIONS.assert_right(&[&source]))
            .expect("a thread of 1 MiB")
            .join()
            .expect("no error");
    };
    on_a_small_stack("function string work(Rec<number> r) { return r.n }");
    on_a_small_stack("function Rec<number> work(Rec<number> r) { return r.with(n: \"a\") }");
}
