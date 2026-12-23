//! The contextual keywords, from the spec's own table: a word added there is tested here.

use std::path::Path;

use laros_test_support::fuzz::generate::CONTEXTUAL_WORDS;

const HEADING: &str = "#### Contextual keywords";

/// Every word in the first column of the table under [`HEADING`], in its order.
pub(super) fn contextual_keywords() -> Vec<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let doc = laros_docs::read_design_doc(&root).expect("read docs/design.md");
    let section = doc.split_once(HEADING).expect("the heading").1;
    let table = section.lines().skip_while(|line| !line.starts_with('|'));
    let rows = table.take_while(|line| line.starts_with('|')).skip(2);
    let words = rows.flat_map(|row| {
        let first = row.split('|').nth(1).unwrap_or_default();
        first.split('`').skip(1).step_by(2).map(str::to_owned)
    });
    words.collect()
}

/// Words other languages give a meaning, which Laros doesn't: ordinary names, all of them.
pub(super) const OF_OTHER_LANGUAGES: &[&str] = &[
    "abstract",
    "and",
    "any",
    "async",
    "begin",
    "bool",
    "case",
    "catch",
    "char",
    "class",
    "const",
    "def",
    "default",
    "defer",
    "delete",
    "do",
    "double",
    "elif",
    "elseif",
    "elsif",
    "end",
    "enum",
    "except",
    "extends",
    "final",
    "finally",
    "float",
    "fn",
    "foreach",
    "func",
    "get",
    "global",
    "go",
    "goto",
    "implements",
    "in",
    "int",
    "integer",
    "keyof",
    "lambda",
    "let",
    "long",
    "loop",
    "module",
    "namespace",
    "new",
    "not",
    "object",
    "or",
    "package",
    "pass",
    "print",
    "private",
    "protected",
    "readonly",
    "satisfies",
    "set",
    "state",
    "static",
    "str",
    "struct",
    "super",
    "switch",
    "symbol",
    "then",
    "this",
    "throw",
    "throws",
    "trait",
    "try",
    "typeof",
    "undefined",
    "unknown",
    "unless",
    "until",
    "using",
    "val",
    "var",
    "when",
    "with",
    "yield",
];

/// The random texts use these words as names too, so their list is the spec's.
#[test]
fn the_generators_contextual_words_are_the_specs_table() {
    let mut table = contextual_keywords();
    table.sort_unstable();
    assert_eq!(table, CONTEXTUAL_WORDS);
}
