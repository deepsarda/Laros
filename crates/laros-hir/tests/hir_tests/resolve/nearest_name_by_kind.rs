//! A name found nowhere is offered the nearest name "of the same kind" (Compiler → 12.
//! Diagnostics → A nearest name: every "Did you mean" line: "Each caller hands the rule the name
//! written and the names it could have meant, of the same kind"): a type the types in scope, a
//! dotted type's head the modules, a tag the components, and a name in code the values and
//! modules, and the types too when a member follows it, since a type's own members are reached
//! through its name (`number.parse`). A name of another kind is never offered, however close,
//! and one of the right kind only within `max(1, length / 3)` edits (rule 2).

use laros_base::{Idx, Name};
use laros_diagnostics::messages::{F007, F034};
use laros_hir::{
    Body, BodyOwner, BodyResolution, FileKind, ResolveAnchor, TypeRef, lower_item_tree,
};
use laros_syntax::parse_file;

use crate::alone::{lower_body_alone, resolve_body_alone, resolve_scope_among};
use crate::fp;
use crate::resolve::{Full, fixed, full, full_at, resolve_first_signature, uses};

/// Resolves the first declaration of `src` at `path`, in a project that also holds `others`.
fn resolve(path: &str, kind: FileKind, src: &str, others: &[&str]) -> (Body, BodyResolution) {
    let path = fp(path);
    let parsed = parse_file(&path, src);
    assert_eq!(parsed.errors(), &[], "{src}");
    let (tree, smap) = lower_item_tree(&path, &parsed.syntax());
    let files: Vec<_> = others.iter().map(|p| fp(p)).chain([path.clone()]).collect();
    let (scope, scope_errors) = resolve_scope_among(&path, kind, &tree, &files, |_| None);
    assert_eq!(scope_errors, [], "{src}");
    let item = &tree.items[0];
    let decl = smap.item_ptr(&item.key).unwrap().to_node(&parsed.syntax());
    let (body, _) = lower_body_alone(&BodyOwner::cast(decl.clone()).expect("a declaration"));
    let res = resolve_body_alone(&item.key, kind, &body, &scope);
    (body, res)
}

fn lib(src: &str) -> (Body, BodyResolution) {
    resolve("lib/near.lr", FileKind::Ordinary, src, &[])
}

/// The first declaration's signature body, which holds the types its signature writes.
fn lib_signature(src: &str) -> (Body, BodyResolution) {
    resolve_first_signature("lib/near.lr", FileKind::Ordinary, src)
}

/// The name of the type the body writes as `written`, its first segment's text.
fn type_name(body: &Body, written: &str) -> ResolveAnchor {
    let found = body
        .types
        .iter()
        .find(|(_, t)| matches!(t, TypeRef::Named { path, .. } if path.segments[0] == Name::new(written)))
        .map(|(id, _)| id)
        .unwrap_or_else(|| panic!("no type `{written}`"));
    ResolveAnchor::TypeSegment {
        ty: found,
        segment: 0,
    }
}

/// `error` with the quick fix that writes `near`. It may be the wrong name, so it isn't safe.
fn offered(error: Full, near: &str) -> Full {
    fixed(error, &format!("not safe: `{near}`"))
}

/// The unknown type error at the type `written`.
fn no_type(body: &Body, written: &str, near: Option<&str>) -> Full {
    let at = type_name(body, written);
    let name = written;
    match near {
        Some(near) => offered(full_at(at, F034::Near { name, near }, None), near),
        None => full_at(at, F034::Unknown { name }, None),
    }
}

/// The error at the first part, `written`, of the dotted type `ty`, which no import brings in.
/// That part names a module, never a type (Types → Writing types, rule 6: "A dotted name is a
/// type from an npm package or from `dom`, read through the name its import brought in"), so
/// it's its own mistake, fixed by a whole-module import. It's anchored at that part alone
/// (Compiler → 12. Diagnostics, Anchors: "one part of a dotted written type, by the type's id
/// and the part's index from 0").
fn no_module(body: &Body, ty: u32, written: &str, near: Option<&str>) -> Full {
    let ty = Idx::from_raw(ty);
    let at = ResolveAnchor::TypeSegment { ty, segment: 0 };
    assert_eq!(type_name(body, written), at, "`{written}`");
    let name = written;
    match near {
        Some(near) => offered(full_at(at, F007::Near { name, near }, None), near),
        None => full_at(at, F034::NothingImported { name }, None),
    }
}

fn not_declared(at: ResolveAnchor, name: &str, near: Option<&str>) -> Full {
    match near {
        Some(near) => offered(full_at(at, F007::Near { name, near }, None), near),
        None => full_at(at, F007::Unknown { name }, None),
    }
}

fn maybe_a_text(at: ResolveAnchor, name: &str) -> Full {
    let error = full_at(at, F007::UnknownOrAText { name }, None);
    fixed(error, &format!("not safe: `\"{name}\"`"))
}

fn no_component(at: ResolveAnchor, name: &str) -> Full {
    full_at(at, F007::Component { name }, None)
}

fn use_of(body: &Body, name: &str) -> ResolveAnchor {
    ResolveAnchor::Expr(uses(body, name)[0])
}

fn name_of_element(body: &Body, tag: &str) -> ResolveAnchor {
    let found = body
        .elements
        .iter()
        .find(|(_, el)| el.tag == Name::new(tag))
        .map(|(id, _)| id)
        .unwrap_or_else(|| panic!("no element `{tag}`"));
    ResolveAnchor::ElementName(found)
}

/// A type is offered the file's types, the standard library's and the type parameters in
/// scope.
#[test]
fn a_type_is_offered_declared_standard_and_type_parameter_names() {
    let (body, res) = lib_signature(concat!(
        "function void f<Item>(strng s, Itme i, Ordr o) {}\n",
        "record Order { string id }\n",
    ));
    assert_eq!(
        full(&res),
        [
            no_type(&body, "strng", Some("string")),
            no_type(&body, "Itme", Some("Item")),
            no_type(&body, "Ordr", Some("Order")),
        ]
    );
}

/// A name imported from a package may be a type, so a type is offered it.
#[test]
fn a_type_is_offered_a_packages_imported_name() {
    let (body, res) = lib_signature(concat!(
        "import { Session } from \"stripe\"\n",
        "function void f(Sesion s) {}\n",
    ));
    assert_eq!(full(&res), [no_type(&body, "Sesion", Some("Session"))]);
}

/// A component, a function and a value one edit away are not types, and aren't offered.
#[test]
fn a_type_is_not_offered_a_component_or_a_value() {
    let (body, res) = lib_signature(concat!(
        "function void f(number count, Crd c, Count n, Total t) {}\n",
        "component Card() { <p>a</p> }\n",
        "function number total() { return 0 }\n",
    ));
    assert_eq!(
        full(&res),
        [
            no_type(&body, "Crd", None),
            no_type(&body, "Count", None),
            no_type(&body, "Total", None),
        ]
    );
}

/// The head of a dotted type names a module: an unknown one is "no module named", offered a
/// whole-module import, and never a type of the file one edit away.
#[test]
fn a_dotted_types_head_is_offered_modules_and_not_types() {
    let (body, res) = lib_signature(concat!(
        "import * as geo from \"geo-kit\"\n",
        "function void f(goe.Point p, Ordr.Line l) {}\n",
        "record Order { string id }\n",
    ));
    assert_eq!(
        full(&res),
        [
            no_module(&body, 1, "goe", Some("geo")),
            no_module(&body, 2, "Ordr", None),
        ]
    );
}

/// A name in code is offered the values and modules in scope: a local, and a standard library
/// module before a member; a bare name one edit only from a type, `strng`, is offered nothing.
/// (A bare uppercase name is a union's case, which waits for type checking, so it's no error
/// here.)
#[test]
fn a_name_in_code_is_offered_values_and_modules() {
    let (body, res) = lib(concat!(
        "function number f(number count) {\n",
        "  number a = coutn\n",
        "  number b = mth.floor(1.5)\n",
        "  string c = strng\n",
        "  return a\n",
        "}\n",
    ));
    assert_eq!(
        full(&res),
        [
            not_declared(use_of(&body, "coutn"), "coutn", Some("count")),
            not_declared(use_of(&body, "mth"), "mth", Some("math")),
            maybe_a_text(use_of(&body, "strng"), "strng"),
        ]
    );
}

/// Before a member, a name in code may be a type, whose own members it reaches: `numbr.parse`
/// is offered `number`. Written bare, `numbr` is offered nothing.
#[test]
fn a_name_before_a_member_is_offered_types_too() {
    let (body, res) = lib(concat!(
        "function number f(string t) {\n",
        "  number? a = numbr.parse(t)\n",
        "  return numbr\n",
        "}\n",
    ));
    let numbr = uses(&body, "numbr");
    assert_eq!(
        full(&res),
        [
            not_declared(ResolveAnchor::Expr(numbr[0]), "numbr", Some("number")),
            maybe_a_text(ResolveAnchor::Expr(numbr[1]), "numbr"),
        ]
    );
}

/// Before a member, values and types are both candidates, and rule 2 decides: `ordr` (4
/// letters) takes names within `max(1, 4 / 3)` = 1 edit. A parameter or a local `order` is one
/// deletion away and offered; the type `Order` is two edits away (a letter's case and the
/// deletion), so with only it in scope the line is left out (rule 4).
#[test]
fn a_name_before_a_member_is_offered_only_a_name_within_its_edit_limit() {
    let record = "record Order { string id }\n";
    let (body, res) = lib(&format!(
        "function string f(Order order) {{\n  return ordr.id\n}}\n{record}"
    ));
    assert_eq!(
        full(&res),
        [not_declared(use_of(&body, "ordr"), "ordr", Some("order"))]
    );

    let (body, res) = lib(&format!(
        "function string f(Order o) {{\n  Order order = o\n  return ordr.id\n}}\n{record}"
    ));
    assert_eq!(
        full(&res),
        [not_declared(use_of(&body, "ordr"), "ordr", Some("order"))]
    );

    let (body, res) = lib(&format!(
        "function string f(Order o) {{\n  return ordr.id\n}}\n{record}"
    ));
    assert_eq!(
        full(&res),
        [not_declared(use_of(&body, "ordr"), "ordr", None)]
    );
}

/// A tag is offered the components: the file's, the standard library's, an imported SVG's
/// component, and a page's, which a test renders as a tag; never a value or a type one edit
/// away.
#[test]
fn a_tag_is_offered_components_and_not_values_or_types() {
    let (body, res) = resolve(
        "routes/near.test.lr",
        FileKind::Test,
        concat!(
            "import SearchIcon from \"./search.svg\"\n",
            "test \"t\" {\n",
            "  Screen s = render(<div><Crad /><Imag src=\"/a.png\" alt=\"a\" /><SerchIcon /><Hom /><Totl /><Ordr /></div>)\n",
            "}\n",
            "component Card() { <p>a</p> }\n",
            "page Home() { <p>a</p> }\n",
            "function number Total() { return 0 }\n",
            "record Order { string id }\n",
        ),
        &["routes/search.svg"],
    );
    assert_eq!(
        full(&res),
        [
            not_declared(name_of_element(&body, "Crad"), "Crad", Some("Card")),
            not_declared(name_of_element(&body, "Imag"), "Imag", Some("Image")),
            not_declared(
                name_of_element(&body, "SerchIcon"),
                "SerchIcon",
                Some("SearchIcon")
            ),
            not_declared(name_of_element(&body, "Hom"), "Hom", Some("Home")),
            no_component(name_of_element(&body, "Totl"), "Totl"),
            no_component(name_of_element(&body, "Ordr"), "Ordr"),
        ]
    );
}

/// "A store is rendered like a component" (Declarations → Stores, rule 1: `<Theme
/// mode="dark">`), so a tag one edit from a store is offered it, in its closing tag too.
#[test]
fn a_tag_is_offered_a_store() {
    let (body, res) = lib(concat!(
        "component App() {\n",
        "  <Them><p>a</p></Them>\n",
        "}\n",
        "store Theme {\n",
        "  mut string mode = \"light\"\n",
        "}\n",
    ));
    assert_eq!(
        full(&res),
        [fixed(
            full_at(
                name_of_element(&body, "Them"),
                F007::Near {
                    name: "Them",
                    near: "Theme"
                },
                None
            ),
            "not safe: `Theme`, `Theme` Replace [App block element 1 end name]"
        )]
    );
}
