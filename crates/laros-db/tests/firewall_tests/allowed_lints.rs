//! Which attributes count as `@allow(lint, "reason")`, on a declaration, a variable and an inner function, and
//! that none of them hides an error: only a lint's warning can be allowed.

use laros_base::Idx;
use laros_db::{
    ItemId, LarosDb, body, file_diagnostics, file_items, placed_diagnostics,
    project_and_route_diagnostics, signature_body, suppress_allowed,
};
use laros_diagnostics::{
    Anchor, BodyNode, BodyPart, BodyRef, Code, CommandKind, Diagnostic, ItemPart, messages::H002,
};
use laros_hir::Stmt;

use crate::fp;

#[test]
fn allow_attr_matching_covers_all_positive_and_negative_shapes_across_item_value_and_function() {
    let mut db = LarosDb::new();
    let path = fp("lib/allows.lr");
    let src = concat!(
        "@allow(useAltText, \"decorative icon\")\n",
        "function number validItem() {\n",
        "  @allow(useAltText, \"decorative value\")\n",
        "  number valOk = 1\n",
        "  @allow(useAltText, \"decorative helper\")\n",
        "  function number fnOk() { return valOk }\n",
        "  @allow(otherLint, \"wrong lint\")\n",
        "  number badLint = 2\n",
        "  @allow(useAltText, \"\")\n",
        "  number badEmpty = 3\n",
        "  @allow(useAltText, \"   \")\n",
        "  number badSpaces = 4\n",
        "  @allow(useAltText, \"for @{valOk}\")\n",
        "  number badInterp = 5\n",
        "  @allow(useAltText)\n",
        "  number badMissing = 6\n",
        "  @allow(useAltText, \"reason\", valOk)\n",
        "  number badExtra = 7\n",
        "  @allow(lint: useAltText, reason: \"named\")\n",
        "  number badNamed = 8\n",
        "  return fnOk() + badLint + badEmpty + badSpaces + badInterp + badMissing + badExtra + badNamed\n",
        "}\n",
        "@allow(otherLint, \"wrong lint\")\n",
        "function number wrongLintItem() { return 1 }\n",
        "@allow(useAltText, \"\")\n",
        "function number emptyReasonItem() { return 1 }\n",
        "@allow(useAltText, \"   \")\n",
        "function number whitespaceReasonItem() { return 1 }\n",
        "@allow(useAltText)\n",
        "function number missingReasonItem() { return 1 }\n",
        "@allow(useAltText, \"reason\", 1)\n",
        "function number extraArgItem() { return 1 }\n",
        "@allow(lint: useAltText, reason: \"named\")\n",
        "function number namedArgsItem() { return 1 }\n",
    );

    let sf = db.set_file(path, src);
    let lf = sf.laros(&db).expect("Laros file");
    let items = file_items(&db, lf);

    // 1. Top-level item `@allow` positive and negative checks on `signature_body`.
    let item_results: Vec<(&str, bool)> = items
        .items
        .iter()
        .map(|item| {
            let sig = signature_body(&db, ItemId::new(&db, item.key.clone()));
            (
                item.name.as_str(),
                sig.has_allow_attr(&sig.signature_entries.attr_args, "useAltText"),
            )
        })
        .collect();
    assert_eq!(
        item_results,
        [
            ("validItem", true),
            ("wrongLintItem", false),
            ("emptyReasonItem", false),
            ("whitespaceReasonItem", false),
            ("missingReasonItem", false),
            ("extraArgItem", false),
            ("namedArgsItem", false),
        ]
    );

    // 2. Statement-level `@allow` positive and negative checks (`Stmt::Value` & `Stmt::Function`).
    let valid_item_key = items.items[0].key.clone();
    let b = body(&db, ItemId::new(&db, valid_item_key.clone()));
    let stmt_results: Vec<(&str, bool)> = b.blocks[b.root]
        .stmts
        .iter()
        .filter_map(|&stmt_id| {
            let label = if let Stmt::Value { local, .. } = &b.stmts[stmt_id] {
                b.locals[*local].name.as_str()
            } else if let Stmt::Function(ib) = &b.stmts[stmt_id] {
                b.inner[*ib].name.as_ref().unwrap().as_str()
            } else {
                return None;
            };
            Some((label, b.stmt_has_allow(stmt_id, "useAltText")))
        })
        .collect();
    assert_eq!(
        stmt_results,
        [
            ("valOk", true),
            ("fnOk", true),
            ("badLint", false),
            ("badEmpty", false),
            ("badSpaces", false),
            ("badInterp", false),
            ("badMissing", false),
            ("badExtra", false),
            ("badNamed", false),
        ]
    );

    // Out-of-bounds StmtId returns false cleanly without panicking.
    assert!(!b.stmt_has_allow(Idx::from_raw(999), "useAltText"));

    // 3. `laros_db::suppress_allowed` never suppresses `Severity::Error` diagnostics (even with
    //    matching `@allow(useAltText, "...")` and `allow_on: Some(...)`), never suppresses when
    //    `allow_on: None`, and handles out-of-bounds `BodyNode::Stmt(999)` without panicking.
    let item_anchor = Anchor::Item {
        item: valid_item_key.clone(),
        part: ItemPart::Name,
    };
    let val_stmt_id = b.blocks[b.root].stmts[0];
    let fn_stmt_id = b.blocks[b.root].stmts[1];
    let body_ref = BodyRef {
        item: valid_item_key,
        part: BodyPart::Block,
    };
    let mut diags = vec![
        Diagnostic::new(H002 {}, item_anchor.clone()).with_allow_on(item_anchor.clone()),
        Diagnostic::new(H002 {}, item_anchor.clone()).with_allow_on(Anchor::Body {
            body: body_ref.clone(),
            node: BodyNode::Stmt(val_stmt_id.into_raw()),
        }),
        Diagnostic::new(H002 {}, item_anchor.clone()).with_allow_on(Anchor::Body {
            body: body_ref.clone(),
            node: BodyNode::Stmt(fn_stmt_id.into_raw()),
        }),
        Diagnostic::new(H002 {}, item_anchor.clone()),
        Diagnostic::new(H002 {}, item_anchor).with_allow_on(Anchor::Body {
            body: body_ref,
            node: BodyNode::Stmt(999),
        }),
    ];
    let before_len = diags.len();
    suppress_allowed(&db, &mut diags);
    assert_eq!(diags.len(), before_len);
}

#[test]
fn two_tier_diagnostics_and_allow_never_suppress_error_severity_diagnostics() {
    let mut db = LarosDb::new();
    let clean_path = fp("lib/clean.lr");
    let err_path = fp("lib/errored.lr");

    let clean_sf = db.set_file(
        clean_path,
        "@allow(missingOwner, \"only the webhook calls it\")\nfunction number ok() { return 1 }\n",
    );
    let err_sf = db.set_file(
        err_path.clone(),
        concat!(
            "@allow(missingOwner, \"reason\")\n",
            "function number a() { return missingOne() }\n",
            "@allow(missingOwner, \"\")\n",
            "function number b() { return missingTwo() }\n",
            "@allow(unusedSelector, \"reason\")\n",
            "function number c() { return missingThree() }\n",
        ),
    );

    assert_eq!(
        file_diagnostics(&db, clean_sf.laros(&db).expect("Laros file")).as_ref(),
        &[]
    );
    assert_eq!(project_and_route_diagnostics(&db).as_ref(), &[]);

    let file_diags = file_diagnostics(&db, err_sf.laros(&db).expect("Laros file"));
    let file_codes: Vec<Code> = file_diags.iter().map(|d| d.code()).collect();
    // An `@allow` with an empty reason has an error of its own.
    assert_eq!(file_codes, [Code::F007, Code::F007, Code::F007, Code::T015]);

    let placed = placed_diagnostics(&db, CommandKind::Check);
    let placed_codes: Vec<Code> = placed.iter().map(|d| d.code).collect();
    assert_eq!(
        placed_codes,
        [Code::F007, Code::T015, Code::F007, Code::F007]
    );
    for diag in &placed {
        assert_eq!(diag.file.as_ref(), Some(&err_path));
    }
}
