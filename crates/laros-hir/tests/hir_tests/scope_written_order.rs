//! Which of two top-level names is the one declared again (Language specification → Declarations
//! → Scope, rules 1 and 3): a file's names are visible throughout it in any order, imports and
//! declarations alike, so of two of one name the second **in written order** is the
//! redeclaration, whichever of them is the import. The first keeps the name, and the error is at
//! the second, saying what the first is and where. An import below a declaration is out of place
//! (Modules → Imports, rule 1, "Imports come first"), which is an error of its own: its names bind
//! where it stands all the same.

use std::collections::BTreeMap;

use laros_base::{ItemKey, ItemKind, ItemName, Name, TextRange};
use laros_diagnostics::{Anchor, Code, Diagnostic, ImportPart, ItemPart};
use laros_hir::{
    FileBinding, FileKind, FileScope, ItemTree, compute_file_exports, lower_item_tree,
    resolve_file_scope,
};
use laros_syntax::parse_file;

use crate::{fp, import_at, render_diag_fix, render_diag_message, shown_errors, syntax_range};

const PATH: &str = "lib/a.lr";
const OTHER: &str = "lib/other.lr";

/// The item tree, and the scope and its errors, of `lib/a.lr`, written as `src`, beside a `lib/other.lr` that shares
/// the functions `one` and `two`. `late` is each import of `src` that stands below a
/// declaration, as the range of its `import`: the file's whole syntax errors.
fn scope_of(src: &str, late: &[TextRange]) -> (ItemTree, (FileScope, Vec<Diagnostic>)) {
    let other = fp(OTHER);
    let parsed = parse_file(
        &other,
        "function number one() { return 1 }\nfunction number two() { return 2 }\n",
    );
    assert_eq!(parsed.errors(), &[]);
    let (tree, _) = lower_item_tree(&other, &parsed.syntax());
    let shared = compute_file_exports(FileKind::Ordinary, &tree);

    let path = fp(PATH);
    let parsed = parse_file(&path, src);
    let errors: Vec<_> = shown_errors(&parsed)
        .iter()
        .map(|d| {
            (
                d.code,
                syntax_range(d),
                d.code.message_in(&d.args, &parsed),
                d.code.fix_in(&d.args, &parsed),
            )
        })
        .collect();
    let expected: Vec<_> = late
        .iter()
        .map(|&at| {
            (
                Code::S117,
                at,
                String::from("an import can't stand below a declaration: imports come first"),
                String::from("Move it to the top of the file, above every declaration."),
            )
        })
        .collect();
    assert_eq!(errors, expected, "{src}");
    let (tree, _) = lower_item_tree(&path, &parsed.syntax());
    let scope = resolve_file_scope(
        &path,
        FileKind::Ordinary,
        &tree,
        &[path.clone(), other.clone()],
        |p| (*p == other).then_some(&shared),
    );
    (tree, scope)
}

fn function(file: &str, name: &str) -> ItemKey {
    ItemKey {
        file: fp(file),
        kind: ItemKind::Function,
        name: ItemName::Ident(Name::new(name)),
        nth: 0,
        container: None,
    }
}

fn imported(name: &str) -> FileBinding {
    FileBinding::ImportedItem(function(OTHER, name))
}

fn declared(name: &str) -> FileBinding {
    FileBinding::LocalItem(function(PATH, name))
}

fn at_function(name: &str) -> Anchor {
    Anchor::Item {
        item: function(PATH, name),
        part: ItemPart::Name,
    }
}

/// What a scope holds: every name's binding, and every error's code, anchor, message and fix.
type Holds = (
    BTreeMap<Name, FileBinding>,
    Vec<(Code, Anchor, String, String)>,
);

fn holds((scope, errors): &(FileScope, Vec<Diagnostic>)) -> Holds {
    assert_eq!(scope.stylesheets, Vec::<String>::new());
    let errors = errors
        .iter()
        .map(|d| {
            (
                d.code,
                d.anchor.clone(),
                render_diag_message(d.code, &d.args),
                render_diag_fix(d.code, &d.args),
            )
        })
        .collect();
    (scope.bindings.clone(), errors)
}

fn again(at: Anchor, name: &str, first: &str) -> (Code, Anchor, String, String) {
    (
        Code::F005,
        at,
        format!("`{name}` is already declared: {first}"),
        String::from("Give this one another name."),
    )
}

/// The range of the `nth` `import` of `src`.
fn import_word(src: &str, nth: usize) -> TextRange {
    let (start, word) = src.match_indices("import").nth(nth).expect("an import");
    TextRange::new(
        start.try_into().unwrap(),
        (start + word.len()).try_into().unwrap(),
    )
}

/// How many declarations stand above each import: where its names bind among theirs.
fn items_before(tree: &ItemTree) -> Vec<u32> {
    tree.imports
        .iter()
        .map(|import| import.items_before)
        .collect()
}

#[test]
fn a_function_below_an_import_of_its_name_is_the_one_declared_again() {
    let src = concat!(
        "import { one } from \"./other\"\n",
        "function number one() { return 3 }\n",
    );
    let (tree, scope) = scope_of(src, &[]);
    assert_eq!(items_before(&tree), [0]);
    assert_eq!(
        holds(&scope),
        (
            BTreeMap::from([(Name::new("one"), imported("one"))]),
            vec![again(
                at_function("one"),
                "one",
                "it's imported from \"./other\" at [import ./other Specifier(0)]"
            )],
        )
    );
}

#[test]
fn an_import_below_a_function_of_its_name_is_the_one_declared_again() {
    let src = concat!(
        "function number one() { return 3 }\n",
        "import { one } from \"./other\"\n",
    );
    let (tree, scope) = scope_of(src, &[import_word(src, 0)]);
    assert_eq!(items_before(&tree), [1]);
    assert_eq!(
        holds(&scope),
        (
            BTreeMap::from([(Name::new("one"), declared("one"))]),
            vec![again(
                import_at(&tree, &fp(PATH), 0, ImportPart::Specifier(0)),
                "one",
                "it's a function declared at [one Name]"
            )],
        )
    );
}

/// An import between two declarations is after the one and before the other, and the file's
/// errors stand in written order: the import's own second name, then the function below it.
#[test]
fn an_import_between_two_declarations_is_after_one_and_before_the_other() {
    let src = concat!(
        "function number one() { return 3 }\n",
        "import { two, one } from \"./other\"\n",
        "function number two() { return 4 }\n",
    );
    let (tree, scope) = scope_of(src, &[import_word(src, 0)]);
    assert_eq!(items_before(&tree), [1]);
    assert_eq!(
        holds(&scope),
        (
            BTreeMap::from([
                (Name::new("one"), declared("one")),
                (Name::new("two"), imported("two")),
            ]),
            vec![
                again(
                    import_at(&tree, &fp(PATH), 0, ImportPart::Specifier(1)),
                    "one",
                    "it's a function declared at [one Name]"
                ),
                again(
                    at_function("two"),
                    "two",
                    "it's imported from \"./other\" at [import ./other Specifier(0)]"
                ),
            ],
        )
    );
}

/// The name an import declares is the one after `as`: two imports of one local name clash at
/// the second, and an import's own name that it renames is free for a declaration.
#[test]
fn two_imports_of_one_local_name_clash_at_the_second() {
    let src = concat!(
        "import { one } from \"./other\"\n",
        "import { two as one } from \"./other\"\n",
        "function number two() { return 4 }\n",
    );
    let (tree, scope) = scope_of(src, &[]);
    assert_eq!(items_before(&tree), [0, 0]);
    assert_eq!(
        holds(&scope),
        (
            BTreeMap::from([
                (Name::new("one"), imported("one")),
                (Name::new("two"), declared("two")),
            ]),
            vec![again(
                import_at(&tree, &fp(PATH), 1, ImportPart::Specifier(0)),
                "one",
                "it's imported from \"./other\" at [import ./other Specifier(0)]"
            )],
        )
    );
}
