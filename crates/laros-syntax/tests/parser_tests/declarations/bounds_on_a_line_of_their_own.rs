//! The bounds of type parameters on a line of their own below a type's header, as C#, Rust, Kotlin
//! and Swift are laid out: `where T : class`. "In v1, only a function can have a `where` clause"
//! (Language specification → Types → Generics, rule 2), so below a type of another language they're
//! part of its header, which is "one error at its first word" (Declarations → The order of parts).
//! `where` is no keyword, so on any other line it may be a name.

use laros_diagnostics::{
    Arg, NoteId,
    messages::{S020, S156},
};
use laros_syntax::SyntaxKind;

use crate::around::{assert_none, differs};
use crate::reads_as::{assert_goes_on, without_trivia};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// A type as it's written, in two parts: the words that its error is at, and the rest, with `¶` for
/// each place where a line may end. Then what its advice writes.
type Written = (&'static str, &'static str, &'static str);

const REPO: &str = "a record, like record Repo<T> { … } for its data, and function … name<T>(Repo<T> repo) { … } for each of its methods.";
const REPO_OF_TWO: &str = "a record, like record Repo<T, K> { … } for its data, and function … name<T, K>(Repo<T, K> repo) { … } for each of its methods.";
const PAIR: &str = "a record, like record Pair<T> { … } for its data, and function … name<T>(Pair<T> pair) { … } for each of its methods.";

/// Classes and structs, which may stand in a body too.
const CLASSES: [Written; 14] = [
    // C#
    (
        "public class",
        " Repo<T>¶: IRepo<T>, IOther¶where T : class¶{\n  T Find(int id) { return a; }\n}",
        REPO,
    ),
    (
        "public class",
        " Repo<T>¶where T : class¶{\n  T Find(int id) { return a; }\n}",
        REPO,
    ),
    (
        "public class",
        " Repo<T>¶: IRepo<T>¶where T : new()¶{ }",
        REPO,
    ),
    (
        "public class",
        " Repo<T, K>¶: IRepo<T>, IOther¶where T : class, new()¶where K : struct¶{ }",
        REPO_OF_TWO,
    ),
    (
        "public class",
        " Repo<T, K>¶where T : Named, new()¶where K : notnull¶{ }",
        REPO_OF_TWO,
    ),
    ("class", " Repo<T>¶where T : class { }", REPO),
    // A line may end inside each part as well.
    (
        "public class",
        " Repo<T> :¶IRepo<T>,¶IOther¶where T :¶class,¶new()¶{ }",
        REPO,
    ),
    (
        "public class",
        " Repo<T>(Db db)¶: IRepo<T>¶where T : class¶{\n  T Find(int id) { return a; }\n}",
        "a record, like record Repo<T> { Db db } for its data, and function … name<T>(Repo<T> repo) { … } for each of its methods.",
    ),
    (
        "public struct",
        " Pair<T>¶where T : struct¶{\n  public T A;\n}",
        PAIR,
    ),
    // Rust
    ("struct", " Pair<T>¶where¶T: Named,¶{\n  a: T,\n}", PAIR),
    (
        "pub struct",
        " Pair<T>¶where¶T: Named + Clone,¶Vec<T>: Display,¶{\n  a: T,\n}",
        PAIR,
    ),
    ("struct", " Pair<T>(T)¶where¶T: Named;", PAIR),
    // Kotlin
    (
        "class",
        " Pair<T>(val a: T) : Base()¶where T : Named, T : Other {\n  fun f() { }\n}",
        "a record, like record Pair<T> { T a } for its data, and function … name<T>(Pair<T> pair) { … } for each of its methods.",
    ),
    // Swift
    ("struct", " Pair<T>¶where T: Named {\n  var a: T\n}", PAIR),
];

/// Records, interfaces and unions.
const OTHERS: [Written; 20] = [
    // C#
    (
        "public",
        " record Repo<T>¶: IRepo<T>¶where T : class¶{\n  T Find(int id) { return a; }\n}",
        "a record, like record Repo<T> { … }.",
    ),
    (
        "public",
        " record Repo<T>(T Value)¶where T : class¶{\n  T Find(int id) { return a; }\n}",
        "a record, like record Repo<T> { T value } for its data, and function … name<T>(Repo<T> repo) { … } for each of its methods.",
    ),
    (
        "public",
        " record Repo<T>(T Value)¶where T : class;",
        "a record, like record Repo<T> { T value }.",
    ),
    (
        "public",
        " interface IRepo<T>¶where T : class¶{\n  T Find(int id);\n}",
        "an interface, like interface IRepo { … }.",
    ),
    (
        "public",
        " interface IRepo<T, K>¶: IOther<T>¶where T : class, new()¶where K : struct¶{\n  T Find(int id);\n}",
        "an interface, like interface IRepo { … }.",
    ),
    (
        "public abstract class",
        " Repo<T>¶: Base<T>¶where T : class, IEntity<T>¶{\n  public abstract T Find(int id);\n}",
        "an interface, like interface Repo { … } for its methods, and impl Repo for … { … } for each type that has them.",
    ),
    // Rust. The cases of a union are the ones in the braces: a bound names none.
    (
        "trait",
        " Shape<T>¶where¶T: Named,¶{\n  fn a(&self);\n}",
        "an interface, like interface Shape { … }.",
    ),
    (
        "enum",
        " Shape<T>¶where¶T: Named,¶{\n  Circle, Square\n}",
        "a union, like union Shape<T> = Circle | Square.",
    ),
    (
        "pub enum",
        " Shape<T>¶where T: Named + Clone¶{\n  Circle, Square\n}",
        "a union, like union Shape<T> = Circle | Square.",
    ),
    (
        "enum",
        " Shape<T>¶where¶T: Into<Red>,¶Blue: From<T>,¶{\n  Circle,\n  Square,\n}",
        "a union, like union Shape<T> = Circle | Square.",
    ),
    (
        "enum",
        " Shape<T>¶where¶T: Fn(Red) -> Blue,¶{\n  Circle, Square\n}",
        "a union, like union Shape<T> = Circle | Square.",
    ),
    (
        "enum",
        " Shape<T>¶where¶T: Iterator<Item = Red>,¶{\n  Circle, Square\n}",
        "a union, like union Shape<T> = Circle | Square.",
    ),
    (
        "enum",
        " Shape<F>¶where¶F: Fn(),¶{ A, B }",
        "a union, like union Shape<F> = A | B.",
    ),
    (
        "enum",
        " Shape<T>¶where¶T: 'static + Named,\n{ A(T), B { x: T } }",
        "a union, like union Shape<T> = A | B.",
    ),
    // Swift, which writes a `case` before its cases.
    (
        "enum",
        " Shape<T>¶where T: Named {\n  case circle, square\n}",
        "a union, like union Shape<T> = Circle | Square.",
    ),
    (
        "enum",
        " Shape<T>¶where T: Named {\n  case circle\n  case square\n}",
        "a union, like union Shape<T> = Circle | Square.",
    ),
    (
        "enum",
        " Shape<T: Named>¶{\n  case circle, square\n}",
        "a union, like union Shape<T> = Circle | Square.",
    ),
    (
        "enum",
        " Shape:¶Named¶{ case circle }",
        "a union, like union Shape = Circle.",
    ),
    (
        "enum",
        " Shape: String¶{\n  case circle = \"c\"\n  case square\n}",
        "a union, like union Shape = Circle | Square.",
    ),
    // C#
    (
        "enum",
        " Shape¶: byte¶{ Circle, Square }",
        "a union, like union Shape = Circle | Square.",
    ),
];

/// Files with `§` for the type.
const FILES: [&str; 3] = [
    "§\nrecord R { string s }\n",
    "number n = 1\n\n§\n\nfunction void f() { g() }\n",
    "record R { string s }\n§",
];

/// Files with `§` for a type in a body.
const BODIES: [&str; 2] = [
    "function void f() {\n  §\n  g()\n}\nrecord R { string s }\n",
    "component A() {\n  §\n  <p>a</p>\n}\nrecord R { string s }\n",
];

/// Asserts that each of `types` in each of `files` is one error at its first words, wherever its lines
/// end, and that it reads as it does on one line. `right` is valid in its place.
#[track_caller]
fn assert_one_error_at_the_first_words(files: &[&str], types: &[Written], right: &str) {
    let mut wrong = Vec::new();
    for file in files {
        for (words, rest, advice) in types {
            let on = |line_break: &str| format!("{words}{}", rest.replace('¶', line_break));
            let on_one_line = check(Entry::File, &file.replace('§', &on(" ")));
            for line_break in [" ", "\n", "\n    ", "\r\n  "] {
                let written = on(line_break);
                wrong.extend(differs((Entry::File, file), &written, right, |start| {
                    diag(
                        S156 {
                            word: *words,
                            fix: format!("Write {advice}"),
                        },
                        start..start + words.len(),
                        words,
                    )
                }));
                let input = file.replace('§', &written);
                assert_eq!(
                    without_trivia(&check(Entry::File, &input).root()),
                    without_trivia(&on_one_line.root()),
                    "{input:?} isn't read as on one line"
                );
            }
        }
    }
    assert_none(&wrong, 4 * files.len() * types.len());
}

#[test]
fn a_class_with_bounds_on_lines_of_their_own_is_one_error_at_its_first_words() {
    let right = "record Other { string s }";
    assert_one_error_at_the_first_words(&FILES, &CLASSES, right);
    assert_one_error_at_the_first_words(&BODIES, &CLASSES, "number other = 1");
}

#[test]
fn a_record_an_interface_and_an_enum_with_bounds_on_lines_of_their_own_are_one_error_each() {
    assert_one_error_at_the_first_words(&FILES, &OTHERS, "record Other { string s }");
}

/// The words before the `{` of a type of Laros's own are the error, on the line below as on its line.
#[test]
fn bounds_below_the_header_of_a_type_of_laross_are_the_error() {
    let mut wrong = Vec::new();
    let types = [
        "record Repo<T> § { T a }\nrecord R { string s }\n",
        "number n = 1\nrecord Repo<T> §\n{\n  T a\n}\nrecord R { string s }\n",
        "interface Shape §\n{\n  function number area()\n}\nrecord R { string s }\n",
        "record R { string s }\nimpl Shape for R §\n{\n  function number area() { return 1 }\n}\n",
    ];
    let bounds = [
        "where T : class",
        "where T : class, new()",
        "where T: Named",
        // Laros's own clause, where only a function may have one.
        "where T is Named",
        "where T is Named, T is Comparable",
    ];
    for file in types {
        for bound in bounds {
            for line_break in [" ", "\n", "\n    ", "\r\n  "] {
                let file = file.replace(" §", &format!("{line_break}§"));
                wrong.extend(differs((Entry::File, &file), bound, "", |start| {
                    diag(
                        S020 {
                            expected: NoteId::Quoted.with(["{"]),
                            found: NoteId::Quoted.with([bound]),
                            fix: NoteId::RemoveOrWriteInItsPlace
                                .with([NoteId::Quoted.with([bound]), NoteId::Quoted.with(["{"])]),
                        },
                        start..start + bound.len(),
                        bound,
                    )
                }));
            }
        }
    }
    assert_none(&wrong, 4 * types.len() * bounds.len());
}

#[test]
fn a_where_below_a_functions_header_is_its_own_clause() {
    let clause = "where T is Named { return l[0] }";
    let clauses = "where T is Named, U is Comparable { return l[0] }";
    for (header, clause) in [
        ("function T first<T>(List<T> l)", clause),
        ("export function T first<T, U>(List<T> l, U u)", clauses),
        // A method, and a function in a component's body.
        (
            "record R { string s }\nimpl R {\n  function T first<T>(List<T> l)",
            &format!("{clause}\n  function number one() {{ return 1 }}\n}}"),
        ),
        (
            "component A() {\n  function T first<T>(List<T> l)",
            &format!("{clause}\n  <p>a</p>\n}}"),
        ),
        // The clauses that a function may have beside it, on either side of it.
        ("function T first<T>(List<T> l) requires User", clause),
        (
            "function T first<T>(List<T> l)",
            "where T is Named requires User { return l[0] }",
        ),
    ] {
        assert_goes_on(Entry::File, header, clause);
    }
}

/// The grammar takes a clause there too: `ComponentDecl = "component" … { Clause } Body` (Declarations →
/// Components, pages and layouts). That "a component can't have a where clause in this
/// version" isn't the parser's to say.
#[test]
fn a_where_below_a_components_header_is_read_as_on_its_line() {
    for body in [" { <p>a</p> }", "\n{\n  <p>a</p>\n}"] {
        let file = |line_break| {
            format!(
                "component A<T>(T t){line_break}where T is Named{body}\nrecord R {{ string s }}\n"
            )
        };
        let whole = check(Entry::File, &file(" "));
        let clauses = whole.count(SyntaxKind::CLAUSE);
        assert_eq!(clauses, 1);
        for line_break in ["\n", "\n  ", "\r\n\r\n  "] {
            let input = file(line_break);
            let checked = check(Entry::File, &input);
            assert_eq!(checked.diags.len(), whole.diags.len(), "{input:?}");
            assert_eq!(
                without_trivia(&checked.root()),
                without_trivia(&whole.root()),
                "{input:?}"
            );
        }
    }
}

/// A line that starts with the name `where` stays the statement or the declaration that it is, below
/// a type that has no bounds.
#[test]
fn a_name_where_below_a_type_of_another_language_is_no_bound() {
    let in_a_file = [
        "§\nnumber where = 3\nfunction void f() { log.info(where) }\n",
        "record R { string s }\n§\nstring where = \"a\"",
    ];
    let in_a_body = [
        "function void f() {\n  mut string where = \"a\"\n  §\n  where = \"b\"\n  log.info(where)\n}\n",
        "function void where(string a) { log.info(a) }\nfunction void f() {\n  §\n  where(\"a\")\n}\n",
        "component A(Point where) {\n  §\n  where.show()\n  <p>@{where.x}</p>\n}\n",
        "function void f(List<number> where) {\n  §\n\n  where[0] += 1\n  where\n}\n",
    ];
    let types = [
        (
            "class",
            " User",
            NoteId::WriteOneLike.with([
                Arg::from(NoteId::ARecord),
                Arg::from("record User { … } for its data, and impl User { … } for its methods"),
            ]),
        ),
        (
            "struct",
            " Id(string)",
            NoteId::WriteOneLike.with([
                Arg::from(NoteId::ARecord),
                Arg::from("record Id { … } for its data, and impl Id { … } for its methods"),
            ]),
        ),
        (
            "type",
            " Id = string",
            NoteId::WriteOneLike
                .with([Arg::from(NoteId::ANewtype), Arg::from("newtype Id(string)")]),
        ),
    ];
    let mut wrong = Vec::new();
    let places = in_a_file
        .iter()
        .map(|file| (file, "record Other { string s }"))
        .chain(in_a_body.iter().map(|file| (file, "number other = 1")));
    for (file, right) in places {
        for (word, rest, advice) in types.clone() {
            let written = format!("{word}{rest}");
            wrong.extend(differs((Entry::File, file), &written, right, |start| {
                diag(
                    S156 {
                        word,
                        fix: advice.clone(),
                    },
                    start..start + word.len(),
                    word,
                )
            }));
        }
    }
    assert_none(&wrong, (in_a_file.len() + in_a_body.len()) * types.len());
}

#[test]
fn the_trees_of_types_with_bounds_on_lines_of_their_own() {
    let input = concat!(
        "public class Repo<T, K>\n",
        "    : IRepo<T>, IOther\n",
        "    where T : class, new()\n",
        "    where K : struct\n",
        "{\n",
        "    T Find(int id) { return a; }\n",
        "}\n",
        "enum Shape<T>\n",
        "where\n",
        "    T: Into<Red>,\n",
        "{\n",
        "    Circle, Square\n",
        "}\n",
        "record Pair<T>\n",
        "  where T is Named\n",
        "{\n",
        "  T a\n",
        "}\n",
        "function T first<T>(List<T> l)\n",
        "  where T is Named\n",
        "{\n",
        "  return l[0]\n",
        "}\n",
        "class User\n",
        "number where = 3\n",
    );
    let first_word = |word: &str, fix: Arg| diag(S156 { word, fix }, at(input, word, 0), word);
    let user = at(input, "class User", 0).start;
    let clause = at(input, "where T is Named", 0);
    assert_parse(
        "types_with_bounds_on_lines_of_their_own",
        Entry::File,
        input,
        &[
            first_word("public class", NoteId::WriteOneLike.with([Arg::from(NoteId::ARecord), Arg::from("record Repo<T, K> { … } for its data, and function … name<T, K>(Repo<T, K> repo) { … } for each of its methods")])),
            first_word(
                "enum",
                NoteId::WriteOneLike.with([Arg::from(NoteId::AUnion), Arg::from("union Shape<T> = Circle | Square")]),
            ),
            diag(S020 { expected: NoteId::Quoted.with(["{"]), found: NoteId::Quoted.with(["where T is Named"]), fix: NoteId::RemoveOrWriteInItsPlace.with([NoteId::Quoted.with(["where T is Named"]), NoteId::Quoted.with(["{"])]) }, clause, "where T is Named"),
            Diag {
                at: user..user + "class".len(),
                ..first_word(
                    "class",
                    NoteId::WriteOneLike.with([Arg::from(NoteId::ARecord), Arg::from("record User { … } for its data, and impl User { … } for its methods")]),
                )
            },
        ],
    );
}
