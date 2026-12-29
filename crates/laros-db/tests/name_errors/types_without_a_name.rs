//! A `cookie` and a `collection` have members, like a value of a type. Their types have no name that code could
//! write: the list of built-in types has neither (API reference → 1.1).

use crate::{assert_errors, no_type};

#[test]
fn the_types_of_a_cookie_and_of_a_collection_have_no_name() {
    for name in ["Cookie", "Collection"] {
        println!("{name}");
        let file = format!(
            "cookie string theme\nrecord Kept {{ «{name}»<string> it }}\nfunction void keep(«{name}»<string> it) {{}}\n"
        );
        assert_errors(&[("lib/a.server.lr", &file)], &vec![no_type(name); 2]);
    }
}
