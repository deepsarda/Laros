//! Markup, and a file's top level, that look like another language's code.

use crate::assert_correct;

/// Code in attributes and holes, and texts that only look like code.
#[test]
fn markup_with_code_and_texts_like_code_has_no_error() {
    assert_correct(&[
        (
            "components/A.component.lr",
            r#"import { B, Todo } from "./B.component"
component A(Todo todo, List<Todo> todos, number a, number b, string name) {
  mut number count = 0
  mut boolean open = false
  Todo made = Todo { title: "a", done: a < b }
  <div class="a > b, x = 1, new Foo()" hidden=@{a > b}>
    <button on:click=@{() => count = 1}>+</button>
    <button on:click=@{() => { count = 1 }}>+</button>
    <button on:click=@{() => { count = 1; open = !open }}>+</button>
    <button on:click=@{() => count += 1}>a > b</button>
    <button on:click=@{() => {
      count += 1
      open = a < b
    }} disabled=@{a < b || count > 3}>x -> y</button>
    <B todo=@{Todo { title: "a", done: true }} on=@{() => count = 2} max=@{if (a > b) a else b} />
    <B todo=@{made} on=@{() => {}} max=@{a - 1} />
    @if (a > b) { <p>a > b</p> } else if (a < b && b > 1) { <p>b</p> } else { <p>c = d</p> }
    @for (Todo t of todos; key t.title) { <p>@t.title @{t.done && a > b} and not in new</p> }
    <p>@{todos.filter((Todo t) => t.done).length > 1} @{a > b} @{count -1}</p>
    <p>x = 1, a -> b, \{ y = 2 \}, new Todo() \{ Title = "b" \}, user->name</p>
    @match (a) { 1 => <p>one</p>; _ => <p>@name</p> }
  </div>
}
"#,
        ),
        (
            "components/B.component.lr",
            r#"record Todo { string title, boolean done }
component B(Todo todo, (() => void) on, number max) {
  <p on:click=@{on}>@todo.title @max</p>
}
"#,
        ),
    ]);
}

#[test]
fn records_maps_and_methods_at_a_files_top_level_have_no_error() {
    assert_correct(&[(
        "lib/a.lr",
        r#"record Point { number x, number y }
record Named { Point at, (() => number) go }
Point origin = Point { x: 0, y: 0 }
Map<string, number> sizes = { "a": 1, "b": 2 }
Map<string, Point> places = { "a": Point { x: 1, y: 1 }, "b": origin }
List<Point> all = [origin, Point { x: 1, y: 2 }]
(number) => number double = (number x) => x * 2
boolean big = 1 < 2 && 3 > 2
Named named = Named { at: Point { x: 1, y: 2 }, go: () => 1 }
Set<string> words = Set("new", "not", "in")
impl Point {
  function Point moved(number by) { return Point { x: self.x + by, y: self.y - by } }
  function boolean above(Point other) { return self.y > other.y && self.x < other.x }
}
"#,
    )]);
}
