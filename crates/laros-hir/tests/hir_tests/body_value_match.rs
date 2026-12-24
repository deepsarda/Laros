//! An `if` arm of a `match` needs its `else` exactly where the `match` is a value (Language
//! specification → Patterns → Arms, rule 3): "Used as a value: … every arm needs a value, so an
//! `if` there needs its `else`"; a `match` that shows markup, or whose value nothing uses, takes
//! an `if` with no `else`. With no `else` that `if` is a statement, so its branch has its braces
//! (Compiler → 10. The front end → The parser → Where the grammar alone can't choose), and the
//! error is at the `if` it says has no `else`. A `for` has no value at all, so there it's an error
//! at the `for`, and is one statement of an arm everywhere else. A lambda's body is a value only
//! if its type says so, which is type checking's to know, so lowering says nothing there.

use laros_diagnostics::Code;
use laros_hir::{BlockRole, Body, BodyOwner, lower_body, lower_item_tree};
use laros_syntax::parse_file;

use crate::{fp, render_diag_fix, render_diag_message, syntax_range};

/// The first declaration of `src`, lowered, with each of its body's diagnostics as its code,
/// the text its node covers, its message and its fix.
pub(crate) fn lowered(path: &str, src: &str) -> (Body, Vec<(Code, String, String, String)>) {
    let file = fp(path);
    let parsed = parse_file(&file, src);
    assert_eq!(parsed.errors(), &[], "{src}");
    let (tree, smap) = lower_item_tree(&file, &parsed.syntax());
    let decl = smap
        .item_ptr(&tree.items[0].key)
        .unwrap()
        .to_node(&parsed.syntax());
    let (body, map) = lower_body(&BodyOwner::cast(decl).expect("a declaration"));
    let shown = body
        .diagnostics
        .iter()
        .map(|d| {
            let range = map
                .node_range(&parsed.syntax(), d.node)
                .expect("the node has a range");
            (
                d.code,
                src[usize::from(range.start())..usize::from(range.end())].to_owned(),
                render_diag_message(d.code, &d.args),
                render_diag_fix(d.code, &d.args),
            )
        })
        .collect();
    (body, shown)
}

/// Patterns → Arms, rule 3's error, word for word, at `the_if`.
pub(crate) fn needs_else(the_if: &str) -> (Code, String, String, String) {
    (
        Code::S093,
        the_if.to_owned(),
        String::from("this match is a value, so each arm needs one, and this `if` has no `else`"),
        String::from("Add the `else`, like: else \"\"."),
    )
}

/// The same rule's error for a `for`, at `the_for`.
pub(crate) fn no_value(the_for: &str) -> (Code, String, String, String) {
    (
        Code::S099,
        the_for.to_owned(),
        String::from("this match is a value, so each arm needs one, and a `for` has none"),
        String::from("Write a value here, or run the `for` before the `match`."),
    )
}

#[test]
fn an_if_arm_without_else_in_an_initializer_match_is_the_error_at_the_if() {
    let (_, errors) = lowered(
        "lib/a.lr",
        concat!(
            "function string label(number n, boolean loud) {\n",
            "  string s = match (n) {\n",
            "    1 => if (loud) { \"ONE\" }\n",
            "    _ => \"other\"\n",
            "  }\n",
            "  return s\n",
            "}\n",
        ),
    );
    assert_eq!(errors, [needs_else("if (loud) { \"ONE\" }")]);
}

/// A returned `match` and one handed to a call are values too; an `else if` chain lacks its
/// `else` after its last `if`.
#[test]
fn returned_and_argument_matches_are_values_and_the_error_is_at_the_last_if() {
    let (_, errors) = lowered(
        "lib/a.lr",
        concat!(
            "function string label(number n, boolean a, boolean b) {\n",
            "  log.info(match (n) {\n",
            "    1 => if (a) { \"x\" } else if (b) { \"y\" }\n",
            "    _ => \"z\"\n",
            "  })\n",
            "  return match (n) {\n",
            "    1 => if (a) { \"p\" }\n",
            "    _ => \"q\"\n",
            "  }\n",
            "}\n",
        ),
    );
    assert_eq!(
        errors,
        [
            needs_else("if (b) { \"y\" }"),
            needs_else("if (a) { \"p\" }")
        ]
    );
}

/// A `match` whose value nothing uses takes an `if` statement as an arm, and one that shows
/// markup takes an `if` with no `else` (Markup → Markup statements).
#[test]
fn statement_and_markup_matches_take_an_if_with_no_else() {
    let (_, statement) = lowered(
        "lib/a.lr",
        concat!(
            "function void tell(number n, boolean loud) {\n",
            "  match (n) {\n",
            "    1 => if (loud) { log.info(\"one\") }\n",
            "    _ => log.info(\"other\")\n",
            "  }\n",
            "}\n",
        ),
    );
    assert_eq!(statement, []);
    let (_, markup) = lowered(
        "components/c.component.lr",
        concat!(
            "component C(number n, boolean loud) {\n",
            "  <div>\n",
            "    @match (n) {\n",
            "      1 => if (loud) { <p>one</p> }\n",
            "      _ => <p>other</p>\n",
            "    }\n",
            "  </div>\n",
            "}\n",
        ),
    );
    assert_eq!(markup, []);
}

/// A lambda's body is a value only if the lambda's type returns one, so its `match` is type
/// checking's: no error at lowering, and the block reads as a lambda's. An `if` with no `else`
/// has no value, so nothing takes its branch's.
#[test]
fn a_match_in_a_lambda_body_is_left_to_type_checking() {
    let (body, errors) = lowered(
        "lib/a.lr",
        concat!(
            "function void run(List<number> xs, boolean loud) {\n",
            "  xs.forEach((number n) => match (n) {\n",
            "    1 => if (loud) { log.info(\"one\") }\n",
            "    _ => log.info(\"other\")\n",
            "  })\n",
            "}\n",
        ),
    );
    assert_eq!(errors, []);
    assert_eq!(
        body.blocks
            .iter()
            .map(|(_, block)| block.role)
            .collect::<Vec<_>>(),
        // The `if`'s branch, the arm that is that one statement, the lambda's body, and the
        // function's own body.
        [
            BlockRole::Unused,
            BlockRole::Lambda,
            BlockRole::Lambda,
            BlockRole::Unused
        ]
    );
}

/// "A `for` can't be one", in an initializer, a returned `match`, an argument, and a `match` that
/// is itself an arm's value.
#[test]
fn a_for_arm_of_a_match_used_as_a_value_is_the_error_at_the_for() {
    let (_, errors) = lowered(
        "lib/a.lr",
        concat!(
            "function string label(number n, List<number> xs) {\n",
            "  string s = match (n) {\n",
            "    1 => for (number a of xs) { log.info(a) }\n",
            "    _ => \"z\"\n",
            "  }\n",
            "  log.info(match (n) {\n",
            "    1 => \"x\"\n",
            "    _ => for (number b of xs) { }\n",
            "  })\n",
            "  return match (n) {\n",
            "    1 => match (n) {\n",
            "      2 => for (number c of xs) { \"c\" }\n",
            "      _ => \"y\"\n",
            "    }\n",
            "    2 => if (n > 1) { \"p\" }\n",
            "    _ => s\n",
            "  }\n",
            "}\n",
        ),
    );
    assert_eq!(
        errors,
        [
            no_value("for (number a of xs) { log.info(a) }"),
            no_value("for (number b of xs) { }"),
            no_value("for (number c of xs) { \"c\" }"),
            needs_else("if (n > 1) { \"p\" }"),
        ]
    );
}

/// "Showing markup: one markup statement", and "a statement whose value nothing uses: an
/// expression, or an `if` or a `for` statement".
#[test]
fn statement_and_markup_matches_take_a_for_as_an_arm() {
    let (_, statement) = lowered(
        "lib/a.lr",
        concat!(
            "function void tell(number n, List<number> xs) {\n",
            "  match (n) {\n",
            "    1 => for (number x of xs) { log.info(x) }\n",
            "    _ => log.info(n)\n",
            "  }\n",
            "  xs.forEach((number m) => match (m) {\n",
            "    1 => for (number x of xs) { log.info(x) }\n",
            "    _ => log.info(m)\n",
            "  })\n",
            "}\n",
        ),
    );
    assert_eq!(statement, []);
    let (_, markup) = lowered(
        "components/c.component.lr",
        concat!(
            "component C(number n, List<number> xs) {\n",
            "  match (n) {\n",
            "    1 => for (number x of xs; key x) { <p>@{x}</p> }\n",
            "    _ => <p>z</p>\n",
            "  }\n",
            "  <div>\n",
            "    @match (n) {\n",
            "      1 => for (number x of xs; key x) { <p>@{x}</p> }\n",
            "      _ => <p>z</p>\n",
            "    }\n",
            "  </div>\n",
            "}\n",
        ),
    );
    assert_eq!(markup, []);
}

/// An arm's `if` that is still being typed has its syntax error, and that's the one: it isn't
/// also told that it lacks an `else`.
#[test]
fn an_arms_if_that_a_syntax_error_broke_off_isnt_told_it_has_no_else() {
    for (arm, at, message, fix) in [
        (
            "if (loud)",
            "_",
            "a value is missing: an `if` gives a value, and there's none after its condition",
            "Write the value, like `if (ok) 1 else 0`.",
        ),
        (
            "if (loud) \"x\"",
            "\"",
            "expected `{`, found `\"`",
            "Add `{` here.",
        ),
        (
            // The next line starts an arm, so the value is missing at the end of this one.
            "if (loud) { \"x\" } else",
            "",
            "a value is missing after `else`",
            "Write the value, or remove the `else`.",
        ),
    ] {
        let src = format!(
            "function string f(number n, boolean loud) {{\n  return match (n) {{\n    1 => {arm}\n    _ => \"z\"\n  }}\n}}\n"
        );
        let file = fp("lib/a.lr");
        let parsed = parse_file(&file, &src);
        let syntax: Vec<(std::ops::Range<usize>, String, String)> = parsed
            .errors()
            .iter()
            .map(|d| {
                (
                    std::ops::Range::<usize>::from(syntax_range(d)),
                    d.code.message_in(&d.args, &parsed),
                    d.code.fix_in(&d.args, &parsed),
                )
            })
            .collect();
        // What `at` is stands first after the arm's own `if (loud)`, or right after the arm.
        let start = if at.is_empty() {
            src.find(arm).expect("the arm") + arm.len()
        } else {
            let after = src.find("if (loud)").expect("the arm") + "if (loud)".len();
            after + src[after..].find(at).expect("the text of the error")
        };
        let expected = (start..start + at.len(), message.to_owned(), fix.to_owned());
        assert_eq!(syntax, [expected], "{arm}");
        let (tree, smap) = lower_item_tree(&file, &parsed.syntax());
        let decl = smap
            .item_ptr(&tree.items[0].key)
            .unwrap()
            .to_node(&parsed.syntax());
        let (body, _) = lower_body(&BodyOwner::cast(decl).expect("a declaration"));
        assert_eq!(body.diagnostics, [], "{arm}");
    }
}
