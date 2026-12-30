//! `Paid => if (sure) return`: an `if` with "no `else`" is a statement, "so its branch needs its braces" (Compiler →
//! The front end → The parser → Where the grammar alone can't choose), and so does a branch that no value can be,
//! like a `return`, behind an `else` too. Where the `match` is a statement, that's the mistake of an `if` that
//! stands alone, so it has the same error, and its quick fix writes the braces. Where the `match` is a value, so is
//! the branch, and it's the value that's missing.

use laros_diagnostics::{
    NoteId,
    messages::{S020, S065},
};
use laros_syntax::{SyntaxKind, SyntaxNode};

use super::one_statement_as_an_arm::{PLACES, alone};
use crate::around::assert_none;
use crate::reads_as::shape;
use crate::statements::{no_braces, no_braces_around};
use crate::{Entry, assert_errors, assert_parse, behind, check, diag};

/// What stands in front of the branch, the word that lacks its braces, and the branch.
const WITHOUT_BRACES: [(&str, &str, &str); 13] = [
    ("if (b)", "if", "return"),
    ("if (b)", "if", "return 1"),
    ("if (b)", "if", "n = 1"),
    ("if (b)", "if", "n += 1"),
    ("if (b)", "if", "a.b = c"),
    ("if (b)", "if", "l[0] = c"),
    ("if (b)", "if", "continue"),
    ("if (b)", "if", "break"),
    ("if (b) { n = 1 } else", "else", "return 2"),
    ("if (b) { n = 1 } else", "else", "n = 2"),
    ("if (b) { n = 1 } else if (c)", "if", "return 2"),
    (
        "if (b) { n = 1 } else if (c) { n = 2 } else",
        "else",
        "break",
    ),
    // The first branch may be a value, which a call is.
    ("if (b) g() else", "else", "return 1"),
];

/// The tree of the right text `mended` without the braces around `branch`.
fn without_its_braces(mended: &SyntaxNode, branch: &str) -> String {
    let branch = alone(branch);
    let (with, without) = (format!("BLOCK[{{ {branch} }}]"), format!("BLOCK[{branch}]"));
    let mended = shape(mended);
    assert_eq!(mended.matches(&with).count(), 1, "{with} in {mended}");
    mended.replace(&with, &without)
}

#[test]
fn a_branch_that_is_a_statement_has_the_error_of_an_if_that_stands_alone() {
    let mut wrong = Vec::new();
    for (entry, place) in PLACES {
        for (header, word, branch) in WITHOUT_BRACES {
            let input = place.replace('§', &format!("A => {header} {branch}"));
            let mended = place.replace('§', &format!("A => {header} {{ {branch} }}"));
            // With another arm on its line, the branch isn't the rest of that line.
            let error = if place.contains("§;") {
                no_braces(&input, header, word)
            } else {
                no_braces_around(&input, header, word, branch)
            };
            let right = check(entry, &mended);
            assert_eq!(right.found, [], "{mended:?}");
            // A `;` behind it is in the branch or behind the arm: no rule says which of the two holds it.
            let meant = without_its_braces(&right.root(), branch).replace(" ;", "");

            let checked = check(entry, &input);
            let read = shape(&checked.root()).replace(" ;", "");
            if checked.found != [error] {
                wrong.push(format!("{input:?}\n  {:?}", checked.found));
            } else if read != meant {
                wrong.push(format!("{input:?}\n  read  {read}\n  meant {meant}"));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * WITHOUT_BRACES.len());
}

#[test]
fn a_branch_on_the_line_below_is_the_ifs_too() {
    for branch in ["return 1", "n = 1", "continue"] {
        let input = format!("match (s) {{\n  A => if (b)\n      {branch}\n  _ => g()\n}}\ny = 2\n");
        let mended = input.replace(branch, &format!("{{ {branch} }}"));
        let checked = assert_errors(Entry::Body, &input, &[no_braces(&input, "if (b)", "if")]);
        let right = check(Entry::Body, &mended);
        assert_eq!(right.found, [], "{mended:?}");
        let meant = without_its_braces(&right.root(), branch);
        assert_eq!(shape(&checked.root()), meant, "{input:?}");
    }
}

/// Each branch has its error. They stand on one line, so the first is shown.
#[test]
fn two_branches_without_their_braces_are_an_error_each() {
    let input = "match (s) {\n  A => if (b) return 1 else return 2\n  _ => g()\n}\ny = 2\n";
    let checked = check(Entry::Body, input);
    let both = [
        no_braces(input, "if (b)", "if"),
        no_braces_around(input, "else", "else", "return 2"),
    ];
    assert_eq!(checked.found, both);
    assert_eq!(checked.diags, both[..1]);
}

#[test]
fn the_tree_of_ifs_without_their_braces() {
    let input = concat!(
        "match (s) {\n",
        "  Paid => if (sure) return\n",
        "  Sent(by) => if (late) { n = 1 } else n += by\n",
        "  _ => g()\n",
        "}\n",
        "y = 2\n",
    );
    assert_parse(
        "ifs_of_an_arm_without_their_braces",
        Entry::Body,
        input,
        &[
            no_braces_around(input, "if (sure)", "if", "return"),
            no_braces_around(input, "else", "else", "n += by"),
        ],
    );
}

/// A call may be the branch of an `if` that is a value, whose `else` is still to come.
#[test]
fn a_call_without_braces_and_without_an_else_lacks_the_opening_one() {
    let input = "match (s) {\n  A => if (b) g(1)\n  _ => g(2)\n}\ny = 2\n";
    let message = S020::Bracket {
        missing: "{",
        place: NoteId::Here,
    };
    let expected = [diag(message, behind(input, "if (b)", 0), "")];
    let checked = assert_errors(Entry::Body, input, &expected);
    assert_eq!(checked.count(SyntaxKind::IF_STMT), 1);
    assert_eq!(checked.count(SyntaxKind::MATCH_ARM), 2);
}

/// A `return` there gives the `if` no value.
#[test]
fn a_return_in_the_if_of_a_value_is_a_value_that_is_missing() {
    for place in [
        "x = match (s) {\n  A => §\n  _ => 2\n}\ny = 2\n",
        "return match (s) { A => §; _ => 2 }\n",
        "g(1, match (s) { A => §; _ => 2 })\ny = 2\n",
    ] {
        for the_if in ["if (b) return 1", "if (b) return 1 else 2"] {
            let input = place.replace('§', the_if);
            let expected = [diag(S065::ValueOfAnIf {}, behind(&input, "if (b)", 0), "")];
            let checked = assert_errors(Entry::Body, &input, &expected);
            assert_eq!(checked.count(SyntaxKind::MATCH_ARM), 2, "{input:?}");
        }
    }
}

/// An `if` with its `else` is the same one in an arm that is a value and in one that isn't.
#[test]
fn a_right_if_reads_the_same_in_an_arm_of_any_match() {
    for the_if in [
        "if (b) g() else h()",
        "if (b) { n = 1 } else { n = 2 }",
        "if (b) { n = 1 } else if (c) { return 2 } else { g() }",
        "if (b) { n = 1 } else g()",
        "if (b) g() else { return 1 }",
        "if (b) n == 1 else l[0] == c",
        "if (b) assert(n) else after(n)",
        "if (b) () => a() else () => n = 1",
        "if (b) { \"a\": 1 } else {}",
    ] {
        let of_a_value = check(Entry::Body, &format!("x = match (s) {{ A => {the_if} }}\n"));
        assert_eq!(of_a_value.found, [], "{the_if:?}");
        let arm = of_a_value
            .root()
            .descendants()
            .find(|node| node.kind() == SyntaxKind::MATCH_ARM)
            .expect("an arm");
        let own = shape(&arm.last_child().expect("what the arm holds"));
        for (entry, place) in PLACES {
            let around = check(entry, &place.replace('§', "A => v"));
            let meant = shape(&around.root()).replace("PATH_EXPR[v]", &own);
            let input = place.replace('§', &format!("A => {the_if}"));
            let checked = check(entry, &input);
            assert_eq!(checked.found, [], "{input:?}");
            assert_eq!(shape(&checked.root()), meant, "{input:?}");
        }
    }
}
