//! What the members of a union may be (Language specification → Types → Members: type cases and new cases, and
//! What can be a member).

use laros_diagnostics::Message;
use laros_diagnostics::messages::{F005, S065, T034};

use crate::marked_rows::{Around, assert_rows};

/// "A new case with the name of a type of your own that the file can see, or of the union's own type parameter, is a
/// compile error at the union."
#[test]
fn a_new_case_has_a_name_that_no_type_of_the_project_has() {
    let like = |name| vec![F005::CaseLikeAType { name }.into()];
    let around = Around {
        path: "lib/a.lr",
        above: "\
import { Customer } from \"./customer\"
record Staff { string name }
newtype Email(string)
",
        beside: &[(
            "lib/customer.lr",
            "record Customer { string name }\nrecord Guest { string name }\n",
        )],
    };
    assert_rows(
        around,
        vec![
            ("union Account = «Staff» | Nobody", like("Staff")),
            ("union Account = Nobody | «Customer»", like("Customer")),
            (
                "union Contact = «Email»(string address) | Phone(string digits)",
                like("Email"),
            ),
            (
                "union Kind = «Below» | Other\nrecord Below { number n }",
                like("Below"),
            ),
            ("union Found<T> = «T» | Nothing", like("T")),
            ("union Account = type Staff | Nobody", vec![]),
            ("union Contact = type Email | Phone(string digits)", vec![]),
            ("union Found<T> = type T | Nothing", vec![]),
            // This file doesn't import `Guest`.
            ("union Account = Guest | Nobody", vec![]),
            // "That holds when a built-in type has the same name."
            ("union PostState = Draft | Published", vec![]),
            ("union Show = All | Open", vec![]),
        ],
    );
}

/// "`NotFound`, `Conflict`, `Gone` and `Unprocessable` in a union are the standard error types, each with its status …
/// They can't be cases of your own."
#[test]
fn the_four_standard_errors_are_no_cases_of_a_projects_own() {
    let standard = |name| vec![F005::StandardError { name }.into()];
    let around = Around {
        path: "lib/a.lr",
        above: "record Doc { string title }\n",
        beside: &[],
    };
    assert_rows(
        around,
        vec![
            (
                "union GetError = «NotFound»(string id) | Locked",
                standard("NotFound"),
            ),
            (
                "union SaveError = «Conflict»(Doc latest) | Locked",
                standard("Conflict"),
            ),
            (
                "union GetError = Locked | «Gone»(string since)",
                standard("Gone"),
            ),
            (
                "union CheckError = «Unprocessable»(List<string> reasons) | Locked",
                standard("Unprocessable"),
            ),
            (
                "union SaveError<T> = «Conflict»(T latest) | Locked",
                standard("Conflict"),
            ),
            (
                "union SaveError = @named(\"changed\") «Conflict»(Doc latest) | Locked",
                standard("Conflict"),
            ),
            ("union GetError = NotFound | Locked", vec![]),
            ("union GetError = type NotFound | Locked", vec![]),
            ("union SaveError = Conflicting(Doc latest) | Locked", vec![]),
        ],
    );
}

fn fits_both(ty: &str, union: &str, first: &str, second: &str) -> Vec<Message> {
    vec![
        T034::FitsBoth {
            ty,
            union,
            first,
            second,
        }
        .into(),
    ]
}

/// "No value may fit two members, so every value goes into exactly one case."
#[test]
fn no_value_fits_two_members() {
    let around = Around {
        path: "lib/a.lr",
        above: "\
record User { string name }
record Admin { string name }
newtype UserId(string)
newtype OrderId(string)
union Account = type User | type Admin
",
        beside: &[],
    };
    assert_rows(
        around,
        vec![
            (
                "union Text = string | type «Markup»",
                fits_both("string", "Text", "string", "Markup"),
            ),
            (
                "union Text = type Markup | «string»",
                fits_both("string", "Text", "Markup", "string"),
            ),
            (
                "union Name = string | Nobody | «Pii<string>»",
                fits_both("string", "Name", "string", "Pii<string>"),
            ),
            (
                "union Someone = type Account | type «User»",
                fits_both("User", "Someone", "Account", "User"),
            ),
            (
                "union Text = Plain(string text) | Rich(Markup markup)",
                vec![],
            ),
            ("union Width = number | Auto", vec![]),
            // Two types of one form.
            ("union Someone = type User | type Admin", vec![]),
            ("union Subject = type UserId | type OrderId", vec![]),
            ("union Column = List<string> | List<number>", vec![]),
            // Of a generic union, what's inside of it with its type arguments.
            (
                "union Found<T> = type T | Nothing\nunion Page = type Found<User> | type «User»",
                fits_both("User", "Page", "Found<User>", "User"),
            ),
            (
                "union Found<T> = type T | Nothing\nunion Page = type Found<User> | type Admin",
                vec![],
            ),
            (
                "union Found<T> = type T | Nothing\nunion Page = type Found<User> | type Found<string>",
                vec![],
            ),
        ],
    );
}

/// The same for a type that's inside of two members. So "there's only one way from `Actor` down to `User`" (Language
/// specification → Expressions → is).
#[test]
fn no_type_is_inside_of_two_members() {
    let around = Around {
        path: "lib/a.lr",
        above: "\
record User { string name }
record Admin { string name }
record Guest { string name }
record Helper { string name }
union Staff = type Admin | type User
union Visitor = type User | type Guest
union Team = type Staff | type Helper
union Outsider = type Guest | type Helper
union Reading = Locked | Missing
union Opening = Locked | Broken
",
        beside: &[],
    };
    assert_rows(
        around,
        vec![
            (
                "union Person = type Staff | type «Visitor»",
                fits_both("User", "Person", "Staff", "Visitor"),
            ),
            (
                "union Person = type Visitor | Nobody | type «Staff»",
                fits_both("User", "Person", "Visitor", "Staff"),
            ),
            // Two levels down, on one side and on the other.
            (
                "union Person = type Team | type «Visitor»",
                fits_both("User", "Person", "Team", "Visitor"),
            ),
            (
                "union Person = type Visitor | type «Team»",
                fits_both("User", "Person", "Visitor", "Team"),
            ),
            (
                "union Person = type Team | type «User»",
                fits_both("User", "Person", "Team", "User"),
            ),
            ("union Person = type Staff | type Outsider", vec![]),
            ("union Person = type Team | type Guest", vec![]),
            // With a case of its own for each, the code says which one.
            (
                "union Person = Working(Staff staff) | Visiting(Visitor visitor)",
                vec![],
            ),
            // The `Locked` of one isn't the `Locked` of the other.
            ("union Problem = type Reading | type Opening", vec![]),
        ],
    );
}

/// However many members one generic union gives, each is looked at.
#[test]
fn a_type_is_inside_of_the_last_of_twenty_unions_with_one_name() {
    let users = (0..20).map(|i| format!("record User{i} {{ string name }}\n"));
    let ones: Vec<_> = (0..20).map(|i| format!("type One<User{i}>")).collect();
    let above = format!(
        "{}record Admin {{ string name }}\nunion One<T> = type T\nunion Anyone = {}\n",
        users.collect::<String>(),
        ones.join(" | ")
    );
    let around = Around {
        path: "lib/a.lr",
        above: &above,
        beside: &[],
    };
    assert_rows(
        around,
        vec![
            (
                "union Person = type Anyone | type «User19»",
                fits_both("User19", "Person", "Anyone", "User19"),
            ),
            ("union Person = type Anyone | type Admin", vec![]),
        ],
    );
}

/// "The pinned text is the member's name everywhere outside the code. Two members with one tag are a compile error."
#[test]
fn two_members_have_two_names_outside_the_code() {
    let same = |union, tag| vec![T034::SameTag { union, tag }.into()];
    let no_case = || {
        Message::from(S065::Value {
            sign: ")",
            what: "case",
        })
    };
    let around = Around {
        path: "lib/a.lr",
        above: "\
import { User as Member } from \"./member\"
record User { string name }
record Staff { string name }
",
        beside: &[("lib/member.lr", "record User { number level }\n")],
    };
    assert_rows(
        around,
        vec![
            (
                "union Account = type User | @named(\"User\") type «Staff»",
                same("Account", "User"),
            ),
            (
                "union Account = @named(\"A\") type User | @named(\"A\") type «Staff»",
                same("Account", "A"),
            ),
            (
                "union Plan = Free | Pro | @named(\"Free\") «Trial»",
                same("Plan", "Free"),
            ),
            (
                "union A = @named(\"x\") B | @named(\"x\") «C»",
                same("A", "x"),
            ),
            // A case that has no name yet is marked as a whole, so the error has a line.
            (
                "union A = @named(\"x\")«» | «@named(\"x\")»«»",
                [vec![no_case()], same("A", "x"), vec![no_case()]].concat(),
            ),
            // A type's tag is the name in its own declaration, "never an alias".
            (
                "union Account = type User | type «Member»",
                same("Account", "User"),
            ),
            (
                "union Account = type User | @named(\"Member\") type Member",
                vec![],
            ),
            (
                "union Account = type User | @named(\"Admin\") type Staff",
                vec![],
            ),
            // The name in the code is free again.
            (
                "union Plan = @named(\"Trial\") Free | @named(\"Free\") Trial",
                vec![],
            ),
        ],
    );
}
