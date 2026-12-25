//! A `.` at a line's end, with a declaration or a statement on the line below. "A declaration below
//! an unfinished one is kept whole, with its attributes" (Compiler → 10. The front end → The parser →
//! Recovery, item 3), and the error is right behind the `.`, on its line (docs/errors.md → What an error
//! looks like). A line that starts nothing of its own goes on from the `.`, since "a
//! line break after any other token continues the statement" (Language specification → Lexical
//! structure → Statements and line breaks, rule 1).

use laros_diagnostics::Code;
use laros_syntax::{SyntaxKind, SyntaxNode};

use crate::reads_as::{assert_goes_on, outline};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The error right behind `line`, which ends in a `.`.
fn no_member(input: &str, line: &str) -> Diag {
    nothing_behind(input, line, "a member name")
}

/// The error right behind `line`, at whose end `what` is missing.
fn nothing_behind(input: &str, line: &str, what: &str) -> Diag {
    let end = at(input, &format!("{line}\n"), 0).end - 1;
    diag(
        Code::S020,
        end..end,
        "",
        &format!("expected {what}, found a line break"),
        &format!("Add {what} here."),
    )
}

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
            let expected = no_member(&input, above);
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

#[test]
fn a_member_below_a_dot_at_a_lines_end_stays_in_its_store_record_and_literal() {
    let input = concat!(
        "store S {\n",
        "  string a = b.\n",
        "  function void g() { }\n",
        "  number n = b.\n",
        "  derived number m = 1\n",
        "}\n",
        "record R {\n",
        "  string a = b.\n",
        "  string c\n",
        "  Todo d = b.\n",
        "  Todo e = f()\n",
        "}\n",
    );
    let checked = assert_parse(
        "dots_above_members_and_fields",
        Entry::File,
        input,
        &[
            no_member(input, "{\n  string a = b."),
            no_member(input, "number n = b."),
            no_member(input, "record R {\n  string a = b."),
            no_member(input, "Todo d = b."),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::STORE_DECL), 1);
    assert_eq!(checked.count(SyntaxKind::RECORD_DECL), 1);

    // A union's member is a type, which a `.` goes on in too.
    let input = "union A = page.\nunion B = C | lib.\nrecord Below { string s }\n";
    let no_type = |line| nothing_behind(input, line, "a type name");
    let checked = assert_parse(
        "dots_above_declarations_after_a_unions_members",
        Entry::File,
        input,
        &[no_type("union A = page."), no_type("union B = C | lib.")],
    );
    assert_eq!(checked.count(SyntaxKind::UNION_DECL), 2);

    let input = "x = Todo {\n  p: a.\n  q: 1\n}\ny = 2\n";
    let checked = assert_parse(
        "a_dot_above_a_field_of_a_record_literal",
        Entry::Body,
        input,
        &[no_member(input, "p: a.")],
    );
    assert_eq!(checked.count(SyntaxKind::RECORD_FIELD), 2);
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
    let refused = |input: &str, word: &str, fix: &str| {
        diag(
            Code::S149,
            at(input, word, 0),
            word,
            &format!("Laros has no `{word}`"),
            fix,
        )
    };
    let input = "x = a.\n  b as Foo\nx = a.\n  b and c\n";
    assert_parse(
        "words_after_a_member_below_its_dot",
        Entry::Body,
        input,
        &[
            refused(
                input,
                "as",
                "Remove `as Foo` where the value has that type. To test whether it does, use `is` \
                 or `match`.",
            ),
            refused(input, "and", "Write `&&` instead.").safe("&&"),
        ],
    );
}
