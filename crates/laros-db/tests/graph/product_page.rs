//! The product page of The graph → The idea on one page, as a whole app. The printed answers are about it, so
//! it stays as it is.
//!
//! What the design doesn't show is as small as it can be: the header has nothing that changes, and each of
//! the two lists shows one text for each of its items. The other two pages are there for the links of the layout.
//! A guest's Add to cart fails with an error of the function's own: refused by a provider, it would need a
//! `match` on its status, which would be one more part of the page.

use std::fs;
use std::path::Path;

use laros_base::FilePath;
use laros_db::{LarosDb, placed_diagnostics};
use laros_diagnostics::CommandKind;
use laros_test_support::files_below;

/// The app with all of its files.
pub(crate) fn product_page() -> LarosDb {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/graph/apps/product_page");
    let mut db = LarosDb::default();
    for (path, file) in files_below(&folder) {
        let text = fs::read_to_string(file).expect("a file of the app");
        db.set_file(FilePath::new(&path).expect("a valid path"), text);
    }
    db
}

#[test]
fn the_product_page_has_no_error() {
    let errors = placed_diagnostics(&product_page(), CommandKind::Check);
    let errors: Vec<String> = errors.iter().map(|error| format!("{error:?}")).collect();
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}
