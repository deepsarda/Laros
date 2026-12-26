//! A bracket over several lines whose other half is missing. The error is at the bracket, and where the
//! gap is further down, it says above which line. "An unclosed `(` met by an outer block's `}` closes
//! there, with an error at the `(`" (Compiler → 10. The front end → The parser → Recovery, rule 2).

use super::said;
use super::{Fix, assert_all_right, unmark, wrong_errors};
use crate::reads_as::outline;
use crate::{Entry, check};

/// Brackets whose last items stand on lines below, with the line of what doesn't belong in them any more.
const OPEN: [(&str, &str, usize); 7] = [
    ("x = «[»\n  \"tea\",\n  \"milk\"\n", "[", 4),
    ("x = «[»\n  \"tea\",\n  \"milk\",\n\n", "[", 5),
    ("x = «[»\n  \"tea\", <!-- a note -->\n  \"milk\"\n", "[", 4),
    ("save«(»\n  a,\n  name: b\n", "(", 4),
    ("save«(»a,\n  b\n", "(", 3),
    ("x = «{»\n  \"a\": 1,\n  \"b\": 2\n", "{", 4),
    ("x = Todo «{»\n  a: 1\n  b: 2\n", "{", 4),
];

#[test]
fn a_bracket_open_above_a_statement_says_above_which_line_its_other_half_goes() {
    assert_all_right(OPEN.map(|(open, bracket, line)| {
        let text = format!("{open}number below = 2\n");
        let says = said::never_closed_above(bracket, line);
        wrong_errors(Entry::Body, &text, &says, Fix::No).or_else(|| {
            let last = check(Entry::Body, &unmark(&text).0).root().last_child();
            let alone = check(Entry::Body, "number below = 2\n")
                .root()
                .first_child();
            (last.map(|node| outline(&node)) != alone.map(|node| outline(&node)))
                .then(|| format!("{text:?}: the last line isn't read as it is alone"))
        })
    }));
}

#[test]
fn a_bracket_open_above_its_blocks_brace_says_above_which_line_its_other_half_goes() {
    assert_all_right(OPEN.map(|(open, bracket, line)| {
        // Each line of the block is one level in.
        let open = open.replace('\n', "\n  ");
        let text = format!(
            "if (done) {{\n  {}}}\nnumber below = 2\n",
            open.trim_end_matches(' ')
        );
        let says = said::never_closed_above(bracket, line + 1);
        wrong_errors(Entry::Body, &text, &says, Fix::No)
    }));
}

/// At the end of the file no line follows, so the message is the one for a line. More than the other half
/// may be missing there, so there's no fix.
#[test]
fn a_bracket_open_at_the_end_of_the_file_names_no_line_and_has_no_fix() {
    assert_all_right(OPEN.map(|(open, bracket, _)| {
        let says = said::never_closed(bracket);
        wrong_errors(Entry::Body, open, &says, Fix::No)
    }));
}
