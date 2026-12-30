//! What stands behind the `=>` of a `mock` (Language specification → Statements in a test, rule 6): "A mock's value
//! has the function's return type, or, for an exposed function, is one of its states."

use laros_diagnostics::Code;
use laros_diagnostics::messages::T010;

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

const IN_A_TEST: InProject<'_> = InProject {
    path: "cards.test.lr",
    item: "cards",
    before: "\
import { Card, CardError, Progress, listCards, getCard, ask, importCards } from \"./cards.server\"
test \"cards\" {
  Card milk = Card { id: \"1\", title: \"Milk\" }",
    after: "}",
    beside: &[
        (
            "cards.server.lr",
            "\
record Card { string id; string title }
union CardError = NoSuchCard | Locked(string by)
record Progress { number done = 0 }
@public
expose function List<Card> listCards() { return db.cards.all() }
@public
expose function Result<Card, CardError> getCard(string id) { return Ok(db.cards.byId(id).orError(NoSuchCard)?) }
@public
expose function Stream<string, CardError> ask(string question) { send(\"Yes\") }
@public
expose function Result<number, CardError> importCards(string csv) reports Progress { return Ok(1) }
",
        ),
        (
            "db/cards.lr",
            "\
import { Card } from \"~/cards.server\"
@reads()
function List<Card> all() { return [] }
@reads()
function Card? byId(string id) { return null }
",
        ),
    ],
    // What a `mock` replaces is named there, and is no value.
    without_a_type: &[
        "db",
        "db.cards",
        "listCards",
        "getCard",
        "ask",
        "importCards",
        "db.cards.all",
        "db.cards.byId",
    ],
};

/// What the first line of the test has.
const MILK: [&str; 3] = [
    "\"1\": string",
    "\"Milk\": string",
    "Card { id: \"1\", title: \"Milk\" }: Card",
];

fn assert_types(rows: &[(&str, &[&str])]) {
    let with_milk: Vec<(&str, Vec<&str>)> = rows
        .iter()
        .map(|(row, types)| (*row, [&MILK[..], types].concat()))
        .collect();
    let rows: Vec<(&str, &[&str])> = with_milk
        .iter()
        .map(|(row, types)| (*row, types.as_slice()))
        .collect();
    IN_A_TEST.assert_types(&rows);
}

fn mismatch(expected: &str, found: &str) -> Says {
    T010::Mismatch { found, expected }.into()
}

#[test]
fn a_database_function_gives_a_value_of_its_type() {
    assert_types(&[
        (
            "mock db.cards.all => [milk]",
            &["milk: Card", "[milk]: List<Card>"],
        ),
        ("mock db.cards.all => []", &["[]: List<Card>"]),
        ("mock db.cards.byId => milk", &["milk: Card"]),
        ("mock db.cards.byId => null", &["null: Card?"]),
    ]);
    IN_A_TEST.assert_mistakes(vec![
        (
            "mock db.cards.all => «milk»",
            mismatch("List<Card>", "Card"),
            "mock db.cards.all => [milk]",
        ),
        (
            "mock db.cards.all => «null»",
            mismatch("List<Card>", "null"),
            "mock db.cards.all => []",
        ),
        (
            "mock db.cards.byId => «\"1\"»",
            mismatch("Card?", "string"),
            "mock db.cards.byId => milk",
        ),
        // The states are those of an exposed function.
        (
            "mock db.cards.all => «Done([milk])»",
            Says::Something(Code::T010),
            "mock listCards => Done([milk])",
        ),
    ]);
}

#[test]
fn an_exposed_function_gives_a_value_of_its_type_or_one_of_its_states() {
    assert_types(&[
        (
            "mock listCards => Done([milk])",
            &[
                "milk: Card",
                "[milk]: List<Card>",
                "Done([milk]): Async<List<Card>>",
            ],
        ),
        (
            "mock listCards => [milk]",
            &["milk: Card", "[milk]: List<Card>"],
        ),
        (
            "mock listCards => Done([], freshness: Stale(Offline))",
            &[
                "[]: List<Card>",
                "Offline: WaitReason",
                "Stale(Offline): Freshness",
                "Done([], freshness: Stale(Offline)): Async<List<Card>>",
            ],
        ),
        ("mock listCards => Pending", &["Pending: Async<List<Card>>"]),
        (
            "mock listCards => Pending(why: Offline, slow: true)",
            &[
                "Offline: WaitReason",
                "true: boolean",
                "Pending(why: Offline, slow: true): Async<List<Card>>",
            ],
        ),
        (
            "mock listCards => Failed(GaveUp(Unavailable), attempt: 3)",
            &[
                "Unavailable: GiveUp",
                "GaveUp(Unavailable): RequestError<never>",
                "3: number",
                "Failed(GaveUp(Unavailable), attempt: 3): Async<List<Card>>",
            ],
        ),
    ]);
    IN_A_TEST.assert_mistakes(vec![
        (
            "mock listCards => Done(«milk»)",
            mismatch("List<Card>", "Card"),
            "mock listCards => Done([milk])",
        ),
        (
            "mock listCards => «milk»",
            mismatch("List<Card>", "Card"),
            "mock listCards => [milk]",
        ),
        (
            "mock listCards => Failed(GaveUp(Unavailable), attempt: «\"3\"»)",
            mismatch("number", "string"),
            "mock listCards => Failed(GaveUp(Unavailable), attempt: 3)",
        ),
    ]);
}

/// "A `Result` shows as `Done(x)` for `Ok(x)` and `Failed(App(e))` for `Err(e)`, as it does after a real call."
#[test]
fn a_function_that_gives_a_result_shows_its_value_or_its_error() {
    assert_types(&[
        (
            "mock getCard => Done(milk)",
            &["milk: Card", "Done(milk): Async<Card, CardError>"],
        ),
        (
            "mock getCard => Failed(App(NoSuchCard))",
            &[
                "NoSuchCard: CardError",
                "App(NoSuchCard): RequestError<CardError>",
                "Failed(App(NoSuchCard)): Async<Card, CardError>",
            ],
        ),
        (
            "mock getCard => Ok(milk)",
            &["milk: Card", "Ok(milk): Result<Card, CardError>"],
        ),
        (
            "mock getCard => Err(Locked(\"Asha\"))",
            &[
                "\"Asha\": string",
                "Locked(\"Asha\"): CardError",
                "Err(Locked(\"Asha\")): Result<Card, CardError>",
            ],
        ),
    ]);
    IN_A_TEST.assert_mistakes(vec![
        (
            "mock getCard => Done(«Ok(milk)»)",
            Says::Something(Code::T010),
            "mock getCard => Done(milk)",
        ),
        (
            "mock getCard => Done(«null»)",
            mismatch("Card", "null"),
            "mock getCard => Failed(App(NoSuchCard))",
        ),
        (
            "mock getCard => «milk»",
            mismatch("Result<Card, CardError>", "Card"),
            "mock getCard => Ok(milk)",
        ),
        (
            "mock getCard => Err(«\"locked\"»)",
            mismatch("CardError", "string"),
            "mock getCard => Err(NoSuchCard)",
        ),
    ]);
}

/// Of a stream, "`Done` holds them all" and `partial` "the chunks so far"; of a function that `reports`, `partial` is
/// the latest progress.
#[test]
fn a_function_that_sends_chunks_or_progress_shows_them() {
    assert_types(&[
        (
            "mock ask => Done([\"Yes\", \"and\"])",
            &[
                "\"Yes\": string",
                "\"and\": string",
                "[\"Yes\", \"and\"]: List<string>",
                "Done([\"Yes\", \"and\"]): Stream<string, CardError>",
            ],
        ),
        (
            "mock ask => Pending(partial: [\"Yes\"])",
            &[
                "\"Yes\": string",
                "[\"Yes\"]: List<string>",
                "Pending(partial: [\"Yes\"]): Stream<string, CardError>",
            ],
        ),
        (
            "mock importCards => Pending(partial: Progress { done: 3 })",
            &[
                "3: number",
                "Progress { done: 3 }: Progress",
                "Pending(partial: Progress { done: 3 }): Async<number, CardError, Progress>",
            ],
        ),
    ]);
    IN_A_TEST.assert_mistakes(vec![
        (
            "mock ask => Done(«\"Yes\"»)",
            mismatch("List<string>", "string"),
            "mock ask => Done([\"Yes\"])",
        ),
        (
            "mock importCards => Pending(partial: «3»)",
            mismatch("Progress?", "number"),
            "mock importCards => Pending(partial: Progress { done: 3 })",
        ),
    ]);
}
