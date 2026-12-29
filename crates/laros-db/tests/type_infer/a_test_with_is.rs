//! What a test with `is` may ask, also behind another test of the same value (Language specification → Expressions →
//! is, rule 1).

use laros_diagnostics::messages::T012;

use crate::programs::{Around, assert_rows};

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
