//! Exhaustive tests for all 12 `fits` rules (including Rule 4 `Markup`, Rule 5 `Ty::Fn`,
//! Rule 12 nested covariance, compositions, generic unions) and `join_types` order-independence.

use laros_hir::CurrencyId;
use laros_types::{FitResult, FitSite, Ty, TypeDefId, fits, join_types};

use crate::{TestDeclDb, item_key, make_db, std_id};

#[test]
fn fits_covers_all_twelve_rules_compositions_and_site_restrictions() {
    let src = concat!(
        "record User { string id }\n",
        "record Admin { string id }\n",
        "record Box<T> { T value }\n",
        "newtype Label(string)\n",
        "newtype Count(number)\n",
        "newtype Flag(boolean)\n",
        "union Account = type User | type Admin\n",
        "union BigAccount = type User | type Admin | Guest\n",
        "union Outer = type Account | Empty\n",
        "union Wrap<T> = type T | Nothing\n",
    );
    let db = make_db(&[("lib/a.lr", src)]);
    let decl_db = TestDeclDb(&db);

    let user_def = TypeDefId::Item(item_key(&db, "lib/a.lr", "User"));
    let admin_def = TypeDefId::Item(item_key(&db, "lib/a.lr", "Admin"));
    let box_def = TypeDefId::Item(item_key(&db, "lib/a.lr", "Box"));
    let label_def = TypeDefId::Item(item_key(&db, "lib/a.lr", "Label"));
    let count_def = TypeDefId::Item(item_key(&db, "lib/a.lr", "Count"));
    let flag_def = TypeDefId::Item(item_key(&db, "lib/a.lr", "Flag"));
    let account_def = TypeDefId::Item(item_key(&db, "lib/a.lr", "Account"));
    let big_account_def = TypeDefId::Item(item_key(&db, "lib/a.lr", "BigAccount"));
    let outer_def = TypeDefId::Item(item_key(&db, "lib/a.lr", "Outer"));
    let wrap_def = TypeDefId::Item(item_key(&db, "lib/a.lr", "Wrap"));

    let user = Ty::adt(user_def, []);
    let admin = Ty::adt(admin_def, []);
    let label = Ty::adt(label_def, []);
    let count = Ty::adt(count_def, []);
    let flag = Ty::adt(flag_def, []);
    let account = Ty::adt(account_def.clone(), []);
    let big_account = Ty::adt(big_account_def, []);
    let outer = Ty::adt(outer_def.clone(), []);
    let markup = Ty::std_adt(std_id("Markup"), []);

    let usd = Ty::adt(TypeDefId::Currency(CurrencyId::of("Usd").unwrap()), []);
    let inr = Ty::adt(TypeDefId::Currency(CurrencyId::of("Inr").unwrap()), []);
    let currency = Ty::std_adt(std_id("Currency"), []);
    let money_usd = Ty::std_adt(std_id("Money"), [usd]);
    let money_inr = Ty::std_adt(std_id("Money"), [inr]);
    let money_any = Ty::std_adt(std_id("Money"), [currency]);

    // Rule 1: exact match.
    assert_eq!(
        fits(&decl_db, &Ty::STRING, &Ty::STRING, FitSite::Normal),
        FitResult::Exact
    );
    assert_eq!(
        fits(&decl_db, &Ty::STRING, &Ty::NUMBER, FitSite::Normal),
        FitResult::Mismatch
    );

    // Rule 2 & 8: `T` fits `T?`, `T?` does NOT fit `T`, `A?` fits `B?` when `A` fits `B`.
    assert_eq!(
        fits(
            &decl_db,
            &Ty::STRING,
            &Ty::nullable(Ty::STRING),
            FitSite::Normal
        ),
        FitResult::Exact
    );
    assert_eq!(
        fits(
            &decl_db,
            &Ty::nullable(Ty::STRING),
            &Ty::STRING,
            FitSite::Normal
        ),
        FitResult::Mismatch
    );
    assert_eq!(
        fits(
            &decl_db,
            &Ty::nullable(user.clone()),
            &Ty::nullable(account.clone()),
            FitSite::Normal
        ),
        FitResult::IntoUnion(vec![(account_def.clone(), 0)])
    );

    // Rule 3: `never` fits anything.
    assert_eq!(
        fits(&decl_db, &Ty::Never, &Ty::STRING, FitSite::Normal),
        FitResult::Exact
    );
    assert_eq!(
        fits(&decl_db, &Ty::Never, &user, FitSite::Normal),
        FitResult::Exact
    );

    // Rule 4: `Markup` accepts `string`, `number`, newtypes of `string`/`number`, and `List` of
    // text values; rejects `boolean`, newtype of `boolean`, records, `Pii<string>`, and `string?`.
    for accepted in [
        Ty::STRING,
        Ty::NUMBER,
        label.clone(),
        count,
        Ty::std_adt(std_id("List"), [Ty::STRING]),
        Ty::std_adt(std_id("List"), [Ty::NUMBER]),
        Ty::std_adt(std_id("List"), [label]),
    ] {
        assert_eq!(
            fits(&decl_db, &accepted, &markup, FitSite::Normal),
            FitResult::Exact,
            "{accepted:?} must fit Markup"
        );
    }
    for rejected in [
        Ty::BOOLEAN,
        flag,
        user.clone(),
        Ty::pii(Ty::STRING),
        Ty::nullable(Ty::STRING),
        Ty::std_adt(std_id("List"), [Ty::BOOLEAN]),
    ] {
        assert_eq!(
            fits(&decl_db, &rejected, &markup, FitSite::Normal),
            FitResult::Mismatch,
            "{rejected:?} must NOT fit Markup"
        );
    }

    // Rule 5: `Ty::Fn`: `() => number` fits `() => void`; `() => Result<number, string>` does NOT
    // fit `() => void`; `() => string` fits `() => string?`; arity mismatch rejected.
    assert_eq!(
        fits(
            &decl_db,
            &Ty::func([], Ty::NUMBER),
            &Ty::func([], Ty::Void),
            FitSite::Normal
        ),
        FitResult::Exact
    );
    assert_eq!(
        fits(
            &decl_db,
            &Ty::func([], Ty::std_adt(std_id("Result"), [Ty::NUMBER, Ty::STRING])),
            &Ty::func([], Ty::Void),
            FitSite::Normal
        ),
        FitResult::Mismatch
    );
    assert_eq!(
        fits(
            &decl_db,
            &Ty::func([], Ty::STRING),
            &Ty::func([], Ty::nullable(Ty::STRING)),
            FitSite::Normal
        ),
        FitResult::Exact
    );
    assert_eq!(
        fits(
            &decl_db,
            &Ty::func([Ty::NUMBER], Ty::Void),
            &Ty::func([Ty::NUMBER, Ty::STRING], Ty::Void),
            FitSite::Normal
        ),
        FitResult::Mismatch
    );

    // Nothing can be passed for a `void`: `() => string` and `(void) => string` fit each other, and neither fits where
    // a `number` is passed, or the other way round.
    let [without, of_a_void, of_a_number] =
        [&[][..], &[Ty::Void], &[Ty::NUMBER]].map(|it| Ty::func(it.to_vec(), Ty::STRING));
    for (given, expected, result) in [
        (&without, &of_a_void, FitResult::Exact),
        (&of_a_void, &without, FitResult::Exact),
        (&of_a_number, &of_a_void, FitResult::Mismatch),
        (&of_a_void, &of_a_number, FitResult::Mismatch),
        (&without, &of_a_number, FitResult::Mismatch),
    ] {
        assert_eq!(
            fits(&decl_db, given, expected, FitSite::Normal),
            result,
            "{given:?} where {expected:?} goes"
        );
    }

    // Rule 11 & 12: `Money<Usd>` fits `Money<Currency>`, reverse `Money<Currency>` -> `Money<Usd>`
    // is Mismatch, `Money<Usd>` -> `Money<Inr>` is Mismatch. Covariance strictly through
    // `{List, Set, Map, Result, Async}` (including nested) and REJECTED through user records,
    // function params, and `List<User>` -> `List<Account>`.
    assert_eq!(
        fits(&decl_db, &money_usd, &money_any, FitSite::Normal),
        FitResult::Exact
    );
    assert_eq!(
        fits(&decl_db, &money_any, &money_usd, FitSite::Normal),
        FitResult::Mismatch
    );
    assert_eq!(
        fits(&decl_db, &money_usd, &money_inr, FitSite::Normal),
        FitResult::Mismatch
    );
    for container in ["List", "Set"] {
        let id = std_id(container);
        assert_eq!(
            fits(
                &decl_db,
                &Ty::std_adt(id, [money_usd.clone()]),
                &Ty::std_adt(id, [money_any.clone()]),
                FitSite::Normal
            ),
            FitResult::Exact,
            "{container}<Money<Usd>> must fit {container}<Money<Currency>>"
        );
    }
    assert_eq!(
        fits(
            &decl_db,
            &Ty::std_adt(std_id("Map"), [Ty::STRING, money_usd.clone()]),
            &Ty::std_adt(std_id("Map"), [Ty::STRING, money_any.clone()]),
            FitSite::Normal
        ),
        FitResult::Exact
    );
    assert_eq!(
        fits(
            &decl_db,
            &Ty::std_adt(std_id("Result"), [money_usd.clone(), Ty::STRING]),
            &Ty::std_adt(std_id("Result"), [money_any.clone(), Ty::STRING]),
            FitSite::Normal
        ),
        FitResult::Exact
    );
    assert_eq!(
        fits(
            &decl_db,
            &Ty::std_adt(std_id("Async"), [money_usd.clone(), Ty::Never, Ty::Void]),
            &Ty::std_adt(std_id("Async"), [money_any.clone(), Ty::Never, Ty::Void]),
            FitSite::Normal
        ),
        FitResult::Exact
    );
    // Nested Rule 12: `List<Result<Money<Usd>, string>>` -> `List<Result<Money<Currency>, string>>`
    // and `List<Money<Inr>?>` -> `List<Money<Currency>?>`.
    assert_eq!(
        fits(
            &decl_db,
            &Ty::std_adt(
                std_id("List"),
                [Ty::std_adt(
                    std_id("Result"),
                    [money_usd.clone(), Ty::STRING]
                )]
            ),
            &Ty::std_adt(
                std_id("List"),
                [Ty::std_adt(
                    std_id("Result"),
                    [money_any.clone(), Ty::STRING]
                )]
            ),
            FitSite::Normal
        ),
        FitResult::Exact
    );
    assert_eq!(
        fits(
            &decl_db,
            &Ty::std_adt(std_id("List"), [Ty::nullable(money_inr)]),
            &Ty::std_adt(std_id("List"), [Ty::nullable(money_any.clone())]),
            FitSite::Normal
        ),
        FitResult::Exact
    );
    // Rejected: user record `Box<Money<Usd>>`, fn param `(Money<Usd>) => void`, `List<User>` -> `List<Account>`.
    assert_eq!(
        fits(
            &decl_db,
            &Ty::adt(box_def.clone(), [money_usd.clone()]),
            &Ty::adt(box_def, [money_any.clone()]),
            FitSite::Normal
        ),
        FitResult::Mismatch
    );
    assert_eq!(
        fits(
            &decl_db,
            &Ty::func([money_usd], Ty::Void),
            &Ty::func([money_any], Ty::Void),
            FitSite::Normal
        ),
        FitResult::Mismatch
    );
    assert_eq!(
        fits(
            &decl_db,
            &Ty::std_adt(std_id("List"), [user.clone()]),
            &Ty::std_adt(std_id("List"), [account.clone()]),
            FitSite::Normal
        ),
        FitResult::Mismatch
    );

    // Rule 6 & 7: `Pii` & `Owned` labels + compositions (Rule 2+9, Rule 7+9, Rule 6+9).
    assert_eq!(
        fits(&decl_db, &Ty::STRING, &Ty::pii(Ty::STRING), FitSite::Normal),
        FitResult::Exact
    );
    assert_eq!(
        fits(&decl_db, &Ty::pii(Ty::STRING), &Ty::STRING, FitSite::Normal),
        FitResult::Mismatch
    );
    assert_eq!(
        fits(
            &decl_db,
            &Ty::owned(Ty::STRING),
            &Ty::STRING,
            FitSite::Normal
        ),
        FitResult::Narrowed
    );
    assert_eq!(
        fits(
            &decl_db,
            &Ty::STRING,
            &Ty::owned(Ty::STRING),
            FitSite::Normal
        ),
        FitResult::Mismatch
    );
    // Rule 2+9: `User` fits `Account?`.
    assert_eq!(
        fits(
            &decl_db,
            &user,
            &Ty::nullable(account.clone()),
            FitSite::Normal
        ),
        FitResult::IntoUnion(vec![(account_def.clone(), 0)])
    );
    // Rule 7+9: `Owned<User>` fits `Account`.
    assert_eq!(
        fits(
            &decl_db,
            &Ty::owned(user.clone()),
            &account,
            FitSite::Normal
        ),
        FitResult::IntoUnion(vec![(account_def.clone(), 0)])
    );
    // Rule 6+9: `Pii<User>` fits `Pii<Account>`.
    assert_eq!(
        fits(
            &decl_db,
            &Ty::pii(user.clone()),
            &Ty::pii(account.clone()),
            FitSite::Normal
        ),
        FitResult::IntoUnion(vec![(account_def.clone(), 0)])
    );

    // Rule 9: implicit union conversion at Normal site (including multi-hop `User -> Account -> Outer`
    // and generic union `string -> Wrap<string>`), DISABLED at `InsideFunctionType` and
    // `InsidePackageTypeArg`.
    assert_eq!(
        fits(&decl_db, &user, &account, FitSite::Normal),
        FitResult::IntoUnion(vec![(account_def.clone(), 0)])
    );
    assert_eq!(
        fits(&decl_db, &user, &outer, FitSite::Normal),
        FitResult::IntoUnion(vec![(outer_def, 0), (account_def, 0)])
    );
    assert_eq!(
        fits(
            &decl_db,
            &Ty::STRING,
            &Ty::adt(wrap_def.clone(), [Ty::STRING]),
            FitSite::Normal
        ),
        FitResult::IntoUnion(vec![(wrap_def, 0)])
    );
    assert_eq!(
        fits(&decl_db, &user, &account, FitSite::InsideFunctionType),
        FitResult::Mismatch
    );
    assert_eq!(
        fits(&decl_db, &user, &account, FitSite::InsidePackageTypeArg),
        FitResult::Mismatch
    );
    assert_eq!(
        fits(
            &decl_db,
            &Ty::func([], user.clone()),
            &Ty::func([], account.clone()),
            FitSite::Normal
        ),
        FitResult::Mismatch
    );

    // Union-to-union non-widening: `Account` does NOT implicitly widen into `BigAccount`.
    assert_eq!(
        fits(&decl_db, &account, &big_account, FitSite::Normal),
        FitResult::Mismatch
    );

    // Unknown suppression.
    assert_eq!(
        fits(&decl_db, &Ty::Unknown, &Ty::NUMBER, FitSite::Normal),
        FitResult::Unknown
    );
    assert_eq!(
        fits(&decl_db, &Ty::STRING, &Ty::Unknown, FitSite::Normal),
        FitResult::Unknown
    );
    assert_eq!(
        fits(&decl_db, &admin, &user, FitSite::Normal),
        FitResult::Mismatch
    );
}

#[test]
fn join_types_is_order_independent_handles_edge_cases_and_never_invents_unions() {
    let src = concat!(
        "record User { string id }\n",
        "record Admin { string id }\n",
        "union Account = type User | type Admin\n",
    );
    let db = make_db(&[("lib/a.lr", src)]);
    let decl_db = TestDeclDb(&db);

    let user = Ty::adt(TypeDefId::Item(item_key(&db, "lib/a.lr", "User")), []);
    let admin = Ty::adt(TypeDefId::Item(item_key(&db, "lib/a.lr", "Admin")), []);
    let usd = Ty::adt(TypeDefId::Currency(CurrencyId::of("Usd").unwrap()), []);
    let inr = Ty::adt(TypeDefId::Currency(CurrencyId::of("Inr").unwrap()), []);
    let money_usd = Ty::std_adt(std_id("Money"), [usd]);
    let money_inr = Ty::std_adt(std_id("Money"), [inr]);
    let money_any = Ty::std_adt(std_id("Money"), [Ty::std_adt(std_id("Currency"), [])]);

    // Empty slice joins to `Never`.
    assert_eq!(join_types(&decl_db, &[], FitSite::Normal), Ok(Ty::Never));

    // `Unknown` propagation.
    assert_eq!(
        join_types(&decl_db, &[Ty::Unknown, Ty::NUMBER], FitSite::Normal),
        Ok(Ty::Unknown)
    );
    assert_eq!(
        join_types(&decl_db, &[Ty::STRING, Ty::Unknown], FitSite::Normal),
        Ok(Ty::Unknown)
    );

    // `T` and `T?` join to `T?` in either order.
    let a = join_types(
        &decl_db,
        &[Ty::STRING, Ty::nullable(Ty::STRING)],
        FitSite::Normal,
    );
    let b = join_types(
        &decl_db,
        &[Ty::nullable(Ty::STRING), Ty::STRING],
        FitSite::Normal,
    );
    assert_eq!(a, Ok(Ty::nullable(Ty::STRING)));
    assert_eq!(a, b);

    // 3-element order independence: `[Never, Money<Usd>, Money<Currency>]` in all permutations.
    let perms = [
        [Ty::Never, money_usd.clone(), money_any.clone()],
        [money_any.clone(), Ty::Never, money_usd.clone()],
        [money_usd.clone(), money_any.clone(), Ty::Never],
    ];
    for p in &perms {
        assert_eq!(
            join_types(&decl_db, p, FitSite::Normal),
            Ok(money_any.clone())
        );
    }

    // No invented union: `&[User, Admin]` MUST return `Err` even though `Account` exists in scope.
    assert_eq!(
        join_types(&decl_db, &[user.clone(), admin.clone()], FitSite::Normal),
        Err((user, admin))
    );

    // `Money<Usd>` and `Money<Inr>` do NOT silently widen.
    assert!(join_types(&decl_db, &[money_usd, money_inr], FitSite::Normal).is_err());

    // `string` and `number` do NOT join.
    assert_eq!(
        join_types(&decl_db, &[Ty::STRING, Ty::NUMBER], FitSite::Normal),
        Err((Ty::STRING, Ty::NUMBER))
    );
}
