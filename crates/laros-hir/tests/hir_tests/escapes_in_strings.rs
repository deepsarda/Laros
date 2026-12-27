//! What the escapes for signs stand for in a string: "to write the sign itself, put a `\` in front of it:
//! `\@{name}` is the text `@{name}`" (Language specification → Lexical structure → Literals → Strings, rule
//! 2). Two `\` write one, and the sign behind them "does what it always does" (Markup → Back to code with @,
//! rule 8).

use laros_hir::{
    Body, BodyOwner, Expr, ExprId, ImportKind, Literal, Pat, Stmt, StrPart, lower_item_tree,
};
use laros_syntax::parse_file;

use crate::alone::lower_body_alone;
use crate::fp;

/// The one function of `source`, which has no error.
#[track_caller]
fn body_of(source: &str) -> Body {
    let file = fp("lib/escapes.lr");
    let parsed = parse_file(&file, source);
    assert_eq!(parsed.errors(), &[], "{source}");
    let (tree, map) = lower_item_tree(&file, &parsed.syntax());
    let function = map.item_ptr(&tree.items[0].key).expect("the function");
    let owner = BodyOwner::cast(function.to_node(&parsed.syntax())).expect("a declaration");
    let (body, _) = lower_body_alone(&owner);
    assert_eq!(body.diagnostics, vec![], "{source}");
    body
}

/// What `expr` shows: a string is its text, with `«name»` for each value in it, and a call has the string
/// that it's given in its parentheses. A text stands alone between two values, and is never empty.
#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "nothing else stands in these tests"
)]
fn shown(body: &Body, expr: ExprId) -> String {
    match &body.exprs[expr] {
        Expr::Lit(Literal::String(text)) => text.clone(),
        Expr::Path(path) => path.segments[0].to_string(),
        Expr::Call { callee, args, .. } => {
            let (callee, string) = (shown(body, *callee), shown(body, args[0].value));
            format!("{callee}({string})")
        }
        Expr::Str { parts, .. } => {
            let is_text = |part: &StrPart| matches!(part, StrPart::Text(_));
            let split = parts.windows(2).any(|two| two.iter().all(is_text));
            assert!(!split, "a text in two parts: {parts:?}");
            let part = |part: &StrPart| match part {
                StrPart::Text(text) => {
                    assert_ne!(text, "", "{parts:?}");
                    text.clone()
                }
                StrPart::Interp(value) => format!("«{}»", shown(body, *value)),
            };
            parts.iter().map(part).collect()
        }
        other => panic!("{other:?} is no string"),
    }
}

/// What the string `x = {value}` shows.
#[track_caller]
fn shown_by(value: &str) -> String {
    let body = body_of(&format!(
        "function void f(string name) {{\n  string x = {value}\n}}\n"
    ));
    let statement = body.blocks[body.root].stmts[0];
    let Stmt::Value {
        init: Some(value), ..
    } = body.stmts[statement]
    else {
        panic!("{:?}", body.stmts[statement]);
    };
    shown(&body, value)
}

/// Asserts that a string of `written` shows `expected`, in quotes of both kinds, with and without a tag, and
/// as what a function is given.
#[track_caller]
fn assert_shows(written: &str, expected: &str) {
    for (string, around) in [
        ("\"§\"", "§"),
        ("\"\"\"\n    §\n    \"\"\"", "§"),
        ("sql\"§\"", "§"),
        ("sql\"\"\"\n    §\n    \"\"\"", "§"),
        ("regex(\"§\")", "regex(§)"),
    ] {
        let value = string.replace('§', written);
        assert_eq!(shown_by(&value), around.replace('§', expected), "{value}");
    }
}

#[test]
fn an_escape_for_a_sign_is_the_sign_in_one_text_with_the_words_beside_it() {
    for (written, text) in [
        (r"\@", "@"),
        (r"\{", "{"),
        (r"\}", "}"),
        (r"a \@ b \{ c \} d", "a @ b { c } d"),
        (r"\@{name}", "@{name}"),
        (r"@\{name\}", "@{name}"),
        (r"\@\{name\}", "@{name}"),
        (r"$\{name\}", "${name}"),
        (r"$\{name}", "${name}"),
        (r"\@{a {b} c}", "@{a {b} c}"),
        (r"me\@b.com", "me@b.com"),
        (r"a\n\@{name}\tb", "a\n@{name}\tb"),
        // An `@` or a brace written by its number starts no value either.
        (r"\u{40}{name}", "@{name}"),
        (r"@\u{7B}name}", "@{name}"),
        (r"\u{24}{name}", "${name}"),
        // Signs that need no escape.
        ("me@b.com, @media, @ {a}", "me@b.com, @media, @ {a}"),
        ("$5, {name}, {0,3}, }", "$5, {name}, {0,3}, }"),
    ] {
        assert_shows(written, text);
    }
}

#[test]
fn two_backslashes_before_a_sign_are_one_and_the_sign_counts() {
    for (written, expected) in [
        (r"\\@", r"\@"),
        (r"\\{name\\}", r"\{name\}"),
        (r"\\@{name}", r"\«name»"),
        (r"\\\@{name}", r"\@{name}"),
        (r"\\\\@{name}", r"\\«name»"),
        (r"\\\{name\\\}", r"\{name\}"),
        (r"C:\\@{name}\\a", r"C:\«name»\a"),
    ] {
        assert_shows(written, expected);
    }
}

#[test]
fn a_value_beside_a_sign_or_an_escape_is_the_value() {
    for (written, expected) in [
        ("@@{name}", "@«name»"),
        (r"\@@{name}", "@«name»"),
        ("$@{name}", "$«name»"),
        ("{@{name}}", "{«name»}"),
        (r"\{@{name}\}", "{«name»}"),
        (r"@{name}\@{name}@{name}", "«name»@{name}«name»"),
        (r"\@{a @{name} b} c", "@{a «name» b} c"),
    ] {
        assert_shows(written, expected);
    }
}

/// The code in a value is code again, so a string there has escapes and values of its own.
#[test]
fn an_escape_in_a_string_within_a_value_is_that_strings_alone() {
    for (written, expected) in [
        (
            r#"a \@{b} @{g("\{ @{name} \@{c}")} \}"#,
            "a @{b} «g({ «name» @{c})» }",
        ),
        (r#"\\@{g("\\@{name}")}"#, r"\«g(\«name»)»"),
        (r#"\@{g} @{g("}")}"#, "@{g} «g(})»"),
    ] {
        assert_shows(written, expected);
    }
}

/// A pattern's string is compared with a value, so it's the text without its `\` too.
#[test]
fn an_escape_in_a_patterns_string_is_the_sign() {
    for (written, text) in [
        (r"\@{name}", "@{name}"),
        (r"$\{name\}", "${name}"),
        (r"\\\@", r"\@"),
        ("me@b.com", "me@b.com"),
    ] {
        for string in ["\"§\"", "\"\"\"\n      §\n      \"\"\""] {
            let string = string.replace('§', written);
            let body = body_of(&format!(
                "function number f(string a) {{\n  match (a) {{\n    {string} => 1\n    _ => 2\n  }}\n}}\n"
            ));
            let patterns: Vec<_> = body.pats.iter().map(|(_, pattern)| pattern).collect();
            let literal = Pat::Lit(Literal::String(text.to_owned()));
            assert_eq!(patterns, [&literal, &Pat::Wildcard], "{string}");
        }
    }
}

/// Paths of packages and files start with an `@` or hold one, which needs no `\` there.
#[test]
fn an_escape_in_an_imports_path_or_a_name_brought_in_is_the_sign() {
    let source = concat!(
        "import { a } from \"@scope/a\"\n",
        "import { b } from \"./\\@{b}\\{c\\}.js\"\n",
        "import { \"$\\{d\\}\" as d } from \"\\\\\\@e\"\n",
    );
    let file = fp("lib/paths.lr");
    let parsed = parse_file(&file, source);
    assert_eq!(parsed.errors(), &[]);
    let (tree, _) = lower_item_tree(&file, &parsed.syntax());
    let paths: Vec<_> = tree.imports.iter().map(|it| it.path.as_deref()).collect();
    assert_eq!(
        paths,
        [Some("@scope/a"), Some("./@{b}{c}.js"), Some("\\@e")]
    );
    let ImportKind::Named(names) = &tree.imports[2].kind else {
        panic!("{:?}", tree.imports[2]);
    };
    let names: Vec<_> = names.iter().map(|it| it.imported.to_string()).collect();
    assert_eq!(names, ["${d}"]);
}
