//! Which files take an `export` is told twice: the parser, which knows a file's name alone, leaves the
//! word out of an advice by it, and name lookup reports the word by the file's kind. Both hold rule 2 of
//! Language specification → Modules → What a module shares, so they agree on every kind of file.

use laros_base::{FilePath, ItemKind};
use laros_db::{LarosDb, front_end_diagnostics};
use laros_diagnostics::Code;
use laros_syntax::file_takes_export;

use super::{Declaration, FILES, File};
use crate::{assert_errors, error};

/// Whether `path` takes an `export`, by the errors of a file that has one before `declaration`, which the
/// file takes: one that it doesn't take has no error for its `export`.
fn takes_export_by_its_kind(path: &str, declaration: &str) -> bool {
    let mut db = LarosDb::default();
    let path = FilePath::new(path).expect("a path");
    db.set_file(path.clone(), format!("export {declaration}"));
    let file = db.laros_file(&path).expect("a Laros file");
    let diagnostics = front_end_diagnostics(&db, file);
    !diagnostics.iter().any(|d| d.code == Code::F060)
}

#[test]
fn the_parser_and_name_lookup_agree_on_which_files_take_an_export() {
    // Each kind's path, and names that only their last ending or their letter case tells.
    let others = [
        ("lib/cart.store.server.lr", true),
        ("lib/cart.server.store.lr", false),
        ("lib/cart.client.component.lr", false),
        ("lib/server.lr", false),
        ("lib/client.lr", false),
        ("lib/my-server.lr", false),
        ("lib/a.Server.lr", true),
        ("lib/a.CLIENT.lr", true),
        ("routes/a/Route.server.lr", true),
        ("db/a.test.lr", false),
    ];
    let function = Declaration::of(ItemKind::Function).written;
    let of_each_kind = FILES.map(File::of).map(|file| {
        // `app.config.lr` and `tokens.lr` take none, and each has a block of its own.
        let block = file.must.or(file.once).map(Declaration::of);
        let declaration = match block {
            Some(block) if !file.takes(ItemKind::Function) => block.written,
            _ => function,
        };
        (file.path, declaration, file.words.contains(&"export"))
    });
    let others = others.map(|(path, takes)| (path, function, takes));
    for (path, declaration, takes) in of_each_kind.into_iter().chain(others) {
        let by_name = file_takes_export(&FilePath::new(path).expect("a path"));
        let answers = (by_name, takes_export_by_its_kind(path, declaration));
        assert_eq!(answers, (takes, takes), "{path}");
    }
}

/// "The same, with `export` on each line where the file takes one" (Declarations written as in other
/// languages), so what the advice writes has no error of its own.
#[test]
fn an_advice_for_an_exported_declaration_has_the_word_where_the_file_takes_it() {
    for file in FILES.map(File::of) {
        // They take no constant at all, which is another error.
        if matches!(file.path, "tokens.lr" | "app.config.lr") {
            continue;
        }
        let word = if file.words.contains(&"export") {
            "export "
        } else {
            ""
        };
        assert_errors(
            &[(
                file.path,
                &format!("{}export «const a = 1, b = 2»\n", file.whole()),
            )],
            &[error(
                Code::S156,
                "Laros has no `const`",
                &format!(
                    "Write a declaration for each: `{word}number a = 1` and `{word}number b = 2`."
                ),
            )],
        );
    }
}
