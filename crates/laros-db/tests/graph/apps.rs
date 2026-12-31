//! The apps that the printed answers are about, a folder of `apps/` for each. They have no error, and stay as they
//! are, since the answers name their parts.
//!
//! - **`product_page`** is the product page of The graph → The idea on one page. What the design doesn't show is as small
//!   as it can be: the header has nothing that changes, and each of the two lists shows one text for each of its
//!   items. The other two pages are there for the links of the layout. A guest's Add to cart fails with an error of the
//!   function's own: refused by a provider, it would need a `match` on its status, which would be one more part of the
//!   page.
//! - **`todos`** has what the smaller examples take from Guide → A todo app, start to finish, and `pick`.
//! - **`lists`** has the functions that call themselves and each other.
//! - **`guest_carts`** has a cart that a guest has too, like the one of Guide → Data, once from a provider and once from
//!   the database.
//! - **`blog`** has posts that hold the email of their author.
//! - **`mail`** has a component that awaits an email, and a page that knows its id.

use std::fs;
use std::path::{Path, PathBuf};

use laros_base::FilePath;
use laros_db::{LarosDb, placed_diagnostics};
use laros_diagnostics::CommandKind;
use laros_test_support::files_below;

fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/graph/apps")
}

/// The app `name` with all of its files, and with those of `instead` in place of its own.
pub(crate) fn app(name: &str, instead: &[(String, String)]) -> LarosDb {
    let mut db = LarosDb::default();
    let mut set = |path: &str, text: String| {
        db.set_file(FilePath::new(path).expect("a valid path"), text);
    };
    for (path, file) in files_below(&folder().join(name)) {
        set(&path, fs::read_to_string(file).expect("a file of the app"));
    }
    for (path, text) in instead {
        set(path, text.clone());
    }
    db
}

/// The code and the place of each error of the project, like `N001 lib/pick.lr:2`.
pub(crate) fn errors_of(db: &LarosDb) -> Vec<String> {
    let errors = placed_diagnostics(db, CommandKind::Check).into_iter();
    let errors = errors.map(|error| {
        let file = error.file.as_ref().map_or("", FilePath::as_str);
        let line = error.range.map_or(0, |range| range.line);
        format!("{} {file}:{line}", error.code.as_str())
    });
    errors.collect()
}

#[test]
fn no_app_has_an_error() {
    let files = files_below(&folder()).into_iter();
    let mut names: Vec<String> = files
        .filter_map(|(path, _)| Some(path.split_once('/')?.0.to_owned()))
        .collect();
    names.dedup();
    assert!(names.iter().any(|name| name == "product_page"));
    for name in names {
        let errors = errors_of(&app(&name, &[]));
        assert!(errors.is_empty(), "{name}:\n{}", errors.join("\n"));
    }
}
