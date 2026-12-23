//! An `import` still being typed, or with a slip, where none can stand: in a function or a store.
//! "Imports come first", at a file's top level (Language specification → Modules → Imports), so
//! where it stands is its one error, whatever is wrong with the import itself. It ends with its
//! line, and the lines after it are read as if it weren't there.

use laros_diagnostics::Code;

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
            &[diag(
                Code::S157,
                at(&input, "import", 0),
                "import",
                "`import` can't stand in a body: only a file's top level holds it",
                "Move it out of the body, to the file's top level.",
            )],
        );
    }
}

/// A store's error is over the import, and quotes its first line.
#[test]
fn in_a_store_it_is_one_error_over_it_and_the_values_after_it_stay() {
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
        let first_line = import.lines().next().unwrap_or(import);
        assert_reads_as(
            Entry::File,
            &input,
            &around(""),
            &[import],
            &[diag(
                Code::S118,
                at(&input, import, 0),
                import,
                &format!("a store holds values and functions, so `{first_line}` can't stand in it"),
                "Move it to the top of the file, above every declaration.",
            )],
        );
    }
}
