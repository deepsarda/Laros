//! The parts of a body, and the steps that each one's id is made of: "a part is named by its steps: the positions it sits
//! under, from its body's root, each named by what it is" (Compiler → 14. Keys and the route graph → Part skeletons →
//! Steps: how each part is named in its body).

use laros_db::graph::skeleton::skeleton_shape;
use laros_db::{ItemId, LarosDb, file_items};
use laros_graph::skeleton::print_shape;

use crate::apps::{app, errors_of};
use crate::routes::{path, project};

/// The skeleton of `name` as text, with one space between two words. Empty for a declaration that shows nothing.
pub(crate) fn skeleton(db: &LarosDb, file: &str, name: &str) -> String {
    let items = file_items(db, db.laros_file(&path(file)).expect("a Laros file"));
    let mut named = items.all_items().filter(|item| {
        let ident = item.key.name.ident();
        ident.is_some_and(|ident| ident.as_str() == name)
    });
    let found = named
        .next()
        .unwrap_or_else(|| panic!("no `{name}` in {file}"));
    let shape = skeleton_shape(db, ItemId::new(db, found.key.clone()));
    let text = shape.map_or_else(String::new, |shape| print_shape(&shape));
    let lines = text
        .lines()
        .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "));
    lines.collect::<Vec<_>>().join("\n")
}

/// Checks the skeleton of the first declaration of `file`, which has no error.
#[track_caller]
pub(crate) fn check(file: &str, name: &str, text: &str, wanted: &[&str]) {
    let db = project(&[(file, text)]);
    assert_eq!(errors_of(&db), [""; 0], "{text}");
    assert_eq!(skeleton(&db, file, name), wanted.join("\n"), "{text}");
}

pub(crate) const FILE: &str = "ui/it.component.lr";

/// The arm for `Pending` is fixed, and `Done(null)` shows nothing. It's still the first arm for `Done`.
#[test]
fn the_link_of_the_cart_badge_stands_in_the_second_arm_for_done() {
    let db = app("product_page", &[]);
    assert_eq!(
        skeleton(&db, "routes/layout.lr", "CartBadge"),
        "0 root Body CartBadge\n\
         1 match in 0 Part match cart#0\n\
         2 element in 1 Arm Done#1 › Part a#0"
    );
}

#[test]
fn what_never_changes_is_no_part_and_what_shows_nothing_has_no_skeleton() {
    let fixed = "component It() { <section><p class=\"note\">Tea</p></section> }";
    check(FILE, "It", fixed, &["0 root Body It"]);
    check(
        FILE,
        "It",
        "component It() { nothing }",
        &["0 root Body It"],
    );
    let store = "store Basket { mut number count = 0 }";
    check(
        "ui/basket.store.lr",
        "Basket",
        store,
        &["0 root Body Basket"],
    );
    let helper = "function Markup it(string text) { return <b>@{text}</b> }";
    let shown = ["takes text", "0 root Body it", "1 element in 0 Part b#0"];
    check("ui/it.lr", "it", helper, &shown);
    check(
        "ui/it.lr",
        "it",
        "function string it(string text) { return text }",
        &[],
    );
    check("ui/it.lr", "It", "record It { string text }", &[]);
}

/// "`nth` counts the steps of the same kind and name among the siblings under the same previous step."
#[test]
fn equal_steps_are_numbered_below_the_same_step_and_not_below_another() {
    check(
        FILE,
        "It",
        "\
component It(number a, boolean open) {
  <p>@{a}</p>
  <p>Tea</p>
  <section>
    <p>@{a} and @{a}</p>
    <b>@{a}</b>
  </section>
  <div class=@{\"box-@{a}\"}><p>@{a}</p><p>@{a}</p></div>
  if (open) { <p>@{a}</p> } else {
    <p>@{a}</p>
    <p>@{a}</p>
  }
  if (open) { <b>@{a}</b> }
  if (a > 1) { <b>@{a}</b> }
  if (a > 2) { <b>@{a}</b> }
}
",
        &[
            "takes a, open",
            "0 root Body It",
            "1 element in 0 Part p#0",
            "2 element in 0 Part p#1",
            "3 element in 0 Part b#0",
            "4 element in 0 Part div#0",
            "5 element in 4 Part p#0",
            "6 element in 4 Part p#1",
            "7 if in 0 Part if open#0",
            "8 element in 7 If then › Part p#0",
            "9 element in 7 If else › Part p#0",
            "10 element in 7 If else › Part p#1",
            "11 if in 0 Part if open#1",
            "12 element in 11 If then › Part b#0",
            "13 if in 0 Part if#0",
            "14 element in 13 If then › Part b#0",
            "15 if in 0 Part if#1",
            "16 element in 15 If then › Part b#0",
        ],
    );
}

/// An `else if` is another `if`, in the `else` of the first.
#[test]
fn an_else_if_stands_in_the_else_around_it() {
    check(
        FILE,
        "It",
        "\
component It(boolean one, boolean two, number a) {
  if (one) { <p>@{a}</p> }
  else if (two) { <p>@{a}</p> }
  else { <p>@{a}</p> }
}
",
        &[
            "takes one, two, a",
            "0 root Body It",
            "1 if in 0 Part if one#0",
            "2 element in 1 If then › Part p#0",
            "3 if in 1 If else › Part if two#0",
            "4 element in 3 If then › Part p#0",
            "5 element in 3 If else › Part p#0",
        ],
    );
}

/// "Each row's parts sit under a `For t` step that carries the row's key." The key is only known when it runs.
#[test]
fn what_a_loop_repeats_stands_in_a_row_with_a_key() {
    check(
        FILE,
        "It",
        "\
component It(List<Todo> todos) {
  <ul>@for (Todo t of todos; key t.id) {
    <li>@{t.title}
      @for (string tag of t.tags; key tag) { <i>@{tag}</i> }
    </li>
    <li>@{t.id}</li>
  }</ul>
  for (Todo t of todos; key t.id) { <hr /> }
}
record Todo { string id; string title; List<string> tags }
",
        &[
            "takes todos",
            "0 root Body It",
            "1 for in 0 Part for t#0",
            "2 element in 1 For t keyed › Part li#0",
            "3 for in 2 Part for tag#0",
            "4 element in 3 For tag keyed › Part i#0",
            "5 element in 1 For t keyed › Part li#1",
            "6 for in 0 Part for t#1",
        ],
    );
}

/// "A `match` on `cart` is `Part` `match cart`, and one on a field is its names joined by dots … Anything else a `match`
/// or an `if` tests, like a call, gives no name."
#[test]
fn a_match_is_named_by_what_it_tests_and_its_arms_by_their_cases() {
    check(
        FILE,
        "It",
        "\
component It(Todo? one, Async<Todo> loaded, Todo sure) {
  match (one) {
    null   => <p>Nothing</p>
    Todo t => <p>@{t.title}</p>
  }
  match (sure.state) {
    Open        => <p>@{sure.title}</p>
    Shut(0)     => <p>Shut</p>
    Shut(times) => <p>@{times}</p>
  }
  match (loaded) {
    Pending            => <p>Loading…</p>
    Failed(GaveUp(_))  => <p>@{sure.title}</p>
    Failed             => <p>@{sure.title}</p>
    Done(t)            => t.title
  }
  match (stateOf(sure)) {
    Open => <p>@{sure.title}</p>
    Shut => nothing
  }
}
union State = Open | Shut(number times)
record Todo { string title; State state }
function State stateOf(Todo todo) { return todo.state }
",
        &[
            "takes one, loaded, sure",
            "0 root Body It",
            "1 match in 0 Part match one#0",
            "2 element in 1 Arm Todo#0 › Part p#0",
            "3 match in 0 Part match sure.state#0",
            "4 element in 3 Arm Open#0 › Part p#0",
            "5 element in 3 Arm Shut#1 › Part p#0",
            "6 match in 0 Part match loaded#0",
            "7 element in 6 Arm Failed#0 › Part p#0",
            "8 element in 6 Arm Failed#1 › Part p#0",
            "9 text in 6 Arm Done#0 › Part text#0",
            "10 match in 0 Part match#0",
            "11 element in 10 Arm Open#0 › Part p#0",
        ],
    );
}

/// `<main>` and `<div>` have nothing of their own to fill, so they're no parts, and what's inserted there is.
#[test]
fn markup_that_is_inserted_is_a_part_and_the_element_around_it_is_not() {
    let layout = "layout Root(Markup children) { <main>@{children}</main> }";
    let placed = [
        "takes children",
        "0 root Body Root",
        "1 insertion in 0 Children#0",
    ];
    check("routes/layout.lr", "Root", layout, &placed);
    check(
        FILE,
        "It",
        "\
component It(string title, Markup children, Markup? footer = null) {
  <section class=@{title}>
    <div>@{children}</div>
    @{children}
    @if (footer != null) { <footer>@{footer}</footer> }
  </section>
}
",
        &[
            "takes title, children, footer",
            "0 root Body It",
            "1 element in 0 Part section#0",
            "2 insertion in 1 Insert children#0",
            "3 insertion in 1 Insert children#1",
            "4 if in 1 Part if#0",
            "5 insertion in 4 If then › Insert footer#0",
        ],
    );
}

/// "What stands behind a `??` sits in the else of the part made from what's in front of it: `@{heading ?? <h3>…</h3>}` is
/// `Insert heading#0 › If else › Part h3#0`."
#[test]
fn the_markup_behind_two_question_marks_stands_in_the_else_of_what_is_in_front() {
    check(
        FILE,
        "It",
        "\
component It(string word, Markup? heading = null) {
  <header>@{heading ?? <h3>@{word}</h3>}</header>
  <main>@{heading ?? <h3>None</h3>}</main>
}
",
        &[
            "takes word, heading",
            "0 root Body It",
            "1 insertion in 0 Insert heading#0",
            "2 element in 1 If else › Part h3#0",
            "3 insertion in 0 Insert heading#1",
        ],
    );
}

/// Nobody can tell before it runs which markup a record holds.
#[test]
fn markup_out_of_a_record_is_one_part_whose_content_nobody_knows() {
    check(
        FILE,
        "It",
        "\
component It(Panel panel) { <div>@{panel.body}</div> }
record Panel { string title; Markup body }
",
        &[
            "takes panel",
            "0 root Body It",
            "1 insertion in 0 Insert panel.body#0 (made when it runs)",
        ],
    );
}

#[test]
fn a_page_and_a_layout_say_what_they_require() {
    let db = app("todos", &[]);
    let page = skeleton(&db, "routes/(app)/todos/page.lr", "Todos");
    assert_eq!(page.lines().next(), Some("requires Viewer"));
}

/// "`skeleton_shape` comes out equal when an edit inside a body changes no part, step, use or insertion: a new local, a
/// statement in a handler, a changed literal" (Compiler → 14. Keys and the route graph → Queries, and what an edit
/// rebuilds).
#[test]
fn an_edit_that_moves_no_part_leaves_the_skeleton_equal() {
    let text = "\
component It(boolean open) {
  mut number count = 0
  <button on:click=@{() => count += 1}>One more</button>
  if (open) { <p>@{count}</p> }
}
";
    let shape = |text: &str| {
        let db = project(&[(FILE, text)]);
        assert_eq!(errors_of(&db), [""; 0], "{text}");
        let items = file_items(&db, db.laros_file(&path(FILE)).expect("a Laros file"));
        let first = items.all_items().next().expect("a component").key.clone();
        skeleton_shape(&db, ItemId::new(&db, first)).expect("a skeleton")
    };
    let before = shape(text);
    let no_part_moves = [
        ("component", "<!-- Counts. -->\n\ncomponent"),
        ("  if", "\n  <!-- Only then. -->\n  if"),
        ("One more", "Another one"),
        ("count = 0", "count = 5"),
        ("mut", "string word = \"tea\"\n  mut"),
        (
            "() => count += 1",
            "() => {\n    count += 1\n    log.info(\"More\")\n  }",
        ),
        ("<p>@{count}</p>", "<p>@{count} pieces</p>"),
    ];
    for (from, to) in no_part_moves {
        assert_eq!(before, shape(&text.replacen(from, to, 1)), "`{to}`");
    }
    let some_part_moves = [
        ("<p>@{count}</p>", "<b>@{count}</b>"),
        (
            "<p>@{count}</p>",
            "<p>@{count}</p>\n    <p>@{count}</p>\n  ",
        ),
        ("(boolean open)", "(boolean open, string word)"),
        ("if (open)", "if (!open)"),
        ("{ <p>@{count}</p> }", "{ } else { <p>@{count}</p> }"),
    ];
    for (from, to) in some_part_moves {
        assert_ne!(before, shape(&text.replacen(from, to, 1)), "`{to}`");
    }
}
