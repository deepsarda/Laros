//! What the graph of a body says of a live value, like an answer or an action: which code changes it, which code shows how
//! it's doing, and what the function given to an action reads (Compiler → 13. The fact engine → The body graph, as data).

use laros_db::LarosDb;
use laros_db::graph::body::{body_graph, printed_graph};

use crate::apps::errors_of;
use crate::printers::item;
use crate::routes::project;

const SERVER: &str = "\
@public expose function List<string> listTeas() { return [] }
@public expose function string save(string tea) { return tea }
@public expose function string nameOf(string id) { return id }
@public expose function Stream<string> ask(string question) { send(\"Yes\") }
";

fn shown(text: &str) -> LarosDb {
    let text =
        format!("import {{ ask, listTeas, nameOf, save }} from \"~/shop/shop.server\"\n{text}");
    let db = project(&[
        ("shop/shop.server.lr", SERVER),
        ("ui/it.component.lr", &text),
    ]);
    assert_eq!(errors_of(&db), [""; 0], "{text}");
    db
}

/// The graphs of `It`, with one space between two words.
fn graph(text: &str) -> String {
    let db = shown(text);
    let graph = printed_graph(&db, item(&db, "It"));
    let lines = graph
        .lines()
        .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "));
    lines.collect::<Vec<_>>().join("\n")
}

/// "`.run`, `.refresh`, … and `.optimistic`'s target: a `Step` node", with "`Writes` to the live value's node … It reads
/// nothing, and it has no `Calls` link".
#[test]
fn a_handler_that_refreshes_or_runs_changes_the_live_value_and_does_not_read_it() {
    let text = "\
component It(string id) {
  Async<List<string>> teas = listTeas()
  Action<string, string> add = action(save)
  <button on:click=@{() => teas.refresh()}>Again</button>
  <button on:click=@{() => add.run(id).optimistic(teas, more)}>Add</button>
}
function List<string> more(List<string> all) { return all }
";
    let wanted = "\
body It (root) own context: none; every region fixed
n0 Value(param) id region 0 pure
n1 Value(live) teas region 1 initializer ← Uses from n2
n2 Call(Item listTeas) listTeas() region 1 ← Calls to listTeas
n3 Value(live) add region 1 ← Uses from n4
n4 Call(Api action) action(save) region 1
n5 Part(element) <button on:click=@{() => teas.refresh()}> region 0
n6 Value(function) () => teas.refresh() region 0
n7 Part(element) <button on:click=@{() => add.run(id).optimistic(t… region 0
n8 Value(function) () => add.run(id).optimistic(teas, more) region 0 ← Uses from n0
links, in written order:
n2→n1 Uses listTeas()
n2→listTeas Calls listTeas()
n4→n3 Uses action(save)
n0→It/lambda 1 n2 Uses id
n0→n8 Uses id
body It/handed 0 own context: none; every region fixed
n0 Call(Item save) save region 0 task ← Calls to save
links, in written order:
n0→save Calls save
body It/lambda 0 own context: none; every region fixed
n0 Step(Api refresh) teas.refresh() region 0 handler ← Writes to It n1
links, in written order:
n0→It n1 Writes teas.refresh()
body It/lambda 1 own context: none; every region fixed
n0 Step(Api optimistic) add.run(id).optimistic(teas, more) region 0 handler ← Uses from n1; Writes to It n1
n1 Step(Api run) add.run(id) region 0 ← Uses from n2; Writes to It n3
n2 Value(captured) id region 0
links, in written order:
n0→It n1 Writes add.run(id).optimistic(teas, more)
n1→n0 Uses add.run(id)
n1→It n3 Writes add.run(id)
n2→n1 Uses id
body It/handed 1 own context: none; every region fixed
n0 Call(Item more) more region 0 pure ← Calls to more
links, in written order:
n0→more Calls more";
    assert_eq!(graph(text), wanted);
}

/// "None to the body where it's only passed": an action runs its function later, and so the action doesn't depend on `first`.
/// The test of `.filter` runs at once.
#[test]
fn an_action_does_not_depend_on_what_its_function_reads_and_a_filter_does() {
    let text = "\
component It(string id) {
  derived string first = await nameOf(id)
  Action<string, string> add = action((string it) => save(first))
  derived List<string> some = [id].filter((string it) => it == first)
}
";
    let wanted = "\
body It (root) own context: none; every region fixed
n0 Value(param) id region 0 pure
n1 Value(derived) first region 1 initializer ← Uses from n2, awaited
n2 Call(Item nameOf) nameOf(id) region 1 ← Argument from n0; Calls to nameOf
n3 Value(live) add region 1 ← Uses from n4
n4 Call(Api action) action((string it) => save(first)) region 1
n5 Value(function) (string it) => save(first) region 1 ← Uses from n1
n6 Value(derived) some region 1 ← Uses from n7
n7 Call(Api filter) [id].filter((string it) => it == first) region 1 ← Uses from n0; Uses from n8; Calls to It/lambda 1
n8 Value(function) (string it) => it == first region 1 ← Uses from n1
links, in written order:
n2→n1 Uses, awaited nameOf(id)
n2→nameOf Calls nameOf(id)
n0→n2 Argument id
n4→n3 Uses action((string it) => save(first))
n1→It/lambda 0 n2 Uses first
n1→n5 Uses first
n7→n6 Uses [id].filter((string it) => it == first)
n7→It/lambda 1 Calls [id].filter((string it) => it == first)
n0→n7 Uses id
n8→n7 Uses (string it) => it == first
n1→It/lambda 1 n1 Uses first
n1→n8 Uses first
body It/lambda 0 own context: none; every region fixed
n0 Value(param) it region 0 task
n1 Call(Item save) save(first) region 0 ← Argument from n2; Calls to save
n2 Value(captured) first region 0
n3 Value(result) save(first) region 0 ← Uses from n1
links, in written order:
n1→n3 Uses save(first)
n1→save Calls save(first)
n2→n1 Argument first
body It/lambda 1 own context: none; every region fixed
n0 Value(param) it region 0 pure
n1 Value(captured) first region 0
n2 Value(result) it == first region 0 ← Uses from n0; Uses from n1
links, in written order:
n0→n2 Uses it
n1→n2 Uses first";
    assert_eq!(graph(text), wanted);
}

/// "A `Value` node, before every other node of the body", also where the default of one calls something.
#[test]
fn the_parameters_of_an_inner_function_come_before_what_a_default_calls() {
    let text = "\
component It() {
  function number base() { return 1 }
  function number times(number n, number by = base()) { return n * by }
  <p>@{times(2)}</p>
}
";
    let wanted = "\
body It (root) own context: none; every region fixed
n0 Value(function) base region 0 pure
n1 Value(function) times region 0 ← Uses from n0
n2 Part(element) <p> region 0 ← Uses from n3
n3 Call(Inner times) times(2) region 0 ← Calls to It/times
links, in written order:
n0→n1 Uses base
n3→n2 Uses times(2)
n3→It/times Calls times(2)
body It/base own context: none
n0 Value(result) return 1 region 0 callers
body It/times own context: none
n0 Value(param) n region 0 callers
n1 Value(param) by region 0 ← Uses from n2
n2 Call(Inner base) base() region 0 ← Calls to It/base
n3 Value(result) return n * by region 0 ← Uses from n0; Uses from n1
links, in written order:
n2→n1 Uses base()
n2→It/base Calls base()
n0→n3 Uses n
n1→n3 Uses by";
    assert_eq!(graph(text), wanted);
}

/// "The status is `State`, and the text of a chat's answer isn't." What a link reads beside a value's data says which of the
/// two it is, and what an answer holds says nothing.
#[test]
fn a_link_says_whether_it_reads_how_a_value_is_doing_or_what_a_stream_has_sent() {
    let db = shown(
        "\
component It(string id) {
  Async<List<string>> teas = listTeas()
  Action<string, string> add = action(save)
  derived Stream<string> told = ask(id)
  match (teas) {
    Pending(p)  => <i>@{if (p.slow) \"Slow\" else \"Wait\"}</i>
    Failed      => <i>No teas</i>
    Done(names) => <b>@{names.length}</b>
  }
  match (told) {
    Pending(p) => <i>@{p.partial}</i>
    Failed     => <i>No answer</i>
    Done(all)  => <b>@{all}</b>
  }
  <p class:busy=@{add.status is Pending}>@{id.length}</p>
}
",
    );
    let graph = body_graph(&db, item(&db, "It"));
    let links = graph.bodies.iter().flat_map(|body| &body.links);
    let read = links.filter(|link| link.status.is_some() || !link.fields.is_empty());
    let read = read.map(|link| (link.fields.join("."), format!("{:?}", link.status)));
    let read: Vec<(String, String)> = read.collect();
    let wanted = [
        ("slow", "Some(Detail)"),
        ("partial", "Some(Sent)"),
        ("status", "Some(Detail)"),
    ];
    assert_eq!(
        read,
        wanted.map(|(field, part)| (field.to_owned(), part.to_owned()))
    );
}
