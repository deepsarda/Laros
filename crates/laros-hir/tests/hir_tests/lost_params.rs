//! "A parameter lost to an error keeps its place in every list: a body's, an inner body's, a
//! union case's and the item tree's. It has no name and its type is missing, so an argument is
//! still compared with the parameter it's for, and one mistake gives one message. It holds the
//! names it takes apart, like the `id` of `{ id }`" (Compiler → 10. The front end → Bodies).
//!
//! Each list of [`LISTS`] stands in every kind of declaration, function and lambda that has one.

mod whole_dumps;

use laros_base::Name;
use laros_diagnostics::Code;
use laros_hir::{
    Body, BodyOwner, InnerBodyId, Item, Local, LocalId, LocalOrigin, Member, Param, Path,
    Signature, TypeRef, TypeRefId, UnionSig, WrittenType, lower_item_tree,
};
use laros_syntax::parse_file;

use crate::alone::{lower_body_alone, lower_signature_alone};
use crate::{fp, shown_codes};
use Place::{Kept, Lost, NoType};

/// A declaration, lowered: its item, its block body and its signature
/// body.
struct Lowered {
    item: Item,
    block: Body,
    signature: Body,
}

/// The last declaration of `src`, or the first function in it where `inside` is set. The file has
/// the errors `codes`.
#[track_caller]
fn lowered(path: &str, src: &str, inside: bool, codes: &[Code]) -> Lowered {
    let file = fp(path);
    let parsed = parse_file(&file, src);
    let found = shown_codes(&parsed);
    assert_eq!(found, codes, "{src}");
    assert_eq!(parsed.syntax().text(), src);
    let (tree, map) = lower_item_tree(&file, &parsed.syntax());
    let item = tree.items.last().expect("a declaration");
    let item = if inside { &item.inner[0] } else { item };
    let decl = map.item_ptr(&item.key).expect("a declaration");
    let owner = BodyOwner::cast(decl.to_node(&parsed.syntax())).expect("a declaration");
    Lowered {
        item: item.clone(),
        block: lower_body_alone(&owner).0,
        signature: lower_signature_alone(&owner).0,
    }
}

/// What stands at one place of a list.
enum Place {
    /// A parameter, by its type and its name.
    Kept(&'static str, &'static str),
    /// One with no type, by its name.
    NoType(&'static str),
    /// One lost to an error, by the names it takes apart.
    Lost(&'static [&'static str]),
}

/// A list of parameters as it's written, with its errors: "a line shows one error" (`docs/errors.md`, One
/// error for a line), so each stands on a line of its own.
struct List {
    written: &'static str,
    codes: &'static [Code],
    places: &'static [Place],
}

const fn list(written: &'static str, codes: &'static [Code], places: &'static [Place]) -> List {
    List {
        written,
        codes,
        places,
    }
}

const LISTS: &[List] = &[
    list(
        "{ x }, number n",
        &[Code::S108],
        &[Lost(&["x"]), Kept("number", "n")],
    ),
    list(
        "number a, { x }: Props, string b",
        &[Code::S108],
        &[Kept("number", "a"), Lost(&["x"]), Kept("string", "b")],
    ),
    list(
        "number a, string b, [y]",
        &[Code::S108],
        &[Kept("number", "a"), Kept("string", "b"), Lost(&["y"])],
    ),
    list(
        "[y], number a,\n{ x = 1, z: { v } }, string b,\n{ id: key }: Props",
        &[Code::S108, Code::S108, Code::S108],
        &[
            Lost(&["y"]),
            Kept("number", "a"),
            Lost(&["x", "v"]),
            Kept("string", "b"),
            Lost(&["key"]),
        ],
    ),
    list("{ x }", &[Code::S108], &[Lost(&["x"])]),
    list(
        "{ x },\n[x]",
        &[Code::S108, Code::S108],
        &[Lost(&["x"]), Lost(&["x"])],
    ),
    list(
        "number a, { },",
        &[Code::S108],
        &[Kept("number", "a"), Lost(&[])],
    ),
    // A `,` too many is an error with no parameter behind it.
    list(
        "number a, , string b",
        &[Code::S020],
        &[Kept("number", "a"), Kept("string", "b")],
    ),
    list(", string b", &[Code::S020], &[Kept("string", "b")]),
    list("number a,,", &[Code::S020], &[Kept("number", "a")]),
    list(
        "{ x },\n, string b",
        &[Code::S108, Code::S020],
        &[Lost(&["x"]), Kept("string", "b")],
    ),
    list(
        "number a, string b,",
        &[],
        &[Kept("number", "a"), Kept("string", "b")],
    ),
    list("", &[], &[]),
];

/// JavaScript's rest parameter is one error at its `...` in every list. What follows it is a parameter with
/// no type.
const REST: &[List] = &[
    list("...rest", &[Code::S188], &[NoType("rest")]),
    list(
        "number a, ...rest",
        &[Code::S188],
        &[Kept("number", "a"), NoType("rest")],
    ),
];

/// What's left over after a parameter is no other one, but one that only lacks the `,` in front is. What
/// can't start one is one that's lost.
/// With words like these in it, `( … )` before a `=>` isn't read as a lambda's list.
const LEFT_OVER: &[List] = &[
    list(
        "number a b, string c",
        &[Code::S020],
        &[Kept("number", "a"), Kept("string", "c")],
    ),
    list(
        "number a\nstring b\nnumber c",
        &[Code::S020, Code::S020],
        &[
            Kept("number", "a"),
            Kept("string", "b"),
            Kept("number", "c"),
        ],
    ),
    list(
        "number a, string b c",
        &[Code::S020],
        &[Kept("number", "a"), Kept("string", "b")],
    ),
    list(
        "1, string b",
        &[Code::S020],
        &[Lost(&[]), Kept("string", "b")],
    ),
];

fn names(names: &[&str]) -> Vec<Name> {
    names.iter().copied().map(Name::new).collect()
}

/// `places` as a body holds them, each a local with its type.
fn in_a_body(places: &[Place]) -> Vec<(Local, TypeRef)> {
    let places = places.iter().map(|place| match place {
        Kept(ty, name) => (
            Local {
                name: Name::new(name),
                origin: LocalOrigin::Param,
            },
            TypeRef::Named {
                path: Path::single(Name::new(ty)),
                args: vec![],
            },
        ),
        NoType(name) => (
            Local {
                name: Name::new(name),
                origin: LocalOrigin::Param,
            },
            TypeRef::Missing,
        ),
        Lost(apart) => (
            Local {
                name: Name::missing(),
                origin: LocalOrigin::LostParam {
                    names: names(apart),
                },
            },
            TypeRef::Missing,
        ),
    });
    places.collect()
}

/// `places` as the item tree holds them, which has no use for the names that one takes apart.
fn in_the_item_tree(places: &[Place]) -> Vec<Param> {
    let places = places.iter().map(|place| match place {
        Kept(ty, name) => (Some(WrittenType::new(*ty)), Name::new(name)),
        NoType(name) => (None, Name::new(name)),
        Lost(_) => (None, Name::missing()),
    });
    places
        .map(|(ty, name)| Param {
            attrs: vec![],
            ty,
            name,
            params: None,
            has_default: false,
        })
        .collect()
}

/// The parameters of a declaration that `body`, one of its two bodies, holds. "The nth parameter's
/// type is that body's `SignatureTypes::params[n]`", the signature body's, for both.
#[track_caller]
fn of_the_declaration(body: &Body, signature: &Body) -> Vec<(Local, TypeRef)> {
    let types = &signature.signature_types.params;
    assert_eq!(body.params.len(), types.len());
    let params = body.params.iter().zip(types);
    params
        .map(|(&local, &ty)| (body.locals[local].clone(), signature.types[ty].clone()))
        .collect()
}

fn of_the_inner_body(body: &Body, n: u32) -> Vec<(Local, TypeRef)> {
    let params: &[(LocalId, TypeRefId)] = &body.inner[InnerBodyId::from_raw(n)].params;
    params
        .iter()
        .map(|&(local, ty)| (body.locals[local].clone(), body.types[ty].clone()))
        .collect()
}

fn params_of(signature: &Signature) -> &[Param] {
    if let Signature::Function(function) = signature {
        &function.params
    } else if let Signature::Component(it) | Signature::Page(it) | Signature::Layout(it) = signature
    {
        &it.params
    } else if let Signature::Tag { params } = signature {
        params
    } else {
        panic!("a declaration with no parameters: {signature:?}")
    }
}

#[test]
fn a_declarations_item_and_both_its_bodies_keep_the_place_of_each_lost_parameter() {
    for (path, head, tail, inside) in [
        ("lib/a.lr", "function void f(", ") { }\n", false),
        (
            "lib/a.lr",
            "record R { }\nimpl R { function void f(",
            ") { } }\n",
            true,
        ),
        ("lib/a.lr", "interface I { function void f(", ") }\n", true),
        (
            "lib/c.component.lr",
            "component C(",
            ") { <p>a</p> }\n",
            false,
        ),
        ("routes/page.lr", "page P(", ") { <p>a</p> }\n", false),
        ("routes/layout.lr", "layout L(", ") { <p>a</p> }\n", false),
        ("db/a.lr", "tag T(", ")\n", false),
    ] {
        for list in LISTS.iter().chain(REST).chain(LEFT_OVER) {
            // `tag T()` is an error of its own.
            if list.written.is_empty() && head.starts_with("tag") {
                continue;
            }
            assert_places_in(path, (head, tail), inside, list);
        }
    }
}

/// Asserts that the item and both bodies of the declaration `head` and `tail` write around `list`, or
/// of the first function in it where `inside` is set, have the places of the list and no other.
#[track_caller]
fn assert_places_in(path: &str, (head, tail): (&str, &str), inside: bool, list: &List) {
    let src = [head, list.written, tail].concat();
    let Lowered {
        item,
        block,
        signature,
    } = lowered(path, &src, inside, list.codes);
    assert_eq!(
        params_of(&item.signature),
        in_the_item_tree(list.places),
        "{src}"
    );
    for body in [&block, &signature] {
        let params = of_the_declaration(body, &signature);
        assert_eq!(params, in_a_body(list.places), "{src}");
    }
}

/// "It isn't written as a parameter, since a method has it without one" (Language specification →
/// Types → Interfaces, rule 2): no call gives one, so what a call does give is compared with the
/// parameters beside it.
#[test]
fn a_self_among_a_functions_parameters_takes_no_place() {
    let lists = [
        list("self", &[Code::S188], &[]),
        list("&mut self", &[Code::S188], &[]),
        list("self,", &[Code::S188], &[]),
        list("self, number n", &[Code::S188], &[Kept("number", "n")]),
        list(
            "number a, &self, string b",
            &[Code::S188],
            &[Kept("number", "a"), Kept("string", "b")],
        ),
        list(
            "self,\n{ x },\nself",
            &[Code::S188, Code::S108, Code::S188],
            &[Lost(&["x"])],
        ),
    ];
    for list in &lists {
        for (around, inside) in [
            (("function void f(", ") { }\n"), false),
            (
                ("record R { }\nimpl R { function void f(", ") { } }\n"),
                true,
            ),
            (("interface I { function void f(", ") }\n"), true),
        ] {
            assert_places_in("lib/a.lr", around, inside, list);
        }
        let written = list.written;
        let src = format!("function void f() {{ function void g({written}) {{ }} }}\n");
        let block = lowered("lib/a.lr", &src, false, list.codes).block;
        assert_eq!(block.inner.len(), 1, "{src}");
        assert_eq!(
            of_the_inner_body(&block, 0),
            in_a_body(list.places),
            "{src}"
        );
    }
}

/// A case's fields are written in the signature alone: "a field lost to an error" has no local that
/// could hold its names, and no code that could use them.
#[test]
fn a_unions_item_and_signature_keep_the_place_of_each_cases_lost_fields() {
    for list in LISTS.iter().chain(REST).chain(LEFT_OVER) {
        // `Circle()` is an error of its own.
        if list.written.is_empty() {
            continue;
        }
        let written = list.written;
        let src = format!("union Shape = Circle({written}) | Square\n  | Oval({written})\n");
        let codes = [list.codes, list.codes].concat();
        let Lowered {
            item, signature, ..
        } = lowered("lib/a.lr", &src, false, &codes);

        let member = |name: &str, params: Option<Vec<Param>>| Member {
            attrs: vec![],
            ty: None,
            name: Name::new(name),
            params,
        };
        let expected = Signature::Union(UnionSig {
            type_params: vec![],
            members: vec![
                member("Circle", Some(in_the_item_tree(list.places))),
                member("Square", None),
                member("Oval", Some(in_the_item_tree(list.places))),
            ],
        });
        assert_eq!(item.signature, expected, "{src}");

        let members = signature.signature_types.members.iter();
        let fields: Vec<Vec<(Name, TypeRef)>> = members
            .map(|member| {
                let fields = member.fields.iter();
                fields
                    .map(|(name, ty)| (name.clone(), signature.types[*ty].clone()))
                    .collect()
            })
            .collect();
        let of_a_case: Vec<(Name, TypeRef)> = in_a_body(list.places)
            .into_iter()
            .map(|(field, ty)| (field.name, ty))
            .collect();
        assert_eq!(fields, [of_a_case.clone(), vec![], of_a_case], "{src}");
    }
}

/// A function in a body and a lambda each have a list of their own, whatever the one around them
/// lost. A lambda in a parameter's default is in the signature body.
#[test]
fn each_function_and_lambda_in_a_body_keeps_the_place_of_each_parameter_it_lost() {
    for list in LISTS {
        let (written, places) = (list.written, list.places);
        let src = format!(
            "function void f([w],\n() => void g = ({written}) => 1) {{\n\
             \x20 function void h({written}) {{ }}\n\
             \x20 keep(({written}) => 1, (number other) => 2)\n\
             }}\n"
        );
        let codes = [&[Code::S108], list.codes, list.codes, list.codes].concat();
        let Lowered {
            block, signature, ..
        } = lowered("lib/a.lr", &src, false, &codes);
        assert_eq!(block.inner.len(), 3, "{src}");
        for n in [0, 1] {
            assert_eq!(of_the_inner_body(&block, n), in_a_body(places), "{src}");
        }
        let other = in_a_body(&[Kept("number", "other")]);
        assert_eq!(of_the_inner_body(&block, 2), other, "{src}");

        assert_eq!(signature.inner.len(), 1, "{src}");
        assert_eq!(of_the_inner_body(&signature, 0), in_a_body(places), "{src}");
        for body in [&block, &signature] {
            let own = of_the_declaration(body, &signature);
            assert_eq!(own[..1], in_a_body(&[Lost(&["w"])]), "{src}");
            assert_eq!(own.len(), 2, "{src}");
        }
    }
}

#[test]
fn a_function_and_a_lambda_in_a_body_keep_the_place_of_a_rest_parameter() {
    for list in REST {
        let written = list.written;
        let src = format!(
            "function void f() {{ function void g({written}) {{ }}\n  keep(({written}) => 1) }}\n"
        );
        let codes = [list.codes, list.codes].concat();
        let block = lowered("lib/a.lr", &src, false, &codes).block;
        assert_eq!(block.inner.len(), 2, "{src}");
        for n in [0, 1] {
            assert_eq!(
                of_the_inner_body(&block, n),
                in_a_body(list.places),
                "{src}"
            );
        }
    }
}

#[test]
fn the_lambda_of_an_event_keeps_the_place_of_each_parameter_it_lost() {
    for list in LISTS {
        let written = list.written;
        let src =
            format!("component C() {{ <button on:click=@{{({written}) => 1}}>a</button> }}\n");
        let block = lowered("lib/c.component.lr", &src, false, list.codes).block;
        assert_eq!(block.inner.len(), 1, "{src}");
        assert_eq!(
            of_the_inner_body(&block, 0),
            in_a_body(list.places),
            "{src}"
        );
    }
}

/// `void each({ x }, number n)` is one parameter with a function type, whose own are types alone in
/// a body, a lost one's missing, and parameters like any other in the item tree.
#[test]
fn a_parameter_written_as_a_function_keeps_the_place_of_each_one_it_lost() {
    for list in LISTS.iter().chain(REST).chain(LEFT_OVER) {
        let written = list.written;
        let src = format!("function void f(void each({written})) {{ }}\n");
        let Lowered {
            item,
            block,
            signature,
            ..
        } = lowered("lib/a.lr", &src, false, list.codes);
        let [each] = params_of(&item.signature) else {
            panic!("one parameter in {src}");
        };
        let expected = Param {
            attrs: vec![],
            ty: Some(WrittenType::new("void")),
            name: Name::new("each"),
            params: Some(in_the_item_tree(list.places)),
            has_default: false,
        };
        assert_eq!(*each, expected, "{src}");

        let own = of_the_declaration(&block, &signature);
        let [(local, TypeRef::Function { params, .. })] = own.as_slice() else {
            panic!("one parameter of a function type in {src}, not {own:?}");
        };
        assert_eq!(local.origin, LocalOrigin::Param, "{src}");
        let params: Vec<TypeRef> = params
            .iter()
            .map(|&ty| signature.types[ty].clone())
            .collect();
        let types: Vec<TypeRef> = in_a_body(list.places)
            .into_iter()
            .map(|(_, ty)| ty)
            .collect();
        assert_eq!(params, types, "{src}");
    }
}
