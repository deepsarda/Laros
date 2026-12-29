//! Everything a signature writes after its parameters, the names of the attributes in it and before it, and a
//! design token's value: what the item tree keeps of them, and the types the signature body holds (Compiler →
//! 10. The front end → Name resolution, and Bodies). Whether a caller may call a function goes by its
//! `requires`, so a clause that got lost would let anyone in.

use laros_base::Name;
use laros_hir::{
    BodyOwner, CallableSig, Clause, ConfigItem, Constraint, EnvEntry, Field, FunctionSig, Member,
    Param, RecordSig, Signature, TokenEntry, TokenGroup, UnionSig, WrittenType, lower_item_tree,
};
use laros_syntax::parse_file;

use crate::alone::lower_signature_alone;
use crate::fp;
use crate::same_lines::assert_same_lines;

/// Each declaration of `src`, as the item tree keeps its attributes' names and its signature, and as its
/// signature body prints.
#[track_caller]
fn signatures(path: &str, src: &str) -> Vec<(Vec<Name>, Signature, String)> {
    let file = fp(path);
    let parsed = parse_file(&file, src);
    assert_eq!(parsed.errors(), &[]);
    assert_eq!(parsed.syntax().text(), src);
    let (tree, map) = lower_item_tree(&file, &parsed.syntax());
    tree.items
        .iter()
        .map(|item| {
            let decl = map.item_ptr(&item.key).expect("a declaration");
            let owner = BodyOwner::cast(decl.to_node(&parsed.syntax())).expect("a declaration");
            let (body, _) = lower_signature_alone(&owner);
            (item.attrs.clone(), item.signature.clone(), body.dump())
        })
        .collect()
}

/// What the item tree keeps of each declaration of `src`: its attributes' names and its signature.
#[track_caller]
fn kept(path: &str, src: &str) -> Vec<(Vec<Name>, Signature)> {
    signatures(path, src)
        .into_iter()
        .map(|(attrs, signature, _)| (attrs, signature))
        .collect()
}

fn names(names: &[&str]) -> Vec<Name> {
    names.iter().copied().map(Name::new).collect()
}

fn param(ty: &str, name: &str, has_default: bool) -> Param {
    Param {
        attrs: vec![],
        ty: Some(WrittenType::new(ty)),
        name: Name::new(name),
        params: None,
        has_default,
    }
}

fn types(types: &[&str]) -> Vec<WrittenType> {
    types.iter().copied().map(WrittenType::new).collect()
}

/// A `where`, each constraint of it as its type parameter and that one's interface.
fn where_clause(constraints: &[(&str, &str)]) -> Clause {
    let constraints = constraints.iter().map(|(param, interface)| Constraint {
        param: Name::new(param),
        interface: Some(WrittenType::new(*interface)),
    });
    Clause::Where(constraints.collect())
}

/// "Clause = Constraint | "requires" TypeList | "uses" TypeList | "reports" Type"
/// (Effects and contexts → Clauses), all four, with the lists that may hold more than one.
#[test]
fn a_function_keeps_every_clause_it_writes_with_all_it_names() {
    let src = concat!(
        "expose function Report build<T, U>(T first, U second = none) ",
        "where T is Comparable, U is TextForm requires Viewer, Admin uses Locale, Currency? ",
        "reports Progress { }\n",
    );
    let signature = Signature::Function(FunctionSig {
        returns: Some(WrittenType::new("Report")),
        type_params: names(&["T", "U"]),
        params: vec![param("T", "first", false), param("U", "second", true)],
        clauses: vec![
            where_clause(&[("T", "Comparable"), ("U", "TextForm")]),
            Clause::Requires(types(&["Viewer", "Admin"])),
            Clause::Uses(types(&["Locale", "Currency ?"])),
            Clause::Reports(types(&["Progress"])),
        ],
    });
    let body = r#"root: b0
type_params: <T, U>
params:
  l0 (first): t1
  l1 (second): t2
returns: t0
clause Where: t3 is t4, t5 is t6
clause Requires: t7, t8
clause Uses: t9, t11
clause Reports: t12
locals:
  l0: Local { name: Name("first"), origin: Param }
  l1: Local { name: Name("second"), origin: Param }
blocks:
  b0: Block { stmts: [], role: Unused }
exprs:
  e0: Path(Path { segments: [Name("none")] })
types:
  t0: Named { path: Path { segments: [Name("Report")] }, args: [] }
  t1: Named { path: Path { segments: [Name("T")] }, args: [] }
  t2: Named { path: Path { segments: [Name("U")] }, args: [] }
  t3: Named { path: Path { segments: [Name("T")] }, args: [] }
  t4: Named { path: Path { segments: [Name("Comparable")] }, args: [] }
  t5: Named { path: Path { segments: [Name("U")] }, args: [] }
  t6: Named { path: Path { segments: [Name("TextForm")] }, args: [] }
  t7: Named { path: Path { segments: [Name("Viewer")] }, args: [] }
  t8: Named { path: Path { segments: [Name("Admin")] }, args: [] }
  t9: Named { path: Path { segments: [Name("Locale")] }, args: [] }
  t10: Named { path: Path { segments: [Name("Currency")] }, args: [] }
  t11: Nullable(Idx(10))
  t12: Named { path: Path { segments: [Name("Progress")] }, args: [] }
signature_entries:
  param_defaults: (Idx(1), Idx(0))
"#;
    let [(attrs, kept, found)] = &signatures("lib/a.server.lr", src)[..] else {
        panic!("one declaration: {src}");
    };
    assert_eq!(*attrs, []);
    assert_eq!(*kept, signature);
    assert_same_lines!(found, body);
}

/// The declarations beside a function that take a clause.
#[test]
fn a_component_a_page_and_a_layout_keep_their_clauses() {
    let sig = |type_params: &[&str], params, clauses| CallableSig {
        type_params: names(type_params),
        params,
        clauses,
    };
    let requires = Clause::Requires(types(&["Viewer"]));
    let uses = Clause::Uses(types(&["Locale"]));
    let children = param("Markup", "children", false);
    for (path, src, signature, clauses) in [
        (
            "ui/list.component.lr",
            "component List<T>(T item) uses Locale { }\n",
            Signature::Component(sig(
                &["T"],
                vec![param("T", "item", false)],
                vec![uses.clone()],
            )),
            "clause Uses: t1\n",
        ),
        (
            "routes/page.lr",
            "page Home() requires Viewer uses Locale { }\n",
            Signature::Page(sig(&[], vec![], vec![requires.clone(), uses.clone()])),
            "clause Requires: t0\nclause Uses: t1\n",
        ),
        (
            "routes/layout.lr",
            "layout Shell(Markup children) uses Locale requires Viewer { }\n",
            Signature::Layout(sig(&[], vec![children], vec![uses, requires])),
            "clause Uses: t1\nclause Requires: t2\n",
        ),
    ] {
        let [(attrs, kept, body)] = &signatures(path, src)[..] else {
            panic!("one declaration: {src}");
        };
        assert_eq!(*attrs, [], "{src}");
        assert_eq!(*kept, signature, "{src}");
        let written: String = body
            .lines()
            .filter(|line| line.starts_with("clause "))
            .map(|line| format!("{line}\n"))
            .collect();
        assert_eq!(written, clauses, "{src}");
    }
}

/// Later stages find an attribute by its name here, as the check of the routes' URLs does with `@get` (Compiler →
/// 14. Keys and the route graph → Routes). So a declaration, a field, a case and what a case holds each keep all
/// of theirs, in written order. A variable of `env` has only the one.
#[test]
fn a_declaration_a_field_a_case_and_a_parameter_keep_the_names_of_all_their_attributes() {
    let src = concat!(
        "@public @rateLimit(10 per 1m, by: Ip)\n",
        "expose function void save(string to) { }\n",
        "record Person { @email @named(\"mail\") string email }\n",
        "union SaveError = @status(404) @named(\"gone\") Gone",
        "(@length(max: 9) @named(\"who\") string name)\n",
    );
    let save = Signature::Function(FunctionSig {
        returns: Some(WrittenType::new("void")),
        type_params: vec![],
        params: vec![param("string", "to", false)],
        clauses: vec![],
    });
    let person = Signature::Record(RecordSig {
        type_params: vec![],
        fields: vec![Field {
            attrs: names(&["email", "named"]),
            ty: Some(WrittenType::new("string")),
            name: Name::new("email"),
            has_default: false,
        }],
    });
    let error = Signature::Union(UnionSig {
        type_params: vec![],
        members: vec![Member {
            attrs: names(&["status", "named"]),
            ty: None,
            name: Name::new("Gone"),
            params: Some(vec![Param {
                attrs: names(&["length", "named"]),
                ..param("string", "name", false)
            }]),
        }],
    });
    assert_eq!(
        kept("lib/a.server.lr", src),
        [
            (names(&["public", "rateLimit"]), save),
            (vec![], person),
            (vec![], error),
        ]
    );

    let config = Signature::Config {
        items: vec![ConfigItem::Env(EnvEntry {
            attrs: names(&["masked"]),
            is_public: false,
            ty: Some(WrittenType::new("string")),
            name: Name::new("key"),
            has_default: false,
        })],
    };
    assert_eq!(
        kept("app.config.lr", "config { env { @masked string key } }\n"),
        [(vec![], config)]
    );
}

/// "DesignToken = identifier ":" ( string_lit | css_number )" (Declarations → Other
/// declarations): each value as written, with its unit, and a string's tokens one space apart.
#[test]
fn a_design_token_keeps_its_value_as_written() {
    let src = concat!(
        "tokens {\n",
        "  color { text: \"#1a1a1a\", accent: \"var(--x, red)\" }\n",
        "  space { sm: 4px, md: 1.5rem, half: 50%, none: 0 }\n",
        "}\n",
        "theme Dark {\n",
        "  color { text: \"#f1f1f1\" }\n",
        "}\n",
    );
    let group = |name: &str, entries: &[(&str, &str)]| TokenGroup {
        name: Name::new(name),
        entries: entries
            .iter()
            .map(|&(name, value)| TokenEntry {
                name: Name::new(name),
                value: value.into(),
            })
            .collect(),
    };
    let tokens = Signature::Tokens {
        groups: vec![
            group(
                "color",
                &[("text", "\" #1a1a1a \""), ("accent", "\" var(--x, red) \"")],
            ),
            group(
                "space",
                &[
                    ("sm", "4px"),
                    ("md", "1.5rem"),
                    ("half", "50%"),
                    ("none", "0"),
                ],
            ),
        ],
    };
    let dark = Signature::Theme {
        groups: vec![group("color", &[("text", "\" #f1f1f1 \"")])],
    };
    assert_eq!(kept("tokens.lr", src), [(vec![], tokens), (vec![], dark)]);
}
