//! An import that writes a keyword where a name goes (Language specification → Modules →
//! Imports: `ImportName = ( identifier | string_lit ) [ "as" identifier ]`). The keyword is the
//! parser's one error, S095, and nothing follows from it: the import's other names are read as
//! written, a missing imported name is looked up nowhere (no "declares no …"), and the local
//! name is the alias's when there is one (`x` in `{ if as x }`, a failed import, so `Unknown`)
//! and none when the alias is the keyword.

use std::collections::BTreeMap;
use std::ops::Range;

use laros_base::Name;
use laros_diagnostics::Code;
use laros_hir::{
    FileBinding, FileKind, Import, ImportKind, ImportSpec, ItemKey, ItemKind, ItemName,
    classify_file_kind, compute_file_exports, lower_item_tree, resolve_file_scope,
};
use laros_syntax::parse_file;

use crate::{fp, shown_errors, syntax_range};

const HELPERS: &str = "function string helper() { return \"\" }\n";

/// What one import line gives: the syntax errors by code and range, the import as lowered,
/// and the importing page's file scope, its bindings and its own diagnostics.
struct Imported {
    errors: Vec<(Code, Range<usize>)>,
    import: Import,
    bindings: BTreeMap<Name, FileBinding>,
    diagnostics: Vec<laros_diagnostics::Diagnostic>,
}

/// `import_line`, then a page, in `routes/page.lr`, beside `routes/helpers.lr` ([`HELPERS`]).
fn import_and_scope(import_line: &str) -> Imported {
    let helpers_path = fp("routes/helpers.lr");
    let helpers = parse_file(&helpers_path, HELPERS);
    assert_eq!(helpers.errors(), &[]);
    let (helpers_tree, _) = lower_item_tree(&helpers_path, &helpers.syntax());
    let helpers_exports =
        compute_file_exports(classify_file_kind(&helpers_path).kind, &helpers_tree);

    let path = fp("routes/page.lr");
    let src = format!("{import_line}\npage P() {{ <p>a</p> }}\n");
    let parsed = parse_file(&path, &src);
    let errors = shown_errors(&parsed)
        .iter()
        .map(|e| {
            let range = syntax_range(e);
            (e.code(), range.start().into()..range.end().into())
        })
        .collect();
    let (tree, _) = lower_item_tree(&path, &parsed.syntax());
    let files = [helpers_path.clone(), path.clone()];
    let (scope, scope_errors) = resolve_file_scope(&path, FileKind::Page, &tree, &files, |p| {
        (p == &helpers_path).then_some(&helpers_exports)
    });
    Imported {
        errors,
        import: tree.imports.into_iter().next().expect("the import"),
        bindings: scope.bindings,
        diagnostics: scope_errors,
    }
}

fn page_binding() -> (Name, FileBinding) {
    (
        Name::new("P"),
        FileBinding::LocalItem(ItemKey {
            file: fp("routes/page.lr"),
            kind: ItemKind::Page,
            name: ItemName::Ident(Name::new("P")),
            nth: 0,
            container: None,
        }),
    )
}

fn named(imported: Name, local: Name, has_alias: bool) -> Import {
    Import {
        kind: ImportKind::Named(vec![ImportSpec {
            imported,
            local,
            is_string_name: false,
            has_alias,
            misses_comma: false,
        }]),
        path: Some(String::from("./helpers")),
        items_before: 0,
    }
}

/// `{ if as x }`: nothing is imported, and `x` is still declared, as a failed import is, so a
/// use of it is no second error.
#[test]
fn a_keyword_renamed_on_import_declares_its_alias_as_a_failed_import() {
    let line = "import { if as x } from \"./helpers\"";
    let Imported {
        errors,
        import,
        bindings,
        diagnostics,
    } = import_and_scope(line);
    assert_eq!(errors, [(Code::S095, 9..11)]);
    assert_eq!(import, named(Name::missing(), Name::new("x"), true));
    assert_eq!(diagnostics, []);
    assert_eq!(
        bindings,
        BTreeMap::from([page_binding(), (Name::new("x"), FileBinding::ImportError)])
    );
}

/// `{ if }`: the import binds nothing and reports nothing past the keyword's own error.
#[test]
fn a_keyword_imported_by_itself_binds_nothing_and_reports_nothing_more() {
    let line = "import { if } from \"./helpers\"";
    let Imported {
        errors,
        import,
        bindings,
        diagnostics,
    } = import_and_scope(line);
    assert_eq!(errors, [(Code::S095, 9..11)]);
    assert_eq!(import, named(Name::missing(), Name::missing(), false));
    assert_eq!(diagnostics, []);
    assert_eq!(bindings, BTreeMap::from([page_binding()]));
}

/// `{ helper as if }`: `helper` is shared, so the import is found, but its local name is the
/// keyword: it binds nothing.
#[test]
fn a_keyword_as_the_alias_binds_no_name() {
    let line = "import { helper as if } from \"./helpers\"";
    let Imported {
        errors,
        import,
        bindings,
        diagnostics,
    } = import_and_scope(line);
    assert_eq!(errors, [(Code::S095, 19..21)]);
    assert_eq!(import, named(Name::new("helper"), Name::missing(), true));
    assert_eq!(diagnostics, []);
    assert_eq!(bindings, BTreeMap::from([page_binding()]));
}
