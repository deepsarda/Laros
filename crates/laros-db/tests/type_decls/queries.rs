//! Full-structure tests for `signature`, `type_decl`, and `impls_of`.

use laros_base::Name;
use laros_db::{ItemId, TypeDefKeyId, impls_of, signature, type_decl};
use laros_diagnostics::Code;
use laros_hir::{StdId, StdKind};
use laros_types::{
    CallableSig, CaseFieldDecl, FieldDecl, ImplBlockInfo, ImplMethodInfo, ImplsOf,
    InterfaceMethodDecl, ItemSignatureKind, ParamSig, Ty, TypeDeclKind, TypeDefId, TypeParamId,
    TypeParamSig, UnionMemberDecl, UnionMemberKind, print_ty,
};

use crate::{impl_keys, item_id_by_name, item_key_by_name, make_db, placed_codes};

fn std_id(name: &str) -> StdId {
    StdId::of(name, StdKind::Type)
        .or_else(|| StdId::of(name, StdKind::Api))
        .unwrap_or_else(|| panic!("missing StdId `{name}`"))
}

#[test]
fn signature_lowers_functions_components_generics_clauses_and_default_type_args() {
    let src = concat!(
        "record User { string id }\n",
        "interface Labeled { function string label() }\n",
        "function string formatItem<T, U>(T item, number limit = 10)\n",
        "  where T is Labeled\n",
        "{\n",
        "  return item.label()\n",
        "}\n",
        "function Async<User> loadUser(Stream<string> chunks) {\n",
        "  return Async.resolve(User { id: \"1\" })\n",
        "}\n",
        "function Action<string, User> saveUser(Form<string, User> form) {\n",
        "  return form\n",
        "}\n",
        "string appName = \"Laros\"\n",
    );
    let comp_src = concat!(
        "component Card<T>(number count = 1, T item) {\n",
        "  <p>@{count}</p>\n",
        "}\n",
    );
    let db = make_db(&[
        ("lib/a.lr", src),
        ("components/card.component.lr", comp_src),
    ]);
    assert_eq!(placed_codes(&db), vec![]);

    let user_def = TypeDefId::Item(item_key_by_name(&db, "lib/a.lr", "User"));
    let labeled_def = TypeDefId::Item(item_key_by_name(&db, "lib/a.lr", "Labeled"));

    // 1. Generic function with constraint and default parameter.
    let fmt_sig = signature(&db, item_id_by_name(&db, "lib/a.lr", "formatItem"));
    assert_eq!(fmt_sig.diagnostics, vec![]);
    let ItemSignatureKind::Function(fn_sig) = &fmt_sig.kind else {
        panic!("expected Function signature, got {:?}", fmt_sig.kind);
    };
    assert_eq!(
        fn_sig.type_params,
        vec![
            TypeParamSig {
                id: TypeParamId(0),
                name: Name::new("T"),
                left_open: None,
            },
            TypeParamSig {
                id: TypeParamId(1),
                name: Name::new("U"),
                left_open: None,
            },
        ]
    );
    assert_eq!(
        fn_sig.params,
        vec![
            ParamSig {
                name: Name::new("item"),
                ty: Ty::Param(TypeParamId(0)),
                has_default: false,
                is_lost: false,
            },
            ParamSig {
                name: Name::new("limit"),
                ty: Ty::NUMBER,
                has_default: true,
                is_lost: false,
            },
        ]
    );
    assert_eq!(fn_sig.return_ty, Ty::STRING);
    assert_eq!(fn_sig.constraints.len(), 1);
    assert_eq!(fn_sig.constraints[0].param, TypeParamId(0));
    assert_eq!(fn_sig.constraints[0].param_name, Name::new("T"));
    assert_eq!(fn_sig.constraints[0].interface, Some(labeled_def));
    assert_eq!(fn_sig.constraints[0].interface_name, Name::new("Labeled"));

    // 2. Default trailing type arguments: Async<User> -> Async<User, never, void>,
    //    Stream<string> -> Stream<string, never>.
    let load_sig = signature(&db, item_id_by_name(&db, "lib/a.lr", "loadUser"));
    assert_eq!(load_sig.diagnostics, vec![]);
    let ItemSignatureKind::Function(load_fn) = &load_sig.kind else {
        panic!("expected Function");
    };
    assert_eq!(
        load_fn.return_ty,
        Ty::std_adt(
            std_id("Async"),
            [Ty::adt(user_def.clone(), []), Ty::Never, Ty::Void]
        )
    );
    assert_eq!(
        load_fn.params[0].ty,
        Ty::std_adt(std_id("Stream"), [Ty::STRING, Ty::Never])
    );

    // 3. Action<string, User> -> Action<string, User, never, void>,
    //    Form<string, User> -> Form<string, User, never>.
    let save_sig = signature(&db, item_id_by_name(&db, "lib/a.lr", "saveUser"));
    assert_eq!(save_sig.diagnostics, vec![]);
    let ItemSignatureKind::Function(save_fn) = &save_sig.kind else {
        panic!("expected Function");
    };
    assert_eq!(
        save_fn.return_ty,
        Ty::std_adt(
            std_id("Action"),
            [
                Ty::STRING,
                Ty::adt(user_def.clone(), []),
                Ty::Never,
                Ty::Void
            ]
        )
    );
    assert_eq!(
        save_fn.params[0].ty,
        Ty::std_adt(
            std_id("Form"),
            [Ty::STRING, Ty::adt(user_def, []), Ty::Never]
        )
    );

    // 4. Constant signature.
    let const_sig = signature(&db, item_id_by_name(&db, "lib/a.lr", "appName"));
    assert_eq!(const_sig.diagnostics, vec![]);
    assert_eq!(
        const_sig.kind,
        ItemSignatureKind::Constant { ty: Ty::STRING }
    );

    // 5. Component signature (default param before required param is allowed).
    let card_sig = signature(
        &db,
        item_id_by_name(&db, "components/card.component.lr", "Card"),
    );
    assert_eq!(card_sig.diagnostics, vec![]);
    assert_eq!(
        card_sig.kind,
        ItemSignatureKind::Component(CallableSig {
            type_params: vec![TypeParamSig {
                id: TypeParamId(0),
                name: Name::new("T"),
                left_open: None,
            }],
            params: vec![
                ParamSig {
                    name: Name::new("count"),
                    ty: Ty::NUMBER,
                    has_default: true,
                    is_lost: false,
                },
                ParamSig {
                    name: Name::new("item"),
                    ty: Ty::Param(TypeParamId(0)),
                    has_default: false,
                    is_lost: false,
                },
            ],
            requires: vec![],
            uses: vec![],
        })
    );
}

#[test]
fn type_decl_lowers_record_union_tags_newtype_interface_and_collection_in_full() {
    let lib_src = concat!(
        "record Todo<T> {\n",
        "  string id\n",
        "  T payload\n",
        "  boolean done = false\n",
        "}\n",
        "newtype Email(string)\n",
        "union Outcome<T> =\n",
        "  | Empty\n",
        "  | Value(T item, number code)\n",
        "  | type List<T>\n",
        "  | @named(\"custom_text\") string\n",
        "interface Printable {\n",
        "  function string print(number width)\n",
        "}\n",
        "function void helper() {}\n",
    );
    let content_src = "collection Recipe from \"recipes/*.md\" { string title; number minutes }\n";
    let db = make_db(&[("lib/a.lr", lib_src), ("recipes.content.lr", content_src)]);
    assert_eq!(placed_codes(&db), vec![]);

    // Non-type item returns None.
    assert_eq!(
        type_decl(&db, item_id_by_name(&db, "lib/a.lr", "helper")),
        None
    );

    // Record.
    let todo = type_decl(&db, item_id_by_name(&db, "lib/a.lr", "Todo")).expect("Todo decl");
    assert_eq!(todo.diagnostics, vec![]);
    assert_eq!(
        todo.kind,
        TypeDeclKind::Record {
            type_params: vec![TypeParamSig {
                id: TypeParamId(0),
                name: Name::new("T"),
                left_open: None,
            }],
            fields: vec![
                FieldDecl {
                    name: Name::new("id"),
                    ty: Ty::STRING,
                    has_default: false,
                    attrs: vec![],
                },
                FieldDecl {
                    name: Name::new("payload"),
                    ty: Ty::Param(TypeParamId(0)),
                    has_default: false,
                    attrs: vec![],
                },
                FieldDecl {
                    name: Name::new("done"),
                    ty: Ty::BOOLEAN,
                    has_default: true,
                    attrs: vec![],
                },
            ],
        }
    );

    // Newtype.
    let email = type_decl(&db, item_id_by_name(&db, "lib/a.lr", "Email")).expect("Email decl");
    assert_eq!(email.diagnostics, vec![]);
    assert_eq!(
        email.kind,
        TypeDeclKind::Newtype {
            inner: Ty::STRING,
            attrs: vec![],
        }
    );

    // Union with new cases, `#1`-indexed generic type-case tag, and `@named` pinned tag.
    let outcome =
        type_decl(&db, item_id_by_name(&db, "lib/a.lr", "Outcome")).expect("Outcome decl");
    assert_eq!(outcome.diagnostics, vec![]);
    let list_of_t = Ty::std_adt(std_id("List"), [Ty::Param(TypeParamId(0))]);
    assert_eq!(print_ty(&list_of_t).as_ref(), "List<#1>");
    assert_eq!(
        outcome.kind,
        TypeDeclKind::Union {
            type_params: vec![TypeParamSig {
                id: TypeParamId(0),
                name: Name::new("T"),
                left_open: None,
            }],
            members: vec![
                UnionMemberDecl {
                    kind: UnionMemberKind::NewCase {
                        name: Name::new("Empty"),
                        fields: vec![],
                    },
                    tag: "Empty".into(),
                    attrs: vec![],
                },
                UnionMemberDecl {
                    kind: UnionMemberKind::NewCase {
                        name: Name::new("Value"),
                        fields: vec![
                            CaseFieldDecl {
                                name: Name::new("item"),
                                ty: Ty::Param(TypeParamId(0)),
                                attrs: vec![],
                            },
                            CaseFieldDecl {
                                name: Name::new("code"),
                                ty: Ty::NUMBER,
                                attrs: vec![],
                            },
                        ],
                    },
                    tag: "Value".into(),
                    attrs: vec![],
                },
                UnionMemberDecl {
                    kind: UnionMemberKind::TypeCase { ty: list_of_t },
                    tag: "List<#1>".into(),
                    attrs: vec![],
                },
                UnionMemberDecl {
                    kind: UnionMemberKind::TypeCase { ty: Ty::STRING },
                    tag: "custom_text".into(),
                    attrs: vec![Name::new("named")],
                },
            ],
        }
    );

    // Interface.
    let printable =
        type_decl(&db, item_id_by_name(&db, "lib/a.lr", "Printable")).expect("Printable decl");
    assert_eq!(printable.diagnostics, vec![]);
    let print_key = item_key_by_name(&db, "lib/a.lr", "print");
    assert_eq!(
        printable.kind,
        TypeDeclKind::Interface {
            methods: vec![InterfaceMethodDecl {
                key: print_key,
                name: Name::new("print"),
                params: vec![ParamSig {
                    name: Name::new("width"),
                    ty: Ty::NUMBER,
                    has_default: false,
                    is_lost: false,
                }],
                return_ty: Ty::STRING,
            }],
        }
    );

    // Collection: its own fields, and then the three that every entry has.
    let recipe =
        type_decl(&db, item_id_by_name(&db, "recipes.content.lr", "Recipe")).expect("Recipe decl");
    assert_eq!(recipe.diagnostics, vec![]);
    assert_eq!(
        recipe.kind,
        TypeDeclKind::Collection {
            fields: vec![
                FieldDecl {
                    name: Name::new("title"),
                    ty: Ty::STRING,
                    has_default: false,
                    attrs: vec![],
                },
                FieldDecl {
                    name: Name::new("minutes"),
                    ty: Ty::NUMBER,
                    has_default: false,
                    attrs: vec![],
                },
                FieldDecl {
                    name: Name::new("slug"),
                    ty: Ty::STRING,
                    has_default: false,
                    attrs: vec![],
                },
                FieldDecl {
                    name: Name::new("body"),
                    ty: Ty::std_adt(std_id("SafeHtml"), []),
                    has_default: false,
                    attrs: vec![],
                },
                FieldDecl {
                    name: Name::new("bodyText"),
                    ty: Ty::STRING,
                    has_default: false,
                    attrs: vec![],
                },
            ],
        }
    );
}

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

#[test]
fn impl_on_generic_record_emits_t005_generic_without_t009_cascade() {
    let src = concat!(
        "interface Labeled { function string label() }\n",
        "record Item<T> { string name; T value }\n",
        "impl Item {\n",
        "  function string title() { return self.name }\n",
        "}\n",
        "impl Labeled for Item {}\n",
    );
    let db = make_db(&[("lib/a.lr", src)]);
    assert_eq!(
        crate::file_diags_rendered(&db, "lib/a.lr"),
        vec![
            crate::RenderedDiag::expected(
                laros_diagnostics::messages::T005::Generic { name: "Item" },
                "lib/a.lr",
                src,
                "impl Item {\n  function string title() { return self.name }\n}",
                0,
            ),
            crate::RenderedDiag::expected(
                laros_diagnostics::messages::T005::Generic { name: "Item" },
                "lib/a.lr",
                src,
                "impl Labeled for Item {}",
                0,
            ),
        ]
    );
}

#[test]
fn imported_types_namespace_requires_clauses_and_union_tags_lower_nominally() {
    let m_src = concat!(
        "record User { string id }\n",
        "interface MyInterface { function string show() }\n",
    );
    let auth_src =
        "record User { string id }\nfunction User getMe() { return User { id: \"1\" } }\n";
    let store_src = "store CartStore { mut number count = 0 }\n";
    let app_src = concat!(
        "import { User, MyInterface } from \"./m\"\n",
        "import * as auth from \"./auth\"\n",
        "import { CartStore } from \"~/components/cart.store\"\n",
        "record X { string name }\n",
        "impl MyInterface for X {\n",
        "  function string show() { return self.name }\n",
        "}\n",
        "union U = type User | Empty\n",
        "function User check<T>(User direct, T x)\n",
        "  requires auth.getMe\n",
        "  uses CartStore\n",
        "  where T is MyInterface\n",
        "{\n",
        "  return direct\n",
        "}\n",
    );
    let db = make_db(&[
        ("lib/m.lr", m_src),
        ("lib/auth.lr", auth_src),
        ("components/cart.store.lr", store_src),
        ("lib/app.lr", app_src),
    ]);
    // A helper can't write the two clauses, and they're lowered all the same.
    assert_eq!(placed_codes(&db), vec![Code::S209, Code::S209]);

    let m_user_def = TypeDefId::Item(item_key_by_name(&db, "lib/m.lr", "User"));
    let m_iface_def = TypeDefId::Item(item_key_by_name(&db, "lib/m.lr", "MyInterface"));
    let auth_fn_def = TypeDefId::Item(item_key_by_name(&db, "lib/auth.lr", "getMe"));
    let store_def = TypeDefId::Item(item_key_by_name(
        &db,
        "components/cart.store.lr",
        "CartStore",
    ));

    let sig = signature(&db, item_id_by_name(&db, "lib/app.lr", "check"));
    assert_eq!(sig.diagnostics, vec![]);
    let ItemSignatureKind::Function(fn_sig) = &sig.kind else {
        panic!("expected Function signature");
    };
    assert_eq!(fn_sig.return_ty, Ty::adt(m_user_def.clone(), []));
    assert_eq!(fn_sig.params[0].ty, fn_sig.return_ty);
    assert_eq!(fn_sig.requires, vec![Ty::adt(auth_fn_def, [])]);
    assert_eq!(fn_sig.uses, vec![Ty::adt(store_def, [])]);
    assert_eq!(fn_sig.constraints.len(), 1);
    assert_eq!(fn_sig.constraints[0].interface, Some(m_iface_def.clone()));

    let x_impls = impls_of(
        &db,
        TypeDefKeyId::new(
            &db,
            TypeDefId::Item(item_key_by_name(&db, "lib/app.lr", "X")),
        ),
    );
    assert_eq!(x_impls.blocks.len(), 1);
    assert_eq!(x_impls.blocks[0].interface, Some(m_iface_def));

    let u_decl = type_decl(&db, item_id_by_name(&db, "lib/app.lr", "U")).expect("U decl");
    let TypeDeclKind::Union { members, .. } = &u_decl.kind else {
        panic!("expected Union");
    };
    assert_eq!(members[0].tag.as_ref(), "User");
    assert_eq!(
        members[0].kind,
        UnionMemberKind::TypeCase {
            ty: Ty::adt(m_user_def, []),
        }
    );
}

#[test]
fn missing_return_type_on_broken_function_lowers_to_unknown() {
    let src = "function broken(number x) { return x }\n";
    let db = make_db(&[("lib/a.lr", src)]);
    let sig = signature(&db, item_id_by_name(&db, "lib/a.lr", "broken"));
    let ItemSignatureKind::Function(fn_sig) = &sig.kind else {
        panic!("expected Function signature, got {:?}", sig.kind);
    };
    assert_eq!(fn_sig.return_ty, Ty::Unknown);
}

#[test]
fn interface_self_type_lowers_to_ty_self_ty() {
    let ok_src = concat!(
        "interface Mergeable {\n",
        "  function Self merge(Self other)\n",
        "  function List<Self> split()\n",
        "}\n",
    );
    let db_ok = make_db(&[("lib/a.lr", ok_src)]);
    assert_eq!(placed_codes(&db_ok), vec![]);

    let decl =
        type_decl(&db_ok, item_id_by_name(&db_ok, "lib/a.lr", "Mergeable")).expect("Mergeable");
    let TypeDeclKind::Interface { methods } = &decl.kind else {
        panic!("expected Interface");
    };
    assert_eq!(methods.len(), 2);
    assert_eq!(methods[0].name, Name::new("merge"));
    assert_eq!(methods[0].params.len(), 1);
    assert_eq!(methods[0].params[0].ty, Ty::SelfTy);
    assert_eq!(methods[0].return_ty, Ty::SelfTy);

    assert_eq!(methods[1].name, Name::new("split"));
    assert_eq!(methods[1].params.len(), 0);
    assert_eq!(
        methods[1].return_ty,
        Ty::std_adt(std_id("List"), [Ty::SelfTy])
    );
}

#[test]
fn session_target_lowers_primitives_canonically_and_generic_records_to_unknown() {
    let prim_src = "@maxAge(30d, renew: 1d)\nsession string\n";
    let db_prim = make_db(&[("lib/session.server.lr", prim_src)]);
    let prim_items = laros_db::file_items(
        &db_prim,
        db_prim
            .laros_file(&crate::fp("lib/session.server.lr"))
            .unwrap(),
    );
    let prim_sig = signature(
        &db_prim,
        ItemId::new(&db_prim, prim_items.items[0].key.clone()),
    );
    assert_eq!(prim_sig.diagnostics, vec![]);
    assert_eq!(prim_sig.kind, ItemSignatureKind::Session { ty: Ty::STRING });

    let box_src = "record Box<T> { T value }\n";
    let gen_src = concat!(
        "import { Box } from \"./box\"\n",
        "@maxAge(30d, renew: 1d)\n",
        "session Box\n",
    );
    let db_gen = make_db(&[("lib/box.lr", box_src), ("lib/session.server.lr", gen_src)]);
    let gen_items = laros_db::file_items(
        &db_gen,
        db_gen
            .laros_file(&crate::fp("lib/session.server.lr"))
            .unwrap(),
    );
    let gen_sig = signature(
        &db_gen,
        ItemId::new(&db_gen, gen_items.items[0].key.clone()),
    );
    assert_eq!(gen_sig.kind, ItemSignatureKind::Session { ty: Ty::Unknown });
    assert_eq!(gen_sig.diagnostics, vec![]);
    assert_eq!(
        crate::file_diags_rendered(&db_gen, "lib/session.server.lr"),
        vec![]
    );
}
