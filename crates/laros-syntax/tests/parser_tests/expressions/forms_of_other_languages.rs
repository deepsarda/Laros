//! Values written as another language writes them: a case with its fields after an `is`, and strings in
//! typographic quotes. Each is one error at what was written, and the statements around it stay.

use laros_diagnostics::messages::{S037, S170};
use laros_syntax::SyntaxKind;

use crate::recovery::mistakes;
use crate::value_signs::Sentence;
use crate::{Checked, Diag, Entry, assert_errors, assert_parse, assert_tree, at, check, diag};

/// What the fields `fields` after a case in `input` are reported as.
fn no_pattern_after_is(input: &str, fields: &str) -> Diag {
    let start = at(input, &format!("Circle{fields}"), 0).start + "Circle".len();
    diag(S170 {}, start..start + fields.len(), fields).not_safe("")
}

/// "What follows `is` is a type, or a union's case without its fields. `shape is Circle(r)` is one
/// compile error" (Lexical structure → Operators and punctuation; Expressions → is, rule 1).
#[test]
fn a_case_with_its_fields_after_is_is_one_error_over_the_fields() {
    for (line, fields) in [
        ("x = c is Circle(r)", "(r)"),
        ("x = c is Circle(r) && e", "(r)"),
        ("x = c is Circle(3, 4)", "(3, 4)"),
        ("x = c is Circle(number r)", "(number r)"),
        ("x = c is Circle()", "()"),
        ("x = c is Shape.Circle(r)", "(r)"),
        ("f(c is Circle(r), 2)", "(r)"),
        ("if (c is Circle(r)) { d() }", "(r)"),
        ("while (c is Circle(r)) { d() }", "(r)"),
    ] {
        let input = format!("a()\n{line}\nb()\n");
        assert_eq!(
            check(Entry::Body, &input).diags,
            [no_pattern_after_is(&input, fields)],
            "{input:?}"
        );
    }
}

#[test]
fn the_fields_of_a_case_after_is_are_an_error_node_of_their_own() {
    let input = "if (shape is Circle(r) && r > 2) { d(r) }\nb()\n";
    assert_errors(Entry::Body, input, &[no_pattern_after_is(input, "(r)")]);
    assert_parse(
        "a_case_without_its_fields_after_is",
        Entry::Body,
        "x = plan is Free\nx = (c is Circle) && e\nif (c is Shape.Circle) { d() }\n",
        &[],
    );
}

/// Every string of `checked`, as it's written.
fn strings(checked: &Checked) -> Vec<String> {
    let nodes = checked.root().descendants();
    nodes
        .filter(|node| node.kind() == SyntaxKind::STRING_EXPR)
        .map(|node| node.text().to_string())
        .collect()
}

/// What a string `pair` in typographic quotes in `input`, which holds `text`, is reported as.
fn typographic_pair(input: &str, pair: &str, text: &str) -> Diag {
    let opening = pair.chars().next().expect("a quote");
    diag(
        S037 {
            found: opening.to_string(),
        },
        at(input, pair, 0),
        pair,
    )
    .safe(&format!("\"{text}\""))
}

/// "A typographic quote where a string can start opens one, which ends at the next quote on its
/// line, typographic or `"`: one error for the pair, whose fix writes both as `"`" (Compiler →
/// 10. The front end → The lexers → Errors the lexer finds).
#[test]
fn typographic_quotes_are_one_error_for_the_pair_and_the_text_between_is_a_string() {
    for (line, pair, text) in [
        ("x = “c d”", "“c d”", "c d"),
        ("x = “c d\"", "“c d\"", "c d"),
        ("x = ‘c d’", "‘c d’", "c d"),
        ("x = ”c d”", "”c d”", "c d"),
        ("f(“c”, 2)", "“c”", "c"),
        ("x = “it's”", "“it's”", "it's"),
        ("x = “”", "“”", ""),
    ] {
        let input = format!("a()\n{line}\nb()\n");
        let checked = check(Entry::Body, &input);
        assert_eq!(
            checked.diags,
            [typographic_pair(&input, pair, text)],
            "{input:?}"
        );
        assert_eq!(strings(&checked), [pair], "{input:?}");
    }
}

#[test]
fn the_errors_of_strings_in_typographic_quotes() {
    let input = "f(“c d”, 2)\nx = ‘e’ + g\n";
    assert_errors(
        Entry::Body,
        input,
        &[
            typographic_pair(input, "“c d”", "c d"),
            typographic_pair(input, "‘e’", "e"),
        ],
    );
}

/// With no quote after it on its line, it's open to the line's end, as a string is, and only the
/// one error says so. Neither has one text to put between two quotes, so neither has a safe fix.
#[test]
fn a_typographic_quote_with_no_other_is_one_error_and_the_line_below_stays() {
    for (line, text) in [
        ("x = “c d", "“c d"),
        ("f(“c)", "“c)"),
        ("x = it’s", "’"),
        ("x = 5”", "”"),
    ] {
        let input = format!("{line}\ny = 1\n");
        let quote = text.chars().next().expect("a quote");
        let expected = diag(
            S037 {
                found: quote.to_string(),
            },
            at(&input, text, 0),
            text,
        );
        let checked = assert_errors(Entry::Body, &input, &[expected]);
        let below = checked.root().children().last().expect("a statement");
        assert_eq!(below.text().to_string(), "y = 1", "{input:?}");
    }
}

/// A `"` inside the `${ }` ends nothing there.
#[test]
fn typographic_quotes_around_an_interpolation_and_in_an_import_are_one_error() {
    let input = "x = “a ${b(\"c\")} d”\ny = 1\n";
    let whole = "“a ${b(\"c\")} d”";
    let mut expected = typographic_pair(input, whole, "");
    expected.safe = None;
    let name = "typographic_quotes_around_an_interpolation";
    assert_parse(name, Entry::Body, input, &[expected]);

    let input = "import { a } from “./a”\nnumber y = 1\n";
    assert_errors(
        Entry::File,
        input,
        &[typographic_pair(input, "“./a”", "./a")],
    );
}

/// The quotes become `"` only "where the text between them fits". It doesn't where a `"` in it or a `\` at
/// its end would close the string elsewhere, or where the code in a `${…}` has a mistake of its own or
/// may end at another `}`. The error is the same one.
#[test]
fn typographic_quotes_get_no_edit_where_the_text_between_wouldnt_fit_between_straight_ones() {
    let mut pairs: Vec<String> = [
        "‘a \"b\" c’",
        "“a ${f(\"b\")} c”",
        "“C:\\a\\”",
        "“a ${b}\\”",
        // Typographic quotes in the code of a `${…}`, of the second one too.
        "“it'${” sn} == “",
        "“a ${f(‘b’)} c”",
        "“a ${b} ${‘c’}”",
        // A comment there, which may hold a `}`, or its first characters in a string.
        "“a ${b <!-- } --> ’ }”",
        "“a ${b <!-- c --> } d”",
        "“a ${b /* c */ } d”",
        "“a ${b // c } d”",
        "“a ${f('//c')} d”",
        // A `${` that nothing closes.
        "“a ${b c”",
    ]
    .map(str::to_owned)
    .into();
    pairs.extend(['“', '”', '‘', '’'].map(|quote| format!("“a ${{b{quote}}} c”")));
    for pair in pairs {
        let input = format!("a()\nx = {pair}\nb()\n");
        let mut expected = typographic_pair(&input, &pair, "");
        expected.safe = None;
        let checked = check(Entry::Body, &input);
        assert_eq!(mistakes(&checked), [expected], "{input:?}");
        assert_eq!(strings(&checked), [pair], "{input:?}");
    }
}

/// In the text around an `@{…}`, typographic quotes and the marks of a comment are text, and keep no edit
/// away.
#[test]
fn the_edit_of_typographic_quotes_gives_one_string_with_the_same_text() {
    for (open, text, close) in [
        ('“', "a b c", '”'),
        ('“', "it’s @{name}", '”'),
        ('“', "@{name} isn’t here", '”'),
        ('“', "a @{b} ’ @{c}", '”'),
        ('“', "a @{b} <!-- ’ -->", '”'),
        ('“', "a // b /* c */ d", '”'),
        ('“', "C:\\\\a\\\\", '”'),
        ('“', "a @{b}\\\\", '”'),
        // With the `\` before it, a `"` ends no string, and an `@{` opens no code.
        ('‘', "a \\\" b", '’'),
        ('“', "a \\@{‘b’} c", '”'),
        ('“', "a $\\{‘b’\\} c", '”'),
        ('“', "a $‘ b", '”'),
        ('“', "a @{ { b: 1 }.b } c", '”'),
    ] {
        let pair = format!("{open}{text}{close}");
        let input = format!("a()\nx = {pair}\nb()\n");
        let checked = check(Entry::Body, &input);
        let expected = typographic_pair(&input, &pair, text);
        assert_eq!(checked.diags, [expected], "{input:?}");
        assert_eq!(strings(&checked), [pair.as_str()], "{input:?}");

        let straight = format!("\"{text}\"");
        let edited = input.replace(&pair, &straight);
        let checked = check(Entry::Body, &edited);
        assert_eq!(checked.diags, [], "{edited:?}");
        assert_eq!(strings(&checked), [straight], "{edited:?}");
    }
}

/// The edit changes only the quotes, so a `${` between them has its own error beside theirs, and keeps it
/// behind the edit.
#[test]
fn a_dollar_sign_before_a_hole_in_typographic_quotes_is_an_error_beside_theirs() {
    let signs = |input: &str| -> Vec<Diag> {
        let starts = input.match_indices("${").map(|(at, _)| at);
        starts.map(|start| Sentence::DollarSign.at(start)).collect()
    };
    for (open, text, close) in [
        ('“', "Hello ${name}", '”'),
        ('‘', "Hello ${name}", '’'),
        ('“', "it’s ${name}", '”'),
        ('“', "${a} and ${b.c}", '”'),
        ('“', "@{a}, $${b}", '”'),
        ('“', "a ${ { b: 1 }.b } c", '”'),
    ] {
        let pair = format!("{open}{text}{close}");
        let input = format!("a()\nx = {pair}\nb()\n");
        let mut expected = signs(&input);
        expected.insert(0, typographic_pair(&input, &pair, text));
        assert_eq!(mistakes(&check(Entry::Body, &input)), expected);

        let straight = input.replace(&pair, &format!("\"{text}\""));
        let left = mistakes(&check(Entry::Body, &straight));
        assert_eq!(left, signs(&straight));
        let right = straight.replace("${", "@{");
        assert_eq!(check(Entry::Body, &right).diags, [], "{right:?}");
    }
}

/// The errors above are the same with every form. A tree is kept once for each way the parser recovers.
#[test]
fn the_whole_trees_of_forms_of_other_languages() {
    for (name, entry, input) in [
        (
            "a_typographic_quote_left_open",
            Entry::Body,
            "x = “c d\ny = 1\n",
        ),
        (
            "a_typographic_apostrophe_in_a_name",
            Entry::Body,
            "x = it’s\ny = 1\n",
        ),
    ] {
        assert_tree(name, entry, input);
    }
}
