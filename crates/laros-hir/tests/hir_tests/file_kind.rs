//! `classify_file_kind`: every kind by its whole name, its folder or its ending, compared in
//! exact letter case, and the errors of a name and a folder (Language specification → Modules →
//! File kinds; Imports, "Letter case counts, on every machine").

use laros_diagnostics::{
    Anchor, Change, Code, Message, NoteId,
    messages::{F014, F015, F016, F019, F020, F052},
};
use laros_hir::{FileKind, classify_file_kind};

use crate::{fp, render_diag_fix, render_diag_message, said};

/// One error of a file's name or folder as a test reads it: its code, message, fix, and the
/// file it renames to when `laros fix` can rename it (always a safe edit).
type Shown = (Code, String, String, Option<String>);

/// The kind of `path` and its errors, each checked to point at the whole file.
fn classify(path: &str) -> (FileKind, Vec<Shown>) {
    let file = fp(path);
    let result = classify_file_kind(&file);
    let shown = result
        .diagnostics
        .iter()
        .map(|d| {
            assert_eq!(d.anchor, Anchor::File(file.clone()), "{path}");
            assert_eq!(d.chain.as_ref(), &[], "{path}");
            let rename = d.edit.as_ref().map(|edit| {
                // Only what the letter case is to be is sure to be right.
                assert_eq!(edit.safe, d.code() == Code::F020, "{path}");
                match edit.changes.as_ref() {
                    [Change::Rename { file: from, to }] if *from == file => to.to_string(),
                    other => panic!("{path}: a rename of the file itself, not {other:?}"),
                }
            });
            (
                d.code(),
                render_diag_message(&d.message),
                render_diag_fix(&d.message),
                rename,
            )
        })
        .collect();
    (result.kind, shown)
}

fn shown(message: impl Into<Message>, rename: Option<&str>) -> Shown {
    let (code, text, help) = said(message);
    (code, text, help, rename.map(String::from))
}

/// `F020` for `path`, named like `right` in another letter case, so nothing sees that it's `kind`.
fn renamed(path: &str, right: &str, kind: NoteId, to: &str) -> Shown {
    let found = path.rsplit_once('/').map_or(path, |(_, name)| name);
    shown(F020 { found, right, kind }, Some(to))
}

#[test]
fn every_kind_is_found_by_its_whole_name_its_folder_or_its_ending() {
    let cases = [
        ("routes/page.lr", FileKind::Page),
        ("routes/shop/page.lr", FileKind::Page),
        // `routes/` and `db/` are the folders at the root: this is the page at `/db`.
        ("routes/db/page.lr", FileKind::Page),
        ("routes/layout.lr", FileKind::Layout),
        ("routes/not-found.lr", FileKind::NotFound),
        ("routes/forbidden.lr", FileKind::Forbidden),
        (
            "routes/.well-known/webfinger/route.server.lr",
            FileKind::RouteServer,
        ),
        ("lib/todos.server.lr", FileKind::Server),
        // Only the last ending counts.
        ("lib/cart.store.server.lr", FileKind::Server),
        ("db/todos.lr", FileKind::Database),
        ("db/todos.test.lr", FileKind::Test),
        ("lib/seal.client.lr", FileKind::Client),
        ("lib/index.worker.lr", FileKind::Worker),
        ("components/todo-item.component.lr", FileKind::Component),
        ("stores/theme.store.lr", FileKind::Store),
        ("content/blog.content.lr", FileKind::Content),
        ("tests/app.test.lr", FileKind::Test),
        ("tokens.lr", FileKind::Tokens),
        ("app.config.lr", FileKind::Config),
        ("lib/pricing.lr", FileKind::Ordinary),
        // A db/ folder anywhere but the root is an ordinary folder.
        ("lib/db/todos.lr", FileKind::Ordinary),
        // Some folders hold no code: `node_modules`, and a dot-folder outside `routes/`.
        ("node_modules/pkg/foo.lr", FileKind::Ignored),
        ("web/node_modules/pkg/foo.lr", FileKind::Ignored),
        (".laros/generated.lr", FileKind::Ignored),
        ("lib/.cache/x.lr", FileKind::Ignored),
        // Not a `.lr` file at all.
        ("lib/notes.md", FileKind::Ignored),
    ];
    for (path, kind) in cases {
        assert_eq!(classify(path), (kind, vec![]), "{path}");
    }
}

/// Imports, "Letter case counts": "routes/about/Page.lr is named like page.lr in another letter
/// case, so it isn't the page of /about." / "Rename it to page.lr. laros fix renames it." The
/// URL leaves group folders out (API reference → 13.3, "a group that adds nothing to the URL").
#[test]
fn a_routes_name_in_another_letter_case_names_the_url_it_isnt_the_file_of() {
    let cases = [
        (
            "routes/about/Page.lr",
            FileKind::Page,
            renamed(
                "routes/about/Page.lr",
                "page.lr",
                NoteId::PageFile,
                "routes/about/page.lr",
            ),
        ),
        (
            "routes/Page.lr",
            FileKind::Page,
            renamed(
                "routes/Page.lr",
                "page.lr",
                NoteId::PageFile,
                "routes/page.lr",
            ),
        ),
        (
            "routes/(app)/todos/PAGE.lr",
            FileKind::Page,
            renamed(
                "routes/(app)/todos/PAGE.lr",
                "page.lr",
                NoteId::PageFile,
                "routes/(app)/todos/page.lr",
            ),
        ),
        (
            "routes/(marketing)/Layout.lr",
            FileKind::Layout,
            renamed(
                "routes/(marketing)/Layout.lr",
                "layout.lr",
                NoteId::LayoutFile,
                "routes/(marketing)/layout.lr",
            ),
        ),
        (
            "routes/blog/Not-Found.lr",
            FileKind::NotFound,
            renamed(
                "routes/blog/Not-Found.lr",
                "not-found.lr",
                NoteId::NotFoundFile,
                "routes/blog/not-found.lr",
            ),
        ),
        (
            "routes/admin/Forbidden.lr",
            FileKind::Forbidden,
            renamed(
                "routes/admin/Forbidden.lr",
                "forbidden.lr",
                NoteId::ForbiddenFile,
                "routes/admin/forbidden.lr",
            ),
        ),
        (
            "routes/api/(v1)/hooks/Route.Server.lr",
            FileKind::RouteServer,
            renamed(
                "routes/api/(v1)/hooks/Route.Server.lr",
                "route.server.lr",
                NoteId::RouteFile,
                "routes/api/(v1)/hooks/route.server.lr",
            ),
        ),
    ];
    for (path, kind, error) in cases {
        assert_eq!(classify(path), (kind, vec![error]), "{path}");
    }
}

/// The project's own files in another letter case aren't routes: the error names what they
/// aren't the file of. At the root they're in their folder, so it's the one error.
#[test]
fn a_project_files_name_in_another_letter_case_names_what_it_isnt() {
    assert_eq!(
        classify("Tokens.lr"),
        (
            FileKind::Tokens,
            vec![renamed(
                "Tokens.lr",
                "tokens.lr",
                NoteId::TokensFile,
                "tokens.lr"
            )]
        )
    );
    assert_eq!(
        classify("App.Config.lr"),
        (
            FileKind::Config,
            vec![renamed(
                "App.Config.lr",
                "app.config.lr",
                NoteId::ConfigFile,
                "app.config.lr"
            )]
        )
    );
}

/// An ending or the `.lr` extension in another letter case is one rename, and an ending and the
/// extension both wrong are one rename too.
#[test]
fn an_ending_or_the_extension_in_another_letter_case_is_one_rename() {
    let cases = [
        (
            "components/todo.Component.lr",
            FileKind::Component,
            renamed(
                "components/todo.Component.lr",
                "todo.component.lr",
                NoteId::ComponentFile,
                "components/todo.component.lr",
            ),
        ),
        (
            "lib/todos.SERVER.lr",
            FileKind::Server,
            renamed(
                "lib/todos.SERVER.lr",
                "todos.server.lr",
                NoteId::ServerFile,
                "lib/todos.server.lr",
            ),
        ),
        (
            "lib/todo.LR",
            FileKind::Ordinary,
            renamed("lib/todo.LR", "todo.lr", NoteId::LarosFile, "lib/todo.lr"),
        ),
        (
            "components/card.Component.LR",
            FileKind::Component,
            renamed(
                "components/card.Component.LR",
                "card.component.lr",
                NoteId::ComponentFile,
                "components/card.component.lr",
            ),
        ),
        (
            "routes/Page.LR",
            FileKind::Page,
            renamed(
                "routes/Page.LR",
                "page.lr",
                NoteId::PageFile,
                "routes/page.lr",
            ),
        ),
    ];
    for (path, kind, error) in cases {
        assert_eq!(classify(path), (kind, vec![error]), "{path}");
    }
}

/// File kinds, the folder rules, 1. `routes/` is the root's, so a `routes/` folder anywhere else doesn't
/// count.
#[test]
fn a_routes_file_outside_routes_names_where_its_kind_lives() {
    let not_found = "not-found.lr";
    let (forbidden, route) = ("forbidden.lr", "route.server.lr");
    let cases: [(&str, FileKind, Message); 5] = [
        (
            "lib/page.lr",
            FileKind::Page,
            F014::Page { file: "page.lr" }.into(),
        ),
        (
            "lib/layout.lr",
            FileKind::Layout,
            F014::Layout { file: "layout.lr" }.into(),
        ),
        (
            "lib/not-found.lr",
            FileKind::NotFound,
            F014::NotFound { file: not_found }.into(),
        ),
        (
            "forbidden.lr",
            FileKind::Forbidden,
            F014::Forbidden { file: forbidden }.into(),
        ),
        (
            "lib/routes/route.server.lr",
            FileKind::RouteServer,
            F014::Route { file: route }.into(),
        ),
    ];
    for (path, kind, message) in cases {
        assert_eq!(classify(path), (kind, vec![shown(message, None)]), "{path}");
    }
}

/// A routes file in another letter case outside `routes/` is both errors: its name, and its
/// folder.
#[test]
fn a_misplaced_routes_file_in_another_letter_case_is_both_errors() {
    assert_eq!(
        classify("lib/Page.lr"),
        (
            FileKind::Page,
            vec![
                renamed("lib/Page.lr", "page.lr", NoteId::PageFile, "lib/page.lr"),
                shown(F014::Page { file: "Page.lr" }, None),
            ]
        )
    );
}

/// File kinds, the folder rules, 2: `tokens.lr` and `app.config.lr` anywhere but the project
/// root.
#[test]
fn the_project_files_live_at_the_root() {
    let (tokens, config) = ("tokens.lr", "app.config.lr");
    let cases: [(&str, FileKind, Message); 3] = [
        (
            "sub/tokens.lr",
            FileKind::Tokens,
            F015::Tokens { file: tokens }.into(),
        ),
        (
            "routes/tokens.lr",
            FileKind::Tokens,
            F015::Tokens { file: tokens }.into(),
        ),
        (
            "sub/app.config.lr",
            FileKind::Config,
            F015::Config { file: config }.into(),
        ),
    ];
    for (path, kind, message) in cases {
        assert_eq!(classify(path), (kind, vec![shown(message, None)]), "{path}");
    }
}

/// File kinds, the folder rules, 3: "`db/` holds only database files and their tests". One with a kind's
/// ending can go by the name without it, and one with a kind's whole name by no name that's sure. A folder
/// inside `db/` has none either.
#[test]
fn db_holds_only_database_files_and_their_tests() {
    let with_an_ending = |file| F052::Ending {
        file,
        right: "todos.lr",
    };
    let cases = [
        (
            "db/todos.server.lr",
            FileKind::Server,
            shown(with_an_ending("todos.server.lr"), Some("db/todos.lr")),
        ),
        (
            "db/todos.component.lr",
            FileKind::Component,
            shown(with_an_ending("todos.component.lr"), Some("db/todos.lr")),
        ),
        (
            "db/my-orders.component.lr",
            FileKind::Component,
            shown(
                F052::Ending {
                    file: "my-orders.component.lr",
                    right: "myOrders.lr",
                },
                Some("db/myOrders.lr"),
            ),
        ),
        (
            "db/page.lr",
            FileKind::Page,
            shown(F052::WholeName { file: "page.lr" }, None),
        ),
        ("db/sub/todos.lr", FileKind::Database, shown(F016 {}, None)),
    ];
    for (path, kind, error) in cases {
        assert_eq!(classify(path), (kind, vec![error]), "{path}");
    }
}

/// File kinds, the folder rules, 4: `static/` serves its files as they are, so every visitor could read
/// the code. Under `static/` that's the one error: no
/// folder rule of `routes/` or the root applies there, and a dot-folder holds files like any.
#[test]
fn a_laros_file_under_static_would_publish_its_code() {
    for (path, kind) in [
        ("static/seed.server.lr", FileKind::Server),
        ("static/page.lr", FileKind::Page),
        ("static/tokens.lr", FileKind::Tokens),
        ("static/.well-known/x.lr", FileKind::Ordinary),
    ] {
        assert_eq!(classify(path), (kind, vec![shown(F019 {}, None)]), "{path}");
    }
}

/// Names with characters of several bytes are compared and renamed without splitting one.
#[test]
fn names_with_multi_byte_characters_are_classified_and_renamed_whole() {
    assert_eq!(classify("docs/a\u{1F600}"), (FileKind::Ignored, vec![]));
    assert_eq!(
        classify("a\u{1F600}123456789.lr"),
        (FileKind::Ordinary, vec![])
    );
    assert_eq!(
        classify("lib/caf\u{00E9}\u{1F600}.LR"),
        (
            FileKind::Ordinary,
            vec![renamed(
                "lib/caf\u{00E9}\u{1F600}.LR",
                "caf\u{00E9}\u{1F600}.lr",
                NoteId::LarosFile,
                "lib/caf\u{00E9}\u{1F600}.lr",
            )]
        )
    );
    // A whole name's letters past ASCII are never folded: `pagé.lr` is an ordinary file.
    assert_eq!(
        classify("routes/pag\u{00E9}.lr"),
        (FileKind::Ordinary, vec![])
    );
}
