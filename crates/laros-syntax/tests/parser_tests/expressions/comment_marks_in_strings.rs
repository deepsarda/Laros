//! `<!--` and `-->` in a string or a quoted attribute value: "Inside a string or a quoted attribute
//! value, `<!--` and `-->` are text" (Language specification → Lexical structure → Comments, rule 3). So
//! they open and close none of the comments around them, which end where they're written to.

use crate::{Entry, assert_parse};

#[test]
fn comment_marks_in_strings_leave_the_comments_around_them_as_they_are() {
    let input = concat!(
        "string a = \"<!--\"\n",
        "number b = 1 <!-- c -->\n",
        "string d = \"--> @{b} <!-- /*\"\n",
        "component E() {\n",
        "  <!-- f <!-- g --> h -->\n",
        "  <p title=\"<!--\">i <!-- j --> k</p>\n",
        "  <p title=\"-->\">l</p>\n",
        "}\n",
        "string m = \"\"\"\n",
        "  <!-- */\n",
        "  \"\"\"\n",
        "<!-- n -->\n",
        "number o = 2\n",
    );
    assert_parse("comment_marks_in_strings", Entry::File, input, &[]);
}
