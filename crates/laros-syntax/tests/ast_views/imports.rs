//! An import's names (Language specification → Modules → Imports: `ImportNames = identifier |
//! "*" "as" identifier | "{" List1(ImportName) "}"` and `ImportName = ( identifier | string_lit
//! ) [ "as" identifier ]`): each specifier's `*`, its imported name or string, and its alias,
//! with the alias's own name, read apart, also when one of them is a keyword or missing.

use laros_diagnostics::Code;
use laros_syntax::ast::{AstNode, ImportSpec};

use crate::{all, at, behind, errors, parse_file, text};

/// One specifier as its views read it.
#[derive(Debug, PartialEq, Eq)]
struct Spec {
    star: Option<String>,
    string: Option<String>,
    name: Option<String>,
    /// `None` with no `as`; `Some(None)` for an `as` with no name after it.
    alias: Option<Option<String>>,
}

fn spec(star: bool, string: Option<&str>, name: Option<&str>, alias: Option<Option<&str>>) -> Spec {
    Spec {
        star: star.then(|| String::from("*")),
        string: string.map(String::from),
        name: name.map(String::from),
        alias: alias.map(|a| a.map(String::from)),
    }
}

fn specs(src: &str) -> Vec<Spec> {
    all::<ImportSpec>(&parse_file(src))
        .iter()
        .map(|s| Spec {
            star: s.star_token().map(|t| t.text().to_owned()),
            string: s.string_expr().map(|e| text(&e)),
            name: s.name_def().map(|n| text(&n)),
            alias: s
                .import_alias()
                .map(|a| a.name_def().map(|n| n.syntax().text().to_string())),
        })
        .collect()
}

#[test]
fn each_imported_name_its_string_and_its_alias_read_as_written() {
    let src = "import { a as b, \"c-d\" as e, f } from \"pkg\"\n";
    assert_eq!(errors(&parse_file(src)), []);
    assert_eq!(
        specs(src),
        [
            spec(false, None, Some("a"), Some(Some("b"))),
            spec(false, Some("\"c-d\""), None, Some(Some("e"))),
            spec(false, None, Some("f"), None),
        ]
    );
}

#[test]
fn a_whole_module_import_has_its_star_and_its_alias() {
    let src = "import * as ns from \"pkg\"\n";
    assert_eq!(errors(&parse_file(src)), []);
    assert_eq!(specs(src), [spec(true, None, None, Some(Some("ns")))]);
}

/// `*` must be followed by `as`: the star is still read, with no alias, and the one error is
/// right behind the star, where `as` goes.
#[test]
fn a_star_with_no_as_has_no_alias() {
    let src = "import * from \"pkg\"\n";
    assert_eq!(
        errors(&parse_file(src)),
        [(Code::S020, behind(src, "*", 0))]
    );
    assert_eq!(specs(src), [spec(true, None, None, None)]);
}

/// A keyword imported under another name: the imported name is missing, and the alias is the
/// local name.
#[test]
fn a_keyword_renamed_on_import_has_no_name_but_its_alias() {
    let src = "import { if as x } from \"./a\"\n";
    assert_eq!(errors(&parse_file(src)), [(Code::S095, at(src, "if", 0))]);
    assert_eq!(specs(src), [spec(false, None, None, Some(Some("x")))]);
}

/// An `as` with nothing after it, or a keyword after it, is an alias with no name.
#[test]
fn an_as_with_no_name_or_a_keyword_after_it_is_an_alias_with_no_name() {
    let src = "import { a as } from \"./a\"\n";
    assert_eq!(
        errors(&parse_file(src)),
        [(Code::S020, behind(src, "as", 0))]
    );
    assert_eq!(specs(src), [spec(false, None, Some("a"), Some(None))]);

    let src = "import { a as if } from \"./a\"\n";
    assert_eq!(errors(&parse_file(src)), [(Code::S095, at(src, "if", 0))]);
    assert_eq!(specs(src), [spec(false, None, Some("a"), Some(None))]);
}
