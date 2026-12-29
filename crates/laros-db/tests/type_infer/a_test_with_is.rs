//! What a test with `is` may ask, also of a value that may be `null` and behind another test of the same value, and what
//! it says where it's true and where it's false (Language specification → Expressions → is, rules 1 to 6).

use laros_diagnostics::messages::T012;

use crate::programs::{Around, Says, assert_rows};
use crate::rows_in_a_project::InProject;

const IN_SHOW: Around = Around {
    path: "lib/a.lr",
    item: "show",
    before: "\
record Todo { string title }
record Tag { string name }
record Note { string text }
union Item = type Todo | type Tag
union Entry = type Todo | type Tag | type Note
union Toggle = On | Off
function void show(Item item, Entry entry, Toggle toggle) {
",
    after: "\n}\n",
};

#[test]
fn a_test_before_it_takes_nothing_away_that_is_may_ask() {
    let never_in_it = T012::NotMember {
        target: "Note",
        found: "Item",
    };
    assert_rows(
        IN_SHOW,
        &[
            (
                "boolean isKnown = item is Todo || item is Tag",
                &[
                    "item: Item",
                    "item is Todo: boolean",
                    "item: Item",
                    "item is Tag: boolean",
                    "item is Todo || item is Tag: boolean",
                ],
            ),
            (
                "boolean isBoth = item is Todo && item is Tag",
                &[
                    "item: Item",
                    "item is Todo: boolean",
                    "item: Item",
                    "item is Tag: boolean",
                    "item is Todo && item is Tag: boolean",
                ],
            ),
            // Behind both, `item` is still an `Item`.
            (
                "if (item is Todo || item is Tag) { Item known = item }",
                &[
                    "item: Item",
                    "item is Todo: boolean",
                    "item: Item",
                    "item is Tag: boolean",
                    "item is Todo || item is Tag: boolean",
                    "item: Item",
                ],
            ),
            (
                "boolean isKnown = entry is Todo || entry is Tag || entry is Note",
                &[
                    "entry: Entry",
                    "entry is Todo: boolean",
                    "entry: Entry",
                    "entry is Tag: boolean",
                    "entry is Todo || entry is Tag: boolean",
                    "entry: Entry",
                    "entry is Note: boolean",
                    "entry is Todo || entry is Tag || entry is Note: boolean",
                ],
            ),
            (
                "boolean isKnown = toggle is On || toggle is Off",
                &[
                    "toggle: Toggle",
                    "toggle is On: boolean",
                    "toggle: Toggle",
                    "toggle is Off: boolean",
                    "toggle is On || toggle is Off: boolean",
                ],
            ),
        ],
        vec![(
            "boolean isKnown = item is Todo || «item is Note»",
            vec![never_in_it.into()],
        )],
    );
}

/// Values that may be `null`: in a parameter, and in a record's field.
const MAY_BE_NULL: Around = Around {
    path: "lib/a.lr",
    item: "show",
    before: "\
record Admin { string name; List<string> permissions }
record User { string name }
record Guest { string visit }
union Account = type User | type Admin
union Actor = type Account | type Guest
union Shape = Circle(number radius) | Square(number side) | Dot
union Toggle = On | Off
record Card { Shape? shape; Account? owner }
function void show(Shape? shape, Account? account, Actor? actor, Toggle? toggle, Card card) {
",
    after: "\n}\n",
};

/// "What may stand there for a `T`" may stand there for a `T?`, "so where the test is true, there's a value".
#[test]
fn a_value_that_may_be_null_is_asked_for_a_case_or_a_member_and_is_there_where_its_true() {
    let rows: &[(&str, &[&str])] = &[
        (
            "if (shape is Circle) { number r = shape.radius }",
            &[
                "shape: Shape?",
                "shape is Circle: boolean",
                "shape: Shape",
                "shape.radius: number",
            ],
        ),
        (
            "if (account is Admin) { number n = account.permissions.length }",
            &[
                "account: Account?",
                "account is Admin: boolean",
                "account: Admin",
                "account.permissions: List<string>",
                "account.permissions.length: number",
            ],
        ),
        // The type itself, as before.
        (
            "if (account is Account) { Account one = account }",
            &[
                "account: Account?",
                "account is Account: boolean",
                "account: Account",
            ],
        ),
        // Two members down, as far as a fit reaches (rule 2).
        (
            "if (actor is Admin) { Admin one = actor }",
            &["actor: Actor?", "actor is Admin: boolean", "actor: Admin"],
        ),
        (
            "if (actor is Account) { Account one = actor }",
            &[
                "actor: Actor?",
                "actor is Account: boolean",
                "actor: Account",
            ],
        ),
        // In a record's field.
        (
            "if (card.shape is Circle) { number r = card.shape.radius }",
            &[
                "card: Card",
                "card.shape: Shape?",
                "card.shape is Circle: boolean",
                "card: Card",
                "card.shape: Shape",
                "card.shape.radius: number",
            ],
        ),
        (
            "if (card.owner is Admin) { Admin one = card.owner }",
            &[
                "card: Card",
                "card.owner: Account?",
                "card.owner is Admin: boolean",
                "card: Card",
                "card.owner: Admin",
            ],
        ),
        // Everywhere the outcome is known (rule 3).
        (
            "boolean isBig = shape is Circle && shape.radius > 9",
            &[
                "shape: Shape?",
                "shape is Circle: boolean",
                "shape: Shape",
                "shape.radius: number",
                "9: number",
                "shape.radius > 9: boolean",
                "shape is Circle && shape.radius > 9: boolean",
            ],
        ),
        (
            "if (!(shape is Circle)) { return }\nnumber r = shape.radius",
            &[
                "shape: Shape?",
                "shape is Circle: boolean",
                "!(shape is Circle): boolean",
                "shape: Shape",
                "shape.radius: number",
            ],
        ),
    ];
    let no_member = |target, found| vec![T012::NotMember { target, found }.into()];
    let near = |target, found, near| {
        vec![Says::from(T012::NotMemberNear {
            target,
            found,
            near,
        })]
    };
    assert_rows(
        MAY_BE_NULL,
        rows,
        vec![
            // A case and a member of another union.
            ("boolean isOn = «shape is On»", no_member("On", "Shape")),
            (
                "boolean isGuest = «account is Guest»",
                no_member("Guest", "Account"),
            ),
            (
                "boolean isOn = «card.shape is On»",
                no_member("On", "Shape"),
            ),
            (
                "boolean isRound = «shape is Circel»",
                near("Circel", "Shape", "Circle"),
            ),
        ],
    );
}

/// "A test narrows where it's false, too, when exactly one case is left" (rule 4), and a `null` is one of what's left.
#[test]
fn a_value_that_may_be_null_stays_what_it_was_where_a_test_for_a_case_is_false() {
    let rows: &[(&str, &[&str])] = &[
        // `Off` or `null`.
        (
            "if (toggle is On) { Toggle on = toggle } else { Toggle? other = toggle }",
            &[
                "toggle: Toggle?",
                "toggle is On: boolean",
                "toggle: Toggle",
                "toggle: Toggle?",
            ],
        ),
        (
            "if (account is Admin) { return }\nAccount? other = account",
            &[
                "account: Account?",
                "account is Admin: boolean",
                "account: Account?",
            ],
        ),
        // With the `null` out of the way, only a `User` is left.
        (
            "if (account == null || account is Admin) { return }\nUser one = account",
            &[
                "account: Account?",
                "null: Account?",
                "account == null: boolean",
                "account: Account",
                "account is Admin: boolean",
                "account == null || account is Admin: boolean",
                "account: User",
            ],
        ),
    ];
    assert_rows(MAY_BE_NULL, rows, Vec::new());
}

/// State in a component, whose narrowing lasts in the markup.
#[test]
fn state_that_may_be_null_is_asked_for_a_case_in_markup() {
    let in_a_component = InProject {
        path: "ui/a.component.lr",
        item: "Drawing",
        before: "\
union Shape = Circle(number radius) | Square(number side) | Dot
component Drawing() {
  mut Shape? shape = null",
        after: "  <button on:click=@{() => shape = Dot}>Draw</button>\n}\n",
        beside: &[],
        without_a_type: &["null", "Dot", "() => shape = Dot"],
    };
    let rows: &[(&str, &[&str])] = &[
        (
            "if (shape is Circle) { <p>@{shape.radius}</p> } else { <p>None</p> }",
            &[
                "shape: Shape?",
                "shape is Circle: boolean",
                "shape: Shape",
                "shape.radius: number",
                "shape: Shape?",
            ],
        ),
        (
            "<p>@if (shape is Square) { <b>@{shape.side}</b> }</p>",
            &[
                "shape: Shape?",
                "shape is Square: boolean",
                "shape: Shape",
                "shape.side: number",
                "shape: Shape?",
            ],
        ),
    ];
    in_a_component.assert_types(rows);
}
