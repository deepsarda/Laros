//! A `.` at a line's end, with a declaration or a statement on the line below. "A declaration below
//! an unfinished one is kept whole, with its attributes, and where something other than a value is
//! missing, the error is at the first token of what's below" (Compiler → 10. The front end → The
//! parser → Recovery, item 3). A line that starts nothing of its own goes on from the `.`, since "a
//! line break after any other token continues the statement" (Language specification → Lexical
//! structure → Statements and line breaks, rule 1).

use laros_diagnostics::Code;
use laros_syntax::{SyntaxKind, SyntaxNode};

use crate::reads_as::{assert_goes_on, outline};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The error at `found`, at its `nth` place in `input`.
fn no_member(input: &str, found: &str, nth: usize) -> Diag {
    diag(
        Code::S020,
        at(input, found, nth),
        found,
        &format!("expected a member name, found `{found}`"),
        "Add a member name here.",
    )
}

/// The nodes of `node`, and its text.
fn nodes(node: &SyntaxNode) -> (Vec<String>, String) {
    (outline(node), node.text().to_string())
}

/// What a body's line can start with, and its first token.
const STATEMENTS: [(&str, &str); 21] = [
    ("number n = 1", "number"),
    ("string? n = null", "string"),
    ("Todo t = b", "Todo"),
    ("Shop.Item t = b", "Shop"),
    ("List<Todo> ts = []", "List"),
    ("mut Todo t = b", "mut"),
    ("derived number m = 1", "derived"),
    ("source number m = b()", "source"),
    ("url mut string? q", "url"),
    ("local mut number m = 2", "local"),
    ("ref Element e", "ref"),
    ("mount Chart c = Chart(e) cleanup { c.end() }", "mount"),
    ("effect { g() }", "effect"),
    ("function void g() { h() }", "function"),
    ("if (b) { g() }", "if"),
    ("if (b) { g() } else { h() }", "if"),
    ("for (Todo t of ts) { g() }", "for"),
    ("while (b) { g() }", "while"),
    ("match (t) {\n  B => 1\n}", "match"),
    ("return b", "return"),
    ("<p>x</p>", "<"),
];

#[test]
fn every_statement_below_a_dot_at_a_lines_end_stays() {
    let mut wrong = Vec::new();
    for above in ["x = a.", "a.b().", "x = a?.", "f(a)."] {
        let written = check(Entry::Body, &format!("{above}z")).root();
        let written = written.first_child().expect("a statement").kind();
        for (below, found) in STATEMENTS {
            let alone = check(Entry::Body, below);
            assert_eq!(alone.diags, [], "{below:?}");
            let input = format!("{above}\n{below}\nend()\n");
            let checked = check(Entry::Body, &input);
            let expected = diag(
                Code::S020,
                above.len() + 1..above.len() + 1 + found.len(),
                found,
                &format!("expected a member name, found `{found}`"),
                "Add a member name here.",
            );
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
            no_member(input, "function", 0),
            no_member(input, "derived", 0),
            no_member(input, "string", 2),
            no_member(input, "Todo", 1),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::STORE_DECL), 1);
    assert_eq!(checked.count(SyntaxKind::RECORD_DECL), 1);

    // A union's member is a type, which a `.` goes on in too.
    let input = "union A = page.\nunion B = C | lib.\nrecord Below { string s }\n";
    let no_type = |word: &str, nth: usize| {
        diag(
            Code::S020,
            at(input, word, nth),
            word,
            &format!("expected a type name, found `{word}`"),
            "Add a type name here.",
        )
    };
    let checked = assert_parse(
        "dots_above_declarations_after_a_unions_members",
        Entry::File,
        input,
        &[no_type("union", 1), no_type("record", 0)],
    );
    assert_eq!(checked.count(SyntaxKind::UNION_DECL), 2);

    let input = "x = Todo {\n  p: a.\n  q: 1\n}\ny = 2\n";
    let checked = assert_parse(
        "a_dot_above_a_field_of_a_record_literal",
        Entry::Body,
        input,
        &[no_member(input, "q", 0)],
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
