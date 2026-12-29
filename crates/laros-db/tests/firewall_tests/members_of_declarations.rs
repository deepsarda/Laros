//! What an edit of a store or a collection runs again in the declaration that uses it. That one is checked against what
//! the members are, never against what a store's functions do, like a caller against a signature (Compiler → 11. Type
//! checking → Queries, and what an edit rebuilds: "`signature(labels)`, so no caller is checked again").

use laros_db::{ItemId, LarosDb, file_items, infer};
use laros_diagnostics::messages::{T010, T014, T015};
use laros_diagnostics::{Diagnostic, Message};

use crate::{
    Keys, REPARSE, Shown, executed_queries, forget_executed_queries, fp, nth_range, queries, shown,
};

/// Two files: a declaration, and one that uses its members.
struct Project {
    declares: (&'static str, &'static str),
    uses: (&'static str, &'static str),
    /// The name of the one that uses the members.
    user: &'static str,
}

const STORE: Project = Project {
    declares: (
        "lib/theme.store.lr",
        "\
store Theme {
  mut string mode = \"light\"
  derived boolean isDark = mode == \"dark\"

  function void toggle() { mode = if (isDark) \"light\" else \"dark\" }
}
",
    ),
    uses: (
        "components/theme-button.component.lr",
        "\
import { Theme } from \"~/lib/theme.store\"

component ThemeButton() uses Theme {
  <button on:click=@{() => Theme.toggle()}>@{Theme.mode}</button>
}
",
    ),
    user: "ThemeButton",
};

const COLLECTION: Project = Project {
    declares: (
        "recipes.content.lr",
        "\
collection Recipe from \"content/recipes/*.md\" {
  string title
  boolean draft = false
}
",
    ),
    uses: (
        "lib/titles.lr",
        "function List<string> titles() { return content.Recipe.all().map((content.Recipe r) => r.title) }\n",
    ),
    user: "titles",
};

/// What ran again for the declaration that uses the members, and for the other one, after an edit of that. Each with its
/// file.
struct Ran {
    for_the_user: Vec<(String, String)>,
    for_the_declaration: Vec<(String, String)>,
    /// The errors in the bodies of both.
    errors: Vec<Shown>,
}

impl Project {
    /// The errors in the bodies of both, as they're found: showing one asks for its place, which is a query more.
    fn check(&self, db: &LarosDb) -> Vec<Diagnostic> {
        let mut errors = Vec::new();
        for (path, _) in [self.declares, self.uses] {
            let file = db.laros_file(&fp(path)).expect("a Laros file");
            for item in file_items(db, file).all_items() {
                let result = infer(db, ItemId::new(db, item.key.clone()));
                errors.extend(result.diagnostics.iter().cloned());
            }
        }
        errors
    }

    /// Asks for everything once, writes `new` for `old` in the declaration, and asks again.
    fn after_writing(&self, old: &str, new: &str) -> Ran {
        let (path, source) = self.declares;
        let mut db = LarosDb::with_event_logging();
        db.set_file(fp(path), source);
        db.set_file(fp(self.uses.0), self.uses.1);
        assert_eq!(shown(&db, &self.check(&db)), []);
        let keys = Keys::files(&db, &[path, self.uses.0])
            .items(&db, path)
            .items(&db, self.uses.0);
        forget_executed_queries(&db);

        let edited = source.replacen(old, new, 1);
        assert_ne!(edited, source, "`{old}` isn't in the file");
        db.set_file(fp(path), edited);
        let errors = self.check(&db);
        let (for_the_user, for_the_declaration) = executed_queries(&db, &keys)
            .into_iter()
            .partition(|(_, key)| [self.user, self.uses.0].contains(&key.as_str()));
        Ran {
            for_the_user,
            for_the_declaration,
            errors: shown(&db, &errors),
        }
    }

    /// An error in the file that uses the members, at the first `text` there.
    fn error_at(&self, text: &str, message: impl Into<Message>) -> Shown {
        let (path, source) = self.uses;
        Shown {
            at: (path.to_owned(), Some(nth_range(source, text, 0))),
            text: Some(text.to_owned()),
            ..Shown::saying(message)
        }
    }

    /// Only `infer` runs for the user: its text is the same, and so is what each of its names stands for.
    fn checked_again(&self) -> Vec<(String, String)> {
        queries(&[(self.user, &["infer"])])
    }
}

#[test]
fn an_edit_inside_a_stores_function_runs_nothing_again_in_a_component_that_uses_it() {
    let ran = STORE.after_writing("else \"dark\"", "else \"grey\"");
    assert_eq!(ran.for_the_user, []);
    assert_eq!(ran.errors, []);
    // The store's own members are worked out again, and come out equal.
    assert_eq!(
        ran.for_the_declaration,
        queries(&[
            ("lib/theme.store.lr", &["parse", "file_items_with_map"]),
            (
                "Theme",
                &[
                    "lowered_body_pair",
                    "body",
                    "body_kinds",
                    "body_resolution",
                    "lowered_signature_body_pair",
                    "type_decl",
                    "infer",
                ]
            ),
        ])
    );
}

#[test]
fn another_first_value_of_a_stores_field_runs_nothing_again_in_a_component_that_uses_it() {
    let ran = STORE.after_writing("mode = \"light\"", "mode = \"dark\"");
    assert_eq!(ran.for_the_user, []);
    assert_eq!(ran.errors, []);
}

#[test]
fn a_comment_or_an_empty_line_in_a_store_checks_nothing_again() {
    for (old, new) in [
        ("store Theme", "<!-- the colours -->\n\nstore Theme"),
        ("  mut string", "  <!-- light or dark -->\n  mut string"),
        (
            "{ mode = if",
            "{\n\n    <!-- the other one -->\n    mode = if",
        ),
    ] {
        let ran = STORE.after_writing(old, new);
        assert_eq!(ran.for_the_user, [], "{new}");
        assert_eq!(ran.errors, [], "{new}");
        assert_eq!(
            ran.for_the_declaration,
            queries(&[
                ("lib/theme.store.lr", REPARSE),
                ("lib/theme.store.lr", &["file_item_source_map"]),
                (
                    "Theme",
                    &["lowered_body_pair", "body", "lowered_signature_body_pair",]
                ),
            ]),
            "{new}"
        );
    }
}

#[test]
fn a_new_parameter_of_a_stores_function_checks_a_component_that_calls_it_again() {
    let ran = STORE.after_writing("toggle()", "toggle(string from)");
    assert_eq!(ran.for_the_user, STORE.checked_again());
    let missing = T015::MissingArg {
        callee: "toggle",
        name: "from",
    };
    assert_eq!(ran.errors, [STORE.error_at("Theme.toggle()", missing)]);
}

#[test]
fn a_stores_function_with_another_name_checks_a_component_that_calls_it_again() {
    let ran = STORE.after_writing("toggle()", "swap()");
    assert_eq!(ran.for_the_user, STORE.checked_again());
    let gone = T014::NoSuchMember {
        ty: "Theme",
        name: "toggle",
    };
    assert_eq!(ran.errors, [STORE.error_at("Theme.toggle", gone)]);
}

#[test]
fn a_comment_in_a_collection_checks_nothing_again() {
    for (old, new) in [
        ("collection", "<!-- what we cook -->\n\ncollection"),
        (
            "  string title",
            "  <!-- shown in the list -->\n  string title",
        ),
    ] {
        let ran = COLLECTION.after_writing(old, new);
        assert_eq!(ran.for_the_user, [], "{new}");
        assert_eq!(ran.errors, [], "{new}");
        let checked = ran
            .for_the_declaration
            .iter()
            .filter(|(name, _)| ["type_decl", "signature", "infer"].contains(&name.as_str()));
        assert_eq!(checked.count(), 0, "{new}: {:?}", ran.for_the_declaration);
    }
}

#[test]
fn another_type_of_a_collections_field_checks_what_reads_it_again() {
    let ran = COLLECTION.after_writing("string title", "number title");
    assert_eq!(ran.for_the_user, COLLECTION.checked_again());
    let mismatch = T010::Mismatch {
        found: "number",
        expected: "string",
    };
    // The list that the function returns says what the lambda has to give.
    assert_eq!(ran.errors, [COLLECTION.error_at("r.title", mismatch)]);
}

#[test]
fn a_new_field_of_a_collection_leaves_what_reads_the_others_right() {
    let ran = COLLECTION.after_writing("  boolean draft", "  number minutes\n  boolean draft");
    assert_eq!(ran.for_the_user, COLLECTION.checked_again());
    assert_eq!(ran.errors, []);
}
