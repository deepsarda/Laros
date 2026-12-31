//! What a function does beside giving a value, as its callers know it: it saves something, starts a session, sets a cookie,
//! or reaches something outside (Compiler → 13. The fact engine → Does, "Seeds, op by op").

use laros_db::LarosDb;

use crate::summaries::{checked, summary_of};

const CONFIG: (&str, &str) = (
    "app.config.lr",
    "\
config {
  destinations { rates: Destination { url: \"https://api.rates.example\" } }
}
",
);

const IDENTITY: (&str, &str) = (
    "identity.server.lr",
    "\
newtype UserId(string)
record SessionData { UserId userId }
record Viewer { UserId userId }
@maxAge(30d)
session SessionData
@identity(user: userId)
function Viewer? currentViewer(SessionData data) { return Viewer { userId: data.userId } }
",
);

const NOTES: (&str, &str) = (
    "db/notes.lr",
    "\
import { UserId } from \"~/identity.server\"
tag Notes
@reads(Notes) function List<string> all() { return [] }
@writes(Notes) function void add(string text, string key = \"\") { return }
@writes(Notes) function void addAll(List<string> texts) { log.info(\"Saved\", count: texts.length) }
@writes(Notes) function void tell(Owned<UserId> owner) { return }
",
);

/// The three lines of `name` that say what it does: all of it, what it does in its own request, and what the code around a
/// call of it has to allow.
fn does(db: &LarosDb, file: &str, name: &str) -> [String; 3] {
    let lines = summary_of(db, file, name);
    ["does.ops", "does.in_request", "does.ctx_ops"].map(|fact| {
        let line = lines.iter().find(|line| line.0 == fact);
        line.expect("a line of the summary").1.clone()
    })
}

/// Checks that each function of `file` does what's beside it, all in its own request, and that no caller has to allow any
/// of it.
fn check(db: &LarosDb, file: &str, functions: &[(&str, &str)]) {
    for &(name, wanted) in functions {
        assert_eq!(does(db, file, name), [wanted, wanted, "none"], "{name}");
    }
}

/// "What makes a function a write is read off `ops`: a `Write`, a `Session` change or a `Cookie`."
#[test]
fn a_function_that_starts_a_session_or_sets_a_cookie_is_known_by_it_and_so_is_its_caller() {
    let file = "lib/visits.server.lr";
    let text = "\
import { SessionData, UserId } from \"~/identity.server\"
union Currency = Euro | Dollar
@keepAtSignOut @maxAge(365d)
cookie Currency currency
@keepAtSignOut @maxAge(365d)
cookie Currency second

function void signIn() { session.start(SessionData { userId: UserId(random.uuid()) }) }
function void renew(UserId user) { session.update(SessionData { userId: user }) }
function void signOut() { session.clear() }
function void choose(Currency shown) { currency.set(shown) }
function void forget() { second.clear() }
function void begin(Currency shown) {
  signIn()
  choose(shown)
}
function boolean isEuro(Currency shown) { return shown is Euro }
";
    let db = checked(&[CONFIG, IDENTITY, (file, text)]);
    let functions = [
        ("signIn", "Session(Start)"),
        ("renew", "Session(Update)"),
        ("signOut", "Session(Clear)"),
        ("choose", "Cookie(currency)"),
        ("forget", "Cookie(second)"),
        ("begin", "Session(Start), Cookie(currency)"),
        ("isEuro", "none"),
    ];
    check(&db, file, &functions);
}

/// "A call of a `db/` function, from its `@reads` or `@writes`", and `Outside` "in a `db/` file … never seeded".
#[test]
fn a_function_of_db_does_what_is_written_in_front_of_it_and_its_log_line_says_nothing_more() {
    let file = "lib/notes.server.lr";
    let text = "\
function List<string> read() { return db.notes.all()? }
function void save(string text) { db.notes.add(text)? }
function void saveAll(List<string> texts) { db.notes.addAll(texts)? }
function void saveOnce(string text) { db.notes.add(text, key: Idempotency.key)? }
function void note() { log.info(\"Here\") }
";
    let db = checked(&[CONFIG, IDENTITY, NOTES, (file, text)]);
    let functions = [
        ("read", "Read(Notes, [])"),
        ("save", "Write(Notes, [])"),
        ("saveAll", "Write(Notes, [])"),
        ("saveOnce", "Write(Notes, []), IdempotencyKey"),
        ("note", "Outside"),
    ];
    check(&db, file, &functions);
}

/// "An `http` call … from the enclosing function's own `@reads` or `@writes`: each a destination's tag, with no terms."
#[test]
fn a_call_of_a_service_reads_or_writes_what_the_function_around_it_says() {
    let file = "rates.server.lr";
    let text = "\
@public @reads(rates)
expose function Result<string, HttpError> latest() {
  return Ok(http.get<string>(\"https://api.rates.example/latest\")?)
}
@public @reads()
expose function Result<string, HttpError> anything() {
  return Ok(http.get<string>(\"https://api.rates.example/any\")?)
}
@public @writes(rates)
expose function Result<string, HttpError> order(string text) {
  return Ok(http.post<string>(\"https://api.rates.example/order\", body: text)?)
}
";
    let db = checked(&[CONFIG, (file, text)]);
    let functions = [
        ("latest", "Read(rates, []), Waits"),
        ("anything", "Read(no tag, []), Waits"),
        ("order", "Write(rates, []), Waits"),
    ];
    check(&db, file, &functions);
}

/// The root of a function marked `@rateLimit` has `RateLimit`, and with `by: Ip` also `CountsByAddress`.
#[test]
fn a_limit_a_report_a_metric_and_a_message_are_known_by_what_they_are() {
    let file = "lib/work.server.lr";
    let text = "\
import { Viewer } from \"~/identity.server\"
record Progress { number done = 0 }
record Labels { boolean large }
metric Counter<Labels> orders

@public expose function void work() reports Progress { report(Progress { done: 1 }) }
@public expose function Stream<string> talk() { send(\"Yes\") }
@public @rateLimit(5 per 1m, by: Ip) expose function void byAddress() { return }
@rateLimit(5 per 1m, by: Viewer) expose function void byViewer() requires Viewer { return }
function void count() { orders.add(Labels { large: true }) }
";
    let db = checked(&[CONFIG, IDENTITY, (file, text)]);
    let functions = [
        ("work", "Reports(Progress)"),
        ("talk", "Outside"),
        ("byAddress", "RateLimit, CountsByAddress"),
        ("byViewer", "RateLimit"),
        ("count", "Outside"),
    ];
    check(&db, file, &functions);
}

/// "What an `after response` block does is in its function's `ops`, and never in its `in_request`": a save in there makes
/// the function a write, for a caller too, and the check of an `asOwner` reads `in_request`.
#[test]
fn what_an_after_response_block_does_is_known_but_is_not_done_in_the_functions_own_request() {
    let file = "lib/replies.server.lr";
    let text = "\
import { UserId } from \"~/identity.server\"
function void tell(UserId author) { db.notes.tell(author.asOwner(\"they get a reply\"))? }
function void tellToo(UserId author) { tell(author)? }
function void tellLater(UserId author) {
  after response { tell(author)? }
}
function void tellLaterToo(UserId author) { tellLater(author) }
function void addAndTellLater(UserId author) {
  db.notes.add(\"b\")?
  after response { tell(author)? }
}
";
    let db = checked(&[CONFIG, IDENTITY, NOTES, (file, text)]);
    let tells = "Write(Notes, []), AsOwner";
    check(&db, file, &[("tell", tells), ("tellToo", tells)]);
    let later = [
        ("tellLater", tells, "none"),
        ("tellLaterToo", tells, "none"),
        ("addAndTellLater", tells, "Write(Notes, [])"),
    ];
    for (name, ops, in_request) in later {
        assert_eq!(does(&db, file, name), [ops, in_request, "none"], "{name}");
    }
}

/// "The callee's `ops`, less the six of step 4, into `ops` only, never `in_request`" (The carry rule: a summary across a
/// call, "What crosses a call of an exposed function"). A page starts its reads in requests of their own.
#[test]
fn a_page_that_shows_a_read_has_what_the_read_does_but_not_in_its_own_request() {
    let server = "\
@public expose function List<string> listNotes() {
  log.info(\"Read\")
  return db.notes.all()?
}
expose function number many() { return listNotes().length? }
";
    let server = server.replace("expose function number", "@public expose function number");
    let page = "\
import { listNotes } from \"./notes.server\"
page Home() {
  derived List<string> notes = await listNotes()
  <p>@{notes.length}</p>
}
";
    let db = checked(&[
        CONFIG,
        IDENTITY,
        NOTES,
        ("routes/notes.server.lr", &server),
        ("routes/page.lr", page),
    ]);
    let functions = [
        ("listNotes", "Read(Notes, []), Outside"),
        ("many", "Read(Notes, []), Waits, Outside"),
    ];
    check(&db, "routes/notes.server.lr", &functions);
    assert_eq!(
        does(&db, "routes/page.lr", "Home"),
        ["Read(Notes, []), StartRead, Outside", "StartRead", "none"]
    );
}
