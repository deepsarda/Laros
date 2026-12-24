//! `effect () => { … }`, as React's `useEffect` takes its code: `EffectDecl = "effect" Block [
//! "cleanup" Block ]` (Language specification → Declarations → Values), so an effect has no lambda.
//! "There's no `mount { … }`: code that runs once in the browser and keeps nothing is an `effect`"
//! (the same, under ref, mount and effect, rule 3), so the same lambda after `mount` gets an `effect`
//! too. Each is one error, and its block is read.

use laros_diagnostics::Code;

use crate::around::{advises, assert_none, differs};
use crate::{Entry, diag};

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

/// What stands between the word and the block.
const LAMBDAS: [&str; 3] = [" () => ", " ()=>", " () =>\n    "];

#[test]
fn a_lambda_after_effect_or_mount_is_one_error_that_writes_an_effect() {
    let words = ["effect", "mount"];
    let mut wrong = Vec::new();
    for place in PLACES {
        for word in words {
            for lambda in LAMBDAS {
                for block in BLOCKS {
                    let written = format!("{word}{lambda}{block}");
                    let right = format!("effect {block}");
                    wrong.extend(advises(place, &written, &right, &["effect { … }"]));
                }
            }
        }
    }
    let all = PLACES.len() * words.len() * LAMBDAS.len() * BLOCKS.len();
    assert_none(&wrong, all);
}

/// Behind an `effect` or a `mount`, on its line or below it, the `cleanup` belongs to it. An `effect`
/// in its place would be a second statement on the line, or run what cleans up straight away.
#[test]
fn a_lambda_after_the_cleanup_of_an_effect_or_a_mount_is_one_error_that_writes_its_block() {
    let owners = ["effect { a() }", "mount Chart c = Chart(e)"];
    let mut wrong = Vec::new();
    for (entry, text) in PLACES {
        for owner in owners {
            for before in [" ", "\n  "] {
                let text = text.replace('§', &format!("{owner}{before}§"));
                for block in BLOCKS {
                    let written = format!("cleanup () => {block}");
                    let right = format!("cleanup {block}");
                    let advices = ["cleanup { … }"];
                    wrong.extend(advises((entry, &text), &written, &right, &advices));
                }
            }
        }
    }
    let all = PLACES.len() * owners.len() * 2 * BLOCKS.len();
    assert_none(&wrong, all);
}

/// "`cleanup` belongs to the `effect` or the `mount` right before it" (Declarations → ref, mount and
/// effect). With neither above it there's nothing to clean up, and the block alone would be an error
/// too, so it's told what it is without the lambda.
#[test]
fn a_lambda_after_a_cleanup_with_nothing_above_it_is_one_error_that_never_writes_its_block() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for lambda in LAMBDAS {
            for block in BLOCKS {
                let written = format!("cleanup{lambda}{block}");
                let valid = format!("effect {block}");
                wrong.extend(differs(place, &written, &valid, |start| {
                    diag(
                        Code::S077,
                        start..start + "cleanup".len(),
                        "cleanup",
                        "`cleanup` can't start a statement",
                        "Remove it, or complete the statement it belongs to.",
                    )
                }));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * LAMBDAS.len() * BLOCKS.len());
}

/// The `cleanup` of a `mount { … }` is the one of the `effect` that the advice writes, so it's no
/// mistake of its own.
#[test]
fn a_mount_with_a_block_and_a_cleanup_is_one_error_that_writes_an_effect() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for before in [" ", "\n  "] {
            for block in BLOCKS {
                let parts = format!("{block}{before}cleanup {{ c() }}");
                let (written, right) = (format!("mount {parts}"), format!("effect {parts}"));
                wrong.extend(differs(place, &written, &right, |start| {
                    diag(
                        Code::S159,
                        start..start + "mount".len(),
                        "mount",
                        "Laros has no `mount { … }`",
                        "Write `effect { … }` instead.",
                    )
                }));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * 2 * BLOCKS.len());
}
