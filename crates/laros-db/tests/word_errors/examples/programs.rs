//! The programs that the examples stand in, each with a `§` for one.
//!
//! No name in them hides one that an example uses: `text.compare` doesn't stand beside a parameter called
//! `text`.

use super::Around;

const LR: &str = "lib/a.lr";
const SERVER: &str = "lib/a.server.lr";
const COMPONENT: &str = "components/a.component.lr";

/// A value, in a function on the server.
pub(super) const VALUE: Around = (
    SERVER,
    "\
record Todo { string title; string note = \"\"; boolean done = false }
record User { string name }
union Plan = Free | Pro
union Shape = Circle | Square
union Value = string | number | type List<string>
newtype UserId(string)
function number sum(List<number> values) { return values.length }
function void go(string text, string title, string name, number count, Todo todo, User user, Value value, Plan plan, Shape shape, Bytes bytes, Url url, PlainDate day, Money<Inr> total, Set<string> tags, List<string> names, List<string> more, List<number> values, List<Todo> todos, Map<string, number> prices, List<MapEntry<string, number>> entries) {
  log.info(\"a\", v: §)
}
",
);
/// Here `text` is the module, `plan` a text and `prices` a list.
pub(super) const VALUE_WITH_THE_MODULE_TEXT: Around = (
    LR,
    "\
function void go(string a, string b, string name, string plan, List<number> prices) {
  log.info(\"a\", v: §)
}
",
);
pub(super) const VALUE_OF_NUMBERS: Around = (
    LR,
    "\
function void go(number a, number b, number x, boolean open, boolean ready) {
  log.info(\"a\", v: §)
}
",
);
pub(super) const VALUE_THAT_MAY_BE_NULL: Around = (
    LR,
    "\
record User { string name }
function void go(string? name, List<string>? names, User? user) {
  log.info(\"a\", v: §)
}
",
);
pub(super) const VALUE_OF_SEVERAL_CALLS: Around = (
    SERVER,
    "\
function string first() { return \"a\" }
function string second() { return \"b\" }
function string load(string id) { return id }
export function void go(List<string> ids) {
  log.info(\"a\", v: §)
}
",
);
pub(super) const VALUE_OF_A_CALL_THAT_CAN_FAIL: Around = (
    LR,
    "\
record Todo { string title }
union LoadError = NotFound | Offline
function Result<Todo, LoadError> load() { return Err(Offline) }
function Result<string, LoadError> go() {
  log.info(\"a\", v: §)
  return Err(NotFound)
}
",
);

/// A statement that changes something, or that decides.
pub(super) const STATEMENT: Around = (
    SERVER,
    "\
record Task { string id; string title }
union Value = string | number
function List<string> cleaned(List<string> names) { return names }
function void go(number a, number b, string key, string name, List<string> more, List<Task> tasks, Value value) {
  mut Map<string, number> prices = { \"tea\": 2 }
  mut List<string> names = []
  mut boolean open = true
  mut number count = 0
  mut number total = 1
  mut number size = 1
  mut number flags = 1
  boolean ready = open
  §
}
",
);
pub(super) const STATEMENT_ABOUT_NULL: Around = (
    LR,
    "\
function void go(string? written, List<string>? names, (() => void)? save) {
  mut string? name = written
  §
}
",
);
pub(super) const RETURN: Around = (
    LR,
    "\
union LoadError = NotFound | Offline
function Result<string, LoadError> go(boolean open) {
  if (open) { return Ok(\"a\") }
  §
}
",
);
/// A variable, where nothing has its name yet.
pub(super) const VARIABLE: Around = (
    LR,
    "\
record Todo { string title }
union Theme = Light | Dark
function Todo load() { return Todo { title: \"Buy milk\" } }
function void go(string? name) {
  §
}
",
);
pub(super) const VARIABLE_OF_A_CALL_THAT_CAN_FAIL: Around = (
    LR,
    "\
union LoadError = NotFound | Offline
function Result<string, LoadError> load() { return Err(Offline) }
function Result<string, LoadError> go() {
  §
  return Ok(text)
}
",
);
pub(super) const MATCH_OF_A_TEXT: Around = (
    LR,
    "\
function void save() { log.info(\"a\") }
function void cancel() { log.info(\"b\") }
function void go(string name) {
  §
}
",
);
pub(super) const FIRST_CASE: Around = (
    LR,
    "union Plan = Free | Pro\nfunction string go(Plan plan) { return match (plan) { §; Pro => \"b\" } }\n",
);
pub(super) const SEVERAL_CASES: Around = (
    LR,
    "union Plan = Free | Pro | Team\nfunction string go(Plan plan) { return match (plan) { Free => \"a\"; § } }\n",
);
pub(super) const LAST_CASE: Around = (
    LR,
    "function string go(string name) { return match (name) { \"a\" => \"b\"; § } }\n",
);
pub(super) const CASE_OF_A_FAILURE: Around = (
    COMPONENT,
    "component A(Async<string> name) { <p>@match (name) { Pending => \"a\"; Done(text) => text; § }</p> }\n",
);

/// What stands in a component above its tags.
pub(super) const IN_A_COMPONENT: Around = (
    COMPONENT,
    "component A(string title, number price) {\n  §\n  <p>@{title}</p>\n}\n",
);
pub(super) const TOTAL: Around = (
    COMPONENT,
    "component A(number price, number count) {\n  §\n  <p>@{total}</p>\n}\n",
);
pub(super) const CHART: Around = (
    COMPONENT,
    "\
import { Chart, ChartOptions } from \"chart.js\"
component A(ChartOptions options) {
  ref dom.HTMLCanvasElement canvas
  §
  <canvas ref=@{canvas}></canvas>
}
",
);
pub(super) const ACTION: Around = (
    COMPONENT,
    "\
import { saveAll } from \"~/lib/calls.server\"
component A() {
  §
  <button on:click=@{() => save.run()}>Save</button>
}
",
);
pub(super) const LOADING: Around = (
    COMPONENT,
    "\
import { loadName } from \"~/lib/calls.server\"
component A() {
  §
  <p>a</p>
}
",
);
pub(super) const LOADING_AGAIN_AND_AGAIN: Around = (
    COMPONENT,
    "\
import { load } from \"~/lib/calls.server\"
component A(string id) {
  derived Async<string> answer = §
  <p>a</p>
}
",
);
pub(super) const IN_A_HANDLER: Around = (
    COMPONENT,
    "\
component A(void closed()) {
  mut Timer? hide = null
  <button on:click=@{() => { § }}>a</button>
}
",
);
pub(super) const HANDLER: Around = (
    COMPONENT,
    "\
component A() {
  function void save() { log.info(\"a\") }
  <button on:click=@{§}>a</button>
}
",
);

/// A tag at the top of a component, and what stands in one.
pub(super) const TAG: Around = (
    COMPONENT,
    "\
component A(() => void close, () => void press) {
  mut string title = \"\"
  <p>@{title}</p>
  §
}
",
);
pub(super) const IN_A_TAG: Around = (
    COMPONENT,
    "\
record Task { string id; string title }
union Plan = Free | Pro
component A(string name, string text, number price, number a, number b, boolean open, Plan plan, List<Task> tasks) {
  <div>§</div>
}
",
);
pub(super) const BETWEEN_TWO_BLOCKS: Around = (
    COMPONENT,
    "component A(boolean open, boolean ready) {\n  <div>@if (ready) { <p>a</p> § <p>b</p> }</div>\n}\n",
);
pub(super) const ATTRIBUTE: Around = (
    COMPONENT,
    "\
component A(string name, string title, boolean open, boolean isOpen, () => void save, () => void edit) {
  <div §>a</div>
}
",
);
pub(super) const ATTRIBUTE_OF_A_LINK: Around =
    (COMPONENT, "component A(Url link) { <a §>a</a> }\n");
pub(super) const ATTRIBUTE_OF_AN_INPUT: Around = (
    COMPONENT,
    "component A(() => void save) {\n  mut string name = \"\"\n  <input § aria-label=\"Name\" />\n}\n",
);
pub(super) const ATTRIBUTE_OF_A_COMPONENT: Around = (
    COMPONENT,
    "\
component Items(void itemAdded()) { <button on:click=@{() => itemAdded()}>a</button> }
component A(() => void add) { <Items § /> }
",
);
pub(super) const IN_A_PAGE: Around = (
    "routes/about/page.lr",
    "page About() {\n  §\n  <h1>a</h1>\n}\n",
);

pub(super) const PARAMETER: Around = (
    LR,
    "record Todo { string title }\nfunction void go(§) { log.info(\"a\") }\n",
);
pub(super) const TYPE: Around = (LR, "function void go(§ a) { log.info(\"a\", v: a) }\n");

/// What a file of each kind declares.
pub(super) const FILE: Around = (LR, "§\n");
pub(super) const IMPL: Around = (LR, "record User { string name }\n§\n");
pub(super) const IN_AN_IMPL: Around = (
    LR,
    "record Todo { string title; boolean done }\nimpl Todo { function Todo finished() { return § } }\n",
);
pub(super) const SERVER_FILE: Around = (SERVER, "§\n");
pub(super) const ONLY_FOR_SOME: Around = (
    SERVER,
    "import { Viewer } from \"~/identity.server\"\nrecord Todo { string title }\n§\n",
);
pub(super) const ON_A_SCHEDULE: Around = (SERVER, "§\nfunction void clean() { log.info(\"a\") }\n");
pub(super) const COMPONENT_FILE: Around = (COMPONENT, "§\n");
pub(super) const USES_A_STORE: Around = (
    COMPONENT,
    "import { Theme } from \"~/lib/theme.store\"\n§\n",
);
pub(super) const STORE_FILE: Around = ("lib/a.store.lr", "§\n");
pub(super) const ROUTE_FILE: Around = ("routes/api/a/route.server.lr", "§\n");
pub(super) const TEST_FILE: Around = ("lib/a.test.lr", "§\n");
pub(super) const IN_A_TEST: Around = (
    "lib/a.test.lr",
    "test \"adds\" {\n  number sum = 1 + 2\n  §\n}\n",
);
pub(super) const TEST_OF_A_CALL: Around = (
    "lib/a.test.lr",
    "import { listTodos } from \"~/lib/calls.server\"\n§\n",
);
pub(super) const CONTENT_FILE: Around = ("lib/blog.content.lr", "§\n");
pub(super) const CONFIG_FILE: Around = ("app.config.lr", "§\n");

/// Files beside each program, for the ones that read what they declare.
pub(super) const BESIDE: [super::File<'_>; 8] = [
    ("components/hero.png", ""),
    ("app.config.lr", "config {\n  env { string apiKey }\n}\n"),
    (
        "components/card.component.lr",
        "component Card(string title) { <h2>@{title}</h2> }\n",
    ),
    ("ui/card.component.lr", "component Card() { <h2>a</h2> }\n"),
    ("lib/todos.lr", "function number todos() { return 1 }\n"),
    (
        "lib/theme.store.lr",
        "store Theme { mut string mode = \"light\" }\n",
    ),
    (
        "lib/calls.server.lr",
        "\
@public expose function string load(string id) { return id }
@public expose function string loadName() { return \"Ana\" }
@public expose function void saveAll() { log.info(\"a\") }
@public expose function List<string> listTodos() { return [\"Buy milk\"] }
",
    ),
    (
        "identity.server.lr",
        "record Viewer { string userId; string name }\n",
    ),
];
