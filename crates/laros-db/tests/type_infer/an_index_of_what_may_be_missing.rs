//! "Where the list or the map isn't there itself, there's nothing at the index either, so `[ ]` on a value that may be
//! `null` gives `null` too: `grid[row][column]`, and `prices[shop][item] ?? 0`" (Language specification → Expressions →
//! Member access and indexing, rule 3). An assignment needs something to change: that's in [`crate::parts_of_a_mut`].

use laros_diagnostics::messages::{T010, T014, T024};

use crate::programs::{Around, Says, assert_rows, does_not_fit};

const IN_SHOW: Around = Around {
    path: "lib/a.lr",
    item: "show",
    before: "\
record User { string name; List<string> tags }
record Shop { List<List<number>> shelves }
function void show(List<List<number>> grid, List<List<List<number>>> cube, Map<string, Map<string, number>> prices, Map<string, List<string>> tags, Map<string, Map<string, List<string>>> notes, List<List<number?>> cells, List<List<User>> teams, List<string>? names, Map<string, number?>? known, Bytes? data, User? user, Shop? shop, Pii<List<List<string>>> letters, Pii<List<string>>? emails, Map<string, List<Pii<string>>> contacts, string word, string item) {
  ",
    after: "\n}\n",
};

fn mismatch(found: &str, expected: &str) -> Vec<Says> {
    vec![does_not_fit(found, expected).into()]
}

#[test]
fn an_index_goes_on_where_the_one_in_front_of_it_may_give_null() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "number? n = grid[9][0]",
                &[
                    "grid: List<List<number>>",
                    "9: number",
                    "grid[9]: List<number>?",
                    "0: number",
                    "grid[9][0]: number?",
                ],
            ),
            (
                "number price = prices[word][item] ?? 0",
                &[
                    "prices: Map<string, Map<string, number>>",
                    "word: string",
                    "prices[word]: Map<string, number>?",
                    "item: string",
                    "prices[word][item]: number?",
                    "0: number",
                    "prices[word][item] ?? 0: number",
                ],
            ),
            (
                "string? first = tags[word][0]",
                &[
                    "tags: Map<string, List<string>>",
                    "word: string",
                    "tags[word]: List<string>?",
                    "0: number",
                    "tags[word][0]: string?",
                ],
            ),
            (
                "number? n = cube[0][1][2]",
                &[
                    "cube: List<List<List<number>>>",
                    "0: number",
                    "cube[0]: List<List<number>>?",
                    "1: number",
                    "cube[0][1]: List<number>?",
                    "2: number",
                    "cube[0][1][2]: number?",
                ],
            ),
            (
                "string? note = notes[word][item][0]",
                &[
                    "notes: Map<string, Map<string, List<string>>>",
                    "word: string",
                    "notes[word]: Map<string, List<string>>?",
                    "item: string",
                    "notes[word][item]: List<string>?",
                    "0: number",
                    "notes[word][item][0]: string?",
                ],
            ),
            // The items may be `null` themselves, and there's only one `null`.
            (
                "number? n = cells[0][1]",
                &[
                    "cells: List<List<number?>>",
                    "0: number",
                    "cells[0]: List<number?>?",
                    "1: number",
                    "cells[0][1]: number?",
                ],
            ),
        ],
        vec![
            ("number n = «grid[9][0]»", mismatch("number?", "number")),
            (
                "number? n = grid[9][«word»]",
                vec![T024::IndexNotNumber { found: "string" }.into()],
            ),
            (
                "number? n = prices[word][«1»]",
                mismatch("number", "string"),
            ),
            (
                "number? n = prices[«1»][item]",
                mismatch("number", "string"),
            ),
        ],
    );
}

#[test]
fn a_list_a_map_and_bytes_that_may_be_null_are_read_with_brackets() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "string? first = names[0]",
                &["names: List<string>?", "0: number", "names[0]: string?"],
            ),
            (
                "number? n = known[word]",
                &[
                    "known: Map<string, number?>?",
                    "word: string",
                    "known[word]: number?",
                ],
            ),
            (
                "number? first = data[0]",
                &["data: Bytes?", "0: number", "data[0]: number?"],
            ),
        ],
        vec![
            ("string first = «names[0]»", mismatch("string?", "string")),
            // A `User` has nothing at an index, whether it's there or not.
            (
                "string? first = «user[0]»",
                vec![T024::NotIndexable { found: "User" }.into()],
            ),
        ],
    );
}

/// The `null` that an index gives is its own, so the next `.` has to look for it.
#[test]
fn an_index_stands_in_a_chain_with_a_question_mark_in_front_or_behind() {
    let may_be_null =
        |inner, name| -> Vec<Says> { vec![T014::NullableReceiver { inner, name }.into()] };
    assert_rows(
        IN_SHOW,
        &[
            (
                "number? n = shop?.shelves[0][1]",
                &[
                    "shop: Shop?",
                    "shop?.shelves: List<List<number>>?",
                    "0: number",
                    "shop?.shelves[0]: List<number>?",
                    "1: number",
                    "shop?.shelves[0][1]: number?",
                ],
            ),
            // Parentheses end the chain, and what's in them may be `null`.
            (
                "string? tag = (user?.tags)[0]",
                &[
                    "user: User?",
                    "user?.tags: List<string>?",
                    "(user?.tags): List<string>?",
                    "0: number",
                    "(user?.tags)[0]: string?",
                ],
            ),
            (
                "string? name = teams[0][1]?.name",
                &[
                    "teams: List<List<User>>",
                    "0: number",
                    "teams[0]: List<User>?",
                    "1: number",
                    "teams[0][1]: User?",
                    "teams[0][1]?.name: string?",
                ],
            ),
            (
                "string? tag = teams[0][1]?.tags[2]",
                &[
                    "teams: List<List<User>>",
                    "0: number",
                    "teams[0]: List<User>?",
                    "1: number",
                    "teams[0][1]: User?",
                    "teams[0][1]?.tags: List<string>?",
                    "2: number",
                    "teams[0][1]?.tags[2]: string?",
                ],
            ),
        ],
        vec![
            (
                "string? name = «teams[0][1].name»",
                may_be_null("User", "name"),
            ),
            (
                "number? n = «grid[0].length»",
                may_be_null("List<number>", "length"),
            ),
        ],
    );
}

/// "The `?` goes outside the label" (Types → Labels, rule 8).
#[test]
fn what_is_read_two_steps_into_personal_data_has_the_label() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "Pii<string>? line = letters[0][1]",
                &[
                    "letters: Pii<List<List<string>>>",
                    "0: number",
                    "letters[0]: Pii<List<string>>?",
                    "1: number",
                    "letters[0][1]: Pii<string>?",
                ],
            ),
            (
                "Pii<string>? first = emails[0]",
                &[
                    "emails: Pii<List<string>>?",
                    "0: number",
                    "emails[0]: Pii<string>?",
                ],
            ),
            (
                "Pii<string>? first = contacts[word][0]",
                &[
                    "contacts: Map<string, List<Pii<string>>>",
                    "word: string",
                    "contacts[word]: List<Pii<string>>?",
                    "0: number",
                    "contacts[word][0]: Pii<string>?",
                ],
            ),
        ],
        vec![
            (
                "string? line = «letters[0][1]»",
                vec![T010::LabelBehindNull { inner: "string" }.into()],
            ),
            (
                "string? first = «emails[0]»",
                vec![T010::LabelBehindNull { inner: "string" }.into()],
            ),
        ],
    );
}
