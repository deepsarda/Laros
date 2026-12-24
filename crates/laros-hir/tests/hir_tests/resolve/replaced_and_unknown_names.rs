//! A name found nowhere is one error: the replaced-JavaScript message when the table knows
//! the name (API reference → 3.10 JavaScript globals and what replaces them; Compiler → 10. The
//! front end → Name resolution → Scopes inside a body, rule 4), whether it stands in code or is a
//! component element, and otherwise "isn't declared". A capitalized name in a pattern is a union
//! case whatever its spelling, so it waits for the value's type. Or-pattern alternatives must
//! bind the same names.

use laros_base::{ArenaMap, Name};
use laros_diagnostics::Code;
use laros_hir::{
    Body, BodyResolution, ElementId, FileKind, Pat, PatId, Path, Resolution, ResolveAnchor,
};

use crate::resolve::{local, resolve_first_item};
use crate::{body_anchor, related_local, render_diag_fix, render_diag_message};

type Full = (Code, ResolveAnchor, String, String);

fn full(res: &BodyResolution) -> Vec<Full> {
    assert!(res.diagnostics.iter().all(|d| related_local(d).is_none()));
    res.diagnostics
        .iter()
        .map(|d| {
            (
                d.code,
                body_anchor(d),
                render_diag_message(d.code, &d.args),
                render_diag_fix(d.code, &d.args),
            )
        })
        .collect()
}

/// `F008` for the JavaScript name `js`, whose replacement is `laros` (API reference → 3.10
/// JavaScript globals and what replaces them, its right column), in the words of Modules →
/// Replaced JavaScript built-ins: "Laros has no `setTimeout`." / "Use `after(500ms) { ... }`
/// to run code once, or `every(...)` to repeat."
fn replaced(anchor: ResolveAnchor, js: &str, laros: &str) -> Full {
    (
        Code::F008,
        anchor,
        format!("Laros has no `{js}`"),
        format!("Use {laros}."),
    )
}

/// The table's replacement for `Math` written alone: its rows for `Math`'s functions, `round`
/// and `random`.
const MATH: &str = "`math.…`, and `random.number()` for a random number";

/// The table's row for `Date` and `Date.now()`: "`time.now()` and the date types".
const DATE: &str = "`time.now()` and the date types";

fn case_pat(body: &Body, name: &str, nth: usize) -> PatId {
    let want = Path::single(Name::new(name));
    body.pats
        .iter()
        .filter(|(_, p)| matches!(p, Pat::Case { path, .. } if *path == want))
        .map(|(id, _)| id)
        .nth(nth)
        .unwrap_or_else(|| panic!("case pattern `{name}` #{nth} not found"))
}

fn element(body: &Body, tag: &str) -> ElementId {
    body.elements
        .iter()
        .find(|(_, el)| el.tag == Name::new(tag))
        .map(|(id, _)| id)
        .unwrap_or_else(|| panic!("element <{tag}> not found"))
}

/// "A bare name starting uppercase is a union case" (Patterns → Pattern forms, rule 1), so a
/// union may have a case `Math`, and only the value's type says whether this one does. The table
/// speaks only "where it would otherwise report an unknown name" (Modules → Replaced JavaScript
/// built-ins, rule 1). Written before a dot, `Math.Circle(k)`, it's no case, and an error.
#[test]
fn a_case_pattern_named_like_a_replaced_javascript_name_waits_for_the_values_type() {
    let (body, res) = resolve_first_item(
        "lib/a.lr",
        FileKind::Ordinary,
        "function number f(number x) {\n  return match (x) {\n    Math(k) => k\n    _ => 0\n  }\n}\n",
        false,
    );
    let math = case_pat(&body, "Math", 0);
    let bound = |name: &str| {
        body.pats
            .iter()
            .find(|(_, p)| matches!(p, Pat::Bind(l) if body.locals[*l].name == Name::new(name)))
            .map(|(id, _)| id)
            .expect("a pattern that binds the name")
    };
    assert_eq!(full(&res), []);
    assert_eq!(
        res.pat_resolutions,
        ArenaMap::from_iter([
            (bound("k"), Resolution::Local(local(&body, "k"))),
            (math, Resolution::CaseWaiting),
        ])
    );
}

#[test]
fn component_elements_named_like_replaced_javascript_names_get_that_message() {
    let (body, res) = resolve_first_item(
        "components/c.component.lr",
        FileKind::Component,
        "component C() {\n  <Date />\n  <Math>x</Math>\n  <Nope />\n}\n",
        false,
    );
    let [date, math, nope] = [
        element(&body, "Date"),
        element(&body, "Math"),
        element(&body, "Nope"),
    ];
    assert_eq!(
        full(&res),
        [
            replaced(ResolveAnchor::Element(date), "Date", DATE),
            replaced(ResolveAnchor::Element(math), "Math", MATH),
            (
                Code::F007,
                ResolveAnchor::Element(nope),
                String::from("`Nope` isn't declared"),
                String::from("Check the spelling, or declare or import it."),
            ),
        ]
    );
    assert_eq!(
        res.element_resolutions,
        ArenaMap::from_iter([
            (date, Resolution::Unknown),
            (math, Resolution::Unknown),
            (nope, Resolution::Unknown),
        ])
    );
}

#[test]
fn replaced_javascript_values_in_code_get_that_message() {
    let (body, res) = resolve_first_item(
        "lib/c.lr",
        FileKind::Ordinary,
        "function void h() {\n  number t = Date.now()\n  setTimeout(h, 1)\n  JSON.parse(\"\")\n}\n",
        false,
    );
    let path = |name: &str| {
        body.exprs
            .iter()
            .find(|(_, e)| {
                matches!(e, laros_hir::Expr::Path(p) if *p == Path::single(Name::new(name)))
            })
            .map(|(id, _)| ResolveAnchor::Expr(id))
            .unwrap()
    };
    assert_eq!(
        full(&res),
        [
            // `Date.now()` is the row's own pair: `time.now()`.
            replaced(path("Date"), "Date", "`time.now()`"),
            replaced(
                path("setTimeout"),
                "setTimeout",
                "`after(500ms) { ... }` to run code once, or `every(...)` to repeat",
            ),
            replaced(path("JSON"), "JSON", "`json.parse<T>`"),
        ]
    );
}

#[test]
fn or_pattern_alternatives_binding_other_names_are_each_one_error() {
    let (body, res) = resolve_first_item(
        "lib/b.lr",
        FileKind::Ordinary,
        concat!(
            "function number g(number x) {\n",
            "  return match (x) {\n",
            "    Circle(r) | Square(s) => 1\n",
            "    Pair(a, b) | Single(a) => a\n",
            "    Two(p, q) | Two(q, p) => p\n",
            "    One(m) | None => 0\n",
            "    _ => 0\n",
            "  }\n",
            "}\n",
        ),
        false,
    );
    let binds = |at: PatId, this: &str, first: &str| -> Full {
        (
            Code::F011,
            ResolveAnchor::Pat(at),
            format!(
                "this alternative binds {this}, but the first one binds {first}: the alternatives of an or-pattern must bind the same names, so its arm can use them whichever one matched"
            ),
            String::from(
                "Bind the same names in every alternative, or give this alternative an arm of its own.",
            ),
        )
    };
    // The same names in another order are the same names: `Two(q, p)` is fine.
    assert_eq!(
        full(&res),
        [
            binds(case_pat(&body, "Square", 0), "`s`", "`r`"),
            binds(case_pat(&body, "Single", 0), "`a`", "`a` and `b`"),
            binds(case_pat(&body, "None", 0), "nothing", "`m`"),
        ]
    );
}

/// The JavaScript names of `src`'s function `f`, each one `F008` with the replacement its row of
/// the table names: a member the table names apart gets its own row (`Math.round`,
/// `Number.isInteger`, `JSON.stringify`, `Intl.Collator`), a function of `Math` its `math` twin,
/// and any other member its global's row.
#[test]
fn a_replaced_globals_member_gets_its_own_row_of_the_table() {
    let cases: &[(&str, &str, &str)] = &[
        ("Math.floor(1.5)", "Math", "`math.floor`"),
        ("Math.max(1, 2)", "Math", "`math.max`"),
        (
            "Math.round(1.5)",
            "Math",
            "`math.round(x)`, with `rounding: Nearest` for a tie away from zero",
        ),
        (
            "Math.random()",
            "Math",
            "`random.number()`, `random.whole` or `random.pick`",
        ),
        ("Number.isInteger(1)", "Number", "`math.isWhole`"),
        ("Number.isNaN(1)", "Number", "`math.isNaN`"),
        ("Number.MAX_SAFE_INTEGER", "Number", "`math.maxSafeWhole`"),
        (
            "Number.parseInt(\"1\")",
            "Number",
            "`number.parse(text)`, or `Money.of(text, currency)` for an amount of money",
        ),
        ("JSON.stringify(1)", "JSON", "`json.stringify`"),
        ("Intl.Collator()", "Intl", "`text.compare(a, b)`"),
        ("Intl.NumberFormat()", "Intl", "`format.…`"),
        ("Intl.Segmenter()", "Intl", "`text.graphemes(s)`"),
        ("console.log(1)", "console", "`log.…`"),
        (
            "fetch(\"/x\")",
            "fetch",
            "`http` on a server, or `http.browser` in the browser",
        ),
        (
            "localStorage.getItem(\"k\")",
            "localStorage",
            "a `local mut` field",
        ),
        ("performance.now()", "performance", "`time.elapsed()`"),
        (
            "encodeURIComponent(\"a b\")",
            "encodeURIComponent",
            "`Url.encode`",
        ),
    ];
    for &(code, js, laros) in cases {
        let src = format!("function number f() {{\n  return {code}\n}}\n");
        let (body, res) = resolve_first_item("lib/js.lr", FileKind::Ordinary, &src, false);
        let at = body
            .exprs
            .iter()
            .find(
                |(_, e)| matches!(e, laros_hir::Expr::Path(p) if *p == Path::single(Name::new(js))),
            )
            .map(|(id, _)| ResolveAnchor::Expr(id))
            .unwrap_or_else(|| panic!("no use of `{js}` in `{code}`"));
        assert_eq!(full(&res), [replaced(at, js, laros)], "{code}");
    }
}

/// The globals the table replaces with nothing ("none", and `structuredClone`, since values
/// never change) are their own error: Laros needs nothing in their place.
#[test]
fn a_global_with_nothing_in_its_place_says_so() {
    for js in [
        "eval",
        "Symbol",
        "WeakMap",
        "WeakRef",
        "Proxy",
        "Reflect",
        "BigInt",
        "globalThis",
        "queueMicrotask",
        "Function",
        "structuredClone",
    ] {
        let src = format!("function void f() {{\n  {js}(1)\n}}\n");
        let (body, res) = resolve_first_item("lib/none.lr", FileKind::Ordinary, &src, false);
        let at = body
            .exprs
            .iter()
            .find(
                |(_, e)| matches!(e, laros_hir::Expr::Path(p) if *p == Path::single(Name::new(js))),
            )
            .map(|(id, _)| ResolveAnchor::Expr(id))
            .unwrap();
        assert_eq!(
            full(&res),
            [(
                Code::F035,
                at,
                format!("Laros has no `{js}`, and needs nothing in its place"),
                String::from("Write this code without it."),
            )],
            "{js}"
        );
    }
}

/// "A name your file declares or imports is yours": a function called `fetch`, a parameter
/// called `console` and a local called `window` are ordinary names, and the check leaves them
/// alone (Modules → Replaced JavaScript built-ins, rule 2).
#[test]
fn a_javascript_name_the_file_declares_is_an_ordinary_name() {
    let src = concat!(
        "function string fetch(string url) { return url }\n",
        "function string g(string console) {\n",
        "  string window = fetch(console)\n",
        "  return window\n",
        "}\n",
    );
    let path = laros_base::FilePath::new("lib/mine.lr").unwrap();
    let parsed = laros_syntax::parse_file(&path, src);
    assert_eq!(parsed.errors(), &[]);
    let (tree, smap) = laros_hir::lower_item_tree(&path, &parsed.syntax());
    let scope = laros_hir::resolve_file_scope(
        &path,
        FileKind::Ordinary,
        &tree,
        std::slice::from_ref(&path),
        |_| None,
    );
    let item = &tree.items[1];
    let decl = smap.item_ptr(&item.key).unwrap().to_node(&parsed.syntax());
    let (body, _) =
        laros_hir::lower_body(&laros_hir::BodyOwner::cast(decl.clone()).expect("a declaration"));
    let res = laros_hir::resolve_body(&item.key, FileKind::Ordinary, &body, &scope);
    assert_eq!(full(&res), []);
    assert_eq!(
        crate::resolve::named_resolutions(&body, &res),
        vec![
            (String::from("fetch"), String::from("item fetch")),
            (
                String::from("console"),
                format!(
                    "local console#{}",
                    crate::resolve::local(&body, "console").into_raw()
                )
            ),
            (
                String::from("window"),
                format!(
                    "local window#{}",
                    crate::resolve::local(&body, "window").into_raw()
                )
            ),
        ]
    );
}

/// Every other row of the table (API reference → 3.10 JavaScript globals and what replaces
/// them), each global written as code uses it: the replacement its row names, split where one
/// row pairs several globals with several replacements (`TextEncoder` and `TextDecoder`, `atob`
/// and `btoa`, `URL` and `URLSearchParams`).
#[test]
fn every_other_replaced_global_names_its_rows_replacement() {
    let cases: &[(&str, &str, &str)] = &[
        (
            "Array.from(1)",
            "Array",
            "`List.range` or `Set.from`, and `is` to test a type",
        ),
        ("Error(\"x\")", "Error", "`Result`, `?` and `panic`"),
        (
            "Object.keys(1)",
            "Object",
            "a map's `keys`, `entries` and `values`, `Map.from`, or a record's `.with(…)`",
        ),
        (
            "Promise.all(1)",
            "Promise",
            "line order in server code, browser functions and worker functions, and an `Async` in components",
        ),
        ("TextEncoder()", "TextEncoder", "`Bytes.from(text)`"),
        ("TextDecoder()", "TextDecoder", "`string.from(bytes)`"),
        ("URL(\"x\")", "URL", "`Url`"),
        (
            "URLSearchParams(\"x\")",
            "URLSearchParams",
            "`url.query` and `url.withQuery(…)`",
        ),
        ("atob(\"x\")", "atob", "`Bytes.fromBase64`"),
        ("btoa(\"x\")", "btoa", "`bytes.toBase64()`"),
        (
            "decodeURIComponent(\"x\")",
            "decodeURIComponent",
            "`Url.decode`",
        ),
        ("window.x", "window", "`dom.window`"),
        ("document.title", "document", "`dom.document`"),
        ("navigator.x", "navigator", "`dom.navigator`"),
        ("isFinite(1)", "isFinite", "`math.isFinite`"),
        ("isNaN(1)", "isNaN", "`math.isNaN`"),
        (
            "parseInt(\"1\")",
            "parseInt",
            "`number.parse(text)`, or `Money.of(text, currency)` for an amount of money",
        ),
        (
            "parseFloat(\"1\")",
            "parseFloat",
            "`number.parse(text)`, or `Money.of(text, currency)` for an amount of money",
        ),
        (
            "Number(\"1\")",
            "Number",
            "`number.parse(text)` and `math.…`",
        ),
        (
            "setInterval(1)",
            "setInterval",
            "`every(...) { ... }` to run code again and again",
        ),
        (
            "requestAnimationFrame(1)",
            "requestAnimationFrame",
            "`everyFrame (Duration step) { ... }` to run code on every frame",
        ),
        ("sessionStorage.x", "sessionStorage", "a `local mut` field"),
        ("console.error(1)", "console", "`log.…`"),
        ("JSON.parse(1)", "JSON", "`json.parse<T>`"),
        ("Number.isFinite(1)", "Number", "`math.isFinite`"),
        ("Intl.DateTimeFormat()", "Intl", "`format.…`"),
        ("Intl.RelativeTimeFormat()", "Intl", "`format.…`"),
        // A global alone, or a member its row doesn't name: the global's own row.
        ("Date", "Date", "`time.now()` and the date types"),
        (
            "Math.PI",
            "Math",
            "`math.…`, and `random.number()` for a random number",
        ),
        (
            "Intl",
            "Intl",
            "`format.…`, `text.compare` or `text.graphemes`",
        ),
    ];
    for &(code, js, laros) in cases {
        let src = format!("function number f() {{\n  return {code}\n}}\n");
        let (body, res) = resolve_first_item("lib/js.lr", FileKind::Ordinary, &src, false);
        let at = body
            .exprs
            .iter()
            .find(
                |(_, e)| matches!(e, laros_hir::Expr::Path(p) if *p == Path::single(Name::new(js))),
            )
            .map(|(id, _)| ResolveAnchor::Expr(id))
            .unwrap_or_else(|| panic!("no use of `{js}` in `{code}`"));
        assert_eq!(full(&res), [replaced(at, js, laros)], "{code}");
    }
}
