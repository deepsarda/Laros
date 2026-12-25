//! An `enum` as Rust, Swift, PHP, C#, C++, Kotlin, Java and TypeScript write one: "`enum Color { Red,
//! Green }`" is "`union Color = Red | Green`" (Language specification → Declarations, its table of
//! declarations written as in TypeScript). It's one error at its first words, and the advice has the cases
//! that stand in its own braces, whatever stands before them. An `enum` with no braces has no case to
//! tell, and the declaration below it is another one.

use laros_diagnostics::{Arg, NoteId, messages::S156};
use laros_syntax::SyntaxKind;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The first words of an `enum`, what follows them, with a `¶` where a line may end, and the union.
type Written<'a> = (&'a str, &'a str, &'a str);

/// The error over the first `words` of an `enum` at `start`, whose advice declares `union`.
fn no_enum(start: usize, words: &str, union: &str) -> Diag {
    diag(
        S156 {
            word: words,
            fix: NoteId::WriteOneLike.with([
                Arg::from(NoteId::AUnion),
                Arg::from(format!("union {union}")),
            ]),
        },
        start..start + words.len(),
        words,
    )
}

const RUST: [Written<'static>; 11] = [
    (
        "enum",
        " Shape {¶Circle,¶Square,¶}",
        "Shape = Circle | Square",
    ),
    (
        "pub enum",
        " Shape {¶Circle { r: f64 },¶Square(f64),¶Dot,¶}",
        "Shape = Circle | Square | Dot",
    ),
    (
        "enum",
        " E {¶A(i32, String),¶B { x: T, y: U },¶C = 3,¶D¶}",
        "E = A | B | C | D",
    ),
    (
        "enum",
        " Tree<T> {¶Leaf(T),¶Node(Box<Tree<T>>)¶}",
        "Tree<T> = Leaf | Node",
    ),
    // A bound on a type parameter names types, and none of them is a case.
    (
        "enum",
        " Shape<T>¶where¶T: Fn(Red) -> Blue,¶{¶A,¶B¶}",
        "Shape<T> = A | B",
    ),
    (
        "enum",
        " Shape<T> where T: Fn(Red) -> Blue {¶A,¶B¶}",
        "Shape<T> = A | B",
    ),
    (
        "enum",
        " Shape<T>¶where¶T: Iterator<Item = Red>,¶{¶A,¶B¶}",
        "Shape<T> = A | B",
    ),
    (
        "enum",
        " Shape<F>¶where¶F: Fn(),¶{¶A,¶B¶}",
        "Shape<F> = A | B",
    ),
    (
        "enum",
        " Shape<T>¶where¶T: 'static + Named,¶{¶A(T),¶B { x: T }¶}",
        "Shape<T> = A | B",
    ),
    ("enum", " Shape<T: Named> {¶A(T),¶B¶}", "Shape<T> = A | B"),
    (
        "enum",
        " Shape<T: Named, U: Into<Red>> {¶A(T),¶B(U)¶}",
        "Shape<T, U> = A | B",
    ),
];

/// "The new cases of a union" start with an uppercase letter (Lexical structure → Names, rule 4).
const SWIFT: [Written<'static>; 7] = [
    (
        "enum",
        " Shape {¶case circle, square¶}",
        "Shape = Circle | Square",
    ),
    (
        "enum",
        " Shape {¶case circle; case square¶}",
        "Shape = Circle | Square",
    ),
    (
        "enum",
        " Shape {¶case circle(radius: Double, x: Int), square(side: Double)¶}",
        "Shape = Circle | Square",
    ),
    ("enum", " Shape: Named {¶case circle¶}", "Shape = Circle"),
    (
        "enum",
        " Side: String {¶case north = \"n\", south = \"s\"¶}",
        "Side = North | South",
    ),
    (
        "enum",
        " Shape<T>¶where T: Named {¶case circle, square¶}",
        "Shape<T> = Circle | Square",
    ),
    (
        "enum",
        " Shape {¶case darkBlue, lightRed¶}",
        "Shape = DarkBlue | LightRed",
    ),
];

const PHP: [Written<'static>; 4] = [
    (
        "enum",
        " Suit {¶case Hearts;¶case Spades;¶}",
        "Suit = Hearts | Spades",
    ),
    (
        "enum",
        " Suit: string {¶case Hearts = 'H';¶case Spades = 'S';¶}",
        "Suit = Hearts | Spades",
    ),
    (
        "enum",
        " Suit implements HasColor {¶case Hearts;¶case Spades;¶}",
        "Suit = Hearts | Spades",
    ),
    (
        "enum",
        " Suit: string implements HasColor {¶case Hearts = 'H';¶case Spades = 'S';¶public function color(): string { return \"x\"; }¶}",
        "Suit = Hearts | Spades",
    ),
];

const WITH_NO_WORD: [Written<'static>; 16] = [
    // C# and C++, with the type of the numbers behind the name.
    (
        "public enum",
        " Color : byte {¶Red,¶Green¶}",
        "Color = Red | Green",
    ),
    (
        "internal enum",
        " Color¶{¶Red = 1,¶Green = 2,¶}",
        "Color = Red | Green",
    ),
    (
        "enum",
        " Color : uint8_t {¶Red,¶Green¶}",
        "Color = Red | Green",
    ),
    (
        "enum class",
        " Color : uint8_t {¶Red,¶Green¶}",
        "Color = Red | Green",
    ),
    (
        "enum struct",
        " Level : int {¶Low,¶High¶}",
        "Level = Low | High",
    ),
    // Kotlin and Java, with the values that each case is made from.
    ("enum class", " Color {¶Red,¶Green¶}", "Color = Red | Green"),
    (
        "enum class",
        " Color(val rgb: Int) {¶Red(0xFF0000),¶Green(0x00FF00)¶}",
        "Color = Red | Green",
    ),
    (
        "enum class",
        " Color(¶val rgb: Int,¶val name: String¶) {¶Red(1, \"r\"),¶Green(2, \"g\")¶}",
        "Color = Red | Green",
    ),
    (
        "enum class",
        " Op(val f: () -> Unit = { x }) {¶Add,¶Sub¶}",
        "Op = Add | Sub",
    ),
    (
        "public enum",
        " Planet implements Body {¶Mercury(3.3, 2.4),¶Venus(4.8, 6.0);¶private final double mass;¶}",
        "Planet = Mercury | Venus",
    ),
    // TypeScript.
    ("const enum", " Level {¶Low,¶High¶}", "Level = Low | High"),
    ("declare enum", " Level {¶Low,¶High¶}", "Level = Low | High"),
    (
        "enum",
        " Role {¶Admin = \"ADMIN\",¶User = \"USER\"¶}",
        "Role = Admin | User",
    ),
    ("enum", " G {¶A = 1 << 2,¶B = f(1, 2),¶C¶}", "G = A | B | C"),
    // Words of a language with a `case` are names in one with none.
    ("enum", " Word {¶case,¶other¶}", "Word = Case | Other"),
    ("enum", " Word {¶case¶}", "Word = Case"),
];

const FILES: [&str; 4] = [
    "§\nrecord Below { string s }\n",
    "record Above { string s }\n§\nrecord Below { string s }\n",
    "union Above = Up | Down\n§\nfunction void f() { g() }\n",
    "record Above { string s }\n§",
];

const BODIES: [&str; 2] = [
    "function void f() {\n  §\n  g()\n}\nrecord Below { string s }\n",
    "component A() {\n  §\n  <p>a</p>\n}\nrecord Below { string s }\n",
];

#[test]
fn an_enum_is_one_error_whose_advice_has_the_cases_in_its_own_braces() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    let enums = [&RUST[..], &SWIFT, &PHP, &WITH_NO_WORD].concat();
    let places = FILES
        .map(|file| (file, "record Other { string s }"))
        .into_iter()
        .chain(BODIES.map(|body| (body, "number other = 1")));
    for (file, right) in places {
        for (words, rest, union) in &enums {
            for line_break in [" ", "\n", "\n    ", "\r\n  "] {
                all += 1;
                let written = format!("{words}{}", rest.replace('¶', line_break));
                wrong.extend(differs((Entry::File, file), &written, right, |start| {
                    no_enum(start, words, union)
                }));
            }
        }
    }
    assert_none(&wrong, all);
}

/// The advice has the form alone, `First | Second`, since nothing tells the cases.
#[test]
fn an_enum_with_no_braces_takes_no_case_from_the_declaration_below_it() {
    let headers = [
        ("Color", "Color"),
        ("Color<T>", "Color<T>"),
        ("Color : byte", "Color"),
        ("Color: Named", "Color"),
        ("Color implements Named", "Color"),
    ];
    let below = [
        "record User { string id }",
        "record R { A a }",
        "record Pair<A, B> {\n  A a\n  B b\n}",
        "union Shape = Circle | Square",
        "union Shape =\n  | Circle\n  | Square",
        "interface Named { function string name() }",
        "newtype Id(string)",
        "function void f() { g() }",
        "export function void f() { g() }",
        "number n = 1",
        "List<string> l = [\"Red\", \"Green\"]",
        "component A(Color c) { <p>a</p> }",
    ];
    let mut wrong = Vec::new();
    for (header, name) in headers {
        for item in below {
            for gap in ["\n", "\n\n"] {
                let file = format!("§{gap}{item}\n");
                let written = format!("enum {header}");
                let right = "record Other { string s }";
                wrong.extend(differs((Entry::File, &file), &written, right, |start| {
                    no_enum(start, "enum", &format!("{name} = First | Second"))
                }));
            }
        }
    }
    assert_none(&wrong, 2 * headers.len() * below.len());
}

/// An `enum` that is whole is told its cases, however many stand below it, and each its own.
#[test]
fn the_trees_of_enums_between_declarations() {
    let input = concat!(
        "record Above { A a }\n",
        "enum Color: String {\n",
        "  case red = \"r\"\n",
        "  case green\n",
        "}\n",
        "enum Shape\n",
        "record User { B b }\n",
        "enum Level { Low, High }\n",
        "union Below = Up | Down\n",
    );
    let error = |name: &str, union: &str| {
        no_enum(at(input, &format!("enum {name}"), 0).start, "enum", union)
    };
    let checked = assert_parse(
        "enums_between_declarations",
        Entry::File,
        input,
        &[
            error("Color", "Color = Red | Green"),
            error("Shape", "Shape = First | Second"),
            error("Level", "Level = Low | High"),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::RECORD_DECL), 2);
    assert_eq!(checked.count(SyntaxKind::UNION_DECL), 1);
}

/// `union Color = Red | Green` right below and right above every other declaration, with its members on
/// one line or on lines of their own.
#[test]
fn a_union_beside_another_declaration_has_no_error() {
    let others = [
        "import { a } from \"./a\"",
        "record User { A a }",
        "record User {\n  A a\n  B b\n}",
        "union Shape = Circle(number radius) | Square",
        "union Shape =\n  | Circle\n  | Square",
        "interface Named {\n  function string name()\n}",
        "newtype Id(string)",
        "function void f() { g() }",
        "number n = 1",
        "List<string> l = []",
        "component A(Color c) { <p>a</p> }",
    ];
    let unions = [
        "union Color = Red | Green",
        "union Color = Red",
        "union Color<T> = Red(T value) | Green",
        "union Color =\n  | Red\n  | Green",
        "union Color = Red |\n  Green",
        "union Color = Red | type User | string",
    ];
    for other in others {
        for union in unions {
            for (above, below) in [(other, union), (union, other)] {
                if below.starts_with("import") {
                    continue; // Imports come first.
                }
                for gap in ["\n", "\n\n"] {
                    let input = format!("{above}{gap}{below}\n");
                    let checked = check(Entry::File, &input);
                    assert_eq!(checked.diags, [], "{input:?}");
                    assert_eq!(checked.root().children().count(), 2, "{input:?}");
                }
            }
        }
    }
}

/// "The words aren't keywords, so this is only for one that starts a declaration, with a name after it."
#[test]
fn enum_and_case_are_names_where_no_enum_stands() {
    let input = concat!(
        "enum = 1\n",
        "case = enum + 2\n",
        "enum.case(1)\n",
        "f(case: enum)\n",
        "number case = 1\n",
        "x = [enum, case]\n",
        "x = Todo { case: 1, enum: 2 }\n",
    );
    let checked = check(Entry::Body, input);
    assert_eq!(checked.diags, []);
    assert_eq!(checked.root().children().count(), 7);
}
