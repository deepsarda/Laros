//! An `import` still being typed, or with a slip, where none can stand: in a function or a store.
//! "Imports come first", at a file's top level (Language specification → Modules → Imports), so
//! where it stands is its one error, whatever is wrong with the import itself. It ends with its
//! line, and the lines after it are read as if it weren't there.

use laros_diagnostics::messages::S157;

use crate::reads_as::assert_reads_as;
use crate::{Entry, at, diag};

#[test]
fn in_a_function_it_is_one_error_and_the_lines_after_it_stay() {
    for import in [
        "import b",
        "import \"./b\"",
        "import { b }",
        "import { b from",
        "import { b from \"./b\"",
        "import { b } from \"./b",
        "import b from ./b",
        "import b from b\"",
        "import * as b",
    ] {
        let around = |lines: &str| {
            format!("function void f() {{\n  a()\n{lines}  g()\n}}\nrecord R {{ string s }}\n")
        };
        let input = around(&format!("  {import}\n"));
        assert_reads_as(
            Entry::File,
            &input,
            &around(""),
            &[import],
            &[diag(S157::Import {}, at(&input, "import", 0), "import")],
        );
    }
}

#[test]
fn in_a_store_it_is_one_error_and_the_values_after_it_stay() {
    for import in [
        "import b",
        "import {",
        "import { b }",
        "import { b from \"./b\"",
        "import {\n    b,\n  } from \"./b\"",
        "import b from ./b",
        "import b from b\"",
    ] {
        let around = |lines: &str| {
            format!(
                "store S {{\n  number a = 1\n{lines}  number c = 2\n}}\nrecord R {{ string s }}\n"
            )
        };
        let input = around(&format!("  {import}\n"));
        assert_reads_as(
            Entry::File,
            &input,
            &around(""),
            &[import],
            &[diag(S157::Import {}, at(&input, "import", 0), "import")],
        );
    }
}
