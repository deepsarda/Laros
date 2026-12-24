//! The sources, and what's visited in each.

mod place_of_each_node;

use laros_diagnostics::Code;
use laros_hir::{
    Body, BodyOwner, BodySourceMap, lower_body, lower_item_tree, lower_signature_body,
};
use laros_syntax::{SyntaxNode, parse_file};

use crate::fp;

/// A piece of source, and what's visited there.
type Row = (&'static str, &'static str);

const STATEMENTS: &[Row] = &[
    ("A a = b", "stmt Value, type A, b"),
    ("@a(b, c) @d mut A e = f", "stmt Value, b, c, type A, f"),
    ("ref A a", "stmt Ref, type A"),
    ("mount A a = b", "stmt Mount, type A, b"),
    (
        "mount A a = b cleanup { c() }",
        "stmt Mount, type A, b, {, stmt Expr, Call, c",
    ),
    ("effect { a() }", "stmt Effect, {, stmt Expr, Call, a"),
    (
        "effect { a() } cleanup { b() }",
        "stmt Effect, {, stmt Expr, Call, a, {, stmt Expr, Call, b",
    ),
    (
        "function void g() { a() }",
        "stmt Function, function, type void, {, stmt Expr, Call, a",
    ),
    (
        "@a(b) @c(d, e) function A<B> g<T>(C? c = h, D d = i) \
         where T is E, T is F requires G, H uses I reports J { j() }",
        "stmt Function, function, b, d, e, type A, type B, \
         type Nullable, type C, h, type D, i, \
         type T, type E, type T, type F, type G, type H, type I, type J, \
         {, stmt Expr, Call, j",
    ),
    // The one exception to written order: a function type's parameters come before its return
    // type also where it's spelled as a function, `B b(C c)`.
    (
        "function A g(B b(C c, D? d)) { e() }",
        "stmt Function, function, type A, type Function, type C, type Nullable, type D, type B, \
         {, stmt Expr, Call, e",
    ),
    ("a = b", "stmt Assign, a, b"),
    ("a.b += c", "stmt Assign, .b, a, c"),
    ("a()", "stmt Expr, Call, a"),
    ("if (a) { b() }", "stmt If, a, {, stmt Expr, Call, b"),
    (
        "if (a) { b() } else { c() }",
        "stmt If, a, {, stmt Expr, Call, b, {, stmt Expr, Call, c",
    ),
    (
        "if (a) { b() } else if (c) { d() } else { e() }",
        "stmt If, a, {, stmt Expr, Call, b, \
         stmt If, c, {, stmt Expr, Call, d, {, stmt Expr, Call, e",
    ),
    (
        "for (A a of b) { c() }",
        "stmt For, type A, b, {, stmt Expr, Call, c",
    ),
    (
        "for (A a of b; key c) { d() }",
        "stmt For, type A, b, c, {, stmt Expr, Call, d",
    ),
    ("while (a) { break }", "stmt While, a, {, stmt Break"),
    ("while (a) { continue }", "stmt While, a, {, stmt Continue"),
    ("return", "stmt Return"),
    ("return a", "stmt Return, a"),
    (
        "after response { a() }",
        "stmt AfterResponse, {, stmt Expr, Call, a",
    ),
];

/// Each stands behind a `return`.
const VALUES: &[Row] = &[
    ("a", "a"),
    ("1", "Number(1)"),
    ("a.b", ".b, a"),
    ("a[b]", "Index, a, b"),
    ("a<B, C>(d, e: f)", "Call, a, type B, type C, d, f"),
    ("a?.b.c", ".c, .b, a"),
    ("(a?.b).c", ".c, ChainEnd, .b, a"),
    ("(a?.b)[c]", "Index, ChainEnd, .b, a, c"),
    ("(a?.b)(c)", "Call, ChainEnd, .b, a, c"),
    ("!a", "Unary, a"),
    ("a + b", "Binary, a, b"),
    ("a is B<C>", "Is, a, type B, type C"),
    ("a()?", "Try, Call, a"),
    ("if (a) b else c", "If, a, b, c"),
    (
        "if (a) { b } else { c }",
        "If, a, Block, {, stmt Expr, b, Block, {, stmt Expr, c",
    ),
    (
        "match (a) { B => c; D => { d }; _ => raise e }",
        "Match, a, pat B, c, pat D, {, stmt Expr, d, pat Wildcard, Raise, e",
    ),
    ("match (a) { B => raise }", "Match, a, pat B, Raise"),
    (
        "(A a, B b) => c(d)",
        "Lambda, lambda, type A, type B, {, stmt Expr, Call, c, d",
    ),
    ("() => a = b", "Lambda, lambda, {, stmt Assign, a, b"),
    ("() => { a() }", "Lambda, lambda, {, stmt Expr, Call, a"),
    ("[a, b]", "List, a, b"),
    ("{ a: b, c: d }", "Braces, b, d"),
    (
        "{ \"a\": b, \"c\": d }",
        "Map, String(\"a\"), b, String(\"c\"), d",
    ),
    ("{}", "EmptyBraces"),
    ("A { b: c, d: e }", "Record, type A, c, e"),
    ("\"${a} b ${c}\"", "Str, a, c"),
    ("sql\"${a} b ${c}\"", "Str, sql, a, c"),
    ("<p>@{a}</p>", "Element, <p>, a"),
    ("after(a) { b() }", "Timer, a, {, stmt Expr, Call, b"),
    ("every(a) { b() }", "Timer, a, {, stmt Expr, Call, b"),
    (
        "everyFrame(A<B> a) { b() }",
        "Timer, type A, type B, {, stmt Expr, Call, b",
    ),
    ("notFound", "NotFound"),
    ("nothing", "Nothing"),
    ("null", "Null"),
    ("self", "SelfValue"),
];

/// Each is the pattern of an arm.
const PATTERNS: &[Row] = &[
    ("_", "pat Wildcard"),
    ("1", "pat Lit"),
    ("\"a\"", "pat Lit"),
    ("null", "pat Null"),
    ("A", "pat A"),
    ("A(b, _)", "pat A, pat b, pat Wildcard"),
    (
        "A.B(C(d), null, e)",
        "pat A.B, pat C, pat d, pat Null, pat e",
    ),
    ("A<B> c", "pat c, type A, type B"),
    ("A c | B c", "pat Or, pat c, type A, pat c, type B"),
    (
        "A(b, 1 | null) | C",
        "pat Or, pat A, pat b, pat Or, pat Lit, pat Null, pat C",
    ),
];

/// Each is the type of a value.
const TYPES: &[Row] = &[
    ("A", "type A"),
    ("A.B", "type A.B"),
    ("A<B, C<D>>", "type A, type B, type C, type D"),
    ("A?", "type Nullable, type A"),
    (
        "(A, B?) => C",
        "type Function, type A, type Nullable, type B, type C",
    ),
    (
        "A<(B<C>) => D?>",
        "type A, type Function, type B, type C, type Nullable, type D",
    ),
];

/// Each stands in a component.
const MARKUP: &[Row] = &[
    (
        "<p a b=\"c\" d=\"e @{f} g @{h}\" i=@{j} on:click=@{() => k()} class:l=@{m}>n</p>",
        "stmt Markup, <p>, f, h, j, Lambda, handler, {, stmt Expr, Call, k, m",
    ),
    (
        "<A b=@{<p>@{c}</p>}>@{d}<br /></A>",
        "stmt Markup, <A>, Element, <p>, c, d, <br>",
    ),
    (
        "<p>@{A a = b; c}</p>",
        "stmt Markup, <p>, Block, {, stmt Value, type A, b, stmt Expr, c",
    ),
    (
        "<p>a @{b}<i>@{c}</i> @if (d) { <b>@{e}</b> } f @{g}</p>",
        "stmt Markup, <p>, b, <i>, c, stmt If, d, {, stmt Markup, <b>, e, g",
    ),
    (
        "<ul>@for (A a of b; key c) { <li>@{d}</li> }</ul>",
        "stmt Markup, <ul>, stmt For, type A, b, c, {, stmt Markup, <li>, d",
    ),
    (
        "<p>@match (a) { B => <b>@{c}</b>; _ => { <i>@{d}</i> } }</p>",
        "stmt Markup, <p>, stmt Expr, Match, a, pat B, Element, <b>, c, \
         pat Wildcard, {, stmt Markup, <i>, d",
    ),
    (
        "<Boundary><p>@{a}</p>@catch (e, retry) { <i>@{b}</i> }</Boundary>",
        "stmt Markup, <Boundary>, <p>, a, stmt Catch, {, stmt Markup, <i>, b",
    ),
    ("style { p { color: red } }", "stmt Style"),
];

/// Each stands in a test.
const IN_A_TEST: &[Row] = &[
    ("mock a.b => c", "stmt Mock, .b, a, c"),
    ("assert a", "stmt Assert, a"),
    ("provide a", "stmt Provide, a"),
];

/// A whole file of one declaration: its path and its text, then what's visited in its block body
/// and in its signature body.
type File = (&'static str, &'static str, &'static str, &'static str);

/// A signature body holds the types its declaration writes, "then its code": each attribute's
/// arguments and each default, member by member.
const DECLARATIONS: &[File] = &[
    (
        "lib/a.lr",
        "@a(b) @c(d, e) function A<B> f<T>(C? c = h, D d = i) \
         where T is E, T is F requires G, H uses I reports J { j() }\n",
        "stmt Expr, Call, j",
        "type A, type B, type Nullable, type C, type D, \
         type T, type E, type T, type F, type G, type H, type I, type J, b, d, e, h, i",
    ),
    (
        "components/c.component.lr",
        "@a(b) component C(A a = c, (B) => D d) { <p>@{e}</p> }\n",
        "stmt Markup, <p>, e",
        "type A, type Function, type B, type D, b, c",
    ),
    // Both spellings of a function type, `A a(B b)` and `(H) => I`, are one kind of node, and
    // visited in one order: the parameters, then the return type.
    (
        "components/c.component.lr",
        "component C(A a(B b, C<D> c), E d(F e(G f), (H) => I g)) { <p>@{j}</p> }\n",
        "stmt Markup, <p>, j",
        "type Function, type B, type C, type D, type A, \
         type Function, type Function, type G, type F, type Function, type H, type I, type E",
    ),
    (
        "routes/a/page.lr",
        "page P(A a) {\n  head { title: b; meta(c: d) }\n  <p>@{e}</p>\n}\n",
        "stmt Head, b, Call, meta, d, stmt Markup, <p>, e",
        "type A",
    ),
    (
        "routes/a/layout.lr",
        "layout L(A a) { <p>@{b}</p> }\n",
        "stmt Markup, <p>, b",
        "type A",
    ),
    (
        "lib/a.store.lr",
        "store S { mut A a = b }\n",
        "stmt Value, type A, b",
        "",
    ),
    ("lib/a.lr", "A<B> a = c\n", "stmt Expr, c", "type A, type B"),
    (
        "lib/a.lr",
        "@a(b) record R { @c(d) A e = f; @g(h, i) @j B<C> k }\n",
        "",
        "type A, type B, type C, b, d, f, h, i",
    ),
    (
        "lib/a.lr",
        "@a(b) union U = @c(d) A(@e(f) B g, C h) | type D<E> | F<G> | @i(j) H\n",
        "",
        "type B, type C, type D, type E, type F, type G, b, d, f, j",
    ),
    (
        "db/a.lr",
        "@a(b) tag T(@c(d) A e, @f(g) B h)\n",
        "",
        "type A, type B, b, d, g",
    ),
    ("lib/a.lr", "newtype N(A<B>)\n", "", "type A, type B"),
    ("lib/a.lr", "a.b = c\n", "stmt Assign, .b, a, c", ""),
    (
        "lib/a.lr",
        "impl A for B { function void f(C c) { d() } }\n",
        "",
        "type A, type B",
    ),
    (
        "blog.content.lr",
        "collection C from \"./a/*.md\" { @b(c) A d = e; B<D> f }\n",
        "",
        "type A, type B, type D, c, e",
    ),
    ("lib/a.lr", "@a(b) cookie A<B> c\n", "", "type A, type B, b"),
    ("lib/a.lr", "metric A<B> c\n", "", "type A, type B"),
    ("lib/a.lr", "@a(b) session A\n", "", "type A, b"),
    (
        "app.config.lr",
        concat!(
            "config {\n",
            "  a: b\n",
            "  c {\n",
            "    d: e\n",
            "    env { A f = g; @h(i) B j }\n",
            "    k { l: m }\n",
            "  }\n",
            "  env { @n(o, p) @q C r = s; D t }\n",
            "}\n",
        ),
        "stmt Setting, b, stmt Setting, stmt Setting, e, stmt EnvDefault, g, \
         stmt Setting, stmt Setting, m, stmt EnvDefault, s",
        "type A, type B, type C, type D, i, o, p",
    ),
];

/// A piece of source with one error, its code, and what's visited there.
type Broken = (&'static str, Code, &'static str);

/// What's missing, or refused, is a node too. Each stands in a function.
const BROKEN: &[Broken] = &[
    ("enum A { B }", Code::S156, "stmt Refused"),
    (
        "else { a() }",
        Code::S075,
        "stmt Missing, stmt Expr, Block, {, stmt Expr, Call, a",
    ),
    ("A a", Code::S085, "stmt Value, type Valueless, type A"),
    (
        "mut A<B>? a",
        Code::S032,
        "stmt Value, type Valueless, type Nullable, type A, type B",
    ),
    ("A a =", Code::S065, "stmt Value, type A, Missing"),
    // A parameter lost to an error is visited at its place, as a type that's missing.
    (
        "function void g(A a, { b }, C c = d) { e() }",
        Code::S108,
        "stmt Function, function, type void, type A, type Missing, type C, d, \
         {, stmt Expr, Call, e",
    ),
    (
        "a((B b, [c], D d) => e)",
        Code::S108,
        "stmt Expr, Call, a, Lambda, lambda, type B, type Missing, type D, {, stmt Expr, e",
    ),
    ("a =", Code::S065, "stmt Assign, a, Missing"),
    (
        "if (let a = b) { c() }",
        Code::S176,
        "stmt If, Refused, b, {, stmt Expr, Call, c",
    ),
    (
        "a = b is",
        Code::S065,
        "stmt Assign, a, Is, b, type Missing",
    ),
    ("a = (b := c)", Code::S173, "stmt Assign, a, Refused, c"),
    (
        "a = match (b) { + => c }",
        Code::S020,
        "stmt Assign, a, Match, b, pat Missing, c",
    ),
    // It's read as the `!(b is C)` that its error says to write.
    (
        "a = b is not C",
        Code::S149,
        "stmt Assign, a, Unary, Is, b, type C",
    ),
    // The names that the fields of the case would have given are refused.
    (
        "a = b is C(d)",
        Code::S170,
        "stmt Assign, a, Refused, Is, b, type C",
    ),
    (
        "a = b is not C(d)",
        Code::S149,
        "stmt Assign, a, Refused, Unary, Is, b, type C",
    ),
    ("a = \"b ${}\"", Code::S065, "stmt Assign, a, Str, Missing"),
    (
        "a = match (b) { C( => d }",
        Code::S081,
        "stmt Assign, a, Match, b, pat C, pat Missing, d",
    ),
];

/// A file of one declaration, with the codes of its syntax errors and what's visited in its two
/// bodies.
pub(super) struct Source {
    pub(super) path: &'static str,
    pub(super) src: String,
    codes: Vec<Code>,
    /// What's visited in its block body.
    pub(super) block: String,
    /// What's visited in its signature body: a function's return type is one of the types a
    /// signature writes, `void` too.
    pub(super) signature: &'static str,
}

/// Each of `rows` in the braces of `head`, `before` it and `after` it there.
fn in_braces(
    rows: &[Row],
    (path, head): Row,
    (before, after): Row,
    (visited_before, visited_after): Row,
) -> Vec<Source> {
    let signature = if head == FUNCTION.1 { "type void" } else { "" };
    let rows = rows.iter();
    rows.map(|(piece, visited)| Source {
        path,
        src: format!("{head} {{\n  {before}{piece}{after}\n}}\n"),
        codes: vec![],
        block: format!("{visited_before}{visited}{visited_after}"),
        signature,
    })
    .collect()
}

const FUNCTION: Row = ("lib/a.lr", "function void f()");
const COMPONENT: Row = ("components/c.component.lr", "component C()");
const TEST: Row = ("lib/a.test.lr", "test \"t\"");
const NOTHING: Row = ("", "");

pub(super) fn statements() -> Vec<Source> {
    in_braces(STATEMENTS, FUNCTION, NOTHING, NOTHING)
}

pub(super) fn values() -> Vec<Source> {
    in_braces(VALUES, FUNCTION, ("return ", ""), ("stmt Return, ", ""))
}

pub(super) fn patterns() -> Vec<Source> {
    in_braces(
        PATTERNS,
        FUNCTION,
        ("return match (x) { ", " => y }"),
        ("stmt Return, Match, x, ", ", y"),
    )
}

pub(super) fn types() -> Vec<Source> {
    in_braces(TYPES, FUNCTION, ("", " x = y"), ("stmt Value, ", ", y"))
}

pub(super) fn markup_and_tests() -> Vec<Source> {
    let mut sources = in_braces(MARKUP, COMPONENT, NOTHING, NOTHING);
    sources.extend(in_braces(IN_A_TEST, TEST, NOTHING, NOTHING));
    sources
}

pub(super) fn declarations() -> Vec<Source> {
    let files = DECLARATIONS.iter();
    files
        .map(|&(path, src, block, signature)| Source {
            path,
            src: String::from(src),
            codes: vec![],
            block: String::from(block),
            signature,
        })
        .collect()
}

pub(super) fn broken() -> Vec<Source> {
    let in_a_function = BROKEN.iter().map(|&(piece, code, visited)| Source {
        path: "lib/a.lr",
        src: format!("function void f() {{\n  {piece}\n}}\n"),
        codes: vec![code],
        block: String::from(visited),
        signature: "type void",
    });
    let elsewhere = [
        (
            "components/c.component.lr",
            "component C() {\n  <p a=>@{b}</p>\n}\n",
            "stmt Markup, <p>, b",
        ),
        (
            "app.config.lr",
            "config {\n  a:\n  b: c\n}\n",
            "stmt Setting, Missing, stmt Setting, c",
        ),
    ];
    let elsewhere = elsewhere.map(|(path, src, visited)| Source {
        path,
        src: String::from(src),
        codes: vec![Code::S065],
        block: String::from(visited),
        signature: "",
    });
    in_a_function.chain(elsewhere).collect()
}

type Mapped = (Body, BodySourceMap);

impl Source {
    /// Its block body and its signature body.
    #[track_caller]
    pub(super) fn lower(&self) -> (Body, Body) {
        let (_, (block, _), (signature, _)) = self.lower_with_maps();
        (block, signature)
    }

    /// Its tree, then its block body and its signature body, each with its source map.
    #[track_caller]
    fn lower_with_maps(&self) -> (SyntaxNode, Mapped, Mapped) {
        let Self { path, src, .. } = self;
        let file = fp(path);
        let parsed = parse_file(&file, src);
        assert_eq!(parsed.syntax().text(), src.as_str());
        let codes: Vec<Code> = parsed.errors().iter().map(|error| error.code).collect();
        assert_eq!(codes, self.codes, "{src}");
        let (tree, map) = lower_item_tree(&file, &parsed.syntax());
        let decl = map.item_ptr(&tree.items[0].key).expect("a declaration");
        let decl = decl.to_node(&parsed.syntax());
        let owner = BodyOwner::cast(decl).expect("a declaration");
        let (block, signature) = (lower_body(&owner), lower_signature_body(&owner));
        assert_eq!(block.0.diagnostics, vec![], "{src}");
        assert_eq!(signature.0.diagnostics, vec![], "{src}");
        (parsed.syntax(), block, signature)
    }
}
