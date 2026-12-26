//! A `//` right after a name and its `:`. With "a space" or "the line's end behind that", it starts no
//! address, so it's the comment that it is with a space before it (Language specification → Lexical
//! structure → Comments, rule 4).

use crate::reads_as::without_trivia;
use crate::{Entry, at, check, mended_comment};

#[test]
fn a_comment_right_after_a_label_is_no_address() {
    for text in [
        "f(b:// c\n  1)\nz = 1\n",
        "f(b: // c\n  1)\nz = 1\n",
        "f(https:// c\n  1)\nz = 1\n",
        "x = Todo {\n  b:// c\n  1\n}\nz = 1\n",
        "x = { \"b\":// c\n  1 }\nz = 1\n",
        "x = b// c\nz = 1\n",
    ] {
        let expected = mended_comment(at(text, "// c", 0).start, "// c", "<!-- c -->");
        let checked = check(Entry::Body, text);
        assert_eq!(checked.diags, [expected], "{text:?}");
        let meant = check(Entry::Body, &text.replace("// c", "<!-- c -->"));
        assert_eq!(meant.diags, [], "{text:?}");
        assert_eq!(
            without_trivia(&checked.root()),
            without_trivia(&meant.root()),
            "{text:?}"
        );
    }
}
