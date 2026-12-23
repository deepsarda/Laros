//! An `import` stands at a file's top level alone (Language specification → Modules → Imports,
//! rule 1). In a body the whole of it is the one mistake, whatever its names look like and however
//! many lines it takes, and the lines after it are read on.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_parse, at, diag};

const IMPORTS: [(&str, &str); 9] = [
    ("names", "import { b, c as d } from \"y\""),
    ("a_module", "import * as y from \"y\""),
    ("one_name", "import y from \"y\""),
    ("a_file_alone", "import \"./a.css\""),
    (
        "names_over_lines",
        "import {\n    b,\n    c\n  } from \"y\"",
    ),
    ("a_break_after_its_brace", "import {\n  b } from \"y\""),
    ("a_break_before_its_brace", "import { b\n  } from \"y\""),
    ("a_paren_in_its_names", "import { (b } from \"y\""),
    ("no_closing_brace", "import { b from \"y\""),
];

/// A store's error quotes the import's first line.
fn not_in_a_store(input: &str, import: &str) -> Diag {
    let quoted = import.lines().next().unwrap_or(import);
    diag(
        Code::S118,
        at(input, import, 0),
        import,
        &format!("a store holds values and functions, so `{quoted}` can't stand in it"),
        "Move it to the top of the file, above every declaration.",
    )
}

#[test]
fn an_import_in_a_store_is_one_error_over_all_of_it() {
    for (name, import) in IMPORTS {
        let input = format!("store S {{\n  number a = 1\n  {import}\n  number z = 1\n}}\n");
        let checked = assert_parse(
            &format!("store_import_with_{name}"),
            Entry::File,
            &input,
            &[not_in_a_store(&input, import)],
        );
        assert_eq!(checked.count(SyntaxKind::VALUE_DECL), 2, "{input}");
    }
}

#[test]
fn an_import_in_a_function_is_one_error_at_its_word() {
    for (name, import) in IMPORTS {
        let input =
            format!("function void f() {{\n  {import}\n  g()\n}}\nrecord R {{ string s }}\n");
        let checked = assert_parse(
            &format!("function_import_with_{name}"),
            Entry::File,
            &input,
            &[diag(
                Code::S157,
                at(&input, "import", 0),
                "import",
                "`import` can't stand in a body: only a file's top level holds it",
                "Move it out of the body, to the file's top level.",
            )],
        );
        assert_eq!(checked.count(SyntaxKind::CALL_EXPR), 1, "{input}");
        assert_eq!(checked.count(SyntaxKind::RECORD_DECL), 1, "{input}");
    }
}
