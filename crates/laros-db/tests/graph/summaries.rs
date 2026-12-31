//! What a function does for whoever calls it: its summary, and that of each body inside a component (Compiler → 13. The
//! fact engine → Summaries; The carry rule: a summary across a call; Solving one item).

use laros_base::ItemKey;
use laros_db::graph::body::printed_graph;
use laros_db::graph::facts::body_facts;
use laros_db::graph::summary::summary;
use laros_db::{ItemId, LarosDb, file_items};
use laros_graph::print::print_summary;

use crate::apps::errors_of;
use crate::routes::{path, project};

/// One function that waits, and one that doesn't.
pub(crate) const TIMERS: (&str, &str) = (
    "lib/timers.lr",
    "\
function void later() { sleep(1s) }
function number plain(number a) { return a + 1 }
",
);

/// What a summary says where nothing is read, done or needed.
const NOTHING: [(&str, &str); 10] = [
    ("own_context", "none"),
    ("key", "none"),
    ("runs_on", "none"),
    ("does.ops", "none"),
    ("does.in_request", "none"),
    ("does.ctx_ops", "none"),
    ("does.raises", "none"),
    ("does.fails", "none"),
    ("needs", "none"),
    ("knows", "none"),
];

/// The lines about what code does, without how it fails.
const DOES: [&str; 4] = ["own_context", "does.ops", "does.in_request", "does.ctx_ops"];

fn item<'db>(db: &'db LarosDb, file: &str, name: &str) -> ItemId<'db> {
    let items = file_items(db, db.laros_file(&path(file)).expect("a Laros file"));
    let mut named = items.all_items().filter(|item| {
        let ident = item.key.name.ident();
        ident.is_some_and(|ident| ident.as_str() == name)
    });
    let found = named
        .next()
        .unwrap_or_else(|| panic!("no `{name}` in {file}"));
    ItemId::new(db, found.key.clone())
}

fn lines(key: &ItemKey, of: &laros_graph::summary::Summary) -> Vec<(String, String)> {
    let text = print_summary(key, of);
    let lines = text.lines().skip(1).map(|line| {
        let (fact, says) = line
            .trim()
            .split_once(' ')
            .expect("a fact and what it says");
        (fact.to_owned(), says.trim().to_owned())
    });
    lines.collect()
}

/// Each line of the summary of `name`.
pub(crate) fn summary_of(db: &LarosDb, file: &str, name: &str) -> Vec<(String, String)> {
    let item = item(db, file, name);
    lines(item.key(db), &summary(db, item))
}

/// The lines [`DOES`] of the summary of `name`, in one: its context, and then the three sets of what it does.
fn does(db: &LarosDb, file: &str, name: &str) -> String {
    joined(&summary_of(db, file, name))
}

fn joined(lines: &[(String, String)]) -> String {
    let says = DOES.map(|fact| {
        let line = lines.iter().find(|line| line.0 == fact);
        line.expect("a line of the summary").1.as_str()
    });
    says.join(" | ")
}

/// [`NOTHING`] with other words in the lines of `changed`.
fn all_but(changed: &[(&str, &str)]) -> Vec<(String, String)> {
    let line = |(fact, says): (&str, &str)| {
        let other = changed.iter().find(|line| line.0 == fact);
        (
            fact.to_owned(),
            other.map_or(says, |line| line.1).to_owned(),
        )
    };
    NOTHING.map(line).to_vec()
}

/// Each body of a declaration by its name, with the line of [`does`].
fn bodies(db: &LarosDb, file: &str, name: &str) -> Vec<(String, String)> {
    let item = item(db, file, name);
    let graph = printed_graph(db, item);
    let names = graph.lines().filter_map(|line| {
        let name = line.strip_prefix("body ")?.split("  ").next()?;
        Some(name.trim_end_matches(" (root)").to_owned())
    });
    let solved = body_facts(db, item);
    let does = solved
        .bodies
        .iter()
        .map(|body| joined(&lines(item.key(db), &body.whole)));
    names.zip(does).collect()
}

pub(crate) fn checked(files: &[(&str, &str)]) -> LarosDb {
    let db = project(files);
    assert_eq!(errors_of(&db), [""; 0]);
    db
}

#[test]
fn a_function_waits_when_one_that_it_calls_does_however_far_away() {
    let db = checked(&[
        TIMERS,
        (
            "lib/more.lr",
            "\
import { later, plain } from \"~/lib/timers\"
function void soon() { later() }
function number last(number n) {
  soon()
  return plain(n)
}
function number twice(number n) { return plain(plain(n)) }
",
        ),
    ]);
    let waits = [
        ("does.ops", "Waits"),
        ("does.in_request", "Waits"),
        ("does.ctx_ops", "Waits"),
    ];
    for (file, name) in [
        ("lib/timers.lr", "later"),
        ("lib/more.lr", "soon"),
        ("lib/more.lr", "last"),
    ] {
        assert_eq!(summary_of(&db, file, name), all_but(&waits), "{name}");
    }
    for (file, name) in [("lib/timers.lr", "plain"), ("lib/more.lr", "twice")] {
        assert_eq!(summary_of(&db, file, name), all_but(&[]), "{name}");
    }
}

/// A server may wait, so nobody who calls such a function is asked whether they may. They wait themselves.
#[test]
fn a_function_with_a_context_of_its_own_hands_on_that_it_waits_and_asks_nothing_of_its_caller() {
    let db = checked(&[
        TIMERS,
        (
            "lib/sums.server.lr",
            "\
import { later } from \"~/lib/timers\"
function number slowly(number n) {
  later()
  return n * 2
}
@public expose function number doubled(number n) { return slowly(n) }
",
        ),
        (
            "lib/sums.worker.lr",
            "\
import { later } from \"~/lib/timers\"
export function number sum(List<number> all) {
  later()
  return all.length
}
",
        ),
    ]);
    let server = "lib/sums.server.lr";
    assert_eq!(does(&db, server, "slowly"), "Server | Waits | Waits | none");
    assert_eq!(
        does(&db, server, "doubled"),
        "Server | Waits | Waits | none"
    );
    assert_eq!(
        does(&db, "lib/sums.worker.lr", "sum"),
        "Worker | Waits | Waits | none"
    );
}

/// The function on the server waits, and the page doesn't: it starts a read, and shows what comes.
#[test]
fn what_starts_a_read_does_not_wait_like_the_function_that_answers_it() {
    let db = checked(&[
        TIMERS,
        (
            "lib/sums.server.lr",
            "\
import { later } from \"~/lib/timers\"
@public expose function number doubled(number n) {
  later()
  return n * 2
}
",
        ),
        (
            "lib/sums.worker.lr",
            "\
import { later } from \"~/lib/timers\"
export function number sum(List<number> all) {
  later()
  return all.length
}
",
        ),
        (
            "ui/sums.component.lr",
            "\
import { doubled } from \"~/lib/sums.server\"
import { sum } from \"~/lib/sums.worker\"

component FromServer(number a) {
  derived Async<number> d = doubled(a)
  match (d) {
    Pending => <p>Adding…</p>
    Failed  => <p>No answer</p>
    Done(n) => <p>@{n}</p>
  }
}

component FromWorker(List<number> all) {
  derived Async<number> s = sum(all)
  match (s) {
    Pending => <p>Adding…</p>
    Failed  => <p>No answer</p>
    Done(n) => <p>@{n}</p>
  }
}
",
        ),
        (
            "lib/calls.lr",
            "\
import { doubled } from \"~/lib/sums.server\"
function number fetched(number n) { return doubled(n)? }
",
        ),
    ]);
    let ui = "ui/sums.component.lr";
    for name in ["FromServer", "FromWorker"] {
        assert_eq!(
            does(&db, ui, name),
            "none | StartRead | StartRead | none",
            "{name}"
        );
    }
    // Where a call gives its value, whoever called it waits.
    assert_eq!(
        does(&db, "lib/calls.lr", "fetched"),
        "none | Waits | Waits | Waits"
    );
}

/// Its handlers, its timers and its `effect` run later, and nobody who shows it runs them.
#[test]
fn a_component_hands_on_nothing_of_what_its_handlers_and_its_effect_do() {
    let (file, nothing) = ("ui/counter.component.lr", "none | none | none | none");
    let counter = |code: &str| {
        let text = format!(
            "component Counter() {{\n  mut number count = 0\n  \
             function void clear() {{ count = 0 }}\n  {code}\n  <p>@{{count}}</p>\n}}\n"
        );
        project(&[(file, &text)])
    };
    let right = [
        "<button on:click=@{() => clear()}>Clear</button>",
        "<button on:click=@{() => { count += 1 }}>One more</button>",
        "every (1s) { clear() }",
        "effect { log.info(\"Counted\", count: count) }",
    ];
    for code in right {
        let db = counter(code);
        assert_eq!(errors_of(&db), [""; 0], "{code}");
        assert_eq!(does(&db, file, "Counter"), nothing, "{code}");
    }
    // An `effect` can't do that, and it's still no business of whoever shows the component.
    let db = counter("effect { clear() }");
    assert_eq!(errors_of(&db), ["E001 ui/counter.component.lr:4"]);
    assert_eq!(does(&db, file, "Counter"), nothing);
}

/// "Two functions of one component that call each other, a nested function that calls itself" (Compiler → 13. The fact
/// engine → Solving one item, step 3).
#[test]
fn the_functions_of_a_component_bring_what_they_call_in_any_order() {
    let db = checked(&[(
        "ui/counter.component.lr",
        "\
component Counter() {
  mut number count = 0
  function void both() {
    clear()
    clear()
  }
  function void clear() { count = 0 }
  function void down(number n) {
    count -= 1
    if (n > 0) { down(n - 1) }
  }
  function void ping(number n) { if (n > 0) { pong(n - 1) } }
  function void pong(number n) {
    ping(n)
    clear()
  }
  function number idle(number n) { return if (n > 0) idle(n - 1) else count }
  <button on:click=@{() => both()}>Clear</button>
  <button on:click=@{() => down(3)}>Down</button>
  <button on:click=@{() => ping(3)}>Ping</button>
  <p>@{idle(2)}</p>
}
",
    )]);
    let changes = "none | State | State | State";
    let wanted = [
        ("Counter", "none | none | none | none"),
        ("Counter/both", changes),
        ("Counter/clear", changes),
        ("Counter/down", changes),
        ("Counter/ping", changes),
        ("Counter/pong", changes),
        ("Counter/idle", "none | none | none | none"),
        // A handler has a context, which allows it. So it asks nothing of anybody.
        ("Counter/lambda 0", "none | State | State | none"),
        ("Counter/lambda 1", "none | State | State | none"),
        ("Counter/lambda 2", "none | State | State | none"),
    ];
    assert_eq!(
        bodies(&db, "ui/counter.component.lr", "Counter"),
        wanted.map(|(name, does)| (name.to_owned(), does.to_owned()))
    );
}

/// Whichever of them somebody asks for first, and whoever was asked before.
#[test]
fn functions_of_several_files_that_call_each_other_all_do_what_one_of_them_does() {
    let ring = |waits: &str| {
        let pong = format!(
            "import {{ ping }} from \"~/lib/ping\"\nimport {{ later }} from \"~/lib/timers\"\n\
             function void pong(number n) {{\n  {waits}\n  ping(n)\n}}\n"
        );
        checked(&[
            TIMERS,
            (
                "lib/ping.lr",
                "\
import { pong } from \"~/lib/pong\"
function void ping(number n) { if (n > 0) { pong(n - 1) } }
function void start() { ping(3) }
",
            ),
            ("lib/pong.lr", &pong),
        ])
    };
    let ping = ("lib/ping.lr", "ping");
    let pong = ("lib/pong.lr", "pong");
    let start = ("lib/ping.lr", "start");
    let orders = [
        [ping, pong, start],
        [ping, start, pong],
        [pong, ping, start],
        [pong, start, ping],
        [start, ping, pong],
        [start, pong, ping],
    ];
    let waits = all_but(&[
        ("does.ops", "Waits"),
        ("does.in_request", "Waits"),
        ("does.ctx_ops", "Waits"),
    ]);
    for (code, wanted) in [("later()", waits), ("<!-- No break. -->", all_but(&[]))] {
        for order in orders {
            let db = ring(code);
            for (file, name) in order {
                assert_eq!(
                    summary_of(&db, file, name),
                    wanted,
                    "{name} of {order:?}, `{code}`"
                );
            }
        }
    }
}

/// "A fact can travel all the way round a ring of functions in one round", so a ring may have more functions than the 200
/// rounds after which salsa gives up (Compiler → 13. The fact engine → Rounds, by salsa's fixed point).
#[test]
fn hundreds_of_functions_that_each_call_the_next_in_a_ring_all_do_what_one_of_them_does() {
    const COUNT: usize = 205;
    let file = "lib/ring.lr";
    let function = |n: usize| {
        let waits = if n == 0 { "sleep(1s)" } else { "" };
        let next = (n + 1) % COUNT;
        format!("function void f{n}() {{\n  {waits}\n  f{next}()\n}}\n")
    };
    let code: String = (0..COUNT).map(function).collect();
    for first in [0, COUNT / 2, COUNT - 1] {
        let db = checked(&[(file, &code)]);
        for n in (first..COUNT).chain(0..first) {
            let does = does(&db, file, &format!("f{n}"));
            assert_eq!(does, "none | Waits | Waits | Waits", "f{n}, after f{first}");
        }
    }
}

/// Each calls both of its neighbours, and only the first one waits.
#[test]
fn hundreds_of_functions_that_each_call_their_neighbours_all_do_what_the_first_does() {
    const LAST: usize = 204;
    let file = "lib/ring.lr";
    let mut code = format!(
        "function void f0() {{\n  sleep(1s)\n  f1()\n}}\nfunction void f{LAST}() {{ f{}() }}\n",
        LAST - 1
    );
    for n in 1..LAST {
        code += &format!(
            "function void f{n}() {{\n  f{}()\n  f{}()\n}}\n",
            n - 1,
            n + 1
        );
    }
    for first in [0, LAST / 2, LAST] {
        let db = checked(&[(file, &code)]);
        for n in (first..=LAST).chain(0..first) {
            let does = does(&db, file, &format!("f{n}"));
            assert_eq!(does, "none | Waits | Waits | Waits", "f{n}, after f{first}");
        }
    }
}

/// "A callee of type `Unknown` gives nothing but the `Bug` with the `Unknown` bit in `fails`" (Compiler → 13. The fact
/// engine → The carry rule: a summary across a call, step 1). What the other calls do stays as it is.
#[test]
fn a_call_of_a_misspelled_function_does_nothing_and_has_no_second_error() {
    let db = project(&[
        TIMERS,
        (
            "lib/more.lr",
            "\
import { later } from \"~/lib/timers\"
function void lost() { ltaer() }
function void both() {
  ltaer()
  later()
}
",
        ),
    ]);
    assert_eq!(errors_of(&db), ["F007 lib/more.lr:2", "F007 lib/more.lr:4"]);
    let lost = summary_of(&db, "lib/more.lr", "lost");
    assert_eq!(lost, all_but(&[("does.fails", "Bug?")]));
    assert_eq!(
        does(&db, "lib/more.lr", "both"),
        "none | Waits | Waits | Waits"
    );
}
