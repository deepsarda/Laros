//! Type arguments whose `<` is never closed, or closed with nothing in it, behind each name that
//! another language has for a type: `Array<`, `str<p`, `Record<>`. What a message says to write is made
//! from the type as it's written, so this is about types that end before they're whole. The parser is
//! one "that never fails" (Compiler → 10. The front end → The parser → Its method).
//!
//! `check` asserts that no text is lost. Which errors there are is pinned for a few alone: the others
//! only have one at all.

use std::collections::BTreeSet;
use std::panic::catch_unwind;

use laros_diagnostics::{
    NoteId,
    messages::{S020, S021, S065},
};
use laros_syntax::foreign_type;

use crate::around::assert_none;
use crate::{Entry, assert_parse, at, behind, check, diag};

/// The tables with the names, which a test can't go through but in their source.
const TABLES: [&str; 2] = [
    include_str!("../../../src/parser/foreign/names.rs"),
    include_str!("../../../src/replaced_globals.rs"),
];

/// Names that no row spells out: a whole family is one row, or the name has a part before its `.`.
const OF_FAMILIES: [&str; 14] = [
    "HTMLDivElement",
    "SVGSVGElement",
    "ClickEventHandler",
    "Dispatch",
    "InputHTMLAttributes",
    "Intl.NumberFormat",
    "JSX.Element",
    "React.FC",
    "React.MouseEvent",
    "React.ReactNode",
    "ReactDOM.Root",
    "f64",
    "i32",
    "uint8",
];

/// Names that Laros has too, or that only the program can have.
const OF_LAROS: [&str; 6] = ["List", "Map", "User", "a.Props", "string", "void"];

/// One name for each thing that a name can be in Laros: a type with one argument or two, one with none,
/// `Markup`, the type's own argument, no type, and one of the program's own.
const ONE_OF_EACH: [&str; 14] = [
    "Array",
    "Vec",
    "Record",
    "str",
    "Integer",
    "ReactNode",
    "HTMLDivElement",
    "React.MouseEvent",
    "Readonly",
    "Partial",
    "any",
    "Promise",
    "React.FC",
    "User",
];

/// Every name of another language's, of React's or of the browser's.
fn names() -> BTreeSet<&'static str> {
    let written = TABLES
        .iter()
        .flat_map(|table| table.split('"').skip(1).step_by(2));
    let is_name = |name: &&str| {
        let is_word =
            |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_alphanumeric());
        name.split('.').all(is_word) && foreign_type(name, Some("HTMLElement")).is_some()
    };
    let mut names: BTreeSet<_> = written.filter(is_name).collect();
    // One of each function and table there, so none has moved away unseen.
    for name in [
        "Array",
        "str",
        "usize",
        "any",
        "MouseEvent",
        "ReactNode",
        "FC",
        "Date",
    ] {
        assert!(names.contains(name), "{name} isn't read from the tables");
    }
    names.extend(OF_FAMILIES);
    names
}

/// Types with the name in the `§`, each with a `<` too many or with nothing in its `< >`.
const LEFT_OPEN: [&str; 20] = [
    "§<",
    "§<p",
    "§<string",
    "§<string,",
    "§<string, number",
    "§<HTMLElement",
    "§<SetStateAction<string>",
    "§<{ a: string }",
    "§<() =>",
    "§<\"a\" |",
    "§<string[]",
    "§<>",
    "§<,>",
    "§<<string>",
    "§<§<§<",
    "§<§<string>",
    "§<Array<str",
    "§<Array<str>",
    "Array<§<str",
    "Record<str, §<str>",
];

/// A file with a type in the `§`, one for each kind of place. Each is right with a type of Laros's.
const PLACES: [&str; 5] = [
    "record R {\n  § a\n  string s\n}\nrecord Below { string s }\n",
    "function void f(number n, § a) { g() }\nrecord Below { string s }\n",
    "function § f() { g() }\nrecord Below { string s }\n",
    "function void f() {\n  § a = b\n  g()\n}\nrecord Below { string s }\n",
    "function void f() {\n  List<§> a = b\n  g()\n}\nrecord Below { string s }\n",
];

/// A field with parameters, which the message about them writes as one whose type is a function's.
const WITH_PARAMETERS: [&str; 2] = [
    "record R { § a(number v) }\nrecord Below { string s }\n",
    "record{§ l(",
];

/// More places, and the same ones as other languages write them.
const MORE_PLACES: [&str; 53] = [
    "record R { § a; string s }\n",
    "record R { a: § }\n",
    "record R { a?: §; string s }\n",
    "record R(§ a, string s)\n",
    "record R<T extends §> { T a }\n",
    "record{§ a}\n",
    "record {\n  a: §\n}\n",
    "union U = One(§ a) | Two\n",
    "union U = type § | type B\n",
    "union U = § | B\n",
    "newtype Id(§)\n",
    "type A = §\n",
    "interface I { function § f(); function void g(§ a) }\n",
    "interface I { a: § }\n",
    "struct S { a: §, b: string }\n",
    "class C { § a; constructor(a: §) { } }\n",
    "config { env { § a; string b } }\n",
    "collection P from \"x/*.md\" { § a; number b }\n",
    "function void f(a: §) { g() }\n",
    "function void f({ a }: §) { g() }\n",
    "function void f(...a: §) { g() }\n",
    "function f(a: string): § { g() }\n",
    "fn f(a: §) -> § { g() }\n",
    "def f(a: §) -> §:\n",
    "component C(§ a) { <p>a</p> }\n",
    "component C({ a }: §) { <p>a</p> }\n",
    "component C() {\n  mut § a = b\n  <p>a</p>\n}\n",
    "component C() {\n  const [a, setA] = useState<§>(b)\n  <p>a</p>\n}\n",
    "component C() {\n  <p on:click=@{(§ a) => g()}>a</p>\n}\n",
    "record R { string s; § a(",
    "collection P from \"x/*.md\" { § a(number v) }\n",
    "config { env { § a(number v) } }\n",
    "union U = One(§ a(number v)) | Two\n",
    "tag T(§ a(number v), number b)\n",
    "function void f(§ a(number v)) { g() }\n",
    "interface I { § a(number v) }\n",
    "class C { § a(number v) { g() } }\n",
    "§ a(number v) { g() }\n",
    "public static § a(number v) { g() }\n",
    "function void f() {\n  § a(number v) { g() }\n}\n",
    "cookie § a = b\n",
    "metric § a = b\n",
    "tag T(§ a, number b)\n",
    "§ a = b\n",
    "export const a: § = b\n",
    "function void f() {\n  let a: § = b\n}\n",
    "function void f() {\n  x = l.map((§ a) => g())\n}\n",
    "function void f() {\n  x = l.map((a: §) => g())\n}\n",
    "function void f() {\n  for (§ a of l) { g() }\n}\n",
    "function void f() {\n  x = new §(b)\n}\n",
    // Its `{` is never closed: with that, `g<Array<User>(b)` is a comparison, and right.
    "function void f() {\n  x = g<§>(b)\n",
    "function void f() {\n  if (a is §) { g() }\n}\n",
    "function void f() {\n  Map<string, §> a = b\n}\n",
];

/// What's wrong with `input`, if anything: the parser crashes, loses text, or has no error.
fn wrong_with(input: &str) -> Option<String> {
    match catch_unwind(|| check(Entry::File, input).diags) {
        Ok(diags) if diags.is_empty() => Some(format!("no error: {input:?}")),
        Ok(_) => None,
        Err(cause) => {
            let said = cause.downcast_ref::<String>().map(String::as_str);
            let said = said.or_else(|| cause.downcast_ref::<&str>().copied());
            Some(format!("{}: {input:?}", said.unwrap_or("it crashes")))
        }
    }
}

/// `place` with `ty` in it, and as far as the end of `ty`, where the file ends.
fn whole_and_cut(place: &str, ty: &str) -> [String; 2] {
    let (before, _) = place.split_once('§').expect("a place for the type");
    [place.replace('§', ty), format!("{before}{ty}")]
}

/// Asserts that each of `types` is an error in each of `places`, and that no text is lost there.
#[track_caller]
fn assert_errors<'a>(places: impl IntoIterator<Item = &'a str>, types: &[String]) {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for place in places {
        for input in types.iter().flat_map(|ty| whole_and_cut(place, ty)) {
            wrong.extend(wrong_with(&input));
            all += 1;
        }
    }
    assert_ne!(all, 0);
    assert_none(&wrong, all);
}

/// Each of [`LEFT_OPEN`] with each of `names`.
fn left_open<'a>(names: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    let with = |name| LEFT_OPEN.map(|ty| ty.replace('§', name));
    names.into_iter().flat_map(with).collect()
}

#[test]
fn every_name_of_another_language_may_have_its_type_arguments_left_open() {
    let types = left_open(names().into_iter().chain(OF_LAROS));
    assert_errors(PLACES.into_iter().chain(WITH_PARAMETERS), &types);
}

#[test]
fn type_arguments_may_be_left_open_wherever_a_type_goes() {
    assert_errors(MORE_PLACES, &left_open(ONE_OF_EACH));
}

/// Long types, whole ones, with every kind of name in the type arguments of another.
const LONG: [&str; 4] = [
    "Array<Record<str, Vec<Array<i32>>>>",
    "Promise<Partial<Readonly<Record<string, React.FC<HTMLDivElement>>>>>",
    "HashMap<string, Array<{ a: Vec<str>; b: Date | null }>>",
    "React.Dispatch<React.SetStateAction<Array<any> | undefined>>",
];

#[test]
fn a_long_type_may_break_off_at_any_character() {
    let cuts = LONG.iter().flat_map(|ty| {
        let open = ty.find('<').expect("its first `<`");
        (open + 1..ty.len()).map(|end| ty[..end].to_owned())
    });
    let cuts: Vec<String> = cuts.collect();
    let places = PLACES.into_iter().chain(WITH_PARAMETERS);
    assert_errors(places.chain(MORE_PLACES), &cuts);
}

/// So the errors above are the types', and not the places'.
#[test]
fn a_type_whose_arguments_are_closed_has_no_error_in_the_same_places() {
    for place in PLACES {
        for ty in [
            "User",
            "List<string>",
            "Map<string, List<User>>",
            "User<string>",
        ] {
            let input = place.replace('§', ty);
            assert_eq!(check(Entry::File, &input).diags, [], "{input:?}");
        }
    }
}

/// The text that crashed the parser, on one line, which shows its first error, and with each of its
/// mistakes on a line of its own.
#[test]
fn the_tree_of_a_record_with_no_name_whose_fields_type_is_left_open() {
    let input = "record{str<p l(";
    assert_parse(
        "record_with_no_name_and_a_type_left_open",
        Entry::File,
        input,
        &[diag(
            S020::Name {
                kind: "record",
                example: "record Todo { string title }",
            },
            behind(input, "record", 0),
            "",
        )],
    );
    let input = "record\n{\n  str<p l\n  (";
    crate::assert_errors(
        Entry::File,
        input,
        &[
            diag(
                S020::Name {
                    kind: "record",
                    example: "record Todo { string title }",
                },
                behind(input, "record", 0),
                "",
            ),
            diag(S021::Brace {}, at(input, "{", 0), "{"),
            diag(S021::Types {}, at(input, "<", 0), "<"),
            diag(
                S021::Bracket {
                    open: "(",
                    close: ")",
                },
                at(input, "(", 0),
                "(",
            ),
        ],
    );
}

#[test]
fn type_arguments_left_open_or_empty_are_one_error_behind_what_they_have() {
    let open = "function void f(Array<str a) { g() }\n";
    let no_close = diag(S021::Types {}, 21..22, "<");
    assert_eq!(check(Entry::File, open).diags, [no_close]);

    let empty = "record R { Array<> a }\n";
    let no_type = diag(
        S065::Value {
            sign: "<",
            what: NoteId::MissingType,
        },
        17..17,
        "",
    );
    assert_eq!(check(Entry::File, empty).diags, [no_type]);
}
