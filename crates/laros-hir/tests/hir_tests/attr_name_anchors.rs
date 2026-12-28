//! Exact source-range anchoring for `BodyNode::AttrName` across plain, prefixed (`on:`, `class:`,
//! `style:`), boolean/bare, multi-attribute, zero-attribute, and multi-byte UTF-8 elements, plus
//! Salsa comment-shift backdating.

use laros_base::Name;
use laros_diagnostics::BodyNode;
use laros_hir::{AttrPrefix, BodyOwner, lower_item_tree};
use laros_syntax::parse_file;

use crate::alone::lower_body_alone;
use crate::fp;

#[test]
fn attr_name_anchors_resolve_exact_ranges_for_plain_prefixed_boolean_utf8_and_empty_elements() {
    let path = fp("components/panel.component.lr");
    let src = concat!(
        "component Panel(boolean isOpen, string accent, void save()) {\n",
        "  <button type=\"button\" disabled class:open=@{isOpen} style:color=@{accent} title=\"café\" on:click=@{() => save()}>\n",
        "    <input checked name=\"title\" />\n",
        "    <span>plain</span>\n",
        "  </button>\n",
        "}\n",
    );

    let parsed = parse_file(&path, src);
    assert_eq!(parsed.errors(), &[]);
    let root = parsed.syntax();
    let (tree, smap) = lower_item_tree(&path, &root);
    let decl = smap.item_ptr(&tree.items[0].key).unwrap().to_node(&root);
    let owner = BodyOwner::cast(decl).expect("component declaration");
    let (body, bmap) = lower_body_alone(&owner);
    assert_eq!(body.diagnostics, vec![]);

    let find_el = |tag: &str| {
        body.elements
            .iter()
            .find(|(_, el)| el.tag == Name::new(tag))
            .map(|(id, _)| id)
            .unwrap_or_else(|| panic!("missing <{tag}>"))
    };
    let button_id = find_el("button");
    let input_id = find_el("input");
    let span_id = find_el("span");

    let button = &body.elements[button_id];
    assert_eq!(
        button
            .attrs
            .iter()
            .map(|a| (a.prefix, a.name.as_str()))
            .collect::<Vec<_>>(),
        [
            (AttrPrefix::Plain, "type"),
            (AttrPrefix::Plain, "disabled"),
            (AttrPrefix::Class, "open"),
            (AttrPrefix::Style, "color"),
            (AttrPrefix::Plain, "title"),
            (AttrPrefix::On, "click"),
        ]
    );

    let button_texts: Vec<(&str, usize, usize)> = (0..button.attrs.len() as u32)
        .map(|attr| {
            let range = bmap
                .node_range(
                    &root,
                    BodyNode::AttrName {
                        element: button_id.into_raw(),
                        attr,
                    },
                )
                .expect("recorded attribute name range");
            let start: usize = range.start().into();
            let end: usize = range.end().into();
            (&src[start..end], start, end)
        })
        .collect();

    assert_eq!(
        button_texts,
        [
            (
                "type",
                src.find("type=").unwrap(),
                src.find("type=").unwrap() + 4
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
                "style:color",
                src.find("style:color").unwrap(),
                src.find("style:color").unwrap() + 11,
            ),
            (
                "title",
                src.find("title=\"café\"").unwrap(),
                src.find("title=\"café\"").unwrap() + 5,
            ),
            (
                "on:click",
                src.find("on:click").unwrap(),
                src.find("on:click").unwrap() + 8,
            ),
        ]
    );

    let input = &body.elements[input_id];
    assert_eq!(
        input
            .attrs
            .iter()
            .map(|a| (a.prefix, a.name.as_str()))
            .collect::<Vec<_>>(),
        [(AttrPrefix::Plain, "checked"), (AttrPrefix::Plain, "name")]
    );
    let input_texts: Vec<&str> = (0..input.attrs.len() as u32)
        .map(|attr| {
            let range = bmap
                .node_range(
                    &root,
                    BodyNode::AttrName {
                        element: input_id.into_raw(),
                        attr,
                    },
                )
                .expect("recorded input attr name range");
            &src[usize::from(range.start())..usize::from(range.end())]
        })
        .collect();
    assert_eq!(input_texts, ["checked", "name"]);

    // Zero-attribute element returns None for attr 0 without panicking.
    assert!(body.elements[span_id].attrs.is_empty());
    assert_eq!(
        bmap.node_range(
            &root,
            BodyNode::AttrName {
                element: span_id.into_raw(),
                attr: 0,
            },
        ),
        None
    );

    // Out-of-bounds attribute or element indices return None cleanly.
    assert_eq!(
        bmap.node_range(
            &root,
            BodyNode::AttrName {
                element: button_id.into_raw(),
                attr: button.attrs.len() as u32,
            },
        ),
        None
    );
    assert_eq!(
        bmap.node_range(
            &root,
            BodyNode::AttrName {
                element: 999,
                attr: 0,
            },
        ),
        None
    );

    // Adding a comment above the element leaves `Body` identical while shifting every `AttrName`.
    let comment = "  <!-- shifted down -->\n";
    let shifted_src = src.replace("  <button", &format!("{comment}  <button"));
    let shifted_parsed = parse_file(&path, &shifted_src);
    assert_eq!(shifted_parsed.errors(), &[]);
    let shifted_root = shifted_parsed.syntax();
    let (shifted_tree, shifted_smap) = lower_item_tree(&path, &shifted_root);
    let shifted_decl = shifted_smap
        .item_ptr(&shifted_tree.items[0].key)
        .unwrap()
        .to_node(&shifted_root);
    let (shifted_body, shifted_bmap) =
        lower_body_alone(&BodyOwner::cast(shifted_decl).expect("component declaration"));

    assert_eq!(body, shifted_body);
    assert_ne!(bmap, shifted_bmap);

    let delta = comment.len();
    for (idx, (_, orig_start, orig_end)) in button_texts.iter().enumerate() {
        let range = shifted_bmap
            .node_range(
                &shifted_root,
                BodyNode::AttrName {
                    element: button_id.into_raw(),
                    attr: idx as u32,
                },
            )
            .expect("shifted attribute name range");
        assert_eq!(usize::from(range.start()), orig_start + delta);
        assert_eq!(usize::from(range.end()), orig_end + delta);
    }
}
