//! "Its advice is what works in Laros" (Language specification → Declarations → Scope): what an
//! error says to write, written there, leaves a program with no error at all. So each line here is a
//! mistake, the code its advice shows, and the same place with that advice followed.

use crate::compare;

/// A mistake in a place, and what its one error says to write.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Advised<'a> {
    /// The file's path, and its text with `§` for the mistake.
    pub(crate) place: (&'a str, &'a str),
    pub(crate) written: &'a str,
    /// The code that the error's advice shows.
    pub(crate) advice: &'a str,
    /// What stands in the mistake's place once the advice is followed.
    pub(crate) followed: &'a str,
}

/// What's wrong with `row`, if anything: its mistake isn't one error, that error's advice doesn't
/// show the code, or the program still has an error once it's followed.
fn wrong_with(row: &Advised<'_>) -> Option<String> {
    let (path, text) = row.place;
    let errors_of = |filled: &str| {
        let (found, _) = compare(&[(path, &text.replace('§', filled))], &[]);
        found
    };
    let found = errors_of(row.written);
    let shows = match &found[..] {
        [(_, _, said)] => said
            .split_once('\n')
            .is_some_and(|(_, advice)| shows(advice, row.advice)),
        _ => false,
    };
    let left = errors_of(row.followed);
    (!shows || !left.is_empty()).then(|| {
        format!(
            "{path}: {}\n  its advice isn't {:?}: {found:?}\n  followed, it has {left:?}",
            row.written, row.advice
        )
    })
}

/// Whether `advice` shows the whole of `code`: `mut number a = 1` doesn't show `number a = 1`, which
/// is another declaration.
fn shows(advice: &str, code: &str) -> bool {
    advice.match_indices(code).any(|(at, _)| {
        ["`", "like ", ": ", "=> ", "Write "]
            .iter()
            .any(|b| advice[..at].ends_with(b))
    })
}

/// Asserts that each of `rows` is one error, that its advice shows the code the row says, and that
/// the program has no error at all once it's followed. It lists every row that isn't so.
#[track_caller]
pub(crate) fn assert_advice_works(rows: &[Advised<'_>]) {
    let wrong: Vec<String> = rows.iter().filter_map(wrong_with).collect();
    assert!(
        wrong.is_empty(),
        "{} of {}:\n{}",
        wrong.len(),
        rows.len(),
        wrong.join("\n\n")
    );
}

/// The rows of one `place`: what's written, the code of the advice, and what's written then.
fn rows<'a>(place: (&'a str, &'a str), of: &[[&'a str; 3]]) -> Vec<Advised<'a>> {
    of.iter()
        .map(|&[written, advice, followed]| Advised {
            place,
            written,
            advice,
            followed,
        })
        .collect()
}

const LR: &str = "lib/a.lr";
const COMPONENT: &str = "components/a.component.lr";

/// "A `@{ }` block holds constants and then its value" (Markup → Inserting values), so a declaration with
/// its value after it may stay there.
#[test]
fn a_declaration_in_an_insertion() {
    let place = (COMPONENT, "component A() {\n  §\n}\n");
    let stays = "<p>@{number a = 1; a + 1}</p>";
    assert_advice_works(&rows(
        place,
        &[
            ["<p>@{a: number = 1; a + 1}</p>", "number a", stays],
            ["<p>@{a := 1; a + 1}</p>", "number total = 0", stays],
        ],
    ));
}

#[test]
fn a_colon_equals_that_gives_a_value() {
    let in_a_function = (
        LR,
        concat!(
            "record R { number b }\n",
            "function void each(() => void run) { run() }\n",
            "function void f() {\n",
            "  mut number n = 0\n",
            "  mut R a = R { b: n }\n",
            "  mut List<number> l = [1]\n",
            "  §\n",
            "  log.info(n, a.b, l)\n",
            "}\n",
        ),
    );
    let in_a_file = (
        COMPONENT,
        "import { app } from \"some-package\"\n§\ncomponent A() { <p>a</p> }\n",
    );
    let in_config = (
        "app.config.lr",
        "config {\n  §\n  coordination: Memory\n}\n",
    );
    let all = [
        rows(
            in_a_function,
            &[
                ["a.b := 1", "=", "a.b = 1"],
                ["l[0] := 1", "=", "l[0] = 1"],
                ["each(() => n := 1)", "=", "each(() => n = 1)"],
                ["each(() => a.b := 1)", "=", "each(() => a.b = 1)"],
                ["x := 1", "number total = 0", "number x = 1"],
                ["mut number x := 1", "=", "mut number x = 1"],
            ],
        ),
        rows(
            in_a_file,
            &[["app.title := \"x\"", "=", "app.title = \"x\""]],
        ),
        rows(
            in_config,
            &[[
                "target := Vercel(plan: Pro)",
                ":",
                "target: Vercel(plan: Pro)",
            ]],
        ),
    ];
    assert_advice_works(&all.concat());
}
