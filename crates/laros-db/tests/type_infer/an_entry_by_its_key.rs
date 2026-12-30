//! "`map[key]` returns `V?`: `null` when there's no entry for the key. That's the one way to read an entry" (Language
//! specification → Expressions → Member access and indexing, rule 3). What sets an entry is in
//! [`crate::parts_of_a_mut`], and a map of a package in [`crate::binding_files`].

use laros_diagnostics::messages::{T010, T024};

use crate::programs::{Around, Says, assert_rows, does_not_fit};

const IN_SHOW: Around = Around {
    path: "lib/a.lr",
    item: "show",
    before: "\
newtype UserId(string)
union Color = Red | Green
record User { string name; Map<string, number> scores }
function void show(Map<string, number> counts, Map<UserId, User> users, Map<Color, string> names, Map<string, number?> known, Map<string, number>? maybe, Pii<Map<string, string>> phones, Map<string, Pii<string>> emails, Map<string, List<string>> tags, List<string> words, string word, string? nickname, UserId id, User? user, number i) {
  ",
    after: "\n}\n",
};

/// Passes a missing entry up.
const COUNTED: Around = Around {
    item: "counted",
    before: "\
union CountError = NotCounted
function Result<number, CountError> counted(Map<string, number> counts, string word) {
  ",
    ..IN_SHOW
};

fn mismatch(found: &str, expected: &str) -> Vec<Says> {
    vec![does_not_fit(found, expected).into()]
}

#[test]
fn an_entry_is_read_by_a_key_of_the_maps_own_type() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "number? n = counts[\"tea\"]",
                &[
                    "counts: Map<string, number>",
                    "\"tea\": string",
                    "counts[\"tea\"]: number?",
                ],
            ),
            (
                "User? one = users[id]",
                &["users: Map<UserId, User>", "id: UserId", "users[id]: User?"],
            ),
            (
                "User? one = users[UserId(\"u_1\")]",
                &[
                    "users: Map<UserId, User>",
                    "\"u_1\": string",
                    "UserId(\"u_1\"): UserId",
                    "users[UserId(\"u_1\")]: User?",
                ],
            ),
            // The key's type says whose case it is.
            (
                "string? name = names[Red]",
                &[
                    "names: Map<Color, string>",
                    "Red: Color",
                    "names[Red]: string?",
                ],
            ),
            // A list is read as before.
            (
                "string? second = words[1]",
                &["words: List<string>", "1: number", "words[1]: string?"],
            ),
        ],
        vec![
            ("number? n = counts[«1»]", mismatch("number", "string")),
            ("User? one = users[«word»]", mismatch("string", "UserId")),
            ("string? name = names[«word»]", mismatch("string", "Color")),
            (
                "number? n = counts[«nickname»]",
                mismatch("string?", "string"),
            ),
            (
                "string? second = words[«word»]",
                vec![T024::IndexNotNumber { found: "string" }.into()],
            ),
        ],
    );
}

#[test]
fn an_entry_that_may_be_missing_goes_where_a_null_may_go() {
    let may_be_missing = || mismatch("number?", "number");
    assert_rows(
        IN_SHOW,
        &[
            (
                "number n = counts[word] ?? 0",
                &[
                    "counts: Map<string, number>",
                    "word: string",
                    "counts[word]: number?",
                    "0: number",
                    "counts[word] ?? 0: number",
                ],
            ),
            (
                "number n = counts[word].orBug(\"every word is counted\")",
                &[
                    "counts: Map<string, number>",
                    "word: string",
                    "counts[word]: number?",
                    "\"every word is counted\": string",
                    "counts[word].orBug(\"every word is counted\"): number",
                ],
            ),
            (
                "string? name = users[id]?.name",
                &[
                    "users: Map<UserId, User>",
                    "id: UserId",
                    "users[id]: User?",
                    "users[id]?.name: string?",
                ],
            ),
            // The map's own values may be `null` too, and there's only one `null`.
            (
                "number? n = known[word]",
                &[
                    "known: Map<string, number?>",
                    "word: string",
                    "known[word]: number?",
                ],
            ),
            // The index belongs to the chain in front of it.
            (
                "number? n = user?.scores[word]",
                &[
                    "user: User?",
                    "user?.scores: Map<string, number>?",
                    "word: string",
                    "user?.scores[word]: number?",
                ],
            ),
        ],
        vec![
            ("number price = «counts[word]»", may_be_missing()),
            ("number total = «counts[word]» + 1", may_be_missing()),
            ("number n = «known[word]»", may_be_missing()),
            ("string first = «words[i]»", mismatch("string?", "string")),
        ],
    );
    assert_rows(
        COUNTED,
        &[
            (
                "return counts[word].orError(NotCounted)",
                &[
                    "counts: Map<string, number>",
                    "word: string",
                    "counts[word]: number?",
                    "NotCounted: CountError",
                    "counts[word].orError(NotCounted): Result<number, CountError>",
                ],
            ),
            (
                "number n = counts[word].orError(NotCounted)?\n  return Ok(n + 1)",
                &[
                    "counts: Map<string, number>",
                    "word: string",
                    "counts[word]: number?",
                    "NotCounted: CountError",
                    "counts[word].orError(NotCounted): Result<number, CountError>",
                    "counts[word].orError(NotCounted)?: number",
                    "n: number",
                    "1: number",
                    "n + 1: number",
                    "Ok(n + 1): Result<number, CountError>",
                ],
            ),
        ],
        vec![],
    );
}

/// "Only a name or a field path narrows. A call or an index never does: bind the result to a name first" (is, rule 5).
#[test]
fn a_test_of_an_entry_says_nothing_about_the_next_read() {
    assert_rows(
        IN_SHOW,
        &[(
            "number? n = counts[word]\n  if (n != null) { number sure = n }",
            &[
                "counts: Map<string, number>",
                "word: string",
                "counts[word]: number?",
                "n: number?",
                "null: number?",
                "n != null: boolean",
                "n: number",
            ],
        )],
        vec![
            (
                "if (counts[word] != null) { number sure = «counts[word]» }",
                mismatch("number?", "number"),
            ),
            (
                "if (words[i] != null) { string sure = «words[i]» }",
                mismatch("string?", "string"),
            ),
        ],
    );
}

/// A map with a label gives it to what's read, and a value keeps its own. The `?` stands outside the label.
#[test]
fn what_is_read_from_personal_data_has_the_label() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "Pii<string>? phone = phones[word]",
                &[
                    "phones: Pii<Map<string, string>>",
                    "word: string",
                    "phones[word]: Pii<string>?",
                ],
            ),
            (
                "Pii<string>? email = emails[word]",
                &[
                    "emails: Map<string, Pii<string>>",
                    "word: string",
                    "emails[word]: Pii<string>?",
                ],
            ),
        ],
        vec![(
            "string? phone = «phones[word]»",
            vec![T010::LabelBehindNull { inner: "string" }.into()],
        )],
    );
}

/// An entry of a map of maps or lists may be missing too, so it's one of those.
#[test]
fn a_map_or_a_list_that_may_be_null_is_not_read_with_brackets() {
    let may_be_null = |found| -> Vec<Says> { vec![T024::MaybeNull { found }.into()] };
    assert_rows(
        IN_SHOW,
        &[
            (
                "if (maybe != null) { number? n = maybe[word] }",
                &[
                    "maybe: Map<string, number>?",
                    "null: Map<string, number>?",
                    "maybe != null: boolean",
                    "maybe: Map<string, number>",
                    "word: string",
                    "maybe[word]: number?",
                ],
            ),
            (
                "string? first = (tags[word] ?? [])[0]",
                &[
                    "tags: Map<string, List<string>>",
                    "word: string",
                    "tags[word]: List<string>?",
                    "[]: List<string>",
                    "tags[word] ?? []: List<string>",
                    "0: number",
                    "(tags[word] ?? [])[0]: string?",
                ],
            ),
        ],
        vec![
            (
                "number? n = «maybe[word]»",
                may_be_null("Map<string, number>?"),
            ),
            (
                "string? first = «tags[word][0]»",
                may_be_null("List<string>?"),
            ),
        ],
    );
}
