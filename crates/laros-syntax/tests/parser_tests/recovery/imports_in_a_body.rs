//! An `import` stands at a file's top level alone (Language specification → Modules → Imports,
//! rule 1). In a body the whole of it is the one mistake, whatever its names look like and however
//! many lines it takes, and the lines after it are read on.

use laros_diagnostics::messages::S157;
use laros_syntax::SyntaxKind;

use crate::{Checked, Entry, assert_errors, assert_parse, at, diag};

/// Imports, each with how many names it declares. One has a name of its own for each way an import is
/// read to its end: through its `}`, past what no list of names holds, and with no `}` at all.
const IMPORTS: [(Option<&str>, &str, usize); 9] = [
    (Some("names"), "import { b, c as d } from \"y\"", 2),
    (None, "import * as y from \"y\"", 1),
    (None, "import y from \"y\"", 1),
    (None, "import \"./a.css\"", 0),
    (None, "import {\n    b,\n    c\n  } from \"y\"", 2),
    (None, "import {\n  b } from \"y\"", 1),
    (None, "import { b\n  } from \"y\"", 1),
    (Some("a_paren_in_its_names"), "import { (b } from \"y\"", 0),
    (Some("no_closing_brace"), "import { b from \"y\"", 1),
];

/// Asserts that the one error of `input` is at its `import`, and its whole tree if it has a `name`.
fn assert_one_error(name: Option<String>, input: &str) -> Checked {
    let expected = [diag(S157::Import {}, at(input, "import", 0), "import")];
    match name {
        Some(name) => assert_parse(&name, Entry::File, input, &expected),
        None => assert_errors(Entry::File, input, &expected),
    }
}

#[test]
fn an_import_in_a_store_is_one_error_at_its_word() {
    for (name, import, names) in IMPORTS {
        let input = format!("store S {{\n  number a = 1\n  {import}\n  number z = 1\n}}\n");
        let name = name.map(|name| format!("store_import_with_{name}"));
        let checked = assert_one_error(name, &input);
        assert_eq!(checked.count(SyntaxKind::VALUE_DECL), 2, "{input}");
        assert_eq!(checked.count(SyntaxKind::NAME_DEF), 3 + names, "{input}");
    }
}

#[test]
fn an_import_in_a_function_is_one_error_at_its_word() {
    for (name, import, names) in IMPORTS {
        let input =
            format!("function void f() {{\n  {import}\n  g()\n}}\nrecord R {{ string s }}\n");
        let name = name.map(|name| format!("function_import_with_{name}"));
        let checked = assert_one_error(name, &input);
        assert_eq!(checked.count(SyntaxKind::CALL_EXPR), 1, "{input}");
        assert_eq!(checked.count(SyntaxKind::RECORD_DECL), 1, "{input}");
        assert_eq!(checked.count(SyntaxKind::NAME_DEF), 3 + names, "{input}");
    }
}
