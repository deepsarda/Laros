//! A type of the program's own with the name of one that other languages have and Laros doesn't, like `Date`
//! and `Promise`: it's the program's, wherever it's declared.

use crate::type_errors::type_behind;
use crate::{Entry, at, check};

/// Each declared above its use, below it, or imported. Before the name of the value it's no error at all.
#[test]
fn a_type_of_the_files_own_with_such_a_name_is_its_own() {
    for name in [
        "FC",
        "CSSProperties",
        "ReactNode",
        "ChangeEvent",
        "Date",
        "Promise",
        "URL",
        "Error",
    ] {
        let used = |param: &str| format!("function void f({param}) {{ g(a) }}\n");
        for declared in [
            format!("record {name} {{ string s }}\n"),
            format!("union {name} = A | B\n"),
            format!("newtype {name}(string)\n"),
            format!("interface {name} {{ function string s() }}\n"),
            format!("import {{ {name} }} from \"./b\"\n"),
            format!("import {{ B as {name} }} from \"./b\"\n"),
        ] {
            let written = format!("a: {name}");
            let mut inputs = vec![format!("{declared}{}", used(&written))];
            if !declared.starts_with("import") {
                inputs.push(format!("{}{declared}", used(&written)));
            }
            for input in inputs {
                let start = at(&input, &written, 0).start;
                let expected = [type_behind(start, &written, &format!("{name} a"))];
                assert_eq!(check(Entry::File, &input).diags, expected, "{input:?}");
                let right = input.replace(&written, &format!("{name} a"));
                assert_eq!(check(Entry::File, &right).diags, [], "{right:?}");
            }
        }
    }
}
