//! A name found nowhere is one error: the replaced-JavaScript message when the table knows
//! the name (API reference → 3.10 JavaScript globals and what replaces them; Compiler → 10. The
//! front end → Name resolution → Scopes inside a body, rule 4), whether it stands in code or is a
//! component element, and otherwise "isn't declared". A capitalized name in a pattern is a union
//! case whatever its spelling, so it waits for the value's type. Or-pattern alternatives must
//! bind the same names.

use laros_base::{ArenaMap, Name};
use laros_diagnostics::Code;
use laros_hir::{
    Body, BodyResolution, ElementId, Expr, FileKind, Pat, PatId, Path, Resolution, ResolveAnchor,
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

/// The error for the JavaScript name `js` at `anchor`.
#[track_caller]
fn replaced(anchor: ResolveAnchor, js: &str) -> Full {
    let (code, message, fix) = crate::replaced(js);
    (code, anchor, message, fix)
}

/// Where `js` stands in `body`: a name, or one with a member behind it, `Date.now`.
fn at(body: &Body, js: &str) -> ResolveAnchor {
    let (global, member) = match js.split_once('.') {
        Some((global, member)) => (global, Some(member)),
        None => (js, None),
    };
    let is_global = |e: &Expr| matches!(e, Expr::Path(p) if *p == Path::single(Name::new(global)));
    let is_meant = |e: &Expr| match (e, member) {
        (Expr::Field { base, name, .. }, Some(member)) => {
            *name == Name::new(member) && is_global(&body.exprs[*base])
        }
        (_, Some(_)) => false,
        (_, None) => is_global(e),
    };
    let found = body.exprs.iter().find(|(_, e)| is_meant(e));
    let (id, _) = found.unwrap_or_else(|| panic!("no use of `{js}`"));
    ResolveAnchor::Expr(id)
}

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

/// What replaces `Date` is a value, and no element. A component of the reader's own may well be called
/// so, with its import missing.
#[test]
fn a_component_element_named_like_a_javascript_name_is_a_component_that_nobody_declared() {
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
    let undeclared = |at, name: &str| -> Full {
        (
            Code::F007,
            ResolveAnchor::Element(at),
            format!("`{name}` isn't declared"),
            String::from("Check the spelling, or declare or import it."),
        )
    };
    assert_eq!(
        full(&res),
        [
            undeclared(date, "Date"),
            undeclared(math, "Math"),
            undeclared(nope, "Nope"),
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
    let names = ["Date.now", "setTimeout", "JSON.parse"];
    assert_eq!(full(&res), names.map(|js| replaced(at(&body, js), js)));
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

/// Asserts that each code, which holds a JavaScript name, has one error at that name, by the name's row.
#[track_caller]
fn assert_replaced(cases: &[(&str, &str)]) {
    for &(code, js) in cases {
        let src = format!("function number f() {{\n  return {code}\n}}\n");
        let (body, res) = resolve_first_item("lib/js.lr", FileKind::Ordinary, &src, false);
        assert_eq!(full(&res), [replaced(at(&body, js), js)], "{code}");
    }
}

/// A member that the table names apart gets its own row, at the whole `Math.round`, and any other
/// member its global's, at the global.
#[test]
fn a_replaced_globals_member_gets_its_own_row_of_the_table() {
    assert_replaced(&[
        ("Math.floor(1.5)", "Math"),
        ("Math.max(1, 2)", "Math"),
        ("Math.round(1.5)", "Math.round"),
        ("Math.random()", "Math.random"),
        ("Math.PI", "Math.PI"),
        ("Math.E", "Math.E"),
        ("Date.now()", "Date.now"),
        ("Number.isInteger(1)", "Number.isInteger"),
        ("Number.isNaN(1)", "Number.isNaN"),
        ("Number.isFinite(1)", "Number.isFinite"),
        ("Number.MAX_SAFE_INTEGER", "Number.MAX_SAFE_INTEGER"),
        ("Number.parseInt(\"1\")", "Number.parseInt"),
        ("Number.parseFloat(\"1\")", "Number.parseFloat"),
        ("Number.toString()", "Number"),
        ("JSON.stringify(1)", "JSON.stringify"),
        ("JSON.parse(1)", "JSON.parse"),
        ("Intl.Collator()", "Intl.Collator"),
        ("Intl.Segmenter()", "Intl.Segmenter"),
        ("Intl.NumberFormat()", "Intl"),
        ("console.log(1)", "console.log"),
        ("console.info(1)", "console.info"),
        ("console.table(1)", "console"),
        ("console.warn(1)", "console.warn"),
        ("console.error(1)", "console.error"),
        ("performance.now()", "performance.now"),
        ("performance.mark(\"a\")", "performance"),
        ("Object.keys(1)", "Object.keys"),
        ("Object.values(1)", "Object.values"),
        ("Object.entries(1)", "Object.entries"),
        ("Object.fromEntries(1)", "Object.fromEntries"),
        ("Object.assign(1)", "Object.assign"),
        ("Object.freeze(1)", "Object.freeze"),
        ("Object.create(1)", "Object"),
        ("Array.from(1)", "Array.from"),
        ("Array.isArray(1)", "Array.isArray"),
        ("Promise.all(1)", "Promise.all"),
        ("process.env.KEY", "process.env"),
        ("module.exports", "module.exports"),
    ]);
}

/// The globals that have nothing of their own in Laros.
#[test]
fn a_global_with_nothing_in_its_place_has_its_row_too() {
    assert_replaced(&[
        ("eval(1)", "eval"),
        ("Symbol(1)", "Symbol"),
        ("WeakMap(1)", "WeakMap"),
        ("WeakRef(1)", "WeakRef"),
        ("Proxy(1)", "Proxy"),
        ("Reflect(1)", "Reflect"),
        ("BigInt(1)", "BigInt"),
        ("globalThis(1)", "globalThis"),
        ("queueMicrotask(1)", "queueMicrotask"),
        ("Function(1)", "Function"),
        ("process.exit(1)", "process.exit"),
    ]);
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
    let (scope, _) = laros_hir::resolve_file_scope(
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

/// The globals of the table by themselves, each as code uses it. Where one row of the documentation
/// pairs several globals with several replacements, each has its own (`TextEncoder` and `TextDecoder`,
/// `atob` and `btoa`, `URL` and `URLSearchParams`).
#[test]
fn every_other_replaced_global_names_its_rows_replacement() {
    assert_replaced(&[
        ("Array(1)", "Array"),
        ("Date", "Date"),
        ("Error(\"x\")", "Error"),
        ("Intl", "Intl"),
        ("Promise(1)", "Promise"),
        ("RegExp(\"a\")", "RegExp"),
        ("TextEncoder()", "TextEncoder"),
        ("TextDecoder()", "TextDecoder"),
        ("URL(\"x\")", "URL"),
        ("URLSearchParams(\"x\")", "URLSearchParams"),
        ("atob(\"x\")", "atob"),
        ("btoa(\"x\")", "btoa"),
        ("decodeURIComponent(\"x\")", "decodeURIComponent"),
        ("encodeURIComponent(\"a b\")", "encodeURIComponent"),
        ("window.x", "window"),
        ("document.title", "document"),
        ("navigator.x", "navigator"),
        ("isFinite(1)", "isFinite"),
        ("isNaN(1)", "isNaN"),
        ("parseInt(\"1\")", "parseInt"),
        ("parseFloat(\"1\")", "parseFloat"),
        ("Number(\"1\")", "Number"),
        ("fetch(\"/x\")", "fetch"),
        ("localStorage.getItem(\"k\")", "localStorage"),
        ("sessionStorage.x", "sessionStorage"),
        ("setInterval(1)", "setInterval"),
        ("requestAnimationFrame(1)", "requestAnimationFrame"),
        ("structuredClone(1)", "structuredClone"),
        ("exports.a", "exports"),
    ]);
}
