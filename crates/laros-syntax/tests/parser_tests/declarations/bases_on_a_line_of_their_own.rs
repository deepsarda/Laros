//! `extends` and `implements` are names of your own (Language specification → Lexical structure → Names).

use crate::{Entry, check};

/// With no declaration above them they are names, like any other word.
#[test]
fn extends_and_implements_below_anything_else_are_names() {
    let input = concat!(
        "number extends = 1\n",
        "record User { string implements }\n",
        "function number f(User u) {\n",
        "  extends = 2\n",
        "  implements(u.implements)\n",
        "  return extends\n",
        "}\n",
    );
    assert_eq!(check(Entry::File, input).diags, []);
}
