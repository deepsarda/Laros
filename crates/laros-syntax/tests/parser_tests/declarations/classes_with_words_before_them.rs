//! `data`, `abstract`, `public` and their like stand before a class in Kotlin, Java and C#, and are names of
//! your own in Laros (Language specification → Lexical structure → Names).

use laros_diagnostics::words::Place;

use crate::{Diag, Entry, assert_errors, check, of_word};

/// Each with the word that the error is about. It stands at both.
#[test]
fn a_class_with_a_word_before_it_is_one_error_about_the_class() {
    for (words, declares) in [
        ("abstract class", "abstract class"),
        ("case class", "class"),
        ("const enum", "enum"),
        ("data class", "data class"),
        ("declare class", "class"),
        ("final class", "class"),
        ("inline class", "class"),
        ("inner class", "class"),
        ("internal class", "class"),
        ("open class", "class"),
        ("partial class", "class"),
        ("private enum", "enum"),
        ("protected class", "class"),
        ("pub struct", "struct"),
        ("public class", "class"),
        ("sealed class", "class"),
        ("static class", "class"),
        ("value class", "class"),
    ] {
        let error = Diag {
            text: String::from(words),
            ..of_word(declares, Place::Declaration, 0..words.len())
        };
        assert_errors(Entry::File, &format!("{words} User {{ }}\n"), &[error]);
    }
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
