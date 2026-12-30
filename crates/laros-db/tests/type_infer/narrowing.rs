//! What a test keeps for the code behind it: each place it says something about, where it holds and where it doesn't
//! (Compiler → Type checking → Narrowing), and which reads then have their declared type again.

use laros_db::{ItemId, LarosDb, body};
use laros_diagnostics::BodyPart;
use laros_diagnostics::messages::{T010, T012, T014, T016};
use laros_hir::ExprId;
use laros_types::{BodyTypes, MemberRef, Narrowed, Place, PlaceRoot, print_ty};

use crate::a_visitor_who_may_be_missing::FOR_ANYONE;
use crate::rows_in_a_project::InProject;
use crate::{RenderedDiag, infer_diags_rendered, infer_named, item_key, make_db};

const IN_SHOW: InProject<'static> = InProject {
    path: "lib/a.lr",
    item: "show",
    before: "\
record Profile { string bio }
record User { string name; Profile? profile }
record Admin { string name }
record Guest { string name }
union Account = type User | type Admin
union Actor = type User | type Admin | type Guest
union Shape = Circle(number radius) | Square(number side)
function User? load() { return null }
function void show(User? user, User? other, Account who, Account? maybe, Actor actor, Shape shape, Result<number, string> saved, string? note, boolean isOpen) {",
    after: "}\n",
    beside: &[],
    without_a_type: &[],
};

/// What each test of `project` says where it holds, and where it doesn't. One that says nothing is as good as none.
fn says(project: &InProject<'_>, db: &LarosDb, types: &BodyTypes) -> Vec<(ExprId, String)> {
    let item = ItemId::new(db, item_key(db, project.path, project.item));
    let locals = &body(db, item).locals;
    let place = |place: &Place| {
        let root = match &place.root {
            PlaceRoot::Local(local) => locals[*local].name.as_str(),
            PlaceRoot::Item(key) => key.name.ident().expect("its name").as_str(),
            root @ (PlaceRoot::SelfValue | PlaceRoot::Export { .. }) => panic!("{root:?} in a row"),
        };
        let fields = place.fields.iter().map(|field| field.as_str());
        [root]
            .into_iter()
            .chain(fields)
            .collect::<Vec<_>>()
            .join(".")
    };
    let list = |when: &str, all: &[(Place, Narrowed)]| {
        let all = all.iter().map(|(of, Narrowed { ty, case })| {
            let case = case.map_or(String::new(), |case| format!(" in its case {case}"));
            format!("{} is {}{case}", place(of), print_ty(ty))
        });
        let all: Vec<_> = all.collect();
        (!all.is_empty()).then(|| format!("{when}: {}", all.join(", ")))
    };
    let kept = types.narrowings.iter().filter_map(|(id, test)| {
        let sides = [list("true", &test.if_true), list("false", &test.if_false)];
        let sides: Vec<_> = sides.into_iter().flatten().collect();
        (!sides.is_empty()).then(|| (*id, sides.join("; ")))
    });
    kept.collect()
}

fn assert_says(rows: &[(&str, &[&str])]) {
    let says_in_show = |db: &LarosDb, types: &BodyTypes| says(&IN_SHOW, db, types);
    IN_SHOW.assert_kept(BodyPart::Block, says_in_show, rows);
}

#[test]
fn a_test_for_null_says_that_a_value_is_there_on_one_side() {
    assert_says(&[
        (
            "if («user != null») { log.info(\"a\", b: user.name) }",
            &["true: user is User"],
        ),
        (
            "if («null == user») { return }\n  log.info(\"a\", b: user.name)",
            &["false: user is User"],
        ),
        // What's equal to a text isn't `null`.
        (
            "if («note == \"a\"») { log.info(\"a\", b: note.trim()) }",
            &["true: note is string"],
        ),
        // Nothing is kept of a value that has no name.
        ("if (load() != null) { return }", &[]),
    ]);
}

/// "`post?.author != null` says of `post`, too, that it isn't `null`."
#[test]
fn a_test_of_a_field_says_something_about_each_step_in_front_of_a_question_mark() {
    assert_says(&[(
        "if («user?.profile != null») { log.info(\"a\", b: user.profile.bio, c: user.name) }",
        &["true: user.profile is Profile, user is User"],
    )]);
}

/// "Where false, a union narrows only when exactly one case is left."
#[test]
fn a_test_for_a_member_or_a_case_says_the_other_side_where_one_is_left() {
    assert_says(&[
        (
            "if («who is Admin») { Admin a = who } else { User b = who }",
            &["true: who is Admin; false: who is User"],
        ),
        (
            "if («actor is Admin») { Admin a = actor }",
            &["true: actor is Admin"],
        ),
        (
            "if («shape is Circle») { log.info(\"a\", b: shape.radius) } else { log.info(\"a\", b: shape.side) }",
            &["true: shape is Shape in its case 0; false: shape is Shape in its case 1"],
        ),
        (
            "if («saved is Ok») { log.info(\"a\", b: saved.value) } else { log.info(\"a\", b: saved.error) }",
            &[
                "true: saved is Result<number, string> in its case 0; false: saved is Result<number, string> in its case 1",
            ],
        ),
    ]);
}

#[test]
fn a_not_swaps_what_a_test_says() {
    assert_says(&[(
        "if («!(«shape is Circle»)») { return }\n  log.info(\"a\", b: shape.radius)",
        &[
            "true: shape is Shape in its case 1; false: shape is Shape in its case 0",
            "true: shape is Shape in its case 0; false: shape is Shape in its case 1",
        ],
    )]);
}

/// "`a`'s true list, then `b`'s on top", and "only what both `a`'s false list and `b`'s false list narrow".
#[test]
fn an_and_says_all_where_it_holds_and_only_what_both_say_where_it_does_not() {
    assert_says(&[
        (
            "if (««user != null» && «user.profile != null»») { log.info(\"a\", b: user.profile.bio) }",
            &[
                "true: user is User, user.profile is Profile",
                "true: user is User",
                "true: user.profile is Profile",
            ],
        ),
        (
            "if (««maybe != null» && «maybe is Admin»») { Admin a = maybe }",
            &[
                "true: maybe is Account, maybe is Admin",
                "true: maybe is Account",
                "true: maybe is Admin; false: maybe is User",
            ],
        ),
        (
            "if (««note != \"a\"» && «note != \"b\"»») { return }\n  log.info(\"a\", b: note.trim())",
            &[
                "false: note is string",
                "false: note is string",
                "false: note is string",
            ],
        ),
        (
            "if («isOpen && «user != null»») { log.info(\"a\", b: user.name) }",
            &["true: user is User", "true: user is User"],
        ),
    ]);
}

/// "Only what both `a`'s true list and `b`'s true list narrow", and "`a`'s false list, then `b`'s on top".
#[test]
fn an_or_says_only_what_both_say_where_it_holds_and_all_where_it_does_not() {
    assert_says(&[
        (
            "if (««user == null» || «other == null»») { return }\n  log.info(\"a\", b: user.name, c: other.name)",
            &[
                "false: user is User, other is User",
                "false: user is User",
                "false: other is User",
            ],
        ),
        (
            "if (««note == \"a\"» || «note == \"b\"»») { log.info(\"a\", b: note.trim()) }",
            &[
                "true: note is string",
                "true: note is string",
                "true: note is string",
            ],
        ),
    ]);
}

/// What a page shows to a visitor who isn't signed in is worked out from this.
#[test]
fn a_test_of_the_visitor_says_something_about_the_provided_value() {
    let says_in_greeting = |db: &LarosDb, types: &BodyTypes| says(&FOR_ANYONE, db, types);
    FOR_ANYONE.assert_kept(
        BodyPart::Block,
        says_in_greeting,
        &[
            (
                "if («Viewer != null») { log.info(\"a\", b: Viewer.name) }",
                &["true: Viewer is Viewer"],
            ),
            (
                "if («Viewer == null») { return }\nlog.info(\"a\", b: Viewer.name)",
                &["false: Viewer is Viewer"],
            ),
        ],
    );
}

/// The field that a name behind a dot is: of a record, or of the case that a test left of a union.
fn fields(_: &LarosDb, types: &BodyTypes) -> Vec<(ExprId, String)> {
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
        } else {
            panic!("no field: {member:?}")
        };
        (*id, says)
    });
    fields.collect()
}

#[test]
fn a_field_that_a_test_lets_code_read_is_kept_with_its_record_or_case() {
    IN_SHOW.assert_kept(
        BodyPart::Block,
        fields,
        &[
            (
                "if (user != null && «user.profile» != null) { string a = ««user.profile».bio» }",
                &["field 1 of User", "field 0 of Profile", "field 1 of User"],
            ),
            (
                "if (!(shape is Circle)) { number a = «shape.side» } else { number a = «shape.radius» }",
                &["field 0 of case 1 of Shape", "field 0 of case 0 of Shape"],
            ),
        ],
    );
}

#[test]
fn both_values_are_there_behind_a_branch_that_returns_if_one_is_missing() {
    IN_SHOW.assert_types(&[(
        "if (user == null || other == null) { return }\n  string a = \"@{user.name} & @{other.name}\"",
        &[
            "user: User?",
            "null: User?",
            "user == null: boolean",
            "other: User?",
            "null: User?",
            "other == null: boolean",
            "user == null || other == null: boolean",
            "user: User",
            "user.name: string",
            "other: User",
            "other.name: string",
            "\"@{user.name} & @{other.name}\": string",
        ],
    )]);
}

#[test]
fn reassignment_branch_mutation_loop_exit_and_three_member_union_do_not_unsoundly_narrow() {
    let src = concat!(
        "function number afterReassign(string? x) {\n",
        "  mut string? s = x\n",
        "  if (s != null) {\n",
        "    s = null\n",
        "    return s.length\n",
        "  }\n",
        "  return 0\n",
        "}\n",
        "function number noResurrection(string? x, boolean b) {\n",
        "  mut string? s = x\n",
        "  if (s != null) {\n",
        "    if (b) { s = null }\n",
        "    return s.length\n",
        "  }\n",
        "  return 0\n",
        "}\n",
        "function string noLoopLeak(List<number> xs, string? y) {\n",
        "  for (number x of xs) {\n",
        "    log.info(\"x\", x: x)\n",
        "    if (y == null) { return \"\" }\n",
        "  }\n",
        "  return y\n",
        "}\n",
        "union Tri = One(number a) | Two(number b) | Three(number c)\n",
        "function number threeMemberFalse(Tri tri) {\n",
        "  if (!(tri is One)) {\n",
        "    return tri.b\n",
        "  }\n",
        "  return 0\n",
        "}\n",
    );
    let db = make_db(&[("lib/a.lr", src)]);

    assert_eq!(
        infer_diags_rendered(&db, "lib/a.lr", "afterReassign"),
        vec![RenderedDiag::expected(
            T014::NullableReceiver {
                inner: "string",
                name: "length",
            },
            "lib/a.lr",
            src,
            "s.length",
            0,
        )]
    );
    assert_eq!(
        infer_diags_rendered(&db, "lib/a.lr", "noResurrection"),
        vec![RenderedDiag::expected(
            T014::NullableReceiver {
                inner: "string",
                name: "length",
            },
            "lib/a.lr",
            src,
            "s.length",
            1,
        )]
    );
    assert_eq!(
        infer_diags_rendered(&db, "lib/a.lr", "noLoopLeak"),
        vec![RenderedDiag::expected(
            T010::MaybeNull { found: "string?" },
            "lib/a.lr",
            src,
            "y",
            2,
        )]
    );
    assert_eq!(
        infer_diags_rendered(&db, "lib/a.lr", "threeMemberFalse"),
        vec![RenderedDiag::expected(
            T014::FieldNotInEachCase {
                r#type: "Tri",
                name: "b",
                none: "One",
                value: "tri",
                case: "Two",
            },
            "lib/a.lr",
            src,
            "tri.b",
            0,
        )]
    );
}

#[test]
fn pre_loop_while_and_reactive_invalidation_fire_only_when_narrowed_member_is_needed() {
    let assigned_src = concat!(
        "function number badFor(string? initial, List<string?> items) {\n",
        "  mut string? x = initial\n",
        "  if (x != null) {\n",
        "    for (string? next of items) {\n",
        "      number len = x.length\n",
        "      log.info(\"len\", len: len)\n",
        "      x = next\n",
        "    }\n",
        "  }\n",
        "  return 0\n",
        "}\n",
        "function number okOptChainInLoop(string? initial, List<string?> items) {\n",
        "  mut string? x = initial\n",
        "  if (x != null) {\n",
        "    for (string? next of items) {\n",
        "      number len = x?.length ?? 0\n",
        "      log.info(\"len\", len: len)\n",
        "      x = next\n",
        "    }\n",
        "  }\n",
        "  return 0\n",
        "}\n",
        "function number whileNarrow(string? initial) {\n",
        "  mut string? x = initial\n",
        "  while (x != null) {\n",
        "    number len = x.length\n",
        "    log.info(\"len\", len: len)\n",
        "    x = null\n",
        "  }\n",
        "  return 0\n",
        "}\n",
        "function number goodPreserved(string? initial, List<number> items) {\n",
        "  mut string? x = initial\n",
        "  if (x != null) {\n",
        "    for (number n of items) {\n",
        "      number len = x.length + n\n",
        "      log.info(\"len\", len: len)\n",
        "    }\n",
        "  }\n",
        "  return 0\n",
        "}\n",
    );
    let db = make_db(&[("lib/loops.lr", assigned_src)]);

    assert_eq!(
        infer_diags_rendered(&db, "lib/loops.lr", "badFor"),
        vec![RenderedDiag::expected(
            T016::NarrowingEndedByLoop { name: "x" },
            "lib/loops.lr",
            assigned_src,
            "x.length",
            0,
        )]
    );
    // Valid `x?.length` after loop invalidation must NOT emit false `T016`.
    assert_eq!(
        infer_diags_rendered(&db, "lib/loops.lr", "okOptChainInLoop"),
        vec![]
    );
    // `while (x != null)` narrows `x` inside the loop body even when `x = null` is assigned.
    assert_eq!(
        infer_diags_rendered(&db, "lib/loops.lr", "whileNarrow"),
        vec![]
    );
    assert_eq!(
        infer_diags_rendered(&db, "lib/loops.lr", "goodPreserved"),
        vec![]
    );

    // Reactive narrowing in markup + handler invalidation (and `?.` in handler stays valid!).
    let comp_src = concat!(
        "record User { string name }\n",
        "component Profile(User? user, void save(string name)) {\n",
        "  @if (user != null) {\n",
        "    <p>@{user.name}</p>\n",
        "    <button on:click=@{() => save(user.name)}>Save</button>\n",
        "    <button on:click=@{() => save(user?.name ?? \"\")}>Safe</button>\n",
        "  }\n",
        "}\n",
    );
    let db_c = make_db(&[("components/profile.component.lr", comp_src)]);
    assert_eq!(
        infer_diags_rendered(&db_c, "components/profile.component.lr", "Profile"),
        vec![RenderedDiag::expected(
            T016::NarrowingEndedByHandler { name: "user" },
            "components/profile.component.lr",
            comp_src,
            "user.name",
            1,
        )]
    );
}

#[test]
fn is_on_nullable_user_vs_invalid_markup_and_zero_leaked_var_in_lambda_narrowing() {
    let src = concat!(
        "record User { string name }\n",
        "function string okUser(User? u) {\n",
        "  if (u is User) { return u.name }\n",
        "  return \"\"\n",
        "}\n",
        "function boolean badMarkup(string? s) { return s is Markup }\n",
        "function List<boolean> noVarLeak() {\n",
        "  List<Result<number, string>> xs = [Ok(1)]\n",
        "  return xs.map((Result<number, string> x) => x is Ok)\n",
        "}\n",
    );
    let db = make_db(&[("lib/a.lr", src)]);
    assert_eq!(infer_diags_rendered(&db, "lib/a.lr", "okUser"), vec![]);
    assert_eq!(
        infer_diags_rendered(&db, "lib/a.lr", "badMarkup"),
        vec![RenderedDiag::expected(
            T012::NotMember {
                target: "Markup",
                found: "string?",
            },
            "lib/a.lr",
            src,
            "s is Markup",
            0,
        )]
    );
    let res = infer_named(&db, "lib/a.lr", "noVarLeak");
    assert_eq!(res.diagnostics, vec![]);
}
