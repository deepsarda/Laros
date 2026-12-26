//! `effect () => { … }`, as React's `useEffect` takes its code: `EffectDecl = "effect" Block [
//! "cleanup" Block ]` (Language specification → Declarations → Values), so an effect has no lambda.
//! "There's no `mount { … }`: code that runs once in the browser and keeps nothing is an `effect`"
//! (the same, under ref, mount and effect, rule 3), so a block after `mount` gets an `effect` too.

use std::ops::Range;

use laros_diagnostics::{
    NoteId,
    messages::{S020, S022},
    words::Place::CalledWord,
};

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_errors, at, diag, of_word};

/// Bodies with `§` for a statement.
const PLACES: [(Entry, &str); 4] = [
    (Entry::Body, "§\ny = 2\n"),
    (
        Entry::File,
        "component A() {\n  §\n  <p>a</p>\n}\nrecord R { string s }\n",
    ),
    (
        Entry::File,
        "component A() {\n  mut number n = 1\n  §\n  effect { b() }\n  <p>a</p>\n}\n",
    ),
    (Entry::File, "page P() {\n  <p>a</p>\n  §\n}\n"),
];

const BLOCKS: [&str; 4] = [
    "{ g(1) }",
    "{\n    g(1)\n    h()\n  }",
    "{\n    if (a) { return }\n    g(1)\n  }",
    "{ }",
];

/// The error at `word`, which starts at `start`.
fn no_function(start: usize, word: &str) -> Diag {
    of_word(word, CalledWord, start..start + word.len())
}

/// The arrow is what's too much. On one line the quick fix takes it out with what's behind it, but nothing
/// takes out several lines, which somebody wrote.
#[test]
fn a_lambda_behind_effect_does_not_fit_there_and_no_fix_takes_out_several_lines() {
    let input = "effect () => { g(1) }\ny = 2\n";
    let arrow = at(input, "=> { g(1) }", 0);
    let space_too = arrow.start - 1..arrow.end;
    assert_errors(
        Entry::Body,
        input,
        &[does_not_fit(arrow, "=> { g(1) }").not_safe_over(space_too, "")],
    );

    let input = "effect () => {\n  g(1)\n  h()\n}\ny = 2\n";
    let left_alone = S022 {
        close: "}",
        open: "{",
    };
    assert_errors(
        Entry::Body,
        input,
        &[
            does_not_fit(at(input, "=> {", 0), "=> {"),
            diag(left_alone, at(input, "}", 0), "}").not_safe(""),
        ],
    );
}

fn does_not_fit(at: Range<usize>, written: &str) -> Diag {
    let found = NoteId::This;
    diag(S020::Leftover { found }, at, written)
}

/// The `cleanup` of a `mount { … }` is the one of the `effect` that's meant, so it's no mistake of its own.
#[test]
fn a_mount_with_a_block_and_a_cleanup_is_one_error_at_the_mount() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for before in [" ", "\n  "] {
            for block in BLOCKS {
                let parts = format!("{block}{before}cleanup {{ c() }}");
                let (written, right) = (format!("mount {parts}"), format!("effect {parts}"));
                wrong.extend(differs(place, &written, &right, |start| {
                    no_function(start, "mount")
                }));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * 2 * BLOCKS.len());
}
