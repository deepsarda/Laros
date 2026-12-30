//! `send(…)` in the body of a function that gives a `Stream`: whether anybody is still there to read it (API reference →
//! 10.3 Streams and progress).

use laros_diagnostics::messages::{T010, T019};

use crate::programs::{Around, assert_rows};

const IN_WORDS: Around = Around {
    path: "lib/a.server.lr",
    item: "words",
    before: "\
union Broken = Offline
function Stream<string, Broken> words(List<string> all, string word) {
  ",
    after: "\n}\n",
};

#[test]
fn send_says_whether_the_caller_is_still_there() {
    assert_rows(
        IN_WORDS,
        &[
            (
                "for (string one of all) { if (!send(one)) { break } }",
                &[
                    "all: List<string>",
                    "one: string",
                    "send(one): boolean",
                    "!send(one): boolean",
                ],
            ),
            (
                "boolean isThere = send(word)\nif (!isThere) { return }",
                &[
                    "word: string",
                    "send(word): boolean",
                    "isThere: boolean",
                    "!isThere: boolean",
                ],
            ),
            // Nobody has to read the answer.
            (
                "send(word)\nsend(\"@{word}!\")",
                &[
                    "word: string",
                    "send(word): boolean",
                    "word: string",
                    "\"@{word}!\": string",
                    "send(\"@{word}!\"): boolean",
                ],
            ),
        ],
        vec![
            (
                "string sent = «send(word)»",
                vec![
                    T010::Mismatch {
                        found: "boolean",
                        expected: "string",
                    }
                    .into(),
                ],
            ),
            // It can't fail: `false` is all that it says.
            (
                "«send(word)?»",
                vec![T019::OnPlainValue { found: "boolean" }.into()],
            ),
        ],
    );
}
