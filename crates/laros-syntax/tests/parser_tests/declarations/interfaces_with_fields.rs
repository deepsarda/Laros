//! An interface holds only functions (Language specification → Types → Interfaces), so one with no field is
//! right.

use crate::{Entry, check, format_diags};

/// An interface with no field is one, an empty one included.
#[test]
fn an_interface_of_functions_only_is_none() {
    for body in [
        "{ }",
        "{ function string greet() }",
        "{ function string name(); function void f() }",
    ] {
        let input = format!("interface User {body}\n");
        let checked = check(Entry::File, &input);
        assert_eq!(format_diags(&checked.diags), [""; 0], "{input:?}");
    }
}
