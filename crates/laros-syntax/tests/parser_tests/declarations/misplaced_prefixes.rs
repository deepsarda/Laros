//! What stands before a declaration: attributes, then `export` or `expose` (`Declaration = {
//! Attribute } [ "export" | "expose" ] DeclarationBody`, Language specification → Declarations →
//! The order of parts), and an import, which comes before every declaration (Modules → Imports).

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_parse, at, diag};

/// `S115` over `written`, a prefix with nothing to stand before.
fn nothing_after(input: &str, written: &str, nth: usize) -> Diag {
    diag(
        Code::S115,
        at(input, written, nth),
        written,
        &format!("`{written}` has no declaration after it"),
        "Remove it, or write the declaration it belongs to after it.",
    )
}

/// `S117` at the `nth` `import` of the input.
fn below_a_declaration(input: &str, nth: usize) -> Diag {
    diag(
        Code::S117,
        at(input, "import", nth),
        "import",
        "an import can't stand below a declaration: imports come first",
        "Move it to the top of the file, above every declaration.",
    )
}

#[test]
fn an_attribute_export_or_expose_at_the_files_end_is_one_error() {
    for (name, prefix) in [
        ("attribute_at_the_end", "@public"),
        ("attributes_at_the_end", "@public @fresh(10m)"),
        ("export_at_the_end", "export"),
        ("expose_at_the_end", "expose"),
    ] {
        let input = format!("function void f() {{ }}\n{prefix}\n");
        let expected = nothing_after(&input, prefix, 0);
        let checked = assert_parse(name, Entry::File, &input, &[expected]);
        assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 1, "{input}");
    }
}

/// `{ Attribute }`, `export` and `expose` are parts of a `Declaration`, and an import and a setup
/// statement are none, so nothing stands before one, and it's read as if nothing did.
#[test]
fn an_attribute_or_export_before_an_import_or_a_setup_statement_is_one_error() {
    let input = concat!(
        "@public\n",
        "import { a } from \"x\"\n",
        "export import { b } from \"y\"\n",
        "@fresh(10m)\n",
        "a.b = 1\n",
        "expose a.c()\n",
        "@public\n",
        "expose function void ok() { }\n",
    );
    let checked = assert_parse(
        "prefixes_before_what_takes_none",
        Entry::File,
        input,
        &[
            nothing_after(input, "@public", 0),
            nothing_after(input, "export", 0),
            nothing_after(input, "@fresh(10m)", 0),
            nothing_after(input, "expose", 0),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::IMPORT_DECL), 2);
    assert_eq!(checked.count(SyntaxKind::SETUP_STMT), 2);
}

/// "Attributes come first … Then `export` or `expose`" (rules 1 and 2).
#[test]
fn an_attribute_after_export_or_expose_is_one_error_that_says_to_write_it_before() {
    let input = concat!(
        "export @public function void f() { }\n",
        "expose @public @fresh(10m) function void g() { }\n",
        "@public @fresh(10m) expose function void ok() { }\n",
        "@public export function void fine() { }\n",
    );
    let late = |written: &str, after: &str| {
        let start = at(input, &format!("{after} {written}"), 0).start + after.len() + 1;
        diag(
            Code::S020,
            start..start + written.len(),
            written,
            &format!("expected a declaration, found `{written}`"),
            &format!("Write `{written}` before `{after}`."),
        )
    };
    let checked = assert_parse(
        "attributes_after_export_or_expose",
        Entry::File,
        input,
        &[
            late("@public", "export"),
            late("@public @fresh(10m)", "expose"),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 4);
}

/// "The code lexer never reads `if`, `else`, `for`, `match` or `catch` as an attribute" (Compiler →
/// 10. The front end → The parser → Where the grammar alone can't choose).
#[test]
fn a_keyword_of_markup_before_a_declaration_is_one_error() {
    let input = concat!(
        "@if (a) { }\n",
        "function void f() { }\n",
        "@for function void g() { }\n",
        "@match(1) record R { string a }\n",
        "@else function void h() { }\n",
        "@catch function void i() { }\n",
        "@iffy function void ok() { }\n",
    );
    let of_markup = |written: &str| {
        diag(
            Code::S116,
            at(input, written, 0),
            written,
            &format!("`{written}` belongs to markup, so it can't stand before a declaration"),
            "Remove it, or move it into a component's markup.",
        )
    };
    let checked = assert_parse(
        "keywords_of_markup_before_declarations",
        Entry::File,
        input,
        &["@if", "@for", "@match", "@else", "@catch"].map(of_markup),
    );
    assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 5);
    assert_eq!(checked.count(SyntaxKind::RECORD_DECL), 1);
}

/// Imports in a row are one error, at the first (Compiler → 10. The front end → The parser →
/// Recovery, rule 1: a run is one error), and each of them still imports.
#[test]
fn an_import_below_a_declaration_is_one_error_and_still_imports() {
    let input = concat!(
        "import { a } from \"x\"\n",
        "function void f() { }\n",
        "import { b } from \"y\"\n",
        "number n = 1\n",
        "import * as c from \"z\"\n",
        "import \"leaflet/dist/leaflet.css\"\n",
    );
    let checked = assert_parse(
        "imports_below_declarations",
        Entry::File,
        input,
        &[below_a_declaration(input, 1), below_a_declaration(input, 2)],
    );
    assert_eq!(checked.count(SyntaxKind::IMPORT_DECL), 4);
}

#[test]
fn an_import_below_a_setup_statement_is_one_error_and_still_imports() {
    let input = concat!(
        "import { a } from \"x\"\n",
        "import { c } from \"z\"\n",
        "a.b = 1\n",
        "import { b } from \"y\"\n",
        "b.c()\n",
    );
    let checked = assert_parse(
        "import_below_a_setup_statement",
        Entry::File,
        input,
        &[below_a_declaration(input, 2)],
    );
    assert_eq!(checked.count(SyntaxKind::IMPORT_DECL), 3);
}
