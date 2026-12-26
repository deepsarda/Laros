//! `data`, `abstract`, `public` and their like stand before a class in Kotlin, Java and C#, and are names of
//! your own in Laros (Language specification → Lexical structure → Names).

use crate::{Entry, check};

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
