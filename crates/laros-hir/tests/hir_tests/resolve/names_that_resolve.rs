//! Names a body writes that look unusual but resolve: a bare currency as `Money`'s type
//! argument (Types → Money and Currency, rule 2), a union case that shares a currency's name or a
//! built-in type's,
//! a `head`'s `meta(…)` and `link(…)` lines (API reference → 13.2 The head and the document),
//! and the standard library's names marked *later*, which are reserved rather than unknown
//! (How to read this specification: "Writing it in v1 is a compile error that says it ships
//! later", which is not "isn't declared").

use laros_base::{Idx, Name};
use laros_diagnostics::messages::F034;
use laros_hir::{
    CallArg, Expr, ExprId, FileKind, HeadEntry, Literal, Path, ResolveAnchor, StdId, StdStatus,
    Stmt,
};

use crate::resolve::whole_file::resolve_whole_file;
use crate::resolve::{
    Full, fixed, full, full_at, named_resolutions, resolve_first_item, resolve_first_signature,
    type_names,
};
use crate::same_lines::assert_same_lines;

fn pairs(items: &[(&str, &str)]) -> Vec<(String, String)> {
    items
        .iter()
        .map(|&(a, b)| (String::from(a), String::from(b)))
        .collect()
}

fn no_type(at: u32, name: &str) -> Full {
    full_at(
        ResolveAnchor::TypeSegment {
            ty: Idx::from_raw(at),
            segment: 0,
        },
        F034::Unknown { name },
        None,
    )
}

/// `Money<Inr>`, `Money<All>` (the Albanian lek) and `Money<Currency>`: a currency written bare
/// where `Money` expects one is that currency, and `Currency` is the standard library's type.
/// A type argument is lowered before its `Money`, and the parameters' types after the return
/// type.
#[test]
fn moneys_type_argument_takes_a_bare_currency() {
    let src = "function void f(Money<Inr> price, Money<All> lek, Money<Currency> any) {\n}\n";
    let (body, res) = resolve_first_signature("lib/m.lr", FileKind::Ordinary, src);
    assert_eq!(full(&res), []);
    assert_eq!(
        type_names(&body, &res),
        pairs(&[
            ("void", "std void"),
            ("Inr", "currency Inr"),
            ("Money", "std Money"),
            ("All", "currency All"),
            ("Money", "std Money"),
            ("Currency", "std Currency"),
            ("Money", "std Money"),
        ])
    );
}

/// A name in `Money`'s type argument that's no currency is looked up as a type, and `Ordr` is
/// none.
#[test]
fn a_name_in_moneys_type_argument_that_is_no_currency_is_an_unknown_type() {
    let src = "function void f(Money<Ordr> bad) {\n}\n";
    let (body, res) = resolve_first_signature("lib/m.lr", FileKind::Ordinary, src);
    assert_eq!(full(&res), [no_type(1, "Ordr")]);
    assert_eq!(
        type_names(&body, &res),
        pairs(&[
            ("void", "std void"),
            ("Ordr", "Unknown"),
            ("Money", "std Money"),
        ])
    );
}

/// "Anywhere else it's qualified: `Currency.Inr`". So in another type's arguments, a currency's bare
/// name is no type, and it's offered with its dot.
#[test]
fn a_currency_is_written_bare_only_in_moneys_type_argument() {
    let src = "function void f(List<Inr> xs, Map<string, All> m) {\n}\n";
    let (body, res) = resolve_first_signature("lib/m.lr", FileKind::Ordinary, src);
    let without_its_dot = |at, name, near| {
        let at = ResolveAnchor::TypeSegment {
            ty: Idx::from_raw(at),
            segment: 0,
        };
        let error = full_at(at, F034::Near { name, near }, None);
        fixed(error, &format!("not safe: `{near}`"))
    };
    let errors = [
        without_its_dot(1, "Inr", "Currency.Inr"),
        without_its_dot(4, "All", "Currency.All"),
    ];
    assert_eq!(full(&res), errors);
    assert_eq!(
        type_names(&body, &res),
        pairs(&[
            ("void", "std void"),
            ("Inr", "Unknown"),
            ("List", "std List"),
            ("string", "std string"),
            ("All", "Unknown"),
            ("Map", "std Map"),
        ])
    );
}

/// "Your own `union Show = All | Open | Finished` keeps its case `All`, though `All` is also a
/// currency": as a value, `All` waits for its type (the union's case); as `Money`'s type
/// argument, it's the lek.
#[test]
fn a_union_case_named_like_a_currency_stays_the_unions_case() {
    let src = concat!(
        "function Show f(Money<All> lek) {\n",
        "  Show s = All\n",
        "  return s\n",
        "}\n",
        "union Show = All | Open | Finished\n",
    );
    let (body, res) = resolve_first_item("lib/s.lr", FileKind::Ordinary, src, false);
    assert_eq!(full(&res), []);
    let s = crate::resolve::local(&body, "s").into_raw();
    assert_eq!(
        named_resolutions(&body, &res),
        pairs(&[("All", "CaseWaiting"), ("s", &format!("local s#{s}"))])
    );
    assert_eq!(type_names(&body, &res), pairs(&[("Show", "item Show")]));
    let (signature, signature_res) = resolve_first_signature("lib/s.lr", FileKind::Ordinary, src);
    assert_eq!(full(&signature_res), []);
    assert_eq!(
        type_names(&signature, &signature_res),
        pairs(&[
            ("Show", "item Show"),
            ("All", "currency All"),
            ("Money", "std Money"),
        ])
    );
}

/// A `head` holds fields and `meta(…)` and `link(…)` lines (`HeadEntry = FieldInit |
/// identifier Call`): each line is a call of the standard library's `meta` or `link`, and
/// nothing in it is an unknown name.
#[test]
fn a_heads_meta_and_link_lines_resolve_to_the_standard_library() {
    let src = concat!(
        "page BlogPostPage(string slug) {\n",
        "  head {\n",
        "    title: slug\n",
        "    meta(property: \"og:type\", content: \"article\")\n",
        "    link(rel: \"icon\", href: \"/f.png\")\n",
        "  }\n",
        "  <p>@{slug}</p>\n",
        "}\n",
    );
    let (body, res) = resolve_first_item("routes/blog/page.lr", FileKind::Page, src, false);
    assert_eq!(full(&res), []);
    let head: Vec<_> = body
        .stmts
        .iter()
        .filter_map(|(_, s)| {
            if let Stmt::Head(entries) = s {
                Some(entries.clone())
            } else {
                None
            }
        })
        .collect();
    // A field is a key and its value; a line is the call itself, `meta(…)` or `link(…)`.
    assert_eq!(
        head,
        [vec![
            HeadEntry::Field {
                key: Name::new("title"),
                value: Idx::from_raw(0),
            },
            HeadEntry::Line(Idx::from_raw(4)),
            HeadEntry::Line(Idx::from_raw(8)),
        ]]
    );
    // Each line's call is lowered as the expression it is: the callee, then its named
    // arguments, then the call.
    let e = |raw: u32| -> ExprId { Idx::from_raw(raw) };
    let path = |name: &str| Expr::Path(Path::single(Name::new(name)));
    let text = |t: &str| Expr::Lit(Literal::String(String::from(t)));
    let named = |name: &str, value: ExprId| CallArg {
        name: Some(Name::new(name)),
        value,
    };
    assert_eq!(
        body.exprs
            .iter()
            .map(|(_, x)| x.clone())
            .collect::<Vec<_>>(),
        [
            path("slug"),
            path("meta"),
            text("og:type"),
            text("article"),
            Expr::Call {
                callee: e(1),
                type_args: vec![],
                args: vec![named("property", e(2)), named("content", e(3))],
            },
            path("link"),
            text("icon"),
            text("/f.png"),
            Expr::Call {
                callee: e(5),
                type_args: vec![],
                args: vec![named("rel", e(6)), named("href", e(7))],
            },
            path("slug"),
        ]
    );
    let slug = crate::resolve::local(&body, "slug").into_raw();
    assert_eq!(
        named_resolutions(&body, &res),
        pairs(&[
            ("slug", &format!("local slug#{slug}")),
            ("meta", "std meta"),
            ("link", "std link"),
            ("slug", &format!("local slug#{slug}")),
        ])
    );
}

/// The standard library's *later* names are reserved: each resolves to its entry, with no
/// "isn't declared", so the error can say that it ships later.
#[test]
fn a_standard_library_name_marked_later_resolves_to_its_entry() {
    let later: Vec<&str> = StdId::all()
        .filter(|id| id.status() == StdStatus::Later)
        .map(StdId::name)
        .collect();
    assert_eq!(
        later,
        [
            "Breaker",
            "Component",
            "Locale",
            "hreflang",
            "latest",
            "messages",
            "t"
        ]
    );
    let src = concat!(
        "function void f(Locale l) {\n",
        "  t.greeting()\n",
        "  messages.load()\n",
        "  latest()\n",
        "  hreflang()\n",
        "}\n",
    );
    let (body, res) = resolve_first_item("lib/l.lr", FileKind::Ordinary, src, false);
    assert_eq!(full(&res), []);
    assert_eq!(
        named_resolutions(&body, &res),
        pairs(&[
            ("t", "std t"),
            ("messages", "std messages"),
            ("latest", "std latest"),
            ("hreflang", "std hreflang"),
        ])
    );
    assert_eq!(type_names(&body, &res), []);
    let (signature, signature_res) = resolve_first_signature("lib/l.lr", FileKind::Ordinary, src);
    assert_eq!(full(&signature_res), []);
    assert_eq!(
        type_names(&signature, &signature_res),
        pairs(&[("void", "std void"), ("Locale", "std Locale")])
    );
}

/// "In braces, a bare name in front of a `:` is always a name, never a variable" (Expressions → Literals), so it
/// refers to nothing, like a record's field. In parentheses it's a value like any other, and so is a longer key.
#[test]
fn a_bare_key_in_braces_is_never_the_variable_of_that_name() {
    let src = concat!(
        "function void f(number k) {\n",
        "  f({ k: 1, \"b\": 2 })\n",
        "  f({ \"b\": 2, k: 1, mode: k })\n",
        "  f({ 2: k, k: 1, Red: 3 })\n",
        "  f({ (k): 1, k + 1: 2 })\n",
        "  f({ k: 1, mode: k })\n",
        "}\n",
    );
    let file = resolve_whole_file("lib/a.lr", src);
    assert_eq!(file.errors, []);
    assert_eq!(
        file.names,
        [
            "1:10 void = std void",
            "1:17 number = std number",
            "2:3 f = function f",
            "3:3 f = function f",
            "3:27 k = local 1:24",
            "4:3 f = function f",
            "4:10 k = local 1:24",
            "5:3 f = function f",
            "5:8 k = local 1:24",
            "5:15 k = local 1:24",
            "6:3 f = function f",
            "6:19 k = local 1:24",
        ]
    );
}

/// "Any other capitalized member is a new case … That holds when a built-in type has the same name:
/// `union PostState = Draft | Published` has a case `Draft`" (Types → Unions, rule 4). "A case with a
/// built-in type's name is found as that type, and type checking looks at the union's cases first"
/// (Compiler → 10. The front end → Name resolution).
#[test]
fn a_case_with_a_built_in_types_name_resolves_to_that_type_until_type_checking() {
    let returned = (
        "function PostState f() { return Draft }",
        r#"root: b0
blocks:
  b0: Block { stmts: [Idx(0)], role: Value }
stmts:
  s0: Return(Some(Idx(0)))
exprs:
  e0: Path(Path { segments: [Name("Draft")] })
"#,
        r#"expr_resolutions:
  e0: Std(StdId { name: "Draft", kind: Api })
"#,
    );
    let tested = (
        "function boolean f(PostState s) { return s is Draft }",
        r#"root: b0
params:
  l0 (s)
locals:
  l0: Local { name: Name("s"), origin: Param }
blocks:
  b0: Block { stmts: [Idx(0)], role: Value }
stmts:
  s0: Return(Some(Idx(1)))
exprs:
  e0: Path(Path { segments: [Name("s")] })
  e1: Is { value: Idx(0), target: Idx(0) }
types:
  t0: Named { path: Path { segments: [Name("Draft")] }, args: [] }
"#,
        r#"expr_resolutions:
  e0: Local(Idx(0))
type_resolutions:
  t0: Std(StdId { name: "Draft", kind: Api })
"#,
    );
    let matched = (
        "function number f(PostState s) { return match (s) { Draft => 1; Published => 2 } }",
        r#"root: b0
params:
  l0 (s)
locals:
  l0: Local { name: Name("s"), origin: Param }
blocks:
  b0: Block { stmts: [Idx(0)], role: Value }
stmts:
  s0: Return(Some(Idx(3)))
exprs:
  e0: Path(Path { segments: [Name("s")] })
  e1: Lit(Number(1))
  e2: Lit(Number(2))
  e3: Match { value: Idx(0), arms: [MatchArm { pat: Idx(0), body: Expr(Idx(1)) }, MatchArm { pat: Idx(1), body: Expr(Idx(2)) }], role: Value }
pats:
  p0: Case { path: Path { segments: [Name("Draft")] }, args: None }
  p1: Case { path: Path { segments: [Name("Published")] }, args: None }
"#,
        r#"expr_resolutions:
  e0: Local(Idx(0))
pat_resolutions:
  p0: Std(StdId { name: "Draft", kind: Api })
  p1: CaseWaiting
"#,
    );
    for (function, body, resolution) in [returned, tested, matched] {
        let src = format!("{function}\nunion PostState = Draft | Published\n");
        let (lowered, res) = resolve_first_item("lib/a.lr", FileKind::Ordinary, &src, false);
        assert_same_lines!(lowered.dump(), body, "{src}");
        assert_same_lines!(res.dump(), resolution, "{src}");
    }
}
