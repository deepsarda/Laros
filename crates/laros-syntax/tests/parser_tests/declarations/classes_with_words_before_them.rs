//! `data class`, `abstract class`, `public class` and their like, at a file's top. In Laros a class
//! is "`record User { … }` for its data, and `impl User { … }` for its methods" (Language
//! specification → Declarations → The order of parts). The words that Kotlin, Java and C# have before
//! it change nothing about that: none is a type, so the line is no value that belongs in a component.

use laros_diagnostics::messages::S156;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// What stands in Laros for a class.
#[derive(Clone, Copy)]
enum Instead {
    /// A record for its data, and an `impl` for its methods.
    RecordAndImpl,
    /// The record with these fields, which stand in parentheses after its name.
    Record(&'static str),
    /// The same for one that has a block with more in it, too.
    RecordWithFieldsAndImpl(&'static str),
    /// An interface for the functions that other types have.
    Interface,
}

use Instead::{Interface, Record, RecordAndImpl, RecordWithFieldsAndImpl};

impl Instead {
    /// What the advice says to write for the class `name`. The whole wording is here.
    fn advice(self, name: &str) -> String {
        let methods = format!("for its data, and impl {name} {{ … }} for its methods");
        match self {
            RecordAndImpl => format!("a record, like record {name} {{ … }} {methods}"),
            Record(fields) => format!("a record, like record {name} {{ {fields} }}"),
            RecordWithFieldsAndImpl(fields) => {
                format!("a record, like record {name} {{ {fields} }} {methods}")
            }
            Interface => format!(
                "an interface, like interface {name} {{ … }} for its methods, and impl {name} for … \
                 {{ … }} for each type that has them"
            ),
        }
    }
}

/// The one error, over `words`, which start at `start` and end with `class`.
fn no_class(start: usize, words: &str, name: &str, instead: Instead) -> Diag {
    diag(
        S156 {
            word: words,
            fix: format!("Write {}.", instead.advice(name)),
        },
        start..start + words.len(),
        words,
    )
}

/// The words up to `class`, what follows them, and what stands for it.
type Class = (&'static str, &'static str, Instead);

const CLASSES: [Class; 22] = [
    ("data class", "A(val x: Int)", Record("number x")),
    (
        "data class",
        "A(val x: Int, var name: String)",
        Record("number x; string name"),
    ),
    (
        "data class",
        "A(\n  val x: Int,\n  val tags: List<String>,\n)",
        Record("number x; List<string> tags"),
    ),
    (
        "data class",
        "A(val x: Int) {\n  fun one() = 1\n}",
        RecordWithFieldsAndImpl("number x"),
    ),
    ("abstract class", "A { }", Interface),
    (
        "abstract class",
        "A {\n  abstract area(): number\n}",
        Interface,
    ),
    ("abstract class", "A extends B { }", Interface),
    ("sealed class", "A { }", RecordAndImpl),
    ("sealed class", "A {\n  int x = 1;\n}", RecordAndImpl),
    ("open class", "A { }", RecordAndImpl),
    ("open class", "A {\n  val x = 1\n}", RecordAndImpl),
    ("final class", "A { }", RecordAndImpl),
    ("final class", "A extends B { }", RecordAndImpl),
    ("static class", "A { }", RecordAndImpl),
    ("static class", "A {\n  int x = 1;\n}", RecordAndImpl),
    ("public class", "A { }", RecordAndImpl),
    (
        "public class",
        "A {\n  private int x = 1;\n  public int one() { return x; }\n}",
        RecordAndImpl,
    ),
    ("public class", "A extends B { }", RecordAndImpl),
    ("public class", "A implements B { }", RecordAndImpl),
    // Several words.
    ("public final class", "A { }", RecordAndImpl),
    ("public static class", "A { }", RecordAndImpl),
    ("public abstract class", "A { }", Interface),
];

/// Where a class stands, with `§` for it: alone, below an import, and between other declarations,
/// components among them.
const FILES: [&str; 5] = [
    "§\nrecord R { string s }\n",
    "import { a } from \"./a\"\n§\n",
    "number n = 1\n\n§\n\nfunction void f() { g() }\n",
    "component C() { <p>a</p> }\n§\ncomponent D() { <C /> }\n",
    "record R { string s }\n§",
];

#[test]
fn a_class_with_words_before_it_is_one_error_that_writes_what_stands_for_a_class() {
    let mut wrong = Vec::new();
    for file in FILES {
        for (words, rest, instead) in CLASSES {
            wrong.extend(differs(
                (Entry::File, file),
                &format!("{words} {rest}"),
                "record A { number x }",
                |start| no_class(start, words, "A", instead),
            ));
        }
    }
    assert_none(&wrong, FILES.len() * CLASSES.len());
}

/// What goes in a component is a value that belongs there, like a `mut`. A type is declared at a
/// file's top level, where the class stands already.
#[test]
fn a_class_with_words_before_it_is_never_to_be_moved() {
    let mut wrong = Vec::new();
    for file in FILES {
        for (words, rest, _) in CLASSES {
            let input = file.replace('§', &format!("{words} {rest}"));
            let found = check(Entry::File, &input).diags;
            let is_moved = found.iter().any(|error| {
                let text = format!("{} {}", error.message, error.fix).to_lowercase();
                text.contains("move") || text.contains("component")
            });
            if is_moved || found.len() != 1 {
                wrong.push(format!("{input:?}\n  {found:?}"));
            }
        }
    }
    assert_none(&wrong, FILES.len() * CLASSES.len());
}

/// None of the words is a keyword, so each names a value, a function, a parameter and a field.
#[test]
fn the_words_before_a_class_are_names_of_your_own() {
    let words = [
        "data", "abstract", "sealed", "open", "final", "static", "public",
    ];
    for word in words {
        let input = format!(
            "number {word} = 1\nfunction number f(number {word}) {{ return {word} }}\nrecord R {{ number {word} }}\n"
        );
        assert_eq!(check(Entry::File, &input).diags, [], "{input:?}");
    }
}

#[test]
fn the_trees_of_classes_with_words_before_them() {
    let input = concat!(
        "data class Point(val x: Int, val y: Int)\n",
        "abstract class Shape {\n",
        "  abstract area(): number\n",
        "}\n",
        "public final class Cart extends Base {\n",
        "  private items = []\n",
        "}\n",
        "record R { string s }\n",
    );
    let error = |words: &str, name: &str, instead: Instead| {
        no_class(at(input, words, 0).start, words, name, instead)
    };
    assert_parse(
        "classes_with_words_before_them",
        Entry::File,
        input,
        &[
            error("data class", "Point", Record("number x; number y")),
            error("abstract class", "Shape", Interface),
            error("public final class", "Cart", RecordAndImpl),
        ],
    );
}
