//! What `type_decl` says of a record, a union, a newtype, an interface and a collection: the fields, the members and
//! the functions, with their types.

use laros_base::Name;
use laros_db::type_decl;
use laros_types::{
    CaseFieldDecl, FieldDecl, InterfaceMethodDecl, ParamSig, Ty, TypeDeclKind, TypeParamId,
    TypeParamSig, UnionMemberDecl, UnionMemberKind, print_ty,
};

use crate::{item_id_by_name, item_key_by_name, make_db, placed_codes, std_id};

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
