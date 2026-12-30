//! What the result keeps for the code that puts a value into a union and reads it out again: a value's way in, the
//! way in of a `?`'s error, and the way back of a tested value (Compiler → Type checking, under The fits test, and
//! the conversions it records).

use std::cmp::Reverse;
use std::ops::Range;

use laros_db::{DbLocate, ItemId, LarosDb, type_decl};
use laros_diagnostics::{Anchor, BodyNode, BodyPart, BodyRef, Locate};
use laros_types::{Conversion, TypeDeclKind, TypeDefId};

use crate::programs::{Program, assert_no_row_is_wrong, types_of_all_expressions, unmarked};
use crate::{infer_named, item_key, make_db};

const PATH: &str = "lib/a.lr";
const ITEM: &str = "show";
const BEFORE: &str = "\
record User { string name }
record Admin { string name }
record Guest { string name }
union Account = type User | type Admin
union Actor = type Account | type Guest
record Team { Account owner; User? lead }
union Shape = Circle(number radius) | Dot
union CartError = Empty | Full
union CheckoutError = type CartError | Declined
union AppError = type CheckoutError | Closed
function Result<User, CartError> load() { return todo() }
function Result<User?, CartError> find() { return todo() }
function Result<User, CheckoutError> pay() { return todo() }
function Result<User, AppError> start() { return todo() }
function Result<void, AppError> show(Account who, Actor actor, Account? maybe, User user, User? perhaps, Admin admin, Team team, Shape shape, CartError full) {
";

/// Each case with its union's name, the outermost first.
fn cases(db: &LarosDb, path: &[(TypeDefId, usize)]) -> String {
    let named = path.iter().map(|(union_def, member)| {
        let key = union_def.key().expect("a union of this file");
        let declared = type_decl(db, ItemId::new(db, key.clone())).expect("its declaration");
        let TypeDeclKind::Union { members, .. } = &declared.kind else {
            panic!("{key:?} is no union");
        };
        let name = key.name.ident().expect("its name");
        format!("{}.{}", name.as_str(), members[*member].tag)
    });
    named.collect::<Vec<_>>().join(", ")
}

/// All that the three maps hold for the body of `show`, by the place of the expression.
fn ways(source: &str) -> Result<Vec<(Range<u32>, String)>, String> {
    types_of_all_expressions(Program {
        path: PATH,
        item: ITEM,
        source,
        beside: &[],
    })?;
    let db = make_db(&[(PATH, source)]);
    let result = infer_named(&db, PATH, ITEM);
    let into = |way: &Conversion| {
        let test = if way.behind_null {
            ", behind a test for null"
        } else {
            ""
        };
        format!("into {}{test}", cases(&db, &way.path))
    };
    let values = result.block.conversions.iter();
    let values = values.map(|(id, way)| (*id, into(way)));
    let errors = result.block.error_conversions.iter();
    let errors = errors.map(|(id, way)| (*id, format!("its error {}", into(way))));
    let back = result.block.read_out_of.iter();
    let back = back.map(|(id, path)| (*id, format!("out of {}", cases(&db, path))));

    let locate = DbLocate::new(&db);
    let place_of = |id: laros_hir::ExprId| {
        let body = BodyRef {
            item: item_key(&db, PATH, ITEM),
            part: BodyPart::Block,
        };
        let node = BodyNode::Expr(id.into_raw());
        let range = locate.range(&Anchor::Body { body, node }).expect("a place");
        u32::from(range.start())..u32::from(range.end())
    };
    let ways = values.chain(errors).chain(back);
    let mut ways: Vec<_> = ways.map(|(id, way)| (place_of(id), way)).collect();
    ways.sort_by_key(|(place, _)| (place.end, Reverse(place.start)));
    Ok(ways)
}

/// Checks lines of `show`. A `«…»` stands around an expression for each thing that's kept for it, and nothing is
/// kept for any other.
fn assert_ways(rows: &[(&str, &[&str])]) {
    let mut wrong = Vec::new();
    for (row, says) in rows {
        let (source, places) = unmarked(&format!("{BEFORE}  {row}\n  return Ok()\n}}\n"));
        assert_eq!(places.len(), says.len(), "a place for each way in {row}");
        let says = says.iter().map(|&says| says.to_owned());
        let expected: Vec<_> = places.into_iter().zip(says).collect();
        match ways(&source) {
            Ok(found) if found == expected => {}
            Ok(found) => {
                // With the rest of its line, since a name can stand there twice.
                let found = found.iter().map(|(place, way)| {
                    let from_here = source[place.start as usize..].lines().next();
                    format!("\n    `{}`: {way}", from_here.unwrap_or_default())
                });
                wrong.push(format!("{row}\n  has:{}", found.collect::<String>()));
            }
            Err(errors) => wrong.push(format!("{row}\n  is right, and has:\n{errors}")),
        }
    }
    assert_no_row_is_wrong(rows.len(), &wrong);
}

#[test]
fn a_value_goes_into_its_union_where_it_stands() {
    assert_ways(&[
        ("Account a = «user»", &["into Account.User"]),
        (
            "AppError e = «full»",
            &["into AppError.CheckoutError, CheckoutError.CartError"],
        ),
        ("Account? a = «user»", &["into Account.User"]),
        (
            "Account? a = «perhaps»",
            &["into Account.User, behind a test for null"],
        ),
        (
            "List<Account> all = [«user», «admin»]",
            &["into Account.User", "into Account.Admin"],
        ),
        // Each of these has its type already, or only gets a `?`.
        (
            "Account a = who\n  Account? b = who\n  User? c = user\n  Shape d = Dot",
            &[],
        ),
    ]);
}

#[test]
fn a_value_in_a_call_of_the_unions_name_goes_into_it() {
    assert_ways(&[
        ("Account a = Account(«user»)", &["into Account.User"]),
        (
            "log.info(\"a\", b: Account(«admin») == who)",
            &["into Account.Admin"],
        ),
        (
            "Actor a = Actor(«admin»)",
            &["into Actor.Account, Account.Admin"],
        ),
        ("Actor a = «Account(who)»", &["into Actor.Account"]),
        // It has that type already.
        ("Account a = Account(who)", &[]),
    ]);
}

#[test]
fn the_error_of_a_question_mark_goes_into_its_union_beside_the_value() {
    assert_ways(&[
        (
            "User a = «load()?»",
            &["its error into AppError.CheckoutError, CheckoutError.CartError"],
        ),
        (
            "User a = «pay()?»",
            &["its error into AppError.CheckoutError"],
        ),
        ("User a = start()?", &[]),
        ("Account a = «start()?»", &["into Account.User"]),
        (
            "Account a = ««load()?»»",
            &[
                "into Account.User",
                "its error into AppError.CheckoutError, CheckoutError.CartError",
            ],
        ),
        (
            "Account? a = ««find()?»»",
            &[
                "into Account.User, behind a test for null",
                "its error into AppError.CheckoutError, CheckoutError.CartError",
            ],
        ),
    ]);
}

#[test]
fn a_name_or_field_path_that_a_test_made_a_member_is_read_out_of_its_union() {
    assert_ways(&[
        (
            "if (who is Admin) { log.info(\"a\", b: «who».name) }",
            &["out of Account.Admin"],
        ),
        (
            "if (who is Admin) { return Ok() }\n  log.info(\"a\", b: «who».name)",
            &["out of Account.User"],
        ),
        (
            "if (actor is Admin) { Admin a = «actor» }",
            &["out of Actor.Account, Account.Admin"],
        ),
        (
            "if (team.owner is Admin) { log.info(\"a\", b: «team.owner».name) }",
            &["out of Account.Admin"],
        ),
        (
            "if (maybe != null && maybe is Admin) { log.info(\"a\", b: «maybe».name) }",
            &["out of Account.Admin"],
        ),
        (
            "if (who is Admin) { Account a = ««who»» }",
            &["into Account.Admin", "out of Account.Admin"],
        ),
    ]);
}

#[test]
fn what_no_test_made_a_member_is_read_as_it_is() {
    assert_ways(&[
        (
            "if (perhaps != null) { log.info(\"a\", b: perhaps.name) }",
            &[],
        ),
        (
            "if (team.lead != null) { log.info(\"a\", b: team.lead.name) }",
            &[],
        ),
        ("if (maybe != null) { Account a = maybe }", &[]),
        // A union's own case holds no value of another type.
        (
            "if (shape is Circle) { log.info(\"a\", b: shape.radius) }",
            &[],
        ),
        (
            "Account a = who\n  if (who is Admin) { log.info(\"a\", b: «who».name) }",
            &["out of Account.Admin"],
        ),
        (
            "mut Account own = who\n  if (own is Admin) {\n    log.info(\"a\", b: «own».name)\n    own = who\n    Account a = own\n  }",
            &["out of Account.Admin"],
        ),
    ]);
}
