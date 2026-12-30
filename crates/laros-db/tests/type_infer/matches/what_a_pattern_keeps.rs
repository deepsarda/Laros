//! What the result keeps for each pattern, from which the code of a `match` is made: its type, which is its own for
//! `User u` and for `User` alone and otherwise that of the value it's held against, and "the way from the matched value
//! to the case a pattern means" (Compiler → Type checking → Queries, and what an edit rebuilds).

use laros_db::LarosDb;
use laros_diagnostics::BodyPart;
use laros_hir::PatId;
use laros_types::{BodyTypes, print_ty};

use crate::into_a_union_and_back::cases;
use crate::rows_in_a_project::InProject;

const IN_SHOW: InProject<'static> = InProject {
    path: "lib/a.lr",
    item: "show",
    before: "\
record User { string name }
record Admin { string name }
record Guest {}
union Account = type User | type Admin
union Actor = type Account | type Guest
union Shape = Circle(number radius) | Ball(number radius) | Dot
union Remote<T> = Waiting | Ready(T value)
union Width = number | Auto
function void show(Account who, Actor actor, Shape shape, Remote<User?> remote, User? maybe, Guest? guest, Width width, Pii<Account> owner, Pii<string>? phone, string? text) {",
    after: "}\n",
    beside: &[],
    without_a_type: &[],
};

/// The type of each pattern, and the case that it means.
pub(crate) fn patterns(db: &LarosDb, types: &BodyTypes) -> Vec<(PatId, String)> {
    let kept = types.pat_ty.iter().map(|(id, ty)| {
        let ty = print_ty(ty);
        let says = match types.pat_cases.get(&id).map(Vec::as_slice) {
            None => ty.into_string(),
            Some([]) => format!("{ty}, by its name"),
            Some(way) => format!("{ty}, as {}", cases(db, way)),
        };
        (id, says)
    });
    kept.collect()
}

fn assert_patterns(rows: &[(&str, &[&str])]) {
    IN_SHOW.assert_kept(BodyPart::Block, patterns, rows);
}

#[test]
fn a_pattern_with_a_type_has_that_type_and_the_way_to_it() {
    assert_patterns(&[
        (
            "string x = match (who) { «User u» => u.name; «Admin a» => a.name }",
            &["User, as Account.User", "Admin, as Account.Admin"],
        ),
        // A member of a member.
        (
            "string x = match (actor) { «Admin a» => a.name; «User u» => u.name; «Guest» => \"guest\" }",
            &[
                "Admin, as Actor.Account, Account.Admin",
                "User, as Actor.Account, Account.User",
                "Guest, as Actor.Guest",
            ],
        ),
        // The value itself is no case.
        (
            "string x = match (maybe) { «null» => \"\"; «User u» => u.name }",
            &["User?", "User"],
        ),
        (
            "string x = match (guest) { «null» => \"\"; «Guest» => \"guest\" }",
            &["Guest?", "Guest, by its name"],
        ),
        (
            "string x = match (width) { «1» => \"thin\"; «number n» => \"@{n}\"; «Auto» => \"\" }",
            &[
                "number, as Width.number",
                "number, as Width.number",
                "Width, as Width.Auto",
            ],
        ),
        (
            "string x = match (width) { «number» => \"fixed\"; «Auto» => \"\" }",
            &["number, as Width.number", "Width, as Width.Auto"],
        ),
        (
            "string x = match (text) { «null» => \"\"; «string» => \"a text\" }",
            &["string?", "string, by its name"],
        ),
    ]);
}

#[test]
fn a_case_has_the_type_of_the_union_and_each_name_in_it_that_of_its_field() {
    assert_patterns(&[
        (
            "number x = match (shape) { «Circle(«r»)» => r; «Ball(«r»)» => r * 2; «Dot» => 0 }",
            &[
                "Shape, as Shape.Circle",
                "number",
                "Shape, as Shape.Ball",
                "number",
                "Shape, as Shape.Dot",
            ],
        ),
        // Each side of a `|` is a case of its own, and the whole is none.
        (
            "number x = match (shape) { ««Circle(«r»)» | «Ball(«r»)»» => r; «Dot» => 0 }",
            &[
                "Shape",
                "Shape, as Shape.Circle",
                "number",
                "Shape, as Shape.Ball",
                "number",
                "Shape, as Shape.Dot",
            ],
        ),
        (
            "string x = match (actor) { «Account(«User(«u»)»)» => u.name; ««Account(«Admin(«_»)»)» | «Guest»» => \"\" }",
            &[
                "Actor, as Actor.Account",
                "Account, as Account.User",
                "User",
                "Actor",
                "Actor, as Actor.Account",
                "Account, as Account.Admin",
                "Admin",
                "Guest, as Actor.Guest",
            ],
        ),
    ]);
}

/// "What the arms above have taken is gone at every depth: behind an arm `Done(null)`, the `u` of `Done(u)` isn't
/// `null`" (Language specification → Patterns → Pattern forms, rule 11).
#[test]
fn a_name_behind_an_arm_for_null_has_the_type_without_the_null() {
    assert_patterns(&[
        (
            "string x = match (remote) { «Waiting» => \"\"; «Ready(«null»)» => \"nobody\"; «Ready(«u»)» => u.name }",
            &[
                "Remote<User?>, as Remote.Waiting",
                "Remote<User?>, as Remote.Ready",
                "User?",
                "Remote<User?>, as Remote.Ready",
                "User",
            ],
        ),
        (
            "string x = match (remote) { «Waiting» => \"\"; «Ready(«u»)» => u?.name ?? \"nobody\" }",
            &[
                "Remote<User?>, as Remote.Waiting",
                "Remote<User?>, as Remote.Ready",
                "User?",
            ],
        ),
        (
            "string x = match (maybe) { «null» => \"\"; «u» => u.name }",
            &["User?", "User"],
        ),
    ]);
}

/// A type has no label, since the code is the same with it and without. The name has it.
#[test]
fn a_pattern_on_personal_data_has_the_type_behind_the_label() {
    assert_patterns(&[
        (
            "Pii<string> x = match (owner) { «User u» => u.name; «Pii<Admin> a» => a.name }",
            &["User, as Account.User", "Admin, as Account.Admin"],
        ),
        (
            "Pii<string> x = match (phone) { «null» => \"none\"; «p» => p }",
            &["Pii<string>?", "Pii<string>"],
        ),
    ]);
}
