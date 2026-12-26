//! Page text with an `@` in front of a word that another language has as a keyword, or that's spelled nearly
//! like one of Laros's. "Without the `{` they're text" (Language specification → Markup → Modes → Back to code
//! with @, rule 3), and the `{` of a value, of an escaped brace or of a statement behind the word is none.

use crate::{Entry, assert_parse};

#[test]
fn a_word_with_an_at_sign_and_parentheses_is_text_whatever_brace_stands_further_on() {
    assert_parse(
        "at_signs_in_sentences",
        Entry::File,
        concat!(
            "component C(string name, boolean late) {\n",
            "  <p>Ask @while (or later) for @{name}</p>\n",
            "  <p>@unless (a) it stops, @{name}</p>\n",
            "  <p>@march (2026) for @{name}</p>\n",
            "  <p>See @foreach (in the notes) \\{ @{name} \\}</p>\n",
            "  <p>Use @switch (or not) @if (late) { <b>now</b> }</p>\n",
            "}\n",
        ),
        &[],
    );
}
