//! What the result keeps for the code that puts a value into a union and reads it out again: a value's way in, the
//! way in of a `?`'s error, and the way back of a tested value (Compiler → Type checking, under The fits test, and
//! the conversions it records).

mod where_nobody_wrote_the_type;

use laros_db::{ItemId, LarosDb, type_decl};
use laros_diagnostics::BodyPart;
use laros_hir::ExprId;
use laros_types::{BodyTypes, Conversion, MemberRef, TypeDeclKind, TypeDefId};

use crate::rows_in_a_project::InProject;

const IN_SHOW: InProject<'static> = InProject {
    path: "lib/a.lr",
    item: "show",
    before: "\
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
function Result<void, AppError> show(Account who, Actor actor, Account? maybe, User user, User? perhaps, Admin admin, Team team, Shape shape, CartError full) {",
    after: "  return Ok()\n}\n",
    beside: &[],
    without_a_type: &[],
};

/// A row is a whole function `area`.
const FUNCTIONS: InProject<'static> = InProject {
    path: "lib/a.lr",
    item: "area",
    before: "\
record User { string name }
record Admin { string name }
union Account = type User | type Admin
union Shape = Circle(number radius) | Dot
User first = User { name: \"Asha\" }",
    after: "",
    beside: &[],
    without_a_type: &[],
};

/// Each case with its union's name, the outermost first.
pub(crate) fn cases(db: &LarosDb, path: &[(TypeDefId, usize)]) -> String {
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

/// The way of each value into a union, that of a `?`'s error, the way out of one, and the way in of what a list or a
/// call holds.
pub(crate) fn ways(db: &LarosDb, types: &BodyTypes) -> Vec<(ExprId, String)> {
    let into = |way: &Conversion| {
        let test = if way.behind_null {
            ", behind a test for null"
        } else {
            ""
        };
        format!("into {}{test}", cases(db, &way.path))
    };
    let values = types.conversions.iter();
    let values = values.map(|(id, way)| (*id, into(way)));
    let errors = types.error_conversions.iter();
    let errors = errors.map(|(id, way)| (*id, format!("its error {}", into(way))));
    let back = types.read_out_of.iter();
    let back = back.map(|(id, path)| (*id, format!("out of {}", cases(db, path))));
    let held = types.inner_conversions.iter();
    let held = held.map(|(id, way)| (*id, format!("what it holds {}", into(way))));
    values.chain(errors).chain(back).chain(held).collect()
}

/// The case that each value is made as.
fn made(db: &LarosDb, types: &BodyTypes) -> Vec<(ExprId, String)> {
    let made = types.cases.iter();
    made.map(|(id, case)| (*id, format!("a {}", cases(db, std::slice::from_ref(case)))))
        .collect()
}

/// All of the above, and the field of a record that a name behind a dot is.
fn ways_cases_and_fields(db: &LarosDb, types: &BodyTypes) -> Vec<(ExprId, String)> {
    let fields = types.members.iter().map(|(id, member)| {
        let MemberRef::Field { owner, index } = member else {
            panic!("no field of a record: {member:?}");
        };
        (*id, format!("field {index} of {}", owner.name()))
    });
    let mut all = ways(db, types);
    all.extend(made(db, types));
    all.extend(fields);
    all
}

fn assert_ways(rows: &[(&str, &[&str])]) {
    IN_SHOW.assert_kept(BodyPart::Block, ways, rows);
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
        // It may be `null` still.
        (
            "if (maybe is Admin) { return Ok() }\n  User? a = «maybe»",
            &["out of Account.User"],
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

#[test]
fn a_case_that_is_made_is_kept_with_its_union() {
    FUNCTIONS.assert_kept(
        BodyPart::Block,
        made,
        &[
            (
                "function Shape area(number r) { return «Circle(r)» }",
                &["a Shape.Circle"],
            ),
            (
                "function Shape area(number r) { return if (r > 0) «Shape.Circle(r)» else «Dot» }",
                &["a Shape.Circle", "a Shape.Dot"],
            ),
            (
                "function List<Shape> area() { return [«Circle(1)», «Dot»] }",
                &["a Shape.Circle", "a Shape.Dot"],
            ),
            // A member that is a type is no case of its own, and a value that's there already isn't made.
            ("function Account area(Shape shape) { return first }", &[]),
        ],
    );
}

/// The code of a default is made from the same maps as that of a body.
#[test]
fn a_default_keeps_its_ways_cases_and_fields() {
    FUNCTIONS.assert_kept(
        BodyPart::Signature,
        ways_cases_and_fields,
        &[
            (
                "function number area(Shape s = «Circle(2)») { return 1 }",
                &["a Shape.Circle"],
            ),
            (
                "function number area(Account who = «first») { return 1 }",
                &["into Account.User"],
            ),
            (
                "function number area(string name = «first.name») { return 1 }",
                &["field 0 of User"],
            ),
            // What's in the body isn't in here.
            (
                "function Shape area(User who = first, Shape? s = null) { return Circle(1) }",
                &[],
            ),
        ],
    );
}
