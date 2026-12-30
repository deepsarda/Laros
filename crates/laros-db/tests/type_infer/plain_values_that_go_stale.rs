//! A plain value in a body is worked out once, so it can't read what changes later: state, a prop, a store's field
//! (Language specification → Declarations → Constants, rule 2). The first value of a `url` field is always the same one
//! (url and local, rule 3).

use laros_diagnostics::Message;
use laros_diagnostics::messages::T032;

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

const BESIDE: &[(&str, &str)] = &[
    (
        "lib/notes.server.lr",
        "\
record NewNote { string title }
record Note { string title }

@public
expose function Note addNote(NewNote note) { return Note { title: note.title } }

@public
expose function string getTitle(string slug) { return slug }
",
    ),
    (
        "ui/theme.store.lr",
        "store Theme {\n  mut string mode = \"light\"\n  function void toggle() { mode = \"dark\" }\n}\n",
    ),
];

const SHOWN: InProject<'_> = InProject {
    path: "ui/a.component.lr",
    item: "Shown",
    before: "\
import { NewNote, Note, addNote, getTitle } from \"~/lib/notes.server\"
import { Theme } from \"~/ui/theme.store\"
record User { string name; number age }
union Plan = Free | Pro
number limit = 3
List<string> drinks = [\"tea\", \"coffee\"]
record Button { string label; () => void press }
function Button button(() => void press) { return Button { label: \"Go\", press: press } }
component Shown(number count, string initial, User user, Plan plan, List<string> names) uses Theme {
  mut number clicks = 0
  derived number twice = count * 2
  source boolean online = sources.online()
  url mut string query = \"\"
  local mut string? kept = null
  Form<NewNote, Note, never> form = formFor(addNote)",
    after: "  <button on:click=@{() => clicks += 1}>@{clicks}</button>\n}\n",
    beside: BESIDE,
    without_a_type: &[],
};

fn goes_stale(name: &str, read: &str, line: &str) -> Says {
    T032::GoesStale { name, read, line }.into()
}

#[test]
fn a_plain_value_that_reads_what_can_change_is_a_derived() {
    SHOWN.assert_mistakes(vec![
        // State.
        (
            "number doubled = «clicks» * 2",
            goes_stale("doubled", "clicks", "number doubled"),
            "derived number doubled = clicks * 2",
        ),
        // A prop, and a part of one.
        (
            "number doubled = «count» * 2",
            goes_stale("doubled", "count", "number doubled"),
            "derived number doubled = count * 2",
        ),
        (
            "string greeting = \"Hi @{«user».name}\"",
            goes_stale("greeting", "user", "string greeting"),
            "derived string greeting = \"Hi @{user.name}\"",
        ),
        (
            "boolean many = «names».length > 9",
            goes_stale("many", "names", "boolean many"),
            "derived boolean many = names.length > 9",
        ),
        (
            "string label = if («online») \"on\" else \"off\"",
            goes_stale("label", "online", "string label"),
            "derived string label = if (online) \"on\" else \"off\"",
        ),
        (
            "string label = match («plan») {\n  Free => \"0\"\n  Pro => \"5\"\n}",
            goes_stale("label", "plan", "string label"),
            "derived string label = match (plan) {\n  Free => \"0\"\n  Pro => \"5\"\n}",
        ),
        // A `derived`, a field of the address, and one that's saved.
        (
            "string text = \"@{«twice»} items\"",
            goes_stale("text", "twice", "string text"),
            "derived string text = \"@{twice} items\"",
        ),
        (
            "string wanted = «query».trim()",
            goes_stale("wanted", "query", "string wanted"),
            "derived string wanted = query.trim()",
        ),
        (
            "string theme = «kept» ?? \"light\"",
            goes_stale("theme", "kept", "string theme"),
            "derived string theme = kept ?? \"light\"",
        ),
        // A field of a store, and of a form.
        (
            "boolean dark = «Theme.mode» == \"dark\"",
            goes_stale("dark", "Theme.mode", "boolean dark"),
            "derived boolean dark = Theme.mode == \"dark\"",
        ),
        (
            "number length = «form.title».length",
            goes_stale("length", "form.title", "number length"),
            "derived number length = form.title.length",
        ),
        // A read, which would load only once.
        (
            "Async<string> title = getTitle(«initial»)",
            goes_stale("title", "initial", "Async<string> title"),
            "derived Async<string> title = getTitle(initial)",
        ),
        // One mistake, however many names it reads.
        (
            "number both = «count» * clicks + twice",
            goes_stale("both", "count", "number both"),
            "derived number both = count * clicks + twice",
        ),
    ]);
}

#[test]
fn a_page_a_layout_and_a_store_are_like_a_component() {
    let rows = |line| {
        vec![(
            "number next = «clicks» + 1",
            goes_stale("next", "clicks", line),
            "derived number next = clicks + 1",
        )]
    };
    for (path, item, before) in [
        (
            "routes/page.lr",
            "Home",
            "page Home() {\n  mut number clicks = 0",
        ),
        (
            "routes/layout.lr",
            "Root",
            "layout Root(Markup children) {\n  <main>@{children}</main>\n  mut number clicks = 0",
        ),
        (
            "ui/clicks.store.lr",
            "Clicks",
            "store Clicks {\n  mut number clicks = 0",
        ),
    ] {
        let after = if path.ends_with(".store.lr") {
            "}\n"
        } else {
            SHOWN.after
        };
        let body = InProject {
            path,
            item,
            before,
            after,
            beside: &[],
            ..SHOWN
        };
        body.assert_mistakes(rows("number next"));
    }
}

/// The search box over a fixed list. The library calls such a function at once, so it's a part of the value.
#[test]
fn a_function_that_runs_at_once_is_a_part_of_the_value() {
    SHOWN.assert_mistakes(vec![
        (
            "List<string> shown = drinks.filter((string drink) => drink.includes(«query»))",
            goes_stale("shown", "query", "List<string> shown"),
            "derived List<string> shown = drinks.filter((string drink) => drink.includes(query))",
        ),
        (
            "string? first = drinks.find((string drink) => drink == «initial»)",
            goes_stale("first", "initial", "string? first"),
            "derived string? first = drinks.find((string drink) => drink == initial)",
        ),
        (
            "List<number> prices = [1, 2].map((number price) => {\n  number all = price * «count»\n  return all\n})",
            goes_stale("prices", "count", "List<number> prices"),
            "derived List<number> prices = [1, 2].map((number price) => {\n  number all = price * count\n  return all\n})",
        ),
        // What the function declares itself is no state, though it's `mut`.
        (
            "List<number> doubled = [1, 2].map((number x) => {\n  mut number y = x\n  y += «clicks»\n  return y\n})",
            goes_stale("doubled", "clicks", "List<number> doubled"),
            "List<number> doubled = [1, 2].map((number x) => {\n  mut number y = x\n  y += 1\n  return y\n})",
        ),
        // Behind another call, and one inside the other.
        (
            "number long = drinks.map((string drink) => drink.length).count((number n) => n > «clicks»)",
            goes_stale("long", "clicks", "number long"),
            "derived number long = drinks.map((string drink) => drink.length).count((number n) => n > clicks)",
        ),
        (
            "boolean twins = drinks.any((string a) => drinks.any((string b) => a.length + b.length == «count»))",
            goes_stale("twins", "count", "boolean twins"),
            "derived boolean twins = drinks.any((string a) => drinks.any((string b) => a.length + b.length == count))",
        ),
        // Its own parameter doesn't change.
        (
            "List<string> shown = drinks.filter((string drink) => drink == «query»)",
            goes_stale("shown", "query", "List<string> shown"),
            "List<string> shown = drinks.filter((string drink) => drink == \"tea\")",
        ),
    ]);
}

/// It runs later, each time with what's there then.
#[test]
fn a_function_that_is_kept_reads_anything() {
    let at_once = "List<string> shown = drinks.filter((string drink) => drink == «initial»)";
    let says = || goes_stale("shown", "initial", "List<string> shown");
    SHOWN.assert_mistakes(vec![
        (
            at_once,
            says(),
            "Action<void, Note> save = action(() => addNote(NewNote { title: initial }))",
        ),
        (
            at_once,
            says(),
            "Form<NewNote, Note, never> other = formFor(addNote, start: () => { title: initial })",
        ),
        (
            at_once,
            says(),
            "Button save = Button { label: \"Save\", press: () => log.info(\"seen\", initial: initial) }",
        ),
        (
            at_once,
            says(),
            "List<() => string> labels = [() => initial, () => query]",
        ),
        // Only its own code says when a function of yours calls it.
        (
            at_once,
            says(),
            "Button save = button(() => log.info(\"seen\", initial: initial))",
        ),
    ]);
}

/// Each of these is right: what it reads can't change, or it runs again when it does.
#[test]
fn a_plain_value_reads_what_stays_the_same() {
    SHOWN.assert_mistakes(vec![
        // State starts from a prop, and goes its own way from there.
        (
            "number left = «count»",
            goes_stale("left", "count", "number left"),
            "mut number left = count\n<button on:click=@{() => left -= 1}>@{left}</button>",
        ),
        // Another plain value, one from the top of the file, and a read without an argument that changes.
        (
            "number most = limit * «count»",
            goes_stale("most", "count", "number most"),
            "number most = limit * 2\nnumber more = most + 1",
        ),
        (
            "Async<string> title = getTitle(«query»)",
            goes_stale("title", "query", "Async<string> title"),
            "Async<string> title = getTitle(\"tea\")",
        ),
        // A function reads it when it's called.
        (
            "number next = «clicks» + 1",
            goes_stale("next", "clicks", "number next"),
            "() => number next = () => clicks + 1",
        ),
        (
            "string first = «names»[0] ?? initial",
            goes_stale("first", "names", "string first"),
            "function string first() {\n  string name = names[0] ?? initial\n  return name\n}",
        ),
    ]);
}

/// "Everywhere else the code runs again when it's needed, so a plain declaration there may read anything."
#[test]
fn a_plain_value_in_a_function_a_branch_or_an_insertion_reads_anything() {
    let in_the_body = || goes_stale("next", "clicks", "number next");
    let wrong = "number next = «clicks» + 1";
    SHOWN.assert_mistakes(vec![
        (
            wrong,
            in_the_body(),
            "<button on:click=@{() => {\n  number next = clicks + 1\n  clicks = next\n}}>Next</button>",
        ),
        (
            wrong,
            in_the_body(),
            "if (online) {\n  number next = clicks + 1\n  <p>@{next}</p>\n}",
        ),
        (
            wrong,
            in_the_body(),
            "for (string name of names; key name) {\n  number next = clicks + name.length\n  <p>@{next}</p>\n}",
        ),
        (
            wrong,
            in_the_body(),
            "match (plan) {\n  Free => {\n    number next = clicks + 1\n    <p>@{next}</p>\n  }\n  Pro => nothing\n}",
        ),
        (
            wrong,
            in_the_body(),
            "<p>@{\n  number next = clicks + 1\n  \"@{next} clicks\"\n}</p>",
        ),
        (
            wrong,
            in_the_body(),
            "effect {\n  number next = clicks + 1\n  log.debug(\"next\", next: next)\n}",
        ),
        // The block of a `derived` runs again as a whole.
        (
            wrong,
            in_the_body(),
            "derived number next = if (online) {\n  number one = clicks + 1\n  one * 2\n} else { 0 }",
        ),
    ]);
}

/// "A page's route parameters are fixed for the instance, because a new URL makes a new page."
#[test]
fn a_page_reads_its_route_parameters() {
    let page = InProject {
        path: "routes/blog/[slug]/page.lr",
        item: "Blog",
        before: "\
import { getTitle } from \"~/lib/notes.server\"
page Blog(string slug) {
  mut number clicks = 0",
        ..SHOWN
    };
    page.assert_mistakes(vec![
        (
            "string twice = \"@{slug} @{«clicks»}\"",
            goes_stale("twice", "clicks", "string twice"),
            "string twice = \"@{slug} @{slug}\"",
        ),
        (
            "Async<string> title = getTitle(\"@{«clicks»}\")",
            goes_stale("title", "clicks", "Async<string> title"),
            "Async<string> title = getTitle(slug)",
        ),
        // The address of another page is another page, with a first value of its own.
        (
            "string twice = \"@{«clicks»}\"",
            goes_stale("twice", "clicks", "string twice"),
            "url mut string shown = slug",
        ),
    ]);
}

#[test]
fn the_first_value_of_a_url_field_is_always_the_same() {
    let from = |name, read| -> Says {
        let message: Message = T032::UrlDefault { name, read }.into();
        message.into()
    };
    SHOWN.assert_mistakes(vec![
        (
            "url mut string q = «initial»",
            from("q", "initial"),
            "url mut string q = \"\"",
        ),
        (
            "url mut string q = «user».name",
            from("q", "user"),
            "url mut string? q",
        ),
        (
            "url mut number page = «clicks»",
            from("page", "clicks"),
            "url mut number page = 1",
        ),
        (
            "url mut Plan shown = «plan»",
            from("shown", "plan"),
            "url mut Plan shown = Free",
        ),
        (
            "url mut number page = «twice»",
            from("page", "twice"),
            "url mut number page = limit",
        ),
        // Only the address has to have one first value for all who open it.
        (
            "url mut string q = «initial»",
            from("q", "initial"),
            "mut string q = initial\n<input field=@{q} aria-label=\"q\" />",
        ),
    ]);
}
