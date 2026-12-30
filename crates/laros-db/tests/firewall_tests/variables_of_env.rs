//! An entry of `env` given another type "changes the `signature` of the `config` …, so `infer` of each body that names
//! it" (Compiler → Every kind of edit, and where it stops → The config file).

use laros_db::{ItemId, LarosDb, file_items, infer};
use laros_diagnostics::Diagnostic;
use laros_diagnostics::messages::T010;

use crate::{
    Keys, REPARSE, Shown, executed_queries, forget_executed_queries, fp, nth_range, queries, shown,
};

const CONFIG: &str = "app.config.lr";
const CONFIG_SOURCE: &str = "\
config {
  navigation { keptPages: 3 }
  env {
    number maxItems = 20
    string siteName
  }
}
";

const SERVER: &str = "lib/shop.server.lr";
const SERVER_SOURCE: &str = "\
function number most() { return env.maxItems }
function string title() { return env.siteName }
function number two() { return 2 }
";

/// The type errors of every declaration of both files.
fn check(db: &LarosDb) -> Vec<Diagnostic> {
    let mut errors = Vec::new();
    for path in [CONFIG, SERVER] {
        let file = db.laros_file(&fp(path)).expect("a Laros file");
        for item in file_items(db, file).all_items() {
            let result = infer(db, ItemId::new(db, item.key.clone()));
            errors.extend(result.diagnostics.iter().cloned());
        }
    }
    errors
}

/// The queries that ran for the functions after `new` was written in place of `old` in the config, those that ran for
/// the config, and the errors.
fn after_writing(old: &str, new: &str) -> ([Vec<(String, String)>; 2], Vec<Shown>) {
    let mut db = LarosDb::with_event_logging();
    db.set_file(fp(CONFIG), CONFIG_SOURCE);
    db.set_file(fp(SERVER), SERVER_SOURCE);
    assert_eq!(check(&db), []);
    let file = db.laros_file(&fp(CONFIG)).expect("a Laros file");
    let config = file_items(&db, file).items[0].key.clone();
    let keys = Keys::files(&db, &[CONFIG, SERVER])
        .item(ItemId::new(&db, config), "config")
        .items(&db, SERVER);
    forget_executed_queries(&db);

    let edited = CONFIG_SOURCE.replacen(old, new, 1);
    assert_ne!(edited, CONFIG_SOURCE, "`{old}` isn't in the file");
    db.set_file(fp(CONFIG), edited);
    let errors = check(&db);
    let (functions, config) = executed_queries(&db, &keys)
        .into_iter()
        .partition(|(_, key)| ["most", "title", "two", SERVER].contains(&key.as_str()));
    ([functions, config], shown(&db, &errors))
}

/// The types of all entries are one answer to a function, so the one that reads the other variable is checked again
/// too, and finds nothing. The third one reads none.
#[test]
fn another_type_of_a_variable_checks_the_functions_that_read_variables_again() {
    let ([functions, _], errors) =
        after_writing("number maxItems = 20", "string maxItems = \"20\"");
    assert_eq!(
        functions,
        queries(&[("most", &["infer"]), ("title", &["infer"])])
    );
    let not_a_number = Shown {
        at: (
            SERVER.to_owned(),
            Some(nth_range(SERVER_SOURCE, "env.maxItems", 0)),
        ),
        text: Some("env.maxItems".to_owned()),
        ..Shown::saying(T010::TextForNumber {})
    };
    assert_eq!(errors, [not_a_number]);
}

/// The value of a default or of a setting is no part of the config's signature.
#[test]
fn another_default_or_another_setting_checks_the_config_alone() {
    let body = &[
        "lowered_body_pair",
        "body",
        "body_kinds",
        "body_resolution",
        "lowered_signature_body_pair",
        "infer",
    ];
    for (old, new) in [("= 20", "= 30"), ("keptPages: 3", "keptPages: 4")] {
        let ([functions, config], errors) = after_writing(old, new);
        assert_eq!(functions, [], "{new}");
        assert_eq!(
            config,
            queries(&[
                (CONFIG, &["parse", "validate", "file_items_with_map"]),
                ("config", body)
            ]),
            "{new}"
        );
        assert_eq!(errors, [], "{new}");
    }
}

/// The parts of the config move, and come out equal.
#[test]
fn a_comment_or_an_empty_line_in_env_checks_nothing_again() {
    let moved = &[
        "lowered_body_pair",
        "body",
        "lowered_signature_body_pair",
        "signature_body",
    ];
    for new in [
        "<!-- a page's -->\n    number maxItems",
        "\n\n    number maxItems",
    ] {
        let ([functions, config], errors) = after_writing("number maxItems", new);
        assert_eq!(functions, [], "{new}");
        assert_eq!(
            config,
            queries(&[
                (CONFIG, REPARSE),
                (CONFIG, &["file_item_source_map"]),
                ("config", moved)
            ]),
            "{new}"
        );
        assert_eq!(errors, [], "{new}");
    }
}
