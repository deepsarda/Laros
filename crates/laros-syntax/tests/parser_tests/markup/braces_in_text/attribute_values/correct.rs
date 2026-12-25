//! Quoted values with braces that are right: "any other brace there is text, as in JSON or in
//! `[0-9]{4}`" (Language specification → Markup → Text, rule 1), and "a `\` in front of an `@`, a `{` or a
//! `}` writes the sign itself. Any other `\` is text" (Modes → Back to code with @, rule 8).

use laros_syntax::SyntaxElement;
use laros_syntax::ast::TextPiece;

use super::TAGS;
use crate::around::assert_none;
use crate::check;

/// Asserts that no tag with one of `values`, quotes left out, has an error, and that the text of the value
/// stands for what the row says, with each inserted value as its code between `‹›`.
#[track_caller]
fn assert_right(rows: &[(&str, &str)]) {
    let mut wrong = Vec::new();
    for (entry, tag) in TAGS {
        let start = tag.find('§').expect("a place for the value");
        for (value, shown) in rows {
            let input = tag.replace('§', &format!("\"{value}\""));
            let checked = check(entry, &input);
            let end = start + value.len() + 1;
            let mut found = String::new();
            let mut hole_end = 0;
            for element in checked.root().descendants_with_tokens() {
                let range = element.text_range();
                let (from, to) = (usize::from(range.start()), usize::from(range.end()));
                if from <= start || to > end || from < hole_end {
                    continue;
                }
                match element {
                    SyntaxElement::Node(hole) => {
                        hole_end = to;
                        found.push_str(&format!("‹{}›", hole.text()));
                    }
                    SyntaxElement::Token(token) => {
                        let piece = TextPiece::cast(token).expect("text of the value");
                        found.push_str(piece.value());
                    }
                }
            }
            if !checked.diags.is_empty() || found != *shown {
                wrong.push(format!("{input:?}\n  {found:?}\n  {:?}", checked.diags));
            }
        }
    }
    assert_none(&wrong, TAGS.len() * rows.len());
}

/// The same for texts that show as they're written.
#[track_caller]
fn assert_shown_as_written(values: &[&str]) {
    let rows: Vec<(&str, &str)> = values.iter().map(|value| (*value, *value)).collect();
    assert_right(&rows);
}

#[test]
fn braces_with_anything_but_one_name_in_them_are_text() {
    assert_shown_as_written(&[
        "{}",
        "{ }",
        "{",
        "}",
        "} {",
        "{{}}",
        "{ &quot;a&quot;: 1 }",
        "{&quot;open&quot;: true}",
        "{ &quot;a&quot;: { &quot;b&quot;: [] } }",
        "{'a': {'b': 1}}",
        "[{}, {}]",
        "{ a: b }",
        "{ a: { b: 1 } }",
        "{a, b}",
        "{a,b}",
        "{0}",
        "{0} of {1}",
        "{1a}",
        "{a b}",
        "{a-b}",
        "{a.}",
        "{.a}",
        "{a..b}",
        "{ü}",
        "{a",
        "a}",
        "{a\n}",
        "{\n  a\n}",
        "if (a) { b; }",
        "a:hover { color: red }",
    ]);
}

/// Code that isn't a name alone may as well be a text, and a word of the language is no name.
#[test]
fn braces_with_code_or_a_word_of_the_language_are_text() {
    assert_shown_as_written(&[
        "{a?.b}",
        "{a[0]}",
        "{f(x)}",
        "{a + b}",
        "{!a}",
        "{a ? b : c}",
        "{'a'}",
        "{a!}",
        "{if}",
        "{true}",
        "{ null }",
        "{string}",
        "{a.for}",
        "{...a}",
        "{a:b}",
        "{% a %}",
        "{#a}",
        "{@a}",
    ]);
}

#[test]
fn patterns_and_paths_with_backslashes_are_text_as_they_are() {
    assert_shown_as_written(&[
        "[0-9]{4}",
        "\\d{4}-\\d{2}",
        "a{2,3}",
        "a{2,}",
        "[A-Za-z]{2,}(\\.[a-z]+)*",
        "\\w+\\s?",
        "^\\S{1,8}$",
        "\\(\\d+\\)",
        "[^{}]*",
        "C:\\dir\\file",
        "\\\\server\\share",
        "\\\\d",
        "a \\\\ b",
        "\\",
        "a\\",
        "\\n",
        "\\$5",
        "\\&quot;",
        "\\ {",
    ]);
}

/// "It's the one escape there": the sign shows without its `\`.
#[test]
fn a_backslash_writes_the_sign_behind_it() {
    assert_right(&[
        ("\\{", "{"),
        ("\\}", "}"),
        ("\\@", "@"),
        ("\\{count\\}", "{count}"),
        ("Hello \\{name\\}", "Hello {name}"),
        // One of the two is enough: what's left is no name in braces.
        ("\\{count}", "{count}"),
        ("{count\\}", "{count}"),
        ("\\{\\{a\\}\\}", "{{a}}"),
        ("\\p\\{L\\}+", "\\p{L}+"),
        ("\\p\\{L}+", "\\p{L}+"),
        ("a\\@b.com", "a@b.com"),
        ("\\@if (a) { b; }", "@if (a) { b; }"),
        ("$\\{name\\}", "${name}"),
        ("$\\{name}", "${name}"),
        // "`\\{` where the regular expression needs a `\{`".
        ("\\\\\\{a\\\\\\}", "\\{a\\}"),
        ("\\\\{0\\\\}", "\\{0\\}"),
    ]);
}

/// "`\@{name}` shows `@{name}`", and "`@@` is two signs".
#[test]
fn a_backslash_before_an_insertion_makes_it_text_and_a_second_at_sign_does_not() {
    assert_right(&[
        ("\\@{name}", "@{name}"),
        ("a \\@{ b.c } d", "a @{ b.c } d"),
        ("\\@{f(\\@{a})}", "@{f(@{a})}"),
        ("\\@{", "@{"),
        ("@\\{name\\}", "@{name}"),
        ("\\@\\{name\\}", "@{name}"),
        ("C:\\@{dir}", "C:@{dir}"),
        ("\\\\\\@{a}", "\\@{a}"),
        // The value, behind what the row and the signs write.
        ("\\\\@{dir}", "\\‹@{dir}›"),
        ("C:\\\\@{dir}\\a", "C:\\‹@{dir}›\\a"),
        ("\\\\\\\\@{a}", "\\\\‹@{a}›"),
        ("@@{user}", "@‹@{user}›"),
        ("/@@{user}/\\@", "/@‹@{user}›/@"),
        ("\\@@{user}", "@‹@{user}›"),
        ("@@", "@@"),
    ]);
}

#[test]
fn a_value_with_an_insertion_is_right_with_braces_beside_it() {
    assert_right(&[
        ("@{count}", "‹@{count}›"),
        ("{@{count}}", "{‹@{count}›}"),
        ("$@{count}", "$‹@{count}›"),
        ("{a: @{b}}", "{a: ‹@{b}›}"),
        ("@{first} @{last}", "‹@{first}› ‹@{last}›"),
        ("@{\"{\"}count}", "‹@{\"{\"}›count}"),
        ("{count@{\"}\"}", "{count‹@{\"}\"}›"),
        ("{@@{a}}", "{@‹@{a}›}"),
        // A brace in an insertion is its code's.
        ("@{\"{count}\"}", "‹@{\"{count}\"}›"),
        ("@{f({ a: 1 })}", "‹@{f({ a: 1 })}›"),
    ]);
}
