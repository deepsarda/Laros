//! A call: from all arguments together, then from the type that's expected.

use std::collections::BTreeMap;

use laros_db::{ItemId, body};
use laros_diagnostics::Arg;
use laros_diagnostics::messages::T013;
use laros_hir::Expr;
use laros_types::{Conversion, Instantiation, Ty, TypeDefId};

use super::{IN_SHOW, mismatch, users_for_accounts};
use crate::programs::{Says, assert_rows};
use crate::{infer_named, item_key, make_db};

fn no_one_type(first: &'static str, second: &'static str) -> Says {
    T013::NoOneType {
        callee: "pair",
        param: "T",
        first,
        second,
    }
    .into()
}

/// `pair(admin, account)` is the spec's own example: an `Admin` fits an `Account`, so `T` is `Account`.
#[test]
fn a_type_parameter_is_the_one_type_that_every_argument_fits_in_any_order() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "Account? found = pair(admin, account)",
                &[
                    "admin: Admin",
                    "account: Account",
                    "pair(admin, account): Account",
                ],
            ),
            (
                "Account? found = pair(account, admin)",
                &[
                    "account: Account",
                    "admin: Admin",
                    "pair(account, admin): Account",
                ],
            ),
            (
                "User? found = pair(maybe, user)",
                &["maybe: User?", "user: User", "pair(maybe, user): User?"],
            ),
            (
                "User? found = pair(user, maybe)",
                &["user: User", "maybe: User?", "pair(user, maybe): User?"],
            ),
            (
                "Account found = pair(admin, admin)",
                &["admin: Admin", "admin: Admin", "pair(admin, admin): Admin"],
            ),
            (
                "Account found = pair<Account>(admin, user)",
                &[
                    "admin: Admin",
                    "user: User",
                    "pair<Account>(admin, user): Account",
                ],
            ),
        ],
        vec![
            // Both are members of `Account`, and the compiler never picks a union by itself.
            (
                "Account found = «pair(admin, user)»",
                vec![no_one_type("Admin", "User")],
            ),
            (
                "string found = «pair(\"a\", 1)»",
                vec![no_one_type("string", "number")],
            ),
            (
                "Account found = pair<User>(«admin», user)",
                vec![mismatch("Admin", "User")],
            ),
        ],
    );
}

#[test]
fn a_call_with_types_in_its_angle_brackets_has_one_for_each_type_parameter() {
    let wrong_count = |callee, expected, found| {
        let found = Arg::Count(found);
        T013::WrongTypeArgCount {
            callee,
            expected,
            found,
        }
        .into()
    };
    assert_rows(
        IN_SHOW,
        &[
            (
                "User found = pair<User>(user, user)",
                &["user: User", "user: User", "pair<User>(user, user): User"],
            ),
            (
                "List<string> found = changed<User, string>(users, (User u) => u.name)",
                &[
                    "users: List<User>",
                    "u: User",
                    "u.name: string",
                    "(User u) => u.name: (User) => string",
                    "changed<User, string>(users, (User u) => u.name): List<string>",
                ],
            ),
        ],
        vec![
            (
                "User found = «pair<User, User>(user, user)»",
                vec![wrong_count("pair", "1 type", 2)],
            ),
            (
                "List<string> found = «changed<User>(users, (User u) => u.name)»",
                vec![wrong_count("changed", "2 types", 1)],
            ),
        ],
    );
}

#[test]
fn an_argument_that_cannot_be_read_alone_is_read_by_the_others() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "Plan found = pair(Free, plan)",
                &["Free: Plan", "plan: Plan", "pair(Free, plan): Plan"],
            ),
            (
                "Plan found = pair(plan, Free)",
                &["plan: Plan", "Free: Plan", "pair(plan, Free): Plan"],
            ),
            (
                "List<User> found = pair([], users)",
                &[
                    "[]: List<User>",
                    "users: List<User>",
                    "pair([], users): List<User>",
                ],
            ),
            (
                "User? found = pair(null, maybe)",
                &["null: User?", "maybe: User?", "pair(null, maybe): User?"],
            ),
        ],
        vec![
            // `user` makes `T` a `User`, whatever the declaration says.
            (
                "User? found = pair(user, «null»)",
                vec![mismatch("null", "User")],
            ),
            (
                "User? found = pair(«null», user)",
                vec![mismatch("null", "User")],
            ),
        ],
    );
}

#[test]
fn the_expected_type_decides_what_the_arguments_leave_open() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "List<number> none = firstN([])",
                &["[]: List<number>", "firstN([]): List<number>"],
            ),
            (
                "List<number>? none = firstN([], count: 3)",
                &[
                    "[]: List<number>",
                    "3: number",
                    "firstN([], count: 3): List<number>",
                ],
            ),
            (
                "Plan found = pair(Free, Pro)",
                &["Free: Plan", "Pro: Plan", "pair(Free, Pro): Plan"],
            ),
            (
                "number? best = largest(scores)",
                &["scores: List<number>", "largest(scores): number?"],
            ),
            (
                "for (number each of firstN<number>([])) {}",
                &["[]: List<number>", "firstN<number>([]): List<number>"],
            ),
        ],
        vec![
            (
                "log.info(\"none\", none: «firstN([])»)",
                vec![
                    T013::UninferredTypeParam {
                        callee: "firstN",
                        param: "T",
                    }
                    .into(),
                ],
            ),
            (
                "List<string> found = «firstN(scores)»",
                vec![mismatch("List<number>", "List<string>")],
            ),
            // A list of one type is never a list of another, also where each item would fit.
            (
                "List<Account> found = «firstN(users)»",
                vec![users_for_accounts("firstN(users)")],
            ),
        ],
    );
}

#[test]
fn a_lambda_gives_back_the_expected_type_or_else_what_its_body_is() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "List<string> found = changed(users, (User u) => u.name)",
                &[
                    "users: List<User>",
                    "u: User",
                    "u.name: string",
                    "(User u) => u.name: (User) => string",
                    "changed(users, (User u) => u.name): List<string>",
                ],
            ),
            (
                "for (number each of names.map((string s) => s.length)) {}",
                &[
                    "names: List<string>",
                    "s: string",
                    "s.length: number",
                    "(string s) => s.length: (string) => number",
                    "names.map((string s) => s.length): List<number>",
                ],
            ),
            // Each `u` goes into its case of `Account` where the lambda gives it back.
            (
                "List<Account> found = users.map((User u) => u)",
                &[
                    "users: List<User>",
                    "u: User",
                    "(User u) => u: (User) => Account",
                    "users.map((User u) => u): List<Account>",
                ],
            ),
            (
                "List<Account> found = changed(users, (User u) => u)",
                &[
                    "users: List<User>",
                    "u: User",
                    "(User u) => u: (User) => Account",
                    "changed(users, (User u) => u): List<Account>",
                ],
            ),
            (
                "for (Account each of users.map((User u) => Account(u))) {}",
                &[
                    "users: List<User>",
                    "u: User",
                    "Account(u): Account",
                    "(User u) => Account(u): (User) => Account",
                    "users.map((User u) => Account(u)): List<Account>",
                ],
            ),
        ],
        vec![(
            "List<Account> found = users.map((User u) => «u.name»)",
            vec![mismatch("string", "Account")],
        )],
    );
}

#[test]
fn a_constraint_is_checked_on_the_type_that_the_parameter_became() {
    let not_comparable = |ty| {
        T013::ConstraintNotMet {
            ty,
            interface: "Comparable",
        }
        .into()
    };
    assert_rows(
        IN_SHOW,
        &[(
            "Size? best = largest(sizes)",
            &["sizes: List<Size>", "largest(sizes): Size?"],
        )],
        vec![
            (
                "User? best = «largest(users)»",
                vec![not_comparable("User")],
            ),
            (
                "Account? best = «largest([admin, account])»",
                vec![not_comparable("Account")],
            ),
        ],
    );
}

/// Lowering reads which argument goes into the union, and what `T` became. A case's `T` is in the type of its value.
#[test]
fn the_argument_that_goes_into_the_union_is_recorded_with_the_types_of_the_call() {
    for (call, is_function, (arg, member)) in [
        ("Account found = pair(account, admin)", true, (1, 1)),
        ("Account found = pair(admin, account)", true, (0, 1)),
        ("Found<Account> found = Hit(user)", false, (0, 0)),
    ] {
        let source = format!("{}{call}{}", IN_SHOW.before, IN_SHOW.after);
        let db = make_db(&[(IN_SHOW.path, &source)]);
        let key = |name| item_key(&db, IN_SHOW.path, name);
        let account = TypeDefId::Item(key("Account"));

        let body = body(&db, ItemId::new(&db, key(IN_SHOW.item)));
        let (call_id, args) = body
            .exprs
            .iter()
            .find_map(|(id, expr)| {
                if let Expr::Call { args, .. } = expr {
                    Some((id, args))
                } else {
                    None
                }
            })
            .expect("the call");
        let result = infer_named(&db, IN_SHOW.path, IN_SHOW.item);

        assert_eq!(result.diagnostics, vec![], "{call}");
        assert_eq!(
            result.block.conversions,
            BTreeMap::from([(
                args[arg].value,
                Conversion {
                    path: vec![(account.clone(), member)],
                    behind_null: false,
                },
            )]),
            "{call}"
        );
        let instantiation = is_function.then(|| Instantiation {
            type_args: vec![Ty::adt(account, [])],
            impls: vec![],
        });
        let instantiations = instantiation.map(|it| (call_id, it));
        assert_eq!(
            result.block.instantiations,
            BTreeMap::from_iter(instantiations),
            "{call}"
        );
    }
}
