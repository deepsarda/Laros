//! Exhaustive tests for `classify_file_kind`: all file kinds, folder rules,
//! wrong-case renames, coalesced renames, and non-ASCII filename safety.

use laros_diagnostics::{Anchor, Arg, Change, Code, Diagnostic, Edit};
use laros_hir::{FileKind, classify_file_kind};

use crate::{fp, render_diag_fix, render_diag_message};

fn expected_f001(path: &str, msg: &str, fix: &str, rename_to: Option<&str>) -> Diagnostic {
    let f = fp(path);
    let mut diag = Diagnostic::new(
        Code::F001,
        Anchor::File(f.clone()),
        [Arg::Text(msg.into()), Arg::Text(fix.into())],
    );
    if let Some(to) = rename_to {
        diag = diag.with_edit(Edit {
            changes: vec![Change::Rename {
                file: f,
                to: fp(to),
            }]
            .into(),
            safe: true,
        });
    }
    diag
}

#[test]
fn file_kind_classifies_all_kinds_folders_and_wrong_case_renames() {
    let valid_cases = [
        ("routes/page.lr", FileKind::Page),
        ("routes/shop/page.lr", FileKind::Page),
        ("routes/db/page.lr", FileKind::Page),
        ("routes/layout.lr", FileKind::Layout),
        ("routes/not-found.lr", FileKind::NotFound),
        ("routes/forbidden.lr", FileKind::Forbidden),
        (
            "routes/.well-known/webfinger/route.server.lr",
            FileKind::RouteServer,
        ),
        ("lib/todos.server.lr", FileKind::Server),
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
        ("node_modules/pkg/foo.lr", FileKind::Ignored),
        (".laros/generated.lr", FileKind::Ignored),
    ];

    for (path_str, expected_kind) in valid_cases {
        let res = classify_file_kind(&fp(path_str));
        assert_eq!(res.kind, expected_kind, "path `{path_str}`");
        assert_eq!(
            res.diagnostics,
            vec![],
            "path `{path_str}` had unexpected diagnostics"
        );
    }

    // Wrong-case whole name: `routes/about/Page.lr` -> F001 + safe Rename to `routes/about/page.lr`.
    let bad_page = classify_file_kind(&fp("routes/about/Page.lr"));
    assert_eq!(bad_page.kind, FileKind::Page);
    assert_eq!(
        bad_page.diagnostics,
        vec![expected_f001(
            "routes/about/Page.lr",
            "routes/about/Page.lr is named like page.lr in another letter case",
            "Rename it to page.lr. laros fix renames it.",
            Some("routes/about/page.lr"),
        )]
    );
    assert_eq!(
        render_diag_message(bad_page.diagnostics[0].code, &bad_page.diagnostics[0].args),
        "routes/about/Page.lr is named like page.lr in another letter case"
    );
    assert_eq!(
        render_diag_fix(bad_page.diagnostics[0].code, &bad_page.diagnostics[0].args),
        "Rename it to page.lr. laros fix renames it."
    );

    // Wrong-case extension: `lib/todo.LR` -> F001 + safe Rename to `lib/todo.lr`.
    let bad_ext = classify_file_kind(&fp("lib/todo.LR"));
    assert_eq!(bad_ext.kind, FileKind::Ordinary);
    assert_eq!(
        bad_ext.diagnostics,
        vec![expected_f001(
            "lib/todo.LR",
            "lib/todo.LR uses the extension in another letter case instead of `.lr`",
            "Rename it to todo.lr. laros fix renames it.",
            Some("lib/todo.lr"),
        )]
    );

    // Wrong-case ending: `components/todo.Component.lr` -> F001 + safe Rename.
    let bad_ending = classify_file_kind(&fp("components/todo.Component.lr"));
    assert_eq!(bad_ending.kind, FileKind::Component);
    assert_eq!(
        bad_ending.diagnostics,
        vec![expected_f001(
            "components/todo.Component.lr",
            "components/todo.Component.lr uses the ending `.component.lr` in another letter case",
            "Rename it to todo.component.lr. laros fix renames it.",
            Some("components/todo.component.lr"),
        )]
    );

    // Wrong-folder violations -> exact F001 with NO rename edit.
    let wrong_folder_cases = [
        (
            "lib/page.lr",
            FileKind::Page,
            "page.lr belongs under routes/, not at lib/page.lr",
            "Move lib/page.lr under routes/, or rename it.",
        ),
        (
            "sub/tokens.lr",
            FileKind::Tokens,
            "tokens.lr belongs at the project root, not at sub/tokens.lr",
            "Move sub/tokens.lr to the project root, or rename it.",
        ),
        (
            "sub/app.config.lr",
            FileKind::Config,
            "app.config.lr belongs at the project root, not at sub/app.config.lr",
            "Move sub/app.config.lr to the project root, or rename it.",
        ),
        (
            "db/todos.server.lr",
            FileKind::Server,
            "db/ holds only database files and their tests, and db/todos.server.lr ends with `.server.lr`",
            "Rename it to db/todos.lr, or move it out of db/.",
        ),
        (
            "db/sub/todos.lr",
            FileKind::Database,
            "db/ holds only database files and their tests, and db/sub/todos.lr is in a subfolder",
            "Move it directly into db/ as `db/<name>.lr`, or move it out of db/.",
        ),
        (
            "db/page.lr",
            FileKind::Page,
            "db/ holds only database files and their tests, and db/page.lr has a reserved file name",
            "Move it out of db/, or rename it.",
        ),
        (
            "static/seed.server.lr",
            FileKind::Server,
            "static/ serves its files as they are, so static/seed.server.lr would publish its code",
            "Move it out of static/, or give it an ending like .txt if it's meant to be served as text.",
        ),
    ];

    for (bad_path, expected_kind, expected_msg, expected_fix) in wrong_folder_cases {
        let res = classify_file_kind(&fp(bad_path));
        assert_eq!(res.kind, expected_kind, "path `{bad_path}`");
        assert_eq!(
            res.diagnostics,
            vec![expected_f001(bad_path, expected_msg, expected_fix, None)],
            "path `{bad_path}`"
        );
    }
}

#[test]
fn file_kind_handles_non_ascii_filenames_without_utf8_panic() {
    // Multi-byte UTF-8 file without `.lr` extension -> Ignored with 0 diagnostics.
    let no_ext = classify_file_kind(&fp("docs/a\u{1F600}"));
    assert_eq!(no_ext.kind, FileKind::Ignored);
    assert_eq!(no_ext.diagnostics, vec![]);

    // Multi-byte UTF-8 `.lr` filename whose byte length exceeds ending lengths -> Ordinary with 0 diagnostics.
    let emoji_lr = classify_file_kind(&fp("a\u{1F600}123456789.lr"));
    assert_eq!(emoji_lr.kind, FileKind::Ordinary);
    assert_eq!(emoji_lr.diagnostics, vec![]);

    // Multi-byte UTF-8 with wrong-case `.LR` extension -> Ordinary + safe rename preserving UTF-8 stem.
    let emoji_bad_ext = classify_file_kind(&fp("lib/caf\u{00E9}\u{1F600}.LR"));
    assert_eq!(emoji_bad_ext.kind, FileKind::Ordinary);
    assert_eq!(
        emoji_bad_ext.diagnostics,
        vec![expected_f001(
            "lib/caf\u{00E9}\u{1F600}.LR",
            "lib/caf\u{00E9}\u{1F600}.LR uses the extension in another letter case instead of `.lr`",
            "Rename it to caf\u{00E9}\u{1F600}.lr. laros fix renames it.",
            Some("lib/caf\u{00E9}\u{1F600}.lr"),
        )]
    );
}

#[test]
fn file_kind_coalesces_wrong_case_whole_name_and_extension_into_single_rename() {
    let res = classify_file_kind(&fp("routes/Page.LR"));
    assert_eq!(res.kind, FileKind::Page);
    assert_eq!(
        res.diagnostics,
        vec![expected_f001(
            "routes/Page.LR",
            "routes/Page.LR is named like page.lr in another letter case",
            "Rename it to page.lr. laros fix renames it.",
            Some("routes/page.lr"),
        )]
    );

    // Same coalescing for wrong-case ending + extension: `components/card.Component.LR`.
    let res_ending = classify_file_kind(&fp("components/card.Component.LR"));
    assert_eq!(res_ending.kind, FileKind::Component);
    assert_eq!(
        res_ending.diagnostics,
        vec![expected_f001(
            "components/card.Component.LR",
            "components/card.Component.LR uses the ending `.component.lr` in another letter case",
            "Rename it to card.component.lr. laros fix renames it.",
            Some("components/card.component.lr"),
        )]
    );
}
