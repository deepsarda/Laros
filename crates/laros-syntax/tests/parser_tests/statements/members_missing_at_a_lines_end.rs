//! A `.` at a line's end, with a declaration or a statement on the line below. "A declaration below
//! an unfinished one is kept whole, with its attributes" (Compiler → 10. The front end → The parser →
//! Recovery, item 3), and the error is right behind the `.`, on its line (docs/errors.md → What an error
//! looks like). A line that starts nothing of its own goes on from the `.`, since "a
//! line break after any other token continues the statement" (Language specification → Lexical
//! structure → Statements and line breaks, rule 1).

use laros_diagnostics::words::Place;
use laros_syntax::SyntaxNode;

use crate::reads_as::{assert_goes_on, outline};
use crate::{Entry, assert_errors, at, check, of_word, one_error_on};

/// The nodes of `node`, and its text.
fn nodes(node: &SyntaxNode) -> (Vec<String>, String) {
    (outline(node), node.text().to_string())
}

/// What a body's line can start with.
const STATEMENTS: [&str; 21] = [
    "number n = 1",
    "string? n = null",
    "Todo t = b",
    "Shop.Item t = b",
    "List<Todo> ts = []",
    "mut Todo t = b",
    "derived number m = 1",
    "source number m = b()",
    "url mut string? q",
    "local mut number m = 2",
    "ref Element e",
    "mount Chart c = Chart(e) cleanup { c.end() }",
    "effect { g() }",
    "function void g() { h() }",
    "if (b) { g() }",
    "if (b) { g() } else { h() }",
    "for (Todo t of ts) { g() }",
    "while (b) { g() }",
    "match (t) {\n  B => 1\n}",
    "return b",
    "<p>x</p>",
];

#[test]
fn every_statement_below_a_dot_at_a_lines_end_stays() {
    let mut wrong = Vec::new();
    for above in ["x = a.", "a.b().", "x = a?.", "f(a)."] {
        let written = check(Entry::Body, &format!("{above}z")).root();
        let written = written.first_child().expect("a statement").kind();
        for below in STATEMENTS {
            let alone = check(Entry::Body, below);
            assert_eq!(alone.diags, [], "{below:?}");
            let input = format!("{above}\n{below}\nend()\n");
            let checked = check(Entry::Body, &input);
            let expected = one_error_on(1, Entry::Body, &input);
            let statements: Vec<_> = checked.root().children().collect();
            let alone = nodes(&alone.root().first_child().expect("a statement"));
            let stays = matches!(&statements[..], [first, second, _]
                if first.kind() == written && first.text() == above && nodes(second) == alone);
            if checked.diags != [expected] || !stays {
                wrong.push(format!("{input:?}\n  {:?}", checked.diags));
            }
        }
    }
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
}

/// "A reserved word used as a member name, directly after `.` or `?.`, counts as an `identifier`",
/// and a declaration's word starts one only where the rest of it follows.
#[test]
fn a_name_below_a_dot_at_a_lines_end_is_the_member() {
    for (first, second) in [
        ("a.", "b"),
        ("a?.", "b"),
        ("a.", "record"),
        ("a.", "use(b)"),
        ("a.", "page(b)"),
        ("a.", "page = 1"),
        ("a.", "effect = 1"),
        ("x = a.", "width * 2"),
        ("x = a.", "b is Foo"),
        ("x = a.", "b ?? c"),
        ("x = a.", "match (b)"),
        ("x = a.", "for(b)"),
        ("x = a.", "after(5s)"),
        ("return a.", "return"),
        ("x = a.", "break"),
        ("x = a.", "continue"),
        ("mount Chart c = lib.", "make cleanup { g() }"),
        ("Shop.", "Item t = b"),
        // "Inside `( )`, `[ ]` and the braces of a map literal" nothing else can start.
        ("x = (a.", "b)"),
        ("x = f(a.", "b, c)"),
        ("x = [a.", "b, c]"),
        ("x = { \"a\": b.", "c }"),
    ] {
        assert_goes_on(Entry::Body, first, second);
    }
}

/// Neither line is broken off: the member is the name, and the word after it is its own mistake.
#[test]
fn a_word_of_another_language_after_the_member_below_a_dot_is_the_one_error() {
    let input = "x = a.\n  b as Foo\nx = a.\n  b and c\n";
    let refused = |word: &str| of_word(word, Place::Between, at(input, word, 0));
    assert_errors(Entry::Body, input, &[refused("as"), refused("and")]);
}
