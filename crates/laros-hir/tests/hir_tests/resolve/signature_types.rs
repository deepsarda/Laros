//! The types a declaration's signature writes (Compiler → 10. The front end → Bodies, "What
//! becomes a body": "each is lowered once, into the signature body, as a written type with its
//! own id, and name resolution resolves it there, through `file_scope`: an unknown type is
//! reported once, at the type"). Each place a signature can write a type is checked with an
//! unknown one: the signature body's resolution reports it, at the type's own bytes, and the
//! block body, which refers to the types there, reports nothing.

use laros_diagnostics::Code;
use laros_hir::{
    BodyOwner, ClauseKeyword, ClauseTypes, MemberTypes, SignatureTypes, TypeRefId,
    classify_file_kind, lower_body, lower_item_tree, lower_signature_body, resolve_body,
    resolve_file_scope, resolve_signature_body,
};
use laros_syntax::parse_file;

use crate::resolve::{full, resolve_first_signature, type_names};
use crate::{body_anchor, fp};

/// One unknown type a signature reports: its code, the text it's anchored at with that text's
/// place in the file, and its message.
type Reported = (Code, String, u32, String);

/// What resolving the first declaration of `src` reports, from its signature body and from its
/// block body.
fn reported(path: &str, src: &str) -> (Vec<Reported>, Vec<Reported>) {
    let path = fp(path);
    let parsed = parse_file(&path, src);
    assert_eq!(parsed.errors(), &[], "{src}");
    let kind = classify_file_kind(&path).kind;
    let (tree, smap) = lower_item_tree(&path, &parsed.syntax());
    let scope = resolve_file_scope(&path, kind, &tree, std::slice::from_ref(&path), |_| None);
    assert_eq!(scope.diagnostics, vec![], "{src}");
    let item = &tree.items[0];
    let decl = smap.item_ptr(&item.key).unwrap().to_node(&parsed.syntax());
    let owner = BodyOwner::cast(decl).expect("a declaration");

    let (signature, signature_map) = lower_signature_body(&owner);
    let signature_res = resolve_signature_body(&item.key, kind, &signature, &scope);
    let (block, block_map) = lower_body(&owner);
    let block_res = resolve_body(&item.key, kind, &block, &scope);
    let in_text = |res, map: &laros_hir::BodySourceMap| {
        full(res)
            .into_iter()
            .map(|(code, at, message, _, _)| {
                let range = map
                    .node_range(&parsed.syntax(), at.to_body_node())
                    .unwrap_or_else(|| panic!("{at:?} places nowhere in {src}"));
                (
                    code,
                    String::from(&src[range]),
                    u32::from(range.start()),
                    message,
                )
            })
            .collect()
    };
    (
        in_text(&signature_res, &signature_map),
        in_text(&block_res, &block_map),
    )
}

/// `F034` at each `Ordr` of `src`, in written order.
fn unknown_at_each_ordr(src: &str) -> Vec<Reported> {
    src.match_indices("Ordr")
        .map(|(at, _)| {
            (
                Code::F034,
                String::from("Ordr"),
                u32::try_from(at).unwrap(),
                String::from("no type named Ordr is declared or imported"),
            )
        })
        .collect()
}

/// Every place a signature writes a type, with an unknown type there: one error at each, from the
/// signature body alone.
#[test]
fn an_unknown_type_is_reported_once_at_each_place_a_signature_writes_one() {
    let cases = [
        // A function's return type, its parameters' (nested in another type too), and its clauses.
        ("lib/a.lr", "function Ordr f() { return f() }\n"),
        ("lib/a.lr", "function void f(Ordr a, List<Ordr>? b) {}\n"),
        ("lib/a.lr", "function void f(void done(Ordr o)) {}\n"),
        ("lib/a.lr", "function void f() requires Ordr {}\n"),
        ("lib/a.lr", "function void f() uses Ordr {}\n"),
        ("lib/a.lr", "function void f<T>(T a) where T is Ordr {}\n"),
        // A prop's type, and a page's and a layout's parameter's.
        (
            "components/c.component.lr",
            "component C(Ordr o) { <p>a</p> }\n",
        ),
        ("routes/page.lr", "page P(Ordr o) { <p>a</p> }\n"),
        (
            "routes/layout.lr",
            "layout L(Markup children, Ordr o) { <main>@{children}</main> }\n",
        ),
        // A record's and a collection's fields.
        (
            "lib/a.lr",
            "record R { string id; Ordr o; List<Ordr> all }\n",
        ),
        (
            "content/blog.content.lr",
            "collection Post from \"content/blog/*.md\" { Ordr o }\n",
        ),
        // A union's member written as a type, and a case's fields.
        ("lib/a.lr", "union U = type Ordr | Case(Ordr o, string s)\n"),
        // A tag's parameters, a newtype's base, a constant's, a cookie's and a metric's type.
        ("lib/a.server.lr", "tag Carts(Ordr o)\n"),
        ("lib/a.lr", "newtype Id(Ordr)\n"),
        ("lib/a.lr", "Ordr limit = 5\n"),
        ("lib/a.lr", "cookie Ordr currency\n"),
        ("lib/a.lr", "metric Counter<Ordr> visits\n"),
        // The record a session names, and the interface and the type of an `impl`'s head.
        ("lib/a.server.lr", "@maxAge(30d, renew: 1d)\nsession Ordr\n"),
        ("lib/a.lr", "impl Ordr { }\n"),
        ("lib/a.lr", "impl Ordr for Ordr { }\n"),
    ];
    for (path, src) in cases {
        assert_eq!(
            reported(path, src),
            (unknown_at_each_ordr(src), vec![]),
            "{src}"
        );
    }
}

/// "A `config` `env` entry's type" is one of the types a signature writes, so an unknown one is
/// reported at it, by the config's signature body: the row `config` of the table gives that body
/// "none of its code: only its `env` entries' types".
#[test]
fn an_unknown_type_of_a_config_env_entry_is_reported_once_at_the_type() {
    let src = concat!(
        "config {\n",
        "  env {\n",
        "    Ordr key\n",
        "    public string appUrl = \"http://localhost:3000\"\n",
        "  }\n",
        "}\n",
    );
    assert_eq!(
        reported("app.config.lr", src),
        (unknown_at_each_ordr(src), vec![])
    );
}

/// The same for an `env` block inside a setting, at any depth, beside the config's own.
#[test]
fn an_unknown_type_in_an_env_block_inside_a_setting_is_reported_once_at_the_type() {
    let src = concat!(
        "config {\n",
        "  db {\n",
        "    env { Ordr url }\n",
        "    replicas {\n",
        "      env { string first; List<Ordr>? others = null }\n",
        "    }\n",
        "  }\n",
        "  env { Ordr key }\n",
        "}\n",
    );
    assert_eq!(unknown_at_each_ordr(src).len(), 3);
    assert_eq!(
        reported("app.config.lr", src),
        (unknown_at_each_ordr(src), vec![])
    );
}

/// A union's payloads aren't names in scope, and two of its cases may use one field name.
#[test]
fn a_unions_signature_holds_each_members_type_or_its_cases_field_types() {
    let (body, res) = resolve_first_signature(
        "lib/a.lr",
        laros_hir::FileKind::Ordinary,
        "union Shape = Circle(number size) | Rect(number size, List<string> tags) | type string | Empty\n",
    );
    assert_eq!(full(&res), []);
    let t = |raw| TypeRefId::from_raw(raw);
    let name = laros_base::Name::new;
    let case = |fields| MemberTypes { ty: None, fields };
    assert_eq!(
        body.signature_types,
        SignatureTypes {
            members: vec![
                case(vec![(name("size"), t(0))]),
                case(vec![(name("size"), t(1)), (name("tags"), t(3))]),
                MemberTypes {
                    ty: Some(t(4)),
                    fields: vec![],
                },
                case(vec![]),
            ],
            ..SignatureTypes::default()
        }
    );
    let std = |ty: &str| (String::from(ty), format!("std {ty}"));
    assert_eq!(
        type_names(&body, &res),
        [
            std("number"),
            std("number"),
            std("string"),
            std("List"),
            std("string")
        ]
    );
}

/// A function's return type, parameters and clauses, each once, in written order; each
/// parameter's type at the parameter's own place in [`laros_hir::Body::params`].
#[test]
fn a_functions_signature_holds_its_return_type_parameters_and_clauses_in_written_order() {
    let src = concat!(
        "function List<T> largest<T>(List<T> items, number count = 1) ",
        "where T is Comparable requires Viewer { return items }\n",
        "record Viewer { string id }\n",
    );
    let (body, res) = resolve_first_signature("lib/a.lr", laros_hir::FileKind::Ordinary, src);
    assert_eq!(full(&res), []);
    let t = |raw| TypeRefId::from_raw(raw);
    assert_eq!(
        body.signature_types,
        SignatureTypes {
            // `List<T>`: its argument is `t0`.
            returns: Some(t(1)),
            params: vec![t(3), t(4)],
            clauses: vec![
                ClauseTypes {
                    keyword: ClauseKeyword::Where,
                    names: vec![t(5)],
                    types: vec![t(6)],
                },
                ClauseTypes {
                    keyword: ClauseKeyword::Requires,
                    names: vec![],
                    types: vec![t(7)],
                },
            ],
            ..SignatureTypes::default()
        }
    );
    assert_eq!(body.params.len(), 2);
    let resolved = |written: &str, to: &str| (String::from(written), String::from(to));
    let type_param = "TypeParam(Name(\"T\"))";
    assert_eq!(
        type_names(&body, &res),
        [
            resolved("T", type_param),
            resolved("List", "std List"),
            resolved("T", type_param),
            resolved("List", "std List"),
            resolved("number", "std number"),
            // `T is Comparable`: the clause names the function's own `T`.
            resolved("T", type_param),
            resolved("Comparable", "std Comparable"),
            resolved("Viewer", "item Viewer"),
        ]
    );
}

/// The two bodies of one declaration share no type: the block body lowers only the types its
/// block writes, and its parameters' are read from the signature body by their place.
#[test]
fn a_block_bodys_parameters_have_their_types_in_the_signature_body_only() {
    let src = "function void f(List<Ordr> a) {\n  Ordr b = a[0]\n  Ordr c = b\n}\n";
    let (signature, block) = reported("lib/a.lr", src);
    let [in_signature, in_block @ ..] = &unknown_at_each_ordr(src)[..] else {
        panic!("three uses");
    };
    assert_eq!(signature, std::slice::from_ref(in_signature));
    assert_eq!(block, in_block);
}

/// A function inside the block is written in the block, so each type its own signature writes, its
/// clauses' too, is one of the block body's, and reported there.
#[test]
fn an_unknown_type_of_a_nested_functions_signature_is_reported_once_by_the_block_body() {
    let src = concat!(
        "function void f() {\n",
        "  function Ordr g<T>(T a, Ordr b) where T is Ordr { return b }\n",
        "}\n",
    );
    assert_eq!(unknown_at_each_ordr(src).len(), 3);
    assert_eq!(
        reported("lib/a.lr", src),
        (vec![], unknown_at_each_ordr(src))
    );
}

/// The anchor of an unknown type in a signature is the type's own id in the signature body.
#[test]
fn an_unknown_signature_types_anchor_is_its_id_in_the_signature_body() {
    let (_, res) = resolve_first_signature(
        "lib/a.lr",
        laros_hir::FileKind::Ordinary,
        "function void f(string s, Ordr o) {}\n",
    );
    assert_eq!(
        res.diagnostics.iter().map(body_anchor).collect::<Vec<_>>(),
        [laros_hir::ResolveAnchor::TypeRef(TypeRefId::from_raw(2))]
    );
}
