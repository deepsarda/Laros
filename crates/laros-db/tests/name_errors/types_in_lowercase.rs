//! `duration timeout = 5s`, `todo t = load()` and `date d = time.now()`: a type of Laros, of one's own or of
//! another language, written in lowercase. "The first letter tells the compiler what a name is without looking
//! it up" (Language specification → Lexical structure → Names), so such a word is a type that isn't there, even
//! if a function is called that. The places it can stand in are the table in `types_and_names_in_every_place`.

use laros_diagnostics::{messages::S103, words::Place};

use crate::{
    Expected, assert_errors, error, no_foreign_type, no_foreign_type_like, no_type, no_type_near,
    no_value, of_word, wrong_letter,
};

const LR: &str = "lib/a.lr";

#[test]
fn a_lowercase_type_is_unknown_though_a_value_or_a_module_has_its_name() {
    for (name, beside) in [
        // These two are Laros's own.
        ("todo", ""),
        ("math", ""),
        ("load", "function void load() { }"),
        ("limit", "number limit = 3"),
        ("words", "import * as words from \"./b\""),
    ] {
        let file = format!("{beside}\nfunction void f(«{name}» a) {{ }}\n");
        assert_errors(
            &[(LR, &file), ("lib/b.lr", "string hello = \"a\"\n")],
            &[no_type(name)],
        );
    }
}

#[test]
fn a_lowercase_type_gets_the_name_of_the_record_that_it_means() {
    let record = "record Todo { string title }\n";
    let function = "function «todo»? f(«todo» a, List<«todo»> l) { return l.first() }\n";
    let near = || no_type_near("todo", "Todo");
    let imported = format!("import {{ Todo }} from \"./b\"\n{function}");
    for files in [
        vec![(LR, format!("{record}{function}"))],
        vec![(LR, imported), ("lib/b.lr", record.to_owned())],
    ] {
        let files: Vec<(&str, &str)> = files.iter().map(|(p, text)| (*p, text.as_str())).collect();
        assert_errors(&files, &[near(), near(), near()]);
    }
}

#[test]
fn a_lowercase_type_of_another_language_gets_the_row_of_the_capitalized_one() {
    for (file, name, written) in [
        (
            "function void f() { «date» d = time.now() }\n",
            "Date",
            "date",
        ),
        ("function void f(«date» d) { }\n", "Date", "date"),
        ("record R { «date»? d }\n", "Date", "date"),
        ("function void f(«dateTime» d) { }\n", "Date", "dateTime"),
        ("function void f(«DateTime» d) { }\n", "Date", "DateTime"),
        ("function void f(«array»<string> a) { }\n", "Array", "array"),
        (
            "function void f(«promise»<string> a) { }\n",
            "Promise",
            "promise",
        ),
        ("function void f(«error» e) { }\n", "Error", "error"),
    ] {
        assert_errors(&[(LR, file)], &[no_foreign_type_like(name, written)]);
    }
}

/// Laros has these types, or the file does, so that's what the reader means.
#[test]
fn a_lowercase_type_that_is_there_with_a_capital_letter_gets_that_name() {
    for (beside, name, near) in [
        ("", "instant", "Instant"),
        ("", "json", "Json"),
        ("", "url", "Url"),
        ("record Date { number a }", "date", "Date"),
        ("union Error = Lost | Late", "error", "Error"),
    ] {
        let file = format!("{beside}\nfunction void f(«{name}» a) {{ }}\n");
        assert_errors(&[(LR, &file)], &[no_type_near(name, near)]);
    }
}

/// What's written before a name and its value is no unknown type if Laros or another language has the word
/// there, and without a value the line may be anything.
#[test]
fn a_word_with_a_meaning_of_its_own_before_a_name_keeps_its_error() {
    let untyped = || error(S103::VariableOrParameter { name: "a" });
    let lines: [(&str, Expected); 9] = [
        ("«let» a = 3", of_word("let", Place::Statement)),
        ("«let» duration a = 5s", of_word("let", Place::Statement)),
        ("«auto» a = 3", of_word("auto", Place::Statement)),
        (
            "«readonly» a = 3",
            of_word("readonly", Place::Declaration).rewritten_with(" ", ""),
        ),
        ("«int» a = 3", no_foreign_type("int")),
        ("key «a» = 3", untyped()),
        ("style «a» = 3", untyped()),
        ("duration «a»", no_value("duration a", None)),
        ("todo «a»", no_value("todo a", None)),
    ];
    for (line, expected) in lines {
        let file = format!("function number f() {{\n  {line}\n  return a\n}}\n");
        assert_errors(&[(LR, &file)], &[expected]);
    }
}

#[test]
fn a_record_declared_in_lowercase_has_its_error_there_and_none_where_its_the_type_of_a_variable() {
    let file = concat!(
        "record «todo» { string title }\n",
        "function string f(todo a) {\n  todo b = a\n  mut todo? c = b\n  return c?.title ?? \"\"\n}\n",
    );
    let expected = wrong_letter("a record", "Todo").rewritten_as("Todo");
    assert_errors(&[(LR, file)], &[expected]);
}
