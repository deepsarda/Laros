//! Values written as another language writes them. Of JavaScript's operators that "don't exist",
//! each "is one compile error, whose fix is the table's right column" (Language specification →
//! Lexical structure → Operators and punctuation), and Laros has no spread and no pattern after
//! `is`. So each of these is one error at what was written, and the statements around it stay.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::around::{assert_none, differs};
use crate::recovery::mistakes;
use crate::value_signs::Sentence;
use crate::{Checked, Diag, Entry, assert_parse, at, check, diag};

/// What the assignment operator `op` in `input` is reported as, where `whole` is the assignment in full.
fn no_such_assignment(input: &str, op: &str, whole: &str) -> Diag {
    diag(
        Code::S149,
        at(input, op, 0),
        op,
        &format!("Laros has no `{op}`"),
        &format!("Write {whole}."),
    )
}

/// `+=`, `-=`, `*=`, `/=` and `%=` are all there are. The others are "the same functions, with
/// `=`", or "`=` with the operator".
#[test]
fn an_assignment_operator_laros_has_none_of_is_one_error_that_writes_it_in_full() {
    for (line, op, value) in [
        ("z ^= 2", "^=", "z = math.bitXor(z, 2)"),
        ("z **= 2", "**=", "z = math.pow(z, 2)"),
        ("z &= 2", "&=", "z = math.bitAnd(z, 2)"),
        ("z |= 2", "|=", "z = math.bitOr(z, 2)"),
        ("z <<= 2", "<<=", "z = math.shiftLeft(z, 2)"),
        ("z >>= 2", ">>=", "z = math.shiftRight(z, 2)"),
        ("z >>>= 2", ">>>=", "z = math.shiftRightUnsigned(z, 2)"),
        ("z ??= 2", "??=", "z = z ?? 2"),
        ("z &&= c", "&&=", "z = z && c"),
        ("z ||= c", "||=", "z = z || c"),
        ("t.u ??= f(1)", "??=", "t.u = t.u ?? f(1)"),
        ("l[0] ^=\n  2", "^=", "l[0] = math.bitXor(l[0], 2)"),
    ] {
        let input = format!("a()\n{line}\nb()\n");
        let checked = check(Entry::Body, &input);
        assert_eq!(
            checked.diags,
            [no_such_assignment(&input, op, value)],
            "{input:?}"
        );
        let statements: Vec<(SyntaxKind, String)> = checked
            .root()
            .children()
            .map(|node| (node.kind(), node.text().to_string()))
            .collect();
        assert_eq!(
            statements,
            [
                (SyntaxKind::EXPR_STMT, "a()".to_owned()),
                (SyntaxKind::ASSIGN_STMT, line.to_owned()),
                (SyntaxKind::EXPR_STMT, "b()".to_owned()),
            ],
            "{input:?}"
        );
    }
}

/// The operator is one token of the assignment, the ones made of a `>` too.
#[test]
fn the_tree_of_an_assignment_operator_laros_has_none_of() {
    let input = "z ??= f(1)\nz >>>= 2\n";
    assert_parse(
        "refused_assignment_operators",
        Entry::Body,
        input,
        &[
            no_such_assignment(input, "??=", "z = z ?? f(1)"),
            no_such_assignment(input, ">>>=", "z = math.shiftRightUnsigned(z, 2)"),
        ],
    );
}

/// An assignment is a statement, a lambda's body and an arm's too, and its operator may start a line.
#[test]
fn an_assignment_operator_laros_has_none_of_is_the_same_error_wherever_an_assignment_stands() {
    let input = concat!(
        "f(() => t.u ??= g(1), 2)\n",
        "match (c) { 1 => b ^= 2;\n  _ => d <<= 1 }\n",
        "z\n  &&= 2\n",
        "y = 2\n",
    );
    assert_parse(
        "refused_assignment_operators_in_lambdas_arms_and_over_lines",
        Entry::Body,
        input,
        &[
            no_such_assignment(input, "??=", "t.u = t.u ?? g(1)"),
            no_such_assignment(input, "^=", "b = math.bitXor(b, 2)"),
            no_such_assignment(input, "<<=", "d = math.shiftLeft(d, 1)"),
            no_such_assignment(input, "&&=", "z = z && 2"),
        ],
    );

    let input = "page P() {\n  page.title ??= \"a\"\n  <p>a</p>\n}\n";
    assert_parse(
        "refused_assignment_operator_in_a_page",
        Entry::File,
        input,
        &[no_such_assignment(
            input,
            "??=",
            "page.title = page.title ?? \"a\"",
        )],
    );
}

/// Each assignment operator that Laros has none of, and what the advice writes after its `=`.
const NO_SUCH_ASSIGNMENTS: [(&str, &str); 10] = [
    ("^=", "z = math.bitXor(z, …)"),
    ("**=", "z = math.pow(z, …)"),
    (
        "&=",
        "z = math.bitAnd(z, …) for whole numbers, or z = z && … for booleans",
    ),
    (
        "|=",
        "z = math.bitOr(z, …) for whole numbers, or z = z || … for booleans",
    ),
    ("<<=", "z = math.shiftLeft(z, …)"),
    (">>=", "z = math.shiftRight(z, …)"),
    (">>>=", "z = math.shiftRightUnsigned(z, …)"),
    ("??=", "z = z ?? …"),
    ("&&=", "z = z && …"),
    ("||=", "z = z || …"),
];

/// "Where the value after such an operator is missing too, that's still the operator's one error",
/// and the line below is whole. Where the assignment is used as a value, "`+=` and its kin give the
/// error of `x = y = 1`" (Language specification → Expressions, rule 2).
#[test]
fn an_assignment_operator_laros_has_none_of_with_no_value_is_still_its_one_error() {
    let input = "z ^=\nnumber y = 2\n";
    assert_parse(
        "refused_assignment_operator_with_no_value",
        Entry::Body,
        input,
        &[no_such_assignment(input, "^=", "z = math.bitXor(z, …)")],
    );

    let (mut wrong, mut all) = (Vec::new(), 0);
    for (op, value) in NO_SUCH_ASSIGNMENTS {
        for (entry, text, right) in [
            (Entry::Body, "§", "z = 1"),
            (Entry::Body, "§\n", "z = 1"),
            (Entry::Body, "§\nnumber y = 2\n", "z = 1"),
            (Entry::Body, "§\ny = 2\n", "z = 1"),
            (Entry::Body, "§;\ny = 2\n", "z = 1"),
            (Entry::Body, "if (a) { § }\ny = 2\n", "z = 1"),
            (Entry::Body, "x = §\ny = 2\n", "z"),
            (Entry::Body, "f(§)\ny = 2\n", "z"),
            (
                Entry::File,
                "function void f() {\n  §\n}\nrecord Below { string s }\n",
                "z = 1",
            ),
        ] {
            all += 1;
            wrong.extend(differs((entry, text), &format!("z {op}"), right, |start| {
                let mut error = no_such_assignment(op, op, value);
                error.at = start + 2..start + 2 + op.len();
                // Used as a value: the assignment of numbers alone.
                if right == "z" {
                    let (assigned, _) = value.split_once(" for ").unwrap_or((value, ""));
                    error.fix = format!("Write {assigned} on a line of its own, and use `z` here.");
                }
                error
            }));
        }
    }
    assert_none(&wrong, all);
}

/// `~=` is `!=` in some languages, and no language's assignment.
#[test]
fn a_tilde_and_an_equals_sign_may_have_meant_a_comparison_or_an_assignment() {
    let input = "a()\nz ~= 2\nb()\n";
    assert_parse(
        "a_tilde_and_an_equals_sign",
        Entry::Body,
        input,
        &[diag(
            Code::S149,
            at(input, "~=", 0),
            "~=",
            "Laros has no `~=`",
            "To compare, write `!=`. To change a value, write `=`.",
        )],
    );
}

/// What the fields `fields` after a case in `input` are reported as.
fn no_pattern_after_is(input: &str, fields: &str) -> Diag {
    let start = at(input, &format!("Circle{fields}"), 0).start + "Circle".len();
    diag(
        Code::S170,
        start..start + fields.len(),
        fields,
        "a pattern can't follow `is`",
        "To look inside a case, use `match`. To compare with a whole value, use `==`.",
    )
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
    assert_parse(
        "a_pattern_after_is",
        Entry::Body,
        input,
        &[no_pattern_after_is(input, "(r)")],
    );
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
        Code::S037,
        at(input, pair, 0),
        pair,
        &format!("`{opening}` can't stand in code: it's a typographic quote, and strings use `\"`"),
        "Write \"…\", with straight quotes.",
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
fn the_tree_of_strings_in_typographic_quotes() {
    let input = "f(“c d”, 2)\nx = ‘e’ + g\n";
    assert_parse(
        "strings_in_typographic_quotes",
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
    for (name, line, text) in [
        ("a_typographic_quote_left_open", "x = “c d", "“c d"),
        ("a_typographic_quote_left_open_in_a_call", "f(“c)", "“c)"),
        ("a_typographic_apostrophe_in_a_name", "x = it’s", "’"),
        ("a_typographic_quote_after_a_number", "x = 5”", "”"),
    ] {
        let input = format!("{line}\ny = 1\n");
        let quote = text.chars().next().expect("a quote");
        let expected = diag(
            Code::S037,
            at(&input, text, 0),
            text,
            &format!(
                "`{quote}` can't stand in code: it's a typographic quote, and strings use `\"`"
            ),
            "Write \"…\", with straight quotes.",
        );
        let checked = assert_parse(name, Entry::Body, &input, &[expected]);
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
    assert_parse(
        "typographic_quotes_around_an_imports_path",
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
