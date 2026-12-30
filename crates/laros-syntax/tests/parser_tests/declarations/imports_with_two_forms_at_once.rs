//! "An import has one form, so two of JavaScript's at once are two imports", and `import dayjs, {
//! isDayjs } from "dayjs"` "is one error over the names" (Language specification → Modules →
//! Imports, rule 2). "Every name counts as declared, and `laros fix` writes the two."

use laros_diagnostics::messages::S181;
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_errors, at, diag};

/// The error over `names`, where `laros fix` writes the two imports in their place. It keeps each list as it
/// was, and the file's own kind of line break.
fn two_imports(input: &str, names: &str, path: &str, line_break: &str) -> Diag {
    let (first, second) = names.split_once(',').expect("two forms");
    let both = format!(
        "{first} from \"{path}\"{line_break}import {}",
        second.trim_start()
    );
    no_edit(input, names).safe(&both)
}

fn no_edit(input: &str, names: &str) -> Diag {
    diag(S181 {}, at(input, names, 0), names)
}

#[test]
fn the_errors_of_imports_with_two_forms_at_once() {
    let input = concat!(
        "import dayjs, { isDayjs, extend as addPlugin } from \"dayjs\"\n",
        "import chart, * as charts from 'chart.js'\n",
        "number n = 1\n",
    );
    let names = "dayjs, { isDayjs, extend as addPlugin }";
    let checked = assert_errors(
        Entry::File,
        input,
        &[
            two_imports(input, names, "dayjs", "\n"),
            two_imports(input, "chart, * as charts", "chart.js", "\n"),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::IMPORT_DECL), 2);
    assert_eq!(checked.count(SyntaxKind::VALUE_DECL), 1);
}

/// A binding file may have a default export, as a package may. From a Laros file the first name only lacks its braces,
/// which `imports_with_a_slip.rs` has.
#[test]
fn two_forms_from_a_binding_file_are_two_imports_too() {
    let input = concat!(
        "import total, { slug } from \"~/bindings/store.ts\"\n",
        "import sum, * as store from \"../bindings/store.ts\"\n",
    );
    let fixed = |names, path| two_imports(input, names, path, "\n");
    assert_errors(
        Entry::File,
        input,
        &[
            fixed("total, { slug }", "~/bindings/store.ts"),
            fixed("sum, * as store", "../bindings/store.ts"),
        ],
    );
}

#[test]
fn the_fix_keeps_a_list_over_lines_and_the_line_breaks_of_windows() {
    let names = "dayjs,\r\n{\r\n  isDayjs, <!-- a -->\r\n  extend,\r\n}";
    let input = format!("import {names} from \"dayjs\"\r\nnumber n = 1\r\n");
    let error = two_imports(&input, names, "dayjs", "\r\n");
    assert_errors(Entry::File, &input, &[error]);
}

/// A comment between the two could belong to either, so nothing is written for it.
#[test]
fn a_comment_between_the_two_forms_leaves_the_error_with_no_fix() {
    for names in [
        "dayjs, <!-- a --> { isDayjs }",
        "dayjs <!-- a -->, { isDayjs }",
    ] {
        let input = format!("import {names} from \"dayjs\"\nnumber n = 1\n");
        assert_errors(Entry::File, &input, &[no_edit(&input, names)]);
    }
}
