//! The default of a parameter, a prop or a field is read by the type that's declared in front of it
//! (Language specification → Types, under The expected type).

use laros_db::{DbLocate, ItemId, infer, signature_body};
use laros_diagnostics::{Anchor, BodyNode, BodyPart, BodyRef, Locate, messages::T010};
use laros_types::print_ty;

use crate::programs::{
    Around, Program, Says, assert_no_row_is_wrong, assert_rows, types_of_all_expressions,
    wrong_errors,
};
use crate::{item_key, make_db};

const TYPES: &str = "\
union Width = Narrow | Wide
record User { string name }
record Admin { string name }
union Account = type User | type Admin
";

/// The file, the declaration to ask about, and the text, in which a row goes where `ROW` is.
type Place = (&'static str, &'static str, &'static str);

const FUNCTIONS: [Place; 5] = [
    ("lib/a.lr", "show", "function void show(ROW) {}"),
    (
        "lib/a.lr",
        "outer",
        "function void outer() { function void show(ROW) {} }",
    ),
    (
        "lib/a.lr",
        "show",
        "impl User { function void show(ROW) {} }",
    ),
    (
        "lib/a.lr",
        "show",
        "interface Shown { function void show(ROW) }",
    ),
    (
        "ui/card.component.lr",
        "Card",
        "component Card(ROW) { <p>a</p> }",
    ),
];
const RECORD: Place = ("lib/a.lr", "Card", "record Card { ROW }");
const COLLECTION: Place = (
    "a.content.lr",
    "Note",
    "collection Note from \"notes/*.md\" { ROW }",
);
/// A page's parameter is named by a folder on its path.
const PAGE: Place = (
    "routes/[title]/page.lr",
    "Notes",
    "page Notes(ROW) { <p>a</p> }",
);
const LAYOUT: Place = (
    "routes/layout.lr",
    "Shell",
    "layout Shell(Markup children, ROW) { <main>@{children}</main> }",
);

fn mismatch(found: &'static str, expected: &'static str) -> Says {
    T010::Mismatch { found, expected }.into()
}

/// The expressions of a right declaration that has them in its defaults only, each with its type, in the order in
/// which they're worked out.
fn types_in_defaults(program: Program<'_>) -> Result<Vec<String>, String> {
    // The defaults of a function inside a body are in that body, and all others in the signature.
    let mut typed = types_of_all_expressions(program)?;
    let db = make_db(&[(program.path, program.source)]);
    let key = item_key(&db, program.path, program.item);
    let item = ItemId::new(&db, key.clone());
    let (locate, result) = (DbLocate::new(&db), infer(&db, item));
    for (id, _) in signature_body(&db, item).exprs.iter() {
        let body = BodyRef {
            item: key.clone(),
            part: BodyPart::Signature,
        };
        let node = BodyNode::Expr(id.into_raw());
        let range = locate.range(&Anchor::Body { body, node }).expect("a place");
        let text = &program.source[usize::from(range.start())..usize::from(range.end())];
        let ty = result.signature.expr_ty.get(id);
        typed.push(format!("{text}: {}", ty.map_or("no type".into(), print_ty)));
    }
    Ok(typed)
}

const fn program((path, item, _): Place, source: &str) -> Program<'_> {
    Program {
        path,
        item,
        source,
        beside: &[],
    }
}

/// Checks right defaults with the types of all their expressions, and wrong ones that look like them with their
/// one error, each in each of the places.
fn assert_defaults(places: &[Place], right: &[(&str, &[&str])], alike: &[(&str, Says)]) {
    let mut wrong = Vec::new();
    for &place in places {
        let text = place.2;
        for (row, types) in right {
            let source = format!("{TYPES}{}\n", text.replace("ROW", row));
            match types_in_defaults(program(place, &source)) {
                Ok(found) if found == *types => {}
                Ok(found) => wrong.push(format!("{row} in {text}\n  has the types {found:#?}")),
                Err(e) => wrong.push(format!("{row} in {text}\n  is right, and has:\n{e}")),
            }
        }
        for (row, says) in alike {
            let source = format!("{TYPES}{}\n", text.replace("ROW", row));
            let says = std::slice::from_ref(says);
            if let Some(difference) = wrong_errors(program(place, &source), says) {
                wrong.push(format!("{row} in {text}\n{difference}"));
            }
        }
    }
    assert_no_row_is_wrong(places.len() * (right.len() + alike.len()), &wrong);
}

#[test]
fn a_default_of_another_type_has_one_error_wherever_a_default_can_stand() {
    let right: &[(&str, &[&str])] = &[("string title = \"a\"", &["\"a\": string"])];
    let alike = [("string title = «3»", mismatch("number", "string"))];
    assert_defaults(&FUNCTIONS, right, &alike);
    assert_defaults(&[PAGE, RECORD, COLLECTION], right, &alike);
    // A layout is given its page and nothing else, so there's no right one with a default.
    assert_defaults(&[LAYOUT], &[], &alike);
}

#[test]
fn a_url_parameter_of_a_page_has_the_error_at_its_default() {
    let page = Around {
        path: "routes/page.lr",
        item: "Search",
        before: "page Search() {\n  url mut ",
        after: "\n  <p>a</p>\n}\n",
    };
    assert_rows(
        page,
        &[("string? query = null", &["null: string?"])],
        vec![("string query = «3»", vec![mismatch("number", "string")])],
    );
}

#[test]
fn a_null_a_bare_case_and_empty_brackets_are_read_by_the_declared_type() {
    let right: &[(&str, &[&str])] = &[
        ("string? name = null", &["null: string?"]),
        ("Width size = Narrow", &["Narrow: Width"]),
        ("List<string> tags = []", &["[]: List<string>"]),
        (
            "Map<string, number> counts = {}",
            &["{}: Map<string, number>"],
        ),
    ];
    let alike = [
        ("string? name = «3»", mismatch("number", "string?")),
        ("Width size = «3»", mismatch("number", "Width")),
        ("List<string> tags = [«3»]", mismatch("number", "string")),
        (
            "Map<string, number> counts = { \"a\": «\"b\"» }",
            mismatch("string", "number"),
        ),
    ];
    assert_defaults(&FUNCTIONS, right, &alike);
    assert_defaults(&[RECORD, COLLECTION], right, &alike);
}

/// Not in a collection: a union there has no case that holds something.
#[test]
fn a_default_can_be_a_member_of_its_union() {
    let right: &[(&str, &[&str])] = &[(
        "Account who = User { name: \"x\" }",
        &["\"x\": string", "User { name: \"x\" }: User"],
    )];
    let alike = [
        ("Account who = «\"x\"»", mismatch("string", "Account")),
        (
            "Account who = User { name: «3» }",
            mismatch("number", "string"),
        ),
    ];
    assert_defaults(&FUNCTIONS, right, &alike);
    assert_defaults(&[RECORD], right, &alike);
}

/// Not in a collection: a default there reads no other field.
#[test]
fn a_default_reads_what_is_written_before_it_with_its_type() {
    let types: &[&str] = &["a: number", "1: number", "a + 1: number"];
    assert_defaults(
        &FUNCTIONS,
        &[("number a, number b = a + 1", types)],
        &[("string a, number b = «a»", mismatch("string", "number"))],
    );
    assert_defaults(
        &[RECORD],
        &[("number a; number b = a + 1", types)],
        &[("string a; number b = «a»", mismatch("string", "number"))],
    );
}

#[test]
fn a_lambda_is_read_by_the_function_type_of_its_parameter() {
    let types: &[&str] = &[
        "x: number",
        "2: number",
        "x * 2: number",
        "(number x) => x * 2: (number) => number",
    ];
    assert_defaults(
        &FUNCTIONS,
        &[("(number) => number twice = (number x) => x * 2", types)],
        &[(
            "(number) => number twice = (number x) => «\"x\"»",
            mismatch("string", "number"),
        )],
    );
}
