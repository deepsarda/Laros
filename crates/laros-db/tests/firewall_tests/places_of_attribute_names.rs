//! Where the name of each attribute of a tag stands (`BodyNode::AttrName`), plain or with a prefix, with a value
//! or without. A comment above the tag moves the places, and neither `body_resolution` nor `body_kinds` runs again.

use laros_base::Name;
use laros_db::{
    DbLocate, ItemId, LarosDb, body, body_kinds, body_resolution, file_diagnostics, file_items,
};
use laros_diagnostics::{Anchor, BodyNode, BodyPart, BodyRef, Locate};

use crate::{Keys, REPARSE, executed_queries, forget_executed_queries, fp, queries};

#[test]
fn a_comment_above_a_tag_moves_the_places_of_its_attributes_names_and_resolves_nothing_again() {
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
