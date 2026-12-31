//! An error about something that a function does, far below the call that isn't allowed: the way from the code that does
//! it back to that call stands under it, one line for each step (Compiler → 12. Diagnostics → Chains; 13. The fact engine
//! → What the engine hands the error step).

use std::fmt::Write;
use std::thread;

use laros_db::{LarosDb, placed_diagnostics};
use laros_diagnostics::{CommandKind, PlacedDiagnostic, render_terminal};

use crate::routes::project;

const SHOWN: &str = "ui/it.component.lr";
const WAITS: &str = "lib/wait.lr";

fn errors(db: &LarosDb) -> Vec<PlacedDiagnostic> {
    placed_diagnostics(db, CommandKind::Check).to_vec()
}

/// Each error with its place and its first line, and a line for each step of its way.
fn told(files: &[(&str, &str)]) -> String {
    let mut out = String::new();
    for error in errors(&project(files)) {
        let file = error.file.as_ref().expect("a file");
        let line = error.range.expect("a place").line;
        writeln!(
            out,
            "{} {file}:{line} {}",
            error.code.as_str(),
            error.message
        )
        .expect("text");
        for step in &error.chain {
            let place = format!("{}:{}", step.file, step.line);
            writeln!(out, "  {} {} {place}", step.text, step.note).expect("text");
        }
    }
    out
}

const TWICE: &str = "\
function void later() {
  sleep(1s)
}
function void twice() {
  later()
  later()
}
";

#[test]
fn the_way_of_an_error_stands_between_its_line_and_its_help() {
    let shown = "\
import { twice } from \"~/lib/wait\"
component It() {
  <button on:click=@{() => twice()}>Go</button>
}
";
    let printed = "\
error[E003]: A handler can't wait, but this one calls `twice`, which calls `sleep` (ui/it.component.lr:3).
           3 |   <button on:click=@{() => twice()}>Go</button>
             |                            ^^^^^^^
               sleep(1s)     in `later` (lib/wait.lr:2)
                 → later()   in `twice` (lib/wait.lr:5)
                 → twice()   in `It` (ui/it.component.lr:3)
             - To do something later, use a timer, for example: `after(3s) { shown = false }`.
             - To wait for something, put it in an action, for example:
               `Action<Upload, string, JsError> read = action((Upload file) => file.text())`.
1 error
Read more: laros explain E003
";
    let db = project(&[(WAITS, TWICE), (SHOWN, shown)]);
    assert_eq!(render_terminal(&errors(&db)), printed);
}

#[track_caller]
pub(crate) fn check(files: &[(&str, &str)], wanted: &str) {
    assert_eq!(told(files), wanted);
}

/// A timer only starts there, so the handler doesn't wait.
#[test]
fn code_that_waits_right_where_it_may_not_has_no_way() {
    let text = "\
component It() {
  mut boolean shown = true
  <button on:click=@{() => { after(1s) { shown = false } }}>Later</button>
  <button on:click=@{() => { sleep(1s) }}>Now</button>
  if (shown) { <p>Tea</p> }
}
";
    check(
        &[(SHOWN, text)],
        "E003 ui/it.component.lr:4 A handler can't wait, but this one calls `sleep`, which takes time\n",
    );
}

/// The design's own mistake: "One mistake, one message", though `clear` assigns twice.
#[test]
fn a_function_with_two_assignments_is_one_error_that_leads_to_the_first() {
    let text = "\
component It() {
  mut string title = \"\"
  mut number picked = 0
  function void clear() {
    title = \"\"
    picked = 0
  }
  effect { clear() }
  <input field=@{title} aria-label=\"New todo\" />
  <p>@{picked}</p>
}
";
    check(
        &[(SHOWN, text)],
        "\
E001 ui/it.component.lr:8 An `effect` can't change state, but this one calls `clear`, which assigns `title`
  title = \"\" in `clear` ui/it.component.lr:5
  clear() in `It` ui/it.component.lr:8
",
    );
}

/// The function promises to change nothing, so the error stands at its name, and not at a call.
#[test]
fn an_error_at_the_name_of_a_function_has_the_way_to_what_it_may_not_do() {
    let route = "\
import { Viewer } from \"~/lib/identity.server\"
@get
expose function void openMessage(string id) requires Viewer { markRead(id)? }
function void markRead(string id) { db.messages.setRead(id)? }
";
    let identity = "\
newtype UserId(string)
@maxAge(8h) session Session
record Session { UserId userId }
record Viewer { UserId userId }
@identity(user: userId)
function Viewer? viewer(Session data) { return Viewer { userId: data.userId } }
";
    let messages = "\
tag Messages
@writes(Messages)
function void setRead(string id) { log.info(\"read\", message: id) }
";
    let files = [
        ("routes/api/inbox/route.server.lr", route),
        ("lib/identity.server.lr", identity),
        ("db/messages.lr", messages),
    ];
    check(
        &files,
        "\
E006 routes/api/inbox/route.server.lr:3 `openMessage` answers a `GET` and gets `Viewer` from a cookie, but it calls \
`markRead`, which writes `Messages`
  db.messages.setRead(id) in `markRead` routes/api/inbox/route.server.lr:4
  markRead(id) in `openMessage` routes/api/inbox/route.server.lr:3
",
    );
}

/// Each call that isn't allowed is an error of its own, and all of them go the way that's written first.
#[test]
fn of_several_ways_the_one_written_first_is_shown() {
    let waits = "\
function void quiet() { log.info(\"Quiet\") }
function void first() { sleep(1s) }
function void both() {
  quiet()
  first()
  sleep(2s)
}
function void other() {
  sleep(2s)
  first()
}
";
    let shown = "\
import { both, other, quiet } from \"~/lib/wait\"
component It() {
  <button on:click=@{() => both()}>Go</button>
  <button on:click=@{() => {
    quiet()
    other()
    both()
  }}>Go</button>
}
";
    check(
        &[(WAITS, waits), (SHOWN, shown)],
        "\
E003 ui/it.component.lr:3 A handler can't wait, but this one calls `both`, which calls `sleep`
  sleep(1s) in `first` lib/wait.lr:2
  first() in `both` lib/wait.lr:5
  both() in `It` ui/it.component.lr:3
E003 ui/it.component.lr:6 A handler can't wait, but this one calls `other`, which calls `sleep`
  sleep(2s) in `other` lib/wait.lr:9
  other() in `It` ui/it.component.lr:6
E003 ui/it.component.lr:7 A handler can't wait, but this one calls `both`, which calls `sleep`
  sleep(1s) in `first` lib/wait.lr:2
  first() in `both` lib/wait.lr:5
  both() in `It` ui/it.component.lr:7
",
    );
}

/// "Never stepping onto a node twice", so the way out of a ring is found, and it ends.
#[test]
fn functions_that_call_each_other_have_a_way_that_ends() {
    let waits = "\
function void again(number n) {
  if (n > 0) { again(n - 1) }
  sleep(1s)
}
function void here(number n) {
  if (n > 0) { there(n - 1) }
}
function void there(number n) {
  here(n)
  sleep(1s)
}
";
    let shown = "\
import { again, here } from \"~/lib/wait\"
component It() {
  <button on:click=@{() => again(2)}>Go</button>
  <button on:click=@{() => here(2)}>Go</button>
}
";
    check(
        &[(WAITS, waits), (SHOWN, shown)],
        "\
E003 ui/it.component.lr:3 A handler can't wait, but this one calls `again`, which calls `sleep`
  sleep(1s) in `again` lib/wait.lr:3
  again(n - 1) in `again` lib/wait.lr:2
  again(2) in `It` ui/it.component.lr:3
E003 ui/it.component.lr:4 A handler can't wait, but this one calls `here`, which calls `sleep`
  sleep(1s) in `there` lib/wait.lr:10
  there(n - 1) in `here` lib/wait.lr:6
  here(2) in `It` ui/it.component.lr:4
",
    );
}

/// What a server and a worker do in there is allowed, so the way ends where they're called.
#[test]
fn a_way_ends_at_the_call_of_a_server_and_of_a_worker() {
    let teas = "\
function List<string> read() {
  sleep(1s)
  return []
}
@public
expose function List<string> listTeas() { return read() }
";
    let worker = "\
export function number most(number n) { return cut(n) }
function number cut(number n) { return n }
";
    let calls = "\
import { listTeas } from \"~/shop/teas.server\"
import { most } from \"~/lib/most.worker\"
function List<string> all() { return listTeas()? }
function number best(number n) { return most(n) }
";
    let shown = "\
import { all, best } from \"~/lib/teas\"
component It() {
  mut number count = 0
  <button on:click=@{() => count = all().length}>@{count}</button>
  <button on:click=@{() => count = best(2)}>@{count}</button>
}
";
    let files = [
        ("shop/teas.server.lr", teas),
        ("lib/most.worker.lr", worker),
        ("lib/teas.lr", calls),
        (SHOWN, shown),
    ];
    check(
        &files,
        "\
E003 ui/it.component.lr:4 A handler can't wait, but this one calls `all`, which calls the server function `listTeas`
  listTeas() in `all` lib/teas.lr:3
  all() in `It` ui/it.component.lr:4
E003 ui/it.component.lr:5 A handler can't wait, but this one calls `best`, which calls `most`
  most(n) in `best` lib/teas.lr:4
  best(2) in `It` ui/it.component.lr:5
",
    );
}

#[test]
fn a_function_that_is_the_handler_itself_is_the_last_line_of_the_way() {
    let shown = "\
import { twice } from \"~/lib/wait\"
component It() {
  function void start() { twice() }
  <button on:click=@{start}>Go</button>
  <button on:click=@{twice}>Go</button>
}
";
    check(
        &[(WAITS, TWICE), (SHOWN, shown)],
        "\
E003 ui/it.component.lr:4 A handler can't wait, but this one calls `start`, which calls `sleep`
  sleep(1s) in `later` lib/wait.lr:2
  later() in `twice` lib/wait.lr:5
  twice() in `start` ui/it.component.lr:3
  start in `It` ui/it.component.lr:4
E003 ui/it.component.lr:5 A handler can't wait, but this one calls `twice`, which calls `sleep`
  sleep(1s) in `later` lib/wait.lr:2
  later() in `twice` lib/wait.lr:5
  twice in `It` ui/it.component.lr:5
",
    );
}

const IDENTITY: &str = "\
newtype UserId(string)
@maxAge(8h) session Session
record Session { UserId userId }
record Viewer { UserId userId }
@identity(user: userId)
function Viewer? viewer(Session data) { return Viewer { userId: data.userId } }
";
const ROLES: &str = "\
import { Viewer, UserId } from \"~/lib/identity.server\"
record Admin { UserId userId }
@provides
function Result<Admin, Denial> admin() requires Viewer {
  return Ok(Admin { userId: Viewer.userId })
}
";
const ORDERS: &str = "\
import { Viewer } from \"~/lib/identity.server\"
import { Admin } from \"~/lib/roles.server\"
expose function string myOrder() requires Viewer { return \"Tea for @{Viewer.userId}\" }
expose function string anyOrder() requires Admin { return \"Tea, says @{Admin.userId}\" }
expose function string twoOrders() requires Viewer, Admin { return \"Tea for @{Viewer.userId}, says @{Admin.userId}\" }
@public @rateLimit(5 per 1m, by: Ip)
expose function void refresh() { log.info(\"Fresh\") }
";
/// Functions of a shared file, which a server and a browser may run.
const TEXTS: &str = "\
import { myOrder, anyOrder, refresh } from \"~/lib/orders.server\"
function string mine() { return myOrder()? }
function string both() { return \"@{mine()?} @{anyOrder()?}\" }
function void refreshAll() { refresh()? }
";

#[track_caller]
fn check_calls_of_texts(overview: &str, wanted: &str) {
    let files = [
        ("lib/identity.server.lr", IDENTITY),
        ("lib/roles.server.lr", ROLES),
        ("lib/orders.server.lr", ORDERS),
        ("lib/texts.lr", TEXTS),
        ("lib/overview.server.lr", overview),
    ];
    check(&files, wanted);
}

/// The way stops at the function that `requires` the value. A test for it, and a clause that comes with it, cover the call.
#[test]
fn a_call_without_a_viewer_leads_through_a_shared_file_to_the_function_that_requires_one() {
    let overview = "\
import { Viewer } from \"~/lib/identity.server\"
import { Admin } from \"~/lib/roles.server\"
import { myOrder } from \"~/lib/orders.server\"
import { mine, both } from \"~/lib/texts\"
@public
expose function string rightAtIt() { return myOrder() }
@public
expose function string overview() { return mine()? }
@public
expose function string tested() uses Viewer? {
  if (Viewer == null) { return \"\" }
  return mine()?
}
@public
expose function string testedForAll() uses Admin? { return if (Admin != null) both()? else \"\" }
expose function string forAll() requires Admin { return both()? }
";
    check_calls_of_texts(
        overview,
        "\
A001 lib/overview.server.lr:6 `myOrder` requires `Viewer`, and `rightAtIt` is `@public`, so it also runs for callers without one
A001 lib/overview.server.lr:8 `myOrder` requires `Viewer`, and `overview` is `@public`, so it also runs for callers without one
  myOrder() in `mine` lib/texts.lr:2
  mine() in `overview` lib/overview.server.lr:8
",
    );
}

/// The check goes on "for each provider the callee requires" (Compiler → 13. The fact engine → Needs, and what covers a
/// call), so a `Viewer` doesn't cover the `Admin` that the same call needs too.
#[test]
fn a_test_for_one_value_leaves_the_error_about_another_that_the_same_call_needs() {
    let overview = "\
import { Viewer } from \"~/lib/identity.server\"
import { twoOrders } from \"~/lib/orders.server\"
import { both } from \"~/lib/texts\"
@public
expose function string rightAtIt() uses Viewer? { return if (Viewer != null) twoOrders() else \"\" }
@public
expose function string overview() uses Viewer? { return if (Viewer != null) both()? else \"\" }
";
    check_calls_of_texts(
        overview,
        "\
A001 lib/overview.server.lr:5 `twoOrders` requires `Admin`, and `rightAtIt` is `@public`, so it also runs for callers without one
A001 lib/overview.server.lr:7 `anyOrder` requires `Admin`, and `overview` is `@public`, so it also runs for callers without one
  anyOrder() in `both` lib/texts.lr:3
  both() in `overview` lib/overview.server.lr:7
",
    );
}

/// A helper in a server's file has the error itself, at its call, so whoever calls it has none.
#[test]
fn a_helper_beside_the_server_functions_has_the_error_and_not_its_callers() {
    let overview = "\
import { mine } from \"~/lib/texts\"
function string helper() { return \"Your order: @{mine()?}\" }
@public
expose function string overview() { return helper()? }
";
    check_calls_of_texts(
        overview,
        "\
A001 lib/overview.server.lr:2 `myOrder` requires `Viewer`, and a helper function like `helper` can't require anything
  myOrder() in `mine` lib/texts.lr:2
  mine() in `helper` lib/overview.server.lr:2
",
    );
}

#[test]
fn a_job_that_gets_to_a_viewer_and_to_an_address_through_others_has_an_error_for_each() {
    let nightly = "\
import { mine, refreshAll } from \"~/lib/texts\"
@schedule(\"0 2 * * *\")
function void nightly() {
  refreshAll()?
  log.info(\"The first\", order: mine()?)
}
";
    check_calls_of_texts(
        nightly,
        "\
A001 lib/overview.server.lr:4 `refresh` has a limit for each IP address, and `nightly` runs by itself, so there's no address
  refresh() in `refreshAll` lib/texts.lr:4
  refreshAll() in `nightly` lib/overview.server.lr:4
A001 lib/overview.server.lr:5 `myOrder` requires `Viewer`, and `nightly` runs by itself, so there's never one
  myOrder() in `mine` lib/texts.lr:2
  mine() in `nightly` lib/overview.server.lr:5
",
    );
}

#[test]
fn a_way_through_many_functions_needs_no_long_stack() {
    let functions = 1_000;
    let mut text = String::new();
    for at in 1..functions {
        writeln!(text, "function void f{at}() {{ f{}() }}", at + 1).expect("text");
    }
    writeln!(text, "function void f{functions}() {{ sleep(1s) }}").expect("text");
    let shown = "import { f1 } from \"~/lib/wait\"\ncomponent It() { <button on:click=@{() => f1()}>Go</button> }\n";
    let thread = thread::Builder::new().stack_size(1 << 20);
    let thread = thread.spawn(move || {
        let found = errors(&project(&[(WAITS, &text), (SHOWN, shown)]));
        let steps: Vec<_> = found.iter().map(|it| it.chain.len()).collect();
        assert_eq!(steps, [functions + 1]);
    });
    thread.expect("a thread").join().expect("no overflow");
}
