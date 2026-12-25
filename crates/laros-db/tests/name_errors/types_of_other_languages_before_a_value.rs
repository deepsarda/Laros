//! A declaration whose own type is another language's, like `int limit = 5`, gets the same error as
//! the type gets anywhere else (Language specification → Declarations → Scope): "A type's name from
//! another language gets an error that says what Laros has for it".

use crate::no_foreign_type;
use crate::types_of_other_languages::{NAMES, assert_named};

#[test]
fn another_languages_type_before_a_value_gets_laross_own_name() {
    for name in NAMES {
        let expected = no_foreign_type(name);
        for marked in [
            "«T» limit = 5\n",
            "function void f() { «T» a = 1 }\n",
            "function void f() { mut «T» a = 1 }\n",
        ] {
            assert_named("lib/a.lr", marked, name, &expected);
        }
    }
}
