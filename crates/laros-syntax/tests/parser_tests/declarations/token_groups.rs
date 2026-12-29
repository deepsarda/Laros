//! A group in a group of tokens, as Tailwind has its colors. "A group holds tokens, never another group"
//! (Language specification → Declarations → Other declarations, rule 5), so it's one error at the inner one's name.

use laros_diagnostics::messages::S190;

use crate::{Entry, assert_parse, at, diag};

/// What the inner group holds has no error of its own, and the token and the group below it are read as usual.
#[test]
fn the_tree_of_a_group_in_a_group_of_tokens() {
    let input = concat!(
        "tokens {\n",
        "  color {\n",
        "    gray {\n",
        "      100: \"#f3f4f6\"\n",
        "    }\n",
        "    accent: \"#3b5bdb\"\n",
        "  }\n",
        "  space { sm: 4px }\n",
        "}\n",
    );
    let error = diag(S190::GroupInAGroup {}, at(input, "gray", 0), "gray");
    assert_parse("a_group_in_a_group_of_tokens", Entry::File, input, &[error]);
}
