//! `classify_file_kind`: every kind by its whole name, its folder or its ending, compared in
//! exact letter case, and the errors of a name and a folder (Language specification → Modules →
//! File kinds; Imports, "Letter case counts, on every machine").

use laros_diagnostics::{Anchor, Change, Code, Edit};
use laros_hir::{FileKind, classify_file_kind};

use crate::{fp, render_diag_fix, render_diag_message};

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
            let rename = d.edit.as_ref().map(|edit| match edit {
                Edit {
                    changes,
                    safe: true,
                } => match changes.as_ref() {
                    [Change::Rename { file: from, to }] if *from == file => to.to_string(),
                    other => panic!("{path}: a rename of the file itself, not {other:?}"),
                },
                Edit { safe: false, .. } => panic!("{path}: a rename is a safe edit"),
            });
            (
                d.code,
                render_diag_message(d.code, &d.args),
                render_diag_fix(d.code, &d.args),
                rename,
            )
        })
        .collect();
    (result.kind, shown)
}

fn shown(code: Code, message: &str, fix: &str, rename: Option<&str>) -> Shown {
    (
        code,
        String::from(message),
        String::from(fix),
        rename.map(String::from),
    )
}

/// `F020` for `path`, named like `real` in another letter case, so it isn't `isnt`.
fn renamed(path: &str, real: &str, isnt: &str, to: &str) -> Shown {
    shown(
        Code::F020,
        &format!("{path} is named like {real} in another letter case, so it isn't {isnt}"),
        &format!("Rename it to {real}. laros fix renames it."),
        Some(to),
    )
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
                "the page of /about",
                "routes/about/page.lr",
            ),
        ),
        (
            "routes/Page.lr",
            FileKind::Page,
            renamed(
                "routes/Page.lr",
                "page.lr",
                "the page of /",
                "routes/page.lr",
            ),
        ),
        (
            "routes/(app)/todos/PAGE.lr",
            FileKind::Page,
            renamed(
                "routes/(app)/todos/PAGE.lr",
                "page.lr",
                "the page of /todos",
                "routes/(app)/todos/page.lr",
            ),
        ),
        (
            "routes/(marketing)/Layout.lr",
            FileKind::Layout,
            renamed(
                "routes/(marketing)/Layout.lr",
                "layout.lr",
                "the layout of /",
                "routes/(marketing)/layout.lr",
            ),
        ),
        (
            "routes/blog/Not-Found.lr",
            FileKind::NotFound,
            renamed(
                "routes/blog/Not-Found.lr",
                "not-found.lr",
                "the not-found page of /blog",
                "routes/blog/not-found.lr",
            ),
        ),
        (
            "routes/admin/Forbidden.lr",
            FileKind::Forbidden,
            renamed(
                "routes/admin/Forbidden.lr",
                "forbidden.lr",
                "the forbidden page of /admin",
                "routes/admin/forbidden.lr",
            ),
        ),
        (
            "routes/api/(v1)/hooks/Route.Server.lr",
            FileKind::RouteServer,
            renamed(
                "routes/api/(v1)/hooks/Route.Server.lr",
                "route.server.lr",
                "the server route of /api/hooks",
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
                "the file of the design tokens",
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
                "the file of the project's config",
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
                "a component file",
                "components/todo.component.lr",
            ),
        ),
        (
            "lib/todos.SERVER.lr",
            FileKind::Server,
            renamed(
                "lib/todos.SERVER.lr",
                "todos.server.lr",
                "a server file",
                "lib/todos.server.lr",
            ),
        ),
        (
            "lib/todo.LR",
            FileKind::Ordinary,
            renamed("lib/todo.LR", "todo.lr", "a Laros file", "lib/todo.lr"),
        ),
        (
            "components/card.Component.LR",
            FileKind::Component,
            renamed(
                "components/card.Component.LR",
                "card.component.lr",
                "a component file",
                "components/card.component.lr",
            ),
        ),
        (
            "routes/Page.LR",
            FileKind::Page,
            renamed(
                "routes/Page.LR",
                "page.lr",
                "the page of /",
                "routes/page.lr",
            ),
        ),
    ];
    for (path, kind, error) in cases {
        assert_eq!(classify(path), (kind, vec![error]), "{path}");
    }
}

/// File kinds, the folder rules, 1: "page.lr is the file of a page, and pages live under
/// routes/." / "Move lib/page.lr under routes/, or rename it." `routes/` is the root's, so a
/// `routes/` folder anywhere else doesn't count.
#[test]
fn a_routes_file_outside_routes_names_where_its_kind_lives() {
    let cases = [
        ("lib/page.lr", FileKind::Page, "page.lr", "a page", "pages"),
        (
            "lib/layout.lr",
            FileKind::Layout,
            "layout.lr",
            "a layout",
            "layouts",
        ),
        (
            "lib/not-found.lr",
            FileKind::NotFound,
            "not-found.lr",
            "a not-found page",
            "not-found pages",
        ),
        (
            "forbidden.lr",
            FileKind::Forbidden,
            "forbidden.lr",
            "a forbidden page",
            "forbidden pages",
        ),
        (
            "lib/routes/route.server.lr",
            FileKind::RouteServer,
            "route.server.lr",
            "a server route",
            "server routes",
        ),
    ];
    for (path, kind, name, is, plural) in cases {
        assert_eq!(
            classify(path),
            (
                kind,
                vec![shown(
                    Code::F014,
                    &format!("{name} is the file of {is}, and {plural} live under routes/"),
                    &format!("Move {path} under routes/, or rename it."),
                    None,
                )]
            ),
            "{path}"
        );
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
                renamed(
                    "lib/Page.lr",
                    "page.lr",
                    "the file of a page",
                    "lib/page.lr"
                ),
                shown(
                    Code::F014,
                    "page.lr is the file of a page, and pages live under routes/",
                    "Move lib/Page.lr under routes/, or rename it.",
                    None,
                ),
            ]
        )
    );
}

/// File kinds, the folder rules, 2: `tokens.lr` and `app.config.lr` anywhere but the project
/// root.
#[test]
fn the_project_files_live_at_the_root() {
    let cases = [
        (
            "sub/tokens.lr",
            FileKind::Tokens,
            "tokens.lr",
            "the design tokens",
        ),
        (
            "routes/tokens.lr",
            FileKind::Tokens,
            "tokens.lr",
            "the design tokens",
        ),
        (
            "sub/app.config.lr",
            FileKind::Config,
            "app.config.lr",
            "the project's config",
        ),
    ];
    for (path, kind, name, is) in cases {
        assert_eq!(
            classify(path),
            (
                kind,
                vec![shown(
                    Code::F015,
                    &format!("{name} is the file of {is}, and it lives at the project root"),
                    &format!("Move {path} to the project root, or rename it."),
                    None,
                )]
            ),
            "{path}"
        );
    }
}

/// File kinds, the folder rules, 3: "db/ holds only database files and their tests, and
/// db/todos.server.lr ends like a server file." / "Rename it to db/todos.lr, or move it out of
/// db/." The same for a whole name, and for a file in a folder inside `db/`.
#[test]
fn db_holds_only_database_files_and_their_tests() {
    const DB: &str = "db/ holds only database files and their tests, and";
    let cases = [
        (
            "db/todos.server.lr",
            FileKind::Server,
            shown(
                Code::F018,
                &format!("{DB} db/todos.server.lr ends like a server file"),
                "Rename it to db/todos.lr, or move it out of db/.",
                None,
            ),
        ),
        (
            "db/todos.component.lr",
            FileKind::Component,
            shown(
                Code::F018,
                &format!("{DB} db/todos.component.lr ends like a component file"),
                "Rename it to db/todos.lr, or move it out of db/.",
                None,
            ),
        ),
        (
            "db/page.lr",
            FileKind::Page,
            shown(
                Code::F017,
                &format!("{DB} db/page.lr is the file of a page"),
                "Rename it, or move it out of db/.",
                None,
            ),
        ),
        (
            "db/sub/todos.lr",
            FileKind::Database,
            shown(
                Code::F016,
                &format!("{DB} db/sub/todos.lr is in a folder inside it"),
                "Move it directly into db/, or out of db/.",
                None,
            ),
        ),
    ];
    for (path, kind, error) in cases {
        assert_eq!(classify(path), (kind, vec![error]), "{path}");
    }
}

/// File kinds, the folder rules, 4: "static/ serves its files as they are, so
/// static/seed.server.lr would publish its code." Under `static/` that's the one error: no
/// folder rule of `routes/` or the root applies there, and a dot-folder holds files like any.
#[test]
fn a_laros_file_under_static_would_publish_its_code() {
    for (path, kind) in [
        ("static/seed.server.lr", FileKind::Server),
        ("static/page.lr", FileKind::Page),
        ("static/tokens.lr", FileKind::Tokens),
        ("static/.well-known/x.lr", FileKind::Ordinary),
    ] {
        assert_eq!(
            classify(path),
            (
                kind,
                vec![shown(
                    Code::F019,
                    &format!(
                        "static/ serves its files as they are, so {path} would publish its code"
                    ),
                    "Move it out of static/, or give it an ending like .txt if it's meant to be served as text.",
                    None,
                )]
            ),
            "{path}"
        );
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
                "a Laros file",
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
