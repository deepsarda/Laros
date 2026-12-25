//! A `where` with an error in it. "`Missing` where an error node stands" (Compiler → 10. The front
//! end → Bodies), so the half of a constraint that an error took is missing, and every other
//! constraint is still on the type parameter it was written for: `where A is , B is Comparable`
//! never says that `A` is `Comparable`. The error is told once, and what's lost is told nothing.

use laros_base::Name;
use laros_diagnostics::{
    Arg, Message, NoteId,
    messages::{S020, S095},
};
use laros_hir::{
    Body, BodyOwner, Clause, ClauseTypes, Constraint, FunctionSig, Param, Signature, TypeRef,
    TypeRefId, WrittenType, lower_body, lower_item_tree, lower_signature_body,
};
use laros_syntax::parse_file;

use crate::fp;
use crate::resolve::where_names::not_its_type_parameter;
use crate::resolve::whole_file::{Found, no_type_named, resolve_whole_file};

/// A file, and what stands around the `where` of a function or a component there with the type
/// parameters `A`, `B` and `C`. The last function is written inside another's body.
const PLACES: [(&str, &str, &str); 3] = [
    (
        "lib/a.lr",
        "function void f<A, B, C>(A a, B b, C c) where ",
        "\n",
    ),
    (
        "c.component.lr",
        "component K<A, B, C>(A a, B b, C c) where ",
        "\n",
    ),
    (
        "lib/a.lr",
        "function void outer() {\n  function void f<A, B, C>(A a, B b, C c) where ",
        "\n}\n",
    ),
];

const SHAPE: &str = "interface Shape { function string name() }\n";

/// The first declaration of a file, as the item tree keeps its signature, and its two bodies.
fn lower(path: &str, src: &str) -> (Signature, [Body; 2]) {
    let file = fp(path);
    let parsed = parse_file(&file, src);
    assert_eq!(parsed.syntax().text(), src);
    let (tree, map) = lower_item_tree(&file, &parsed.syntax());
    let item = &tree.items[0];
    let decl = map.item_ptr(&item.key).expect("a declaration");
    let owner = BodyOwner::cast(decl.to_node(&parsed.syntax())).expect("a declaration");
    let bodies = [lower_signature_body(&owner).0, lower_body(&owner).0];
    (item.signature.clone(), bodies)
}

/// The clauses the item tree keeps of a function or a component.
#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "no other declaration here has a `where`"
)]
fn own_clauses(signature: &mut Signature) -> &mut Vec<Clause> {
    match signature {
        Signature::Function(sig) => &mut sig.clauses,
        Signature::Component(sig) => &mut sig.clauses,
        other => panic!("neither a function nor a component: {other:?}"),
    }
}

/// An error for each part of `marked` in « », which says what `told` has for it, and the source
/// without the marks.
fn marked_errors(marked: &str, told: &[Told]) -> (String, Vec<Found>) {
    let mut src = String::new();
    let mut errors = Vec::new();
    for (n, part) in marked.split(['«', '»']).enumerate() {
        if n % 2 == 1 {
            let line = src.matches('\n').count() + 1;
            let before = src
                .rsplit('\n')
                .next()
                .map_or(0, |text| text.chars().count());
            errors.push(Found {
                at: format!("{line}:{}", before + 1),
                text: String::from(part),
                ..Found::saying(told[errors.len()]())
            });
        }
        src.push_str(part);
    }
    assert_eq!(errors.len(), told.len(), "{marked}");
    (src, errors)
}

/// What an error says.
type Told = fn() -> Message;

/// `item` is missing, before `next`.
fn missing(item: impl Into<Arg>, next: &str) -> Message {
    let item = item.into();
    S020 {
        expected: item.clone(),
        found: NoteId::Quoted.with([next]),
        fix: NoteId::AddHere.with([item]),
    }
    .into()
}

const NO_TYPE_AT_COMMA: Told = || missing(NoteId::AType, ",");
const NO_TYPE_AT_BRACE: Told = || missing(NoteId::AType, "{");
const EXTRA_COMMA: Told = || {
    let comma = NoteId::Quoted.with([","]);
    S020 {
        expected: NoteId::ATypeParameter,
        found: comma.clone(),
        fix: NoteId::RemoveOrWriteInItsPlace.with([comma, NoteId::ATypeParameter.into()]),
    }
    .into()
};

/// A `where` that lacks a type, written out with all that's kept of it.
#[test]
fn a_constraint_that_lacks_its_interface_takes_none_from_the_next_one() {
    let param = |ty: &str, name: &str| Param {
        attrs: vec![],
        ty: Some(WrittenType::new(ty)),
        name: Name::new(name),
        params: None,
        has_default: false,
    };
    let signature = Signature::Function(FunctionSig {
        returns: Some(WrittenType::new("void")),
        type_params: vec![Name::new("A"), Name::new("B")],
        params: vec![param("A", "a"), param("B", "b")],
        clauses: vec![Clause::Where(vec![
            Constraint {
                param: Name::new("A"),
                interface: None,
            },
            Constraint {
                param: Name::new("B"),
                interface: Some(WrittenType::new("Comparable")),
            },
        ])],
    });
    let body = r#"root: b0
type_params: <A, B>
params:
  l0 (a): t1
  l1 (b): t2
returns: t0
clause Where: t3 is t4, t5 is t6
locals:
  l0: Local { name: Name("a"), origin: Param }
  l1: Local { name: Name("b"), origin: Param }
blocks:
  b0: Block { stmts: [], role: Unused }
types:
  t0: Named { path: Path { segments: [Name("void")] }, args: [] }
  t1: Named { path: Path { segments: [Name("A")] }, args: [] }
  t2: Named { path: Path { segments: [Name("B")] }, args: [] }
  t3: Named { path: Path { segments: [Name("A")] }, args: [] }
  t4: Missing
  t5: Named { path: Path { segments: [Name("B")] }, args: [] }
  t6: Named { path: Path { segments: [Name("Comparable")] }, args: [] }
"#;
    let (kept, [signature_body, _]) = lower(
        "lib/a.lr",
        "function void f<A, B>(A a, B b) where A is , B is Comparable { }\n",
    );
    assert_eq!(kept, signature);
    assert_eq!(signature_body.dump(), body);
}

/// Each is what the clause beside it gives, with nothing where `Lost` stands there.
#[test]
fn a_where_that_lacks_a_type_or_has_a_comma_too_many_keeps_each_constraint_as_written() {
    let cases: [(&str, &str, &[Told]); 8] = [
        (
            "A is«», B is Comparable, C is Shape { }",
            "A is Lost, B is Comparable, C is Shape { }",
            &[NO_TYPE_AT_COMMA],
        ),
        (
            "A is Comparable, B is«», C is Shape { }",
            "A is Comparable, B is Lost, C is Shape { }",
            &[NO_TYPE_AT_COMMA],
        ),
        (
            "A is Comparable, B is Shape, C is«» { }",
            "A is Comparable, B is Shape, C is Lost { }",
            &[NO_TYPE_AT_BRACE],
        ),
        (
            "A is«»,\n  B is Comparable, C is«» { }",
            "A is Lost,\n  B is Comparable, C is Lost { }",
            &[NO_TYPE_AT_COMMA, NO_TYPE_AT_BRACE],
        ),
        (
            "A is«», C is Shape uses Locale { }",
            "A is Lost, C is Shape uses Locale { }",
            &[NO_TYPE_AT_COMMA],
        ),
        (
            "«,» B is Comparable, C is Shape { }",
            "B is Comparable, C is Shape { }",
            &[EXTRA_COMMA],
        ),
        (
            "A is Comparable, «,» C is Shape { }",
            "A is Comparable, C is Shape { }",
            &[EXTRA_COMMA],
        ),
        (
            "A is Comparable, B is Shape,«» { }",
            "A is Comparable, B is Shape { }",
            &[|| missing(NoteId::AName, "{")],
        ),
    ];
    for (path, before, after) in PLACES {
        for (marked, whole, told) in cases {
            let (src, errors) = marked_errors(&format!("{before}{marked}{after}{SHAPE}"), told);
            assert_eq!(resolve_whole_file(path, &src).errors, errors, "{src}");

            let (mut signature, bodies) = lower(path, &format!("{before}{whole}{after}{SHAPE}"));
            for clause in own_clauses(&mut signature) {
                if let Clause::Where(constraints) = clause {
                    for constraint in constraints {
                        let interface = constraint.interface.take();
                        constraint.interface = interface.filter(|ty| ty.as_str() != "Lost");
                    }
                }
            }
            let expected = bodies.map(|body| {
                body.dump().replace(
                    "Named { path: Path { segments: [Name(\"Lost\")] }, args: [] }",
                    "Missing",
                )
            });

            let (kept, bodies) = lower(path, &src);
            assert_eq!(kept, signature, "{src}");
            assert_eq!(bodies.map(|body| body.dump()), expected, "{src}");
        }
    }
}

/// A word that can't be a name is lost to its error, and the interface behind its `is` is still that
/// constraint's own: each half is what it is with `Lost` for the word, and that one missing.
#[test]
fn a_constraint_that_lacks_its_name_keeps_its_interface_and_every_other_constraint() {
    const NO_NAME: Told = || S095 { name: "string" }.into();
    for clause in [
        "«string» is Comparable, B is Shape { }",
        "A is Comparable, «string» is Shape { }",
    ] {
        for (path, before, after) in PLACES {
            let marked = format!("{before}{clause}{after}{SHAPE}");
            let (src, errors) = marked_errors(&marked, &[NO_NAME]);
            assert_eq!(resolve_whole_file(path, &src).errors, errors, "{src}");

            let (mut signature, bodies) = lower(path, &marked.replace("«string»", "Lost"));
            for clause in own_clauses(&mut signature) {
                if let Clause::Where(constraints) = clause {
                    for constraint in constraints {
                        if constraint.param.as_str() == "Lost" {
                            constraint.param = Name::missing();
                        }
                    }
                }
            }
            let expected = bodies.map(|body| {
                body.dump().replace(
                    "Named { path: Path { segments: [Name(\"Lost\")] }, args: [] }",
                    "Missing",
                )
            });
            let (kept, bodies) = lower(path, &src);
            assert_eq!(kept, signature, "{src}");
            assert_eq!(bodies.map(|body| body.dump()), expected, "{src}");
        }
    }
}

/// The constraints of the one `where` in a file, each as its type parameter and its interface,
/// with nothing for a half that's missing: as the item tree has them, for a declaration's own,
/// and as the body has them.
fn constraints(path: &str, src: &str) -> Vec<Vec<(String, String)>> {
    let (mut signature, [signature_body, block]) = lower(path, src);
    // The function inside another's body has its clauses in that body alone.
    let inside = block.inner.iter().next();
    let (body, types) = match inside {
        Some((_, inner)) => (&block, &inner.clauses),
        None => (&signature_body, &signature_body.signature_types.clauses),
    };
    let written = |ty: TypeRefId| {
        if let TypeRef::Named { path, args } = &body.types[ty] {
            assert!(args.is_empty(), "{args:?}");
            // The missing name's text is empty.
            let segments: Vec<&str> = path.segments.iter().map(Name::as_str).collect();
            segments.join(".")
        } else {
            assert_eq!(body.types[ty], TypeRef::Missing);
            String::new()
        }
    };
    let [ClauseTypes::Where(types)] = types.as_slice() else {
        panic!("one `where`: {types:?}");
    };
    let in_body = types
        .iter()
        .map(|constraint| (written(constraint.param), written(constraint.interface)));
    let mut found = vec![in_body.collect()];
    let clauses = own_clauses(&mut signature);
    if inside.is_some() {
        assert!(clauses.is_empty(), "{clauses:?}");
    } else {
        let [Clause::Where(clauses)] = clauses.as_slice() else {
            panic!("one `where`: {clauses:?}");
        };
        let in_tree = clauses.iter().map(|constraint| {
            let interface = constraint.interface.as_ref();
            let interface = interface.map_or("", WrittenType::as_str);
            (
                String::from(constraint.param.as_str()),
                String::from(interface),
            )
        });
        found.push(in_tree.collect());
    }
    found
}

/// Where the `is` is gone, or the name before it, the parser may stop reading the clause. What
/// stands behind the error is then in no constraint, and never in one of another type parameter.
#[test]
fn a_where_that_lacks_an_is_or_a_name_gives_no_interface_to_another_type_parameter() {
    let own = |param: &str, interface: &str| (String::from(param), String::from(interface));
    // What the first constraint is on, and every constraint there may be.
    for (clause, first, may_be) in [
        (
            "A, B is Shape { }",
            Some("A"),
            vec![own("A", ""), own("B", "Shape")],
        ),
        (
            "A Comparable, B is Shape { }",
            Some("A"),
            vec![own("A", ""), own("A", "Comparable"), own("B", "Shape")],
        ),
        (
            "B is Shape, A Comparable, C is Shape { }",
            Some("B"),
            vec![
                own("B", "Shape"),
                own("A", ""),
                own("A", "Comparable"),
                own("C", "Shape"),
            ],
        ),
        (
            "is Comparable, B is Shape { }",
            None,
            vec![own("", ""), own("", "Comparable"), own("B", "Shape")],
        ),
        (
            "A is Comparable, is Shape { }",
            Some("A"),
            vec![own("A", "Comparable"), own("", ""), own("", "Shape")],
        ),
    ] {
        for (path, before, after) in PLACES {
            let src = format!("{before}{clause}{after}{SHAPE}");
            for found in constraints(path, &src) {
                if first.is_some() {
                    let on = found.first().map(|(param, _)| param.as_str());
                    assert_eq!(on, first, "{src}");
                }
                for constraint in found {
                    assert!(may_be.contains(&constraint), "{constraint:?} in {src}");
                }
            }
        }
    }
}

#[test]
fn a_where_that_lacks_an_is_has_one_error() {
    let no_is: [(&str, Told); 3] = [
        ("A«», B is Shape { }", || {
            missing(NoteId::Quoted.with(["is"]), ",")
        }),
        ("A«» Comparable, B is Shape { }", || {
            missing(NoteId::Quoted.with(["is"]), "Comparable")
        }),
        ("A is Comparable, B«» { }", || {
            missing(NoteId::Quoted.with(["is"]), "{")
        }),
    ];
    for (marked, told) in no_is {
        for (path, before, after) in PLACES {
            let (src, errors) = marked_errors(&format!("{before}{marked}{after}{SHAPE}"), &[told]);
            assert_eq!(resolve_whole_file(path, &src).errors, errors, "{src}");
        }
    }
}

/// What's missing has no error of its name, and what stands beside it has its own.
#[test]
fn every_name_beside_a_lost_type_is_resolved_as_it_would_be_alone() {
    let lost = |at: &str| Found {
        at: String::from(at),
        text: String::new(),
        ..Found::saying(S020 {
            expected: NoteId::AType,
            found: NoteId::Quoted.with([","]),
            fix: NoteId::AddHere.with([NoteId::AType]),
        })
    };
    let found = resolve_whole_file(
        "a.lr",
        "function void f<A, B>(A a, B b) where A is , D is Comparable { }\n",
    );
    assert_eq!(
        found.errors,
        [lost("1:43"), not_its_type_parameter("1:46", "D", None)]
    );
    assert_eq!(
        found.names,
        [
            "1:10 void = std void",
            "1:23 A = type parameter A",
            "1:28 B = type parameter B",
            "1:39 A = type parameter A",
            "1:46 D = unknown",
            "1:51 Comparable = std Comparable",
        ]
    );

    let found = resolve_whole_file(
        "a.lr",
        "function void f<A, B>(A a, B b) where A is , B is Comparble { }\n",
    );
    assert_eq!(
        found.errors,
        [
            lost("1:43"),
            no_type_named("1:51", "Comparble", "Comparble", Some("Comparable")),
        ]
    );
    assert_eq!(
        found.names,
        [
            "1:10 void = std void",
            "1:23 A = type parameter A",
            "1:28 B = type parameter B",
            "1:39 A = type parameter A",
            "1:46 B = type parameter B",
            "1:51 Comparble = unknown",
        ]
    );
}
