//! Which `impl` blocks `impls_of` finds for a type: those in the type's own file, in the order of the text.

use laros_base::Name;
use laros_db::{ItemId, TypeDefKeyId, impls_of, signature};
use laros_types::{ImplBlockInfo, ImplMethodInfo, ImplsOf, ItemSignatureKind, TypeDefId};

use crate::{impl_keys, item_key_by_name, make_db, std_id};

#[test]
fn impls_of_collects_inherent_and_interface_impls_strictly_in_types_own_file() {
    let a_src = concat!(
        "interface Labeled { function string label() }\n",
        "record Item { string name; number rank }\n",
        "impl Item {\n",
        "  function string upper() { return self.name.toUpperCase() }\n",
        "}\n",
        "impl Labeled for Item {\n",
        "  function string label() { return self.name }\n",
        "}\n",
        "impl Comparable for Item {\n",
        "  function number compare(Item other) { return self.rank - other.rank }\n",
        "}\n",
    );
    // An illegal cross-file impl in lib/b.lr must NOT appear in `impls_of(Item)`.
    let b_src = concat!(
        "import { Item } from \"./a\"\n",
        "impl Item {\n",
        "  function string remote() { return self.name }\n",
        "}\n",
    );
    let db = make_db(&[("lib/a.lr", a_src), ("lib/b.lr", b_src)]);

    let item_key = item_key_by_name(&db, "lib/a.lr", "Item");
    let labeled_def = TypeDefId::Item(item_key_by_name(&db, "lib/a.lr", "Labeled"));
    let comparable_def = TypeDefId::Std(std_id("Comparable"));
    let a_impls = impl_keys(&db, "lib/a.lr");
    assert_eq!(a_impls.len(), 3);

    let labeled_impl_label_key =
        laros_db::file_items(&db, db.laros_file(&crate::fp("lib/a.lr")).unwrap())
            .all_items()
            .find(|i| {
                i.name.as_str() == "label"
                    && matches!(i.key.container, Some(laros_base::Container::Impl(_)))
            })
            .expect("impl label method")
            .key
            .clone();

    let collected = impls_of(&db, TypeDefKeyId::new(&db, TypeDefId::Item(item_key)));
    let inherent_block = ImplBlockInfo {
        impl_key: a_impls[0].clone(),
        interface: None,
        interface_name: None,
        methods: vec![ImplMethodInfo {
            key: item_key_by_name(&db, "lib/a.lr", "upper"),
            name: Name::new("upper"),
        }],
        has_lost_part: false,
    };
    let labeled_block = ImplBlockInfo {
        impl_key: a_impls[1].clone(),
        interface: Some(labeled_def),
        interface_name: Some(Name::new("Labeled")),
        methods: vec![ImplMethodInfo {
            key: labeled_impl_label_key,
            name: Name::new("label"),
        }],
        has_lost_part: false,
    };
    let comparable_block = ImplBlockInfo {
        impl_key: a_impls[2].clone(),
        interface: Some(comparable_def),
        interface_name: Some(Name::new("Comparable")),
        methods: vec![ImplMethodInfo {
            key: item_key_by_name(&db, "lib/a.lr", "compare"),
            name: Name::new("compare"),
        }],
        has_lost_part: false,
    };
    assert_eq!(
        collected.as_ref(),
        &ImplsOf {
            blocks: vec![
                inherent_block.clone(),
                labeled_block.clone(),
                comparable_block.clone(),
            ],
        }
    );
    assert_eq!(
        collected.inherent().collect::<Vec<_>>(),
        vec![&inherent_block]
    );
    assert_eq!(
        collected.interfaces().collect::<Vec<_>>(),
        vec![&labeled_block, &comparable_block]
    );

    // Built-in / non-user types have empty `impls_of`.
    let std_impls = impls_of(&db, TypeDefKeyId::new(&db, TypeDefId::Std(std_id("List"))));
    assert_eq!(std_impls.as_ref(), &ImplsOf::default());

    // Sanity check that signature of an impl exposes its target & interface.
    let labeled_impl_sig = signature(&db, ItemId::new(&db, a_impls[1].clone()));
    assert_eq!(labeled_impl_sig.diagnostics, vec![]);
    assert!(matches!(
        labeled_impl_sig.kind,
        ItemSignatureKind::Impl {
            interface: Some(_),
            target_def: Some(_),
            ..
        }
    ));
}
