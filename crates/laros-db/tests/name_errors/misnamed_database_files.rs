//! "Server code names a database function as `db.<file>.<function>`, so the file's name has to
//! be one plain name" (Language specification → Modules → File kinds, folder rule 3). A file
//! with another name has the one error: code that uses it has none, whichever name it writes,
//! because renaming the file is what's left to do.

use laros_diagnostics::{Arg, NoteId, messages::F052};

use crate::{Expected, assert_errors_and_misnamed, assert_no_errors, error, unknown};

const ITEMS: &str = concat!(
    "record Item { string id }\n",
    "@reads\n",
    "function number all() { return 1 }\n",
    "@reads\n",
    "function number of(string order) { return 2 }\n",
);

/// The error of the file `path`, whose name without `.lr` is `name`.
fn misnamed(path: &str, name: &str, fix: impl Into<Arg>) -> Expected {
    error(F052 {
        file: path,
        name,
        fix,
    })
}

const ORDER_ITEMS: &str = "db/order-items.lr";

fn order_items() -> Expected {
    misnamed(
        ORDER_ITEMS,
        "order-items",
        NoteId::RenameItTo.with(["db/orderItems.lr"]),
    )
}

/// Each use alone, in a server file: as the file is called, which reads as a difference, and as
/// it's to be called.
#[test]
fn a_misnamed_database_file_has_the_one_error_wherever_its_used() {
    for used in [
        "db.order-items.all()",
        "db.order-items.of(\"a\") + 1",
        "1 + db.order-items.all()",
        "db.orderItems.all()",
        "db.orderItems.of(\"a\")",
    ] {
        println!("{used}");
        assert_errors_and_misnamed(
            &[
                (ORDER_ITEMS, ITEMS),
                (
                    "lib/use.server.lr",
                    &format!("function number f() {{ return {used} }}\n"),
                ),
            ],
            (ORDER_ITEMS, &order_items()),
            &[],
        );
    }
}

/// By the name it's to have, too, so nothing has to change once it's renamed.
#[test]
fn a_misnamed_database_files_types_are_imported_by_the_name_its_to_have() {
    let importer = concat!(
        "import { Item } from \"~/db/orderItems\"\n",
        "import { Item as B } from \"../db/orderItems\"\n",
        "function string f(Item i, B b) { return i.id + b.id }\n",
    );
    assert_errors_and_misnamed(
        &[(ORDER_ITEMS, ITEMS), ("lib/use.server.lr", importer)],
        (ORDER_ITEMS, &order_items()),
        &[],
    );
    assert_no_errors(&[("db/orderItems.lr", ITEMS), ("lib/use.server.lr", importer)]);
}

/// Its types are imported by the path of the file as it is, and a test in the folder isn't
/// reached by a name at all.
#[test]
fn a_misnamed_database_files_types_are_imported_as_ever() {
    assert_errors_and_misnamed(
        &[
            (ORDER_ITEMS, ITEMS),
            ("db/order-items.test.lr", "test \"a\" { assert(true) }\n"),
            (
                "lib/use.server.lr",
                concat!(
                    "import { Item } from \"~/db/order-items\"\n",
                    "function string f(Item i) { return i.id }\n",
                ),
            ),
        ],
        (ORDER_ITEMS, &order_items()),
        &[],
    );
}

/// The mistakes beside it are still found: a name after another `-` is only a name.
#[test]
fn a_misnamed_database_file_quiets_no_other_name() {
    assert_errors_and_misnamed(
        &[
            (ORDER_ITEMS, ITEMS),
            ("db/orders.lr", ITEMS),
            (
                "lib/use.server.lr",
                concat!(
                    "function number f(number n) {\n",
                    "  n - «items».all()\n",
                    "  db.orders.all() - «items».all()\n",
                    "  «order»-«items».all()\n",
                    "  return db.order-items.all() - «items».all()\n",
                    "}\n",
                ),
            ),
        ],
        (ORDER_ITEMS, &order_items()),
        &[
            unknown("items", None),
            unknown("items", None),
            unknown("order", None),
            unknown("items", None),
            unknown("items", None),
        ],
    );
}

/// A name is letters `a` to `z` and `A` to `Z`, digits and `_`, with no digit first (Lexical
/// structure → Names).
#[test]
fn a_database_file_is_misnamed_when_its_name_isnt_one_plain_name() {
    let letters = Arg::from(NoteId::RenameWithNameLetters);
    for (path, name, fix) in [
        ("db/a.b.lr", "a.b", NoteId::RenameItTo.with(["db/aB.lr"])),
        (
            "db/order items.lr",
            "order items",
            NoteId::RenameItTo.with(["db/orderItems.lr"]),
        ),
        (
            "db/2024.lr",
            "2024",
            NoteId::RenameItTo.with(["db/_2024.lr"]),
        ),
        ("db/größe.lr", "größe", letters),
    ] {
        println!("{path}");
        assert_errors_and_misnamed(&[(path, ITEMS)], (path, &misnamed(path, name, fix)), &[]);
    }
    for name in [
        "todos",
        "orderItems",
        "order_items",
        "Orders",
        "t2",
        "_x",
        "for",
    ] {
        println!("{name}");
        assert_no_errors(&[(&format!("db/{name}.lr"), ITEMS)]);
    }
}
