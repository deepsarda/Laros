//! Milestone 2.0 `laros-db` tests:
//! - `DbLocate` resolution for `BodyNode::AttrName` (plain, prefixed, boolean, multiple) with
//!   full Salsa firewall assertions proving comment edits backdate `body_resolution` and
//!   `body_kinds` while shifting `AttrName` ranges.
//! - `@allow(lint, "reason")` positive and negative suppression rules across `Anchor::Item`,
//!   `Stmt::Value`, and `Stmt::Function` (via `Body::has_allow_attr` / `Body::stmt_has_allow`
//!   and `laros_db::suppress_allowed`), plus two-tier diagnostic queries (`file_diagnostics`,
//!   `project_and_route_diagnostics`, `placed_diagnostics`).
//! - `Shown` chain rendering for diagnostics carrying non-empty `via` links.

use laros_base::{Idx, Name};
use laros_db::{
    DbLocate, ItemId, LarosDb, body, body_kinds, body_resolution, file_diagnostics, file_items,
    placed_diagnostics, project_and_route_diagnostics, signature_body, suppress_allowed,
};
use laros_diagnostics::{
    Anchor, Arg, BodyNode, BodyPart, BodyRef, Code, CommandKind, Diagnostic, ItemPart, Link,
    Locate,
    messages::{F007, H002},
};
use laros_hir::Stmt;

use crate::{
    Keys, REPARSE, ShownLink, executed_queries, forget_executed_queries, fp, queries, shown,
};

#[test]
fn db_locate_resolves_attr_name_anchors_and_comment_edit_backdates_resolution_and_body_kinds() {
    let path_str = "components/card.component.lr";
    let path = fp(path_str);
    let src = concat!(
        "component Card(boolean active, void save()) {\n",
        "  <button class=\"btn\" disabled class:open=@{active} on:click=@{() => save()}>Go</button>\n",
        "}\n",
    );

    let mut db = LarosDb::with_event_logging();
    let sf = db.set_file(path.clone(), src);
    let lf = sf.laros(&db).expect("Laros file");
    let item_key = file_items(&db, lf).items[0].key.clone();
    let item_id = ItemId::new(&db, item_key.clone());

    // Warm body, body_resolution, body_kinds, and file_diagnostics.
    let b = body(&db, item_id);
    assert_eq!(body_resolution(&db, item_id).diagnostics, vec![]);
    let kinds_before = body_kinds(&db, item_id);
    assert_eq!(file_diagnostics(&db, lf).as_ref(), &[]);

    let button_id = b
        .elements
        .iter()
        .find(|(_, el)| el.tag == Name::new("button"))
        .map(|(id, _)| id)
        .expect("button element");

    let locate = DbLocate::new(&db);
    let body_ref = BodyRef {
        item: item_key.clone(),
        part: BodyPart::Block,
    };

    let resolved: Vec<(&str, usize, usize)> = (0..4u32)
        .map(|attr| {
            let anchor = Anchor::Body {
                body: body_ref.clone(),
                node: BodyNode::AttrName {
                    element: button_id.into_raw(),
                    attr,
                },
            };
            let range = locate.range(&anchor).expect("attr name range");
            let start: usize = range.start().into();
            let end: usize = range.end().into();
            (&src[start..end], start, end)
        })
        .collect();

    assert_eq!(
        resolved,
        [
            (
                "class",
                src.find("class=").unwrap(),
                src.find("class=").unwrap() + 5
            ),
            (
                "disabled",
                src.find("disabled").unwrap(),
                src.find("disabled").unwrap() + 8,
            ),
            (
                "class:open",
                src.find("class:open").unwrap(),
                src.find("class:open").unwrap() + 10,
            ),
            (
                "on:click",
                src.find("on:click").unwrap(),
                src.find("on:click").unwrap() + 8,
            ),
        ]
    );

    // Out-of-bounds attribute index locates nowhere without panicking.
    let oob = Anchor::Body {
        body: body_ref.clone(),
        node: BodyNode::AttrName {
            element: button_id.into_raw(),
            attr: 4,
        },
    };
    assert_eq!(locate.range(&oob), None);

    // Record exact Salsa queries after inserting a comment above `<button>`:
    // `body_resolution` and `body_kinds` MUST backdate and NOT re-execute!
    let keys = Keys::files(&db, &[path_str]).items(&db, path_str);
    forget_executed_queries(&db);

    let comment = "  <!-- button -->\n";
    let shifted = src.replace("  <button", &format!("{comment}  <button"));
    db.set_file(path, shifted.as_str());

    let item_id_after = ItemId::new(&db, item_key);
    let b_after = body(&db, item_id_after);
    assert_eq!(b, b_after);
    assert_eq!(body_resolution(&db, item_id_after).diagnostics, vec![]);
    assert_eq!(body_kinds(&db, item_id_after), kinds_before);
    assert_eq!(file_diagnostics(&db, lf).as_ref(), &[]);

    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[
            (path_str, REPARSE),
            (path_str, &["validate", "file_item_source_map"]),
            (
                "Card",
                &["lowered_body_pair", "body", "lowered_signature_body_pair",],
            ),
        ])
    );

    let locate_after = DbLocate::new(&db);
    for (idx, (_, orig_start, orig_end)) in resolved.iter().enumerate() {
        let anchor = Anchor::Body {
            body: body_ref.clone(),
            node: BodyNode::AttrName {
                element: button_id.into_raw(),
                attr: idx as u32,
            },
        };
        let range = locate_after
            .range(&anchor)
            .expect("shifted attr name range");
        assert_eq!(usize::from(range.start()), orig_start + comment.len());
        assert_eq!(usize::from(range.end()), orig_end + comment.len());
    }
}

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
        "@allow(useAltText, \"decorative icon\")\nfunction number ok() { return 1 }\n",
    );
    let err_sf = db.set_file(
        err_path.clone(),
        concat!(
            "@allow(useAltText, \"reason\")\n",
            "function number a() { return missingOne() }\n",
            "@allow(useAltText, \"\")\n",
            "function number b() { return missingTwo() }\n",
            "@allow(otherLint, \"reason\")\n",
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
    assert_eq!(file_codes, [Code::F007, Code::F007, Code::F007]);

    let placed = placed_diagnostics(&db, CommandKind::Check);
    assert_eq!(placed.len(), 3);
    for diag in &placed {
        assert_eq!(diag.code, Code::F007);
        assert_eq!(diag.file.as_ref(), Some(&err_path));
    }
}

#[test]
fn shown_places_full_via_chains_without_panicking() {
    let mut db = LarosDb::new();
    let path = fp("lib/chain.lr");
    let src = "function number first() { return missing() }\n";
    let sf = db.set_file(path, src);
    let lf = sf.laros(&db).expect("Laros file");
    let item = &file_items(&db, lf).items[0];

    let anchor = Anchor::Item {
        item: item.key.clone(),
        part: ItemPart::Name,
    };
    let diag =
        Diagnostic::new(F007::Function { name: "missing" }, anchor.clone()).with_chain([Link {
            at: anchor,
            note: Arg::Text(Box::from("via first")),
        }]);

    let rendered = shown(&db, &[diag]);
    assert_eq!(rendered.len(), 1);
    let name_start = src.find("first").unwrap() as u32;
    let name_range = name_start..name_start + 5;
    assert_eq!(
        rendered[0].chain,
        vec![ShownLink {
            at: (String::from("lib/chain.lr"), Some(name_range)),
            text: Some(String::from("first")),
            note: String::from("via first"),
        }]
    );
}
