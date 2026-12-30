//! What `signature` says of a function, a component, a constant and a session: the types written there, with the
//! type arguments that may be left out filled in.

use laros_base::Name;
use laros_db::{ItemId, TypeDefKeyId, impls_of, signature, type_decl};
use laros_diagnostics::Code;
use laros_types::{
    CallableSig, ItemSignatureKind, ParamSig, Ty, TypeDeclKind, TypeDefId, TypeParamId,
    TypeParamSig, UnionMemberKind,
};

use crate::{item_id_by_name, item_key_by_name, make_db, placed_codes, std_id};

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
        "function Async<User> loadUser(Stream<string> chunks, Async<User> user) {\n",
        "  return user\n",
        "}\n",
        "function Action<string, User> saveUser(Form<string, User> form, Action<string, User> save) {\n",
        "  return save\n",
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
