//! A type with a slip in its declaration, like `record Admin extends User { string role }`, holds exactly what
//! it holds when it's written right: in the item tree its kind, its name, its type parameters, and the names of
//! its fields or its cases, and in its signature body the types of those, or the type it's made of. So nothing
//! that uses it has an error of its own: "One mistake gives one message" (Compiler → 12. Diagnostics → What
//! stops a flood of follow-on errors). Where the error took a word out, like `User`, the item says that
//! something was lost, and nothing else differs.

use laros_hir::{Body, BodyOwner, ItemTree, TypeRef, TypeRefId, lower_item_tree};
use laros_syntax::parse_file;

use crate::alone::lower_signature_alone;
use crate::{fp, shown_errors};

/// Declarations with a slip, and the same ones without it.
const SLIPS: [(&str, &str); 36] = [
    // Fields in an interface.
    (
        "interface User { name: string }",
        "record User { string name }",
    ),
    (
        "interface User {\n  string name\n  age: number\n}",
        "record User { string name; number age }",
    ),
    (
        "interface Page<T> { items: List<T> }",
        "record Page<T> { List<T> items }",
    ),
    (
        "interface Props extends Base { title: string }",
        "record Props { string title }",
    ),
    (
        "interface Props<T>\n  extends A<T>, B {\n  title: T\n}",
        "record Props<T> { T title }",
    ),
    (
        "interface User {\n  function string greet()\n  name: string\n  number age\n}",
        "interface User { function string greet() }",
    ),
    // What a function of an interface can't have.
    (
        "interface Shape { function number area() { return 1 } }",
        "interface Shape { function number area() }",
    ),
    (
        "interface Shape {\n  function number area() => 1\n  function string label()\n}",
        "interface Shape { function number area(); function string label() }",
    ),
    // What a type builds on.
    (
        "record Admin extends User { string role }",
        "record Admin { string role }",
    ),
    (
        "record Admin\n  extends User, Base\n  implements Named {\n  string role\n  number age = 1\n}",
        "record Admin { string role; number age = 1 }",
    ),
    (
        "record Page<T> extends Base<T> { List<T> items }",
        "record Page<T> { List<T> items }",
    ),
    (
        "record Admin : User { string role }",
        "record Admin { string role }",
    ),
    (
        "interface Solid extends Shape { function number volume() }",
        "interface Solid { function number volume() }",
    ),
    (
        "union Shape extends Thing = Circle(number radius) | Dot",
        "union Shape = Circle(number radius) | Dot",
    ),
    (
        "newtype Email extends Text(string)",
        "newtype Email(string)",
    ),
    // Another sign, or none, where a newtype's type goes in parentheses.
    ("newtype Email = string", "newtype Email(string)"),
    ("newtype Email: string", "newtype Email(string)"),
    ("newtype Email string", "newtype Email(string)"),
    ("newtype Email string)", "newtype Email(string)"),
    (
        "@email newtype Email = string",
        "@email newtype Email(string)",
    ),
    // Another sign, or none, where a union's `=` goes.
    ("union Shape { Circle, Dot }", "union Shape = Circle | Dot"),
    (
        "union Shape {\n  Circle(number radius)\n  Dot\n}",
        "union Shape = Circle(number radius) | Dot",
    ),
    (
        "union Shape<T> { Circle(T radius), Dot }",
        "union Shape<T> = Circle(T radius) | Dot",
    ),
    ("union Shape: Circle | Dot", "union Shape = Circle | Dot"),
    ("union Shape Circle | Dot", "union Shape = Circle | Dot"),
    ("union Shape\n  Circle\n  Dot", "union Shape = Circle | Dot"),
    (
        "union Shape\n  | Circle\n  | Dot",
        "union Shape = Circle | Dot",
    ),
    // What can't be a case, beside those that are.
    ("union Shape = Circle | null", "union Shape = Circle"),
    ("union Shape = Circle | Dot?", "union Shape = Circle | Dot"),
    (
        "union Shape = Circle | \"dot\" | Square",
        "union Shape = Circle | Square",
    ),
    // Fields and functions beside something else.
    (
        "record Point { number x number y }",
        "record Point { number x; number y }",
    ),
    (
        "record Point {\n  number x = 1 number y number z\n}",
        "record Point { number x = 1; number y; number z }",
    ),
    (
        "record Point { number x,, number y }",
        "record Point { number x; number y }",
    ),
    (
        "record Todo {\n  []string tags\n  number n\n}",
        "record Todo { number n }",
    ),
    (
        "interface Named {\n  function string name()\n  foo bar baz\n}",
        "interface Named { function string name() }",
    ),
    (
        "impl Above {\n  foo bar baz\n  function void a() { }\n}",
        "impl Above { function void a() { } }",
    ),
];

/// The slips of both lists whose error took a word out: what the type builds on, a field, a case, or what
/// should have been one of them.
const LOSE_A_WORD: [&str; 15] = [
    "interface Props extends Base { title: string }",
    "interface Props<T>\n  extends A<T>, B {\n  title: T\n}",
    "interface User {\n  function string greet()\n  name: string\n  number age\n}",
    "record Admin extends User { string role }",
    "record Admin\n  extends User, Base\n  implements Named {\n  string role\n  number age = 1\n}",
    "record Page<T> extends Base<T> { List<T> items }",
    "record Admin : User { string role }",
    "interface Solid extends Shape { function number volume() }",
    "union Shape extends Thing = Circle(number radius) | Dot",
    "union Shape = Circle | null",
    "union Shape = Circle | \"dot\" | Square",
    "record Point(number x, number y) : Base(x)",
    "record Todo {\n  []string tags\n  number n\n}",
    "interface Named {\n  function string name()\n  foo bar baz\n}",
    "impl Above {\n  foo bar baz\n  function void a() { }\n}",
];

/// Slips behind which a type is written in a way that Laros doesn't have, or stands where none belongs.
/// Such a type may be lost, since an unknown type has no error of its own. A wrong type would have one.
const SLIPS_THAT_MAY_LOSE_A_TYPE: [(&str, &str); 11] = [
    (
        "interface User {\n  string name\n  tags: string[]\n}",
        "record User { string name; List<string> tags }",
    ),
    ("newtype Tags = string[]", "newtype Tags(List<string>)"),
    // The fields in parentheses, as in Java, C# and Kotlin.
    (
        "record Point(number x, number y)",
        "record Point { number x; number y }",
    ),
    (
        "record Point(int x, int y)",
        "record Point { number x; number y }",
    ),
    (
        "record Point(x: number, y: number)",
        "record Point { number x; number y }",
    ),
    (
        "record Point(val x: Int, val y: Int)",
        "record Point { number x; number y }",
    ),
    (
        "record Point(\n  number x,\n  number y,\n)",
        "record Point { number x; number y }",
    ),
    ("record Point<T>(T x, T y)", "record Point<T> { T x; T y }"),
    (
        "record Point(number x, number y) : Base(x)",
        "record Point { number x; number y }",
    ),
    (
        "record Point(number x) { number y }",
        "record Point { number x; number y }",
    ),
    ("record Point()", "record Point { }"),
];

/// The item tree of a file, and the signature body of each of its declarations, without the names that a wrong
/// text in it refuses: those say nothing of what it holds.
type Lowered = (ItemTree, Vec<Body>);

/// What `src` lowers to, and whether it has an error.
fn lowered(src: &str) -> (Lowered, bool) {
    let parsed = parse_file(&fp("lib/a.lr"), src);
    let root = parsed.syntax();
    assert_eq!(root.text(), src);
    let (tree, places) = lower_item_tree(&fp("lib/a.lr"), &root);
    let bodies = tree.all_items().map(|item| {
        let node = places.item_ptr(&item.key).expect("a declaration");
        let owner = BodyOwner::cast(node.to_node(&root)).expect("a declaration");
        let (body, _) = lower_signature_alone(&owner);
        Body {
            refused_names: Vec::new(),
            ..body
        }
    });
    let bodies = bodies.collect();
    ((tree, bodies), !shown_errors(&parsed).is_empty())
}

/// `declaration` between two others, which stay as they are.
fn among_others(declaration: &str) -> String {
    format!("record Above {{ string s }}\n{declaration}\nfunction void below() {{ }}\n")
}

/// Asserts that each slip has an error, and lowers to the same item tree and the same signature bodies as what's
/// right beside it, but for [what says that a word was lost](LOSE_A_WORD). With `may_lose_types`, a type may be
/// missing in the first one.
fn assert_same_trees<'a>(
    pairs: impl IntoIterator<Item = (&'a str, &'a str)>,
    may_lose_types: bool,
) {
    let mut wrong = Vec::new();
    for (slip, right) in pairs {
        let (written, has_error) = lowered(&among_others(slip));
        assert!(has_error, "{slip}");
        let (mut meant, has_error) = lowered(&among_others(right));
        assert!(!has_error, "{right}");
        meant.0.items[1].has_lost_part = LOSE_A_WORD.contains(&slip);
        if may_lose_types {
            take_lost_types_out(&written.1[1], &mut meant.1[1]);
        }
        if written != meant {
            let item = |(tree, bodies): &Lowered| {
                let bodies: Vec<String> = bodies.iter().map(Body::dump).collect();
                format!("{:?}\n{}", tree.items.get(1), bodies.join("\n"))
            };
            wrong.push(format!("{slip}\n{}\n{}", item(&written), item(&meant)));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Takes each type out of `meant` that's missing in `written`. One of another language, like `int`, is
/// kept as it's written.
fn take_lost_types_out(written: &Body, meant: &mut Body) {
    let types_of = |body: &Body| -> Vec<Option<TypeRefId>> {
        let types = &body.signature_types;
        let fields = types.fields.iter().copied().map(Some);
        fields.chain([types.declared]).collect()
    };
    let is_right_or_lost = |(ty, right): (Option<TypeRefId>, Option<TypeRefId>)| {
        let right = right.map(|right| &meant.types[right]);
        match ty.map(|ty| &written.types[ty]) {
            None | Some(TypeRef::Missing) => true,
            Some(TypeRef::Named { path, .. })
                if ["int", "Int"].contains(&path.segments[0].as_str()) =>
            {
                true
            }
            ty => ty == right,
        }
    };
    let (of_written, of_meant) = (types_of(written), types_of(meant));
    let has_as_many = of_written.len() == of_meant.len();
    if has_as_many && of_written.into_iter().zip(of_meant).all(is_right_or_lost) {
        let types = &written.signature_types;
        meant.types.clone_from(&written.types);
        meant.signature_types.fields.clone_from(&types.fields);
        meant.signature_types.declared = types.declared;
    }
}

#[test]
fn a_type_with_a_slip_holds_what_it_holds_without_it() {
    assert_same_trees(SLIPS, false);
}

#[test]
fn a_slip_that_loses_a_type_loses_nothing_else() {
    assert_same_trees(SLIPS_THAT_MAY_LOSE_A_TYPE, true);
}

/// A `|` is the only sign between two cases, and another one in its place loses none of them.
#[test]
fn a_union_with_another_sign_between_its_cases_keeps_them_all() {
    let right = "union Shape = Circle(number radius) | Dot | Square";
    let slips = [
        "union Shape = Circle(number radius), Dot, Square",
        "union Shape = Circle(number radius) || Dot || Square",
        "union Shape =\n  Circle(number radius),\n  Dot,\n  Square",
        "union Shape = { Circle(number radius), Dot, Square }",
        "union Shape = {\n  Circle(number radius)\n  Dot\n  Square\n}",
    ];
    assert_same_trees(slips.map(|slip| (slip, right)), false);
}

/// A value that leaves such a field out is right, and has no error of its own.
#[test]
fn a_field_with_a_default_keeps_it_with_a_slip() {
    let pairs = [
        (
            "record Point(number x = 1)",
            "record Point { number x = 1 }",
        ),
        (
            "record Point(number x, y: number = 2)",
            "record Point { number x; number y = 2 }",
        ),
    ];
    assert_same_trees(pairs, true);
}
