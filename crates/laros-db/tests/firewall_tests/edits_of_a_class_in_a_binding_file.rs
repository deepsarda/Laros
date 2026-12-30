//! What an edit of a class in a binding file checks again (Compiler → 9. Incremental builds and the 50 ms target → A
//! package, the row "A binding file is edited"). "A class is read by what other code can use" (11. Type checking → At a
//! package's and a binding file's boundary), so an edit of anything else ends at `binding_exports`.

use laros_base::{Container, ItemKey, ItemKind, ItemName, Name};
use laros_db::{ItemId, LarosDb, file_items, infer};
use laros_diagnostics::Code;

use crate::{Keys, executed_queries, forget_executed_queries, fp, queries, scope_errors};

const BASE: &str = "bindings/base.ts";
const STOCK: &str = "bindings/stock.ts";
const USING: &str = "lib/use.lr";

const BASE_TEXT: &str = "\
export class ShopError extends Error {
  #tries = 1;
  private cache = new Map();
  constructor(readonly code: string) {
    super(code);
  }
  explain(): string { return this.code + this.#tries; }
}
";

/// A class that extends the one of the other file.
const STOCK_TEXT: &str = "\
import { ShopError } from \"./base\";
export class OutOfStock extends ShopError {
  constructor(readonly left: number) {
    super(\"gone\");
  }
}
";

/// One body that reads a field, one that makes an object, and one that uses no binding file.
const SRC: &str = "\
import { OutOfStock } from \"~/bindings/stock.ts\"
function string coded(OutOfStock out) { return out.code }
function Result<OutOfStock, JsError> made() { return OutOfStock(3) }
function number plain() { return 1 }
";

fn check(db: &LarosDb) -> Vec<Code> {
    let file = db.laros_file(&fp(USING)).expect("a Laros file");
    for item in file_items(db, file).all_items() {
        let _ = infer(db, ItemId::new(db, item.key.clone()));
    }
    scope_errors(db, file).iter().map(|e| e.code()).collect()
}

/// `keys`, with a name for the type of the objects, that of the class itself, and what calls each.
fn items_of_the_class(db: &LarosDb, mut keys: Keys) -> Keys {
    for (kind, name, of, label) in [
        (ItemKind::Interface, "OutOfStock", None, "OutOfStock"),
        (
            ItemKind::Interface,
            "typeof OutOfStock",
            None,
            "typeof OutOfStock",
        ),
        (
            ItemKind::Function,
            "typeof OutOfStock",
            None,
            "OutOfStock()",
        ),
        (
            ItemKind::Function,
            "explain",
            Some("OutOfStock"),
            "explain()",
        ),
    ] {
        let key = ItemKey {
            file: fp(STOCK),
            kind,
            name: ItemName::Ident(Name::new(name)),
            nth: 0,
            container: of.map(|of| Container::Interface(Name::new(of))),
        };
        keys = keys.item(ItemId::new(db, key), label);
    }
    keys
}

/// The errors of the import, and what runs again, after `new` is written in place of `old` in the binding file `path`.
fn after_writing(path: &str, old: &str, new: &str) -> (Vec<Code>, Vec<(String, String)>) {
    let mut db = LarosDb::with_event_logging();
    db.set_file(fp(BASE), BASE_TEXT);
    db.set_file(fp(STOCK), STOCK_TEXT);
    db.set_file(fp(USING), SRC);
    assert_eq!(check(&db), []);
    let keys = Keys::files(&db, &[BASE, STOCK, USING]).items(&db, USING);
    let keys = items_of_the_class(&db, keys);
    forget_executed_queries(&db);

    let text = if path == BASE { BASE_TEXT } else { STOCK_TEXT };
    assert_eq!(text.matches(old).count(), 1, "{old}");
    db.set_file(fp(path), text.replace(old, new).as_str());
    let errors = check(&db);
    (errors, executed_queries(&db, &keys))
}

#[test]
fn an_edit_of_what_only_the_class_uses_types_no_laros_code_again() {
    for (path, old, new) in [
        (BASE, "return this.code + this.#tries;", "return \"\";"),
        (BASE, "#tries = 1;", "#tries = \"\"; #more() {}"),
        (BASE, "private cache = new Map();", "private cached = 1;"),
        (BASE, "super(code);", "super(code.trim());"),
        (BASE, "  explain()", "\n  // What went wrong.\n  explain()"),
        (STOCK, "super(\"gone\");", "super(\"out\");"),
    ] {
        assert_eq!(
            after_writing(path, old, new),
            (vec![], queries(&[(path, &["binding_exports"])])),
            "{new}"
        );
    }
}

/// The body that reads it is checked, and not the one that makes an object.
#[test]
fn another_type_of_a_field_of_the_class_above_checks_only_the_bodies_that_read_fields() {
    let (errors, ran) = after_writing(BASE, "readonly code: string", "readonly code: number");
    assert_eq!(errors, []);
    assert_eq!(
        ran,
        queries(&[
            (BASE, &["binding_exports"]),
            (STOCK, &["package_types", "package_exports"]),
            (USING, &["file_scope_with_errors"]),
            ("OutOfStock", &["type_decl"]),
            ("typeof OutOfStock", &["type_decl"]),
            ("OutOfStock()", &["signature"]),
            ("coded", &["infer"]),
        ])
    );
}

/// The body that makes an object is checked, and not the one that reads a field of one.
#[test]
fn another_constructor_checks_only_the_bodies_that_call_the_class() {
    let (errors, ran) = after_writing(STOCK, "left: number)", "left: number, why?: string)");
    assert_eq!(errors, []);
    assert_eq!(
        ran,
        queries(&[
            (
                STOCK,
                &["binding_exports", "package_types", "package_exports"]
            ),
            (USING, &["file_scope_with_errors"]),
            ("OutOfStock", &["type_decl"]),
            ("typeof OutOfStock", &["type_decl"]),
            ("OutOfStock()", &["signature"]),
            ("made", &["infer"]),
        ])
    );
}
