//! Several names in one declaration, as other languages let it: `let a = 1, b = 2` in JavaScript,
//! `int a = 1, b = 2` in Java, C# and C (Language specification → Declarations → The order of
//! parts). In Laros each has a declaration of its own.
//!
//! The first one is read as if it stood alone. [A `,` and another name](at_another) behind it tell.

use std::collections::BTreeSet;

use laros_diagnostics::messages::S182;

use crate::SyntaxKind;
use crate::parser::parts::skip_type;
use crate::parser::stmt::decl::parse_stmt_value;
use crate::parser::stmt::ends_line;
use crate::parser::{Parser, decls};

/// Reads a declaration with `read`, which returns its node's kind, and the names after it, if there
/// are some. Then all of them are one mistake with one error. Each is declared, in a node of its own.
/// Returns the kind of the node that's open around them.
pub(super) fn parse_with_others(
    p: &mut Parser<'_>,
    read: impl FnOnce(&mut Parser<'_>) -> SyntaxKind,
) -> SyntaxKind {
    let from = p.checkpoint();
    let first = p.start();
    let kind = read(p);
    if !at_another(p) {
        first.abandon(p);
        return kind;
    }
    first.complete_unless_empty(p, kind); // `@` above `, b` has no first one
    while at_another(p) {
        p.bump(); // `,`
        let value = p.start();
        parse_name_and_type(p);
        if p.eat(SyntaxKind::EQ) {
            parse_stmt_value(p, "=");
        }
        value.complete(p, SyntaxKind::VALUE_DECL);
    }
    if let Some(whole) = p.span_since(from) {
        p.error_at(S182 {}, whole);
    }
    SyntaxKind::ERROR
}

/// Whether a `,` and another name to declare stand at the cursor, behind a declaration.
pub(super) fn at_another(p: &mut Parser<'_>) -> bool {
    p.at(SyntaxKind::COMMA)
        && p.nth(1) == SyntaxKind::NAME
        && (ends_line(p, 2)
            || matches!(
                p.nth(2),
                SyntaxKind::EQ | SyntaxKind::COLON | SyntaxKind::COMMA
            ))
}

/// Whether the names from lookahead token `name` on, with a `,` between them, are all that the
/// statement at the cursor holds, up to one with a value: `a`, `a, b` and `a, b = 1`. A line of text
/// goes on with words.
pub(super) fn has_names_alone(p: &mut Parser<'_>, mut name: usize) -> bool {
    loop {
        let is_value = p.nth(name) == SyntaxKind::NAME
            && p.nth_text(name)
                .starts_with(|c: char| c.is_ascii_lowercase());
        match p.nth(name + 1) {
            _ if !is_value => return false,
            SyntaxKind::EQ => return true,
            SyntaxKind::COMMA => name += 2,
            _ => return ends_line(p, name + 1),
        }
    }
}

/// Whether `Todo a` or `Todo a, b` stands at the cursor, with a type that the file declares or
/// imports. With any other name it's a line of text, as `Hello there` is.
pub(super) fn at_type_of_file(p: &mut Parser<'_>) -> bool {
    let name = p.nth_text(0);
    name.starts_with(|c: char| c.is_ascii_uppercase())
        && has_names_alone(p, 1)
        && is_type_of_file(p, name)
}

/// Whether the file declares or imports a type called `name`.
pub(in crate::parser) fn is_type_of_file(p: &mut Parser<'_>, name: &str) -> bool {
    let text = p.text();
    p.types_of_file
        .get_or_insert_with(|| types_in(text))
        .contains(name)
}

/// The names of the types that the lines of `text` declare, and all that they import.
fn types_in(text: &str) -> BTreeSet<&str> {
    let mut types = BTreeSet::new();
    let mut in_import = false;
    for line in text.lines() {
        let names = line.split(" from ").next().unwrap_or_default();
        let mut names = names
            .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
            .skip_while(|word| *word == "export");
        if in_import || line.starts_with("import ") {
            types.extend(names);
            // They may go on below, up to the `}`.
            in_import = (in_import || line.contains('{')) && !line.contains('}');
        } else if matches!(
            names.next(),
            Some("record" | "union" | "newtype" | "interface")
        ) {
            types.extend(names.next());
        }
    }
    types
}

/// Reads the name at the cursor, and the type that TypeScript writes after it, as an error node.
fn parse_name_and_type(p: &mut Parser<'_>) {
    decls::parse_name_def(p);
    let ty = p.start();
    skip_type(p);
    ty.complete_unless_empty(p, SyntaxKind::ERROR);
}
