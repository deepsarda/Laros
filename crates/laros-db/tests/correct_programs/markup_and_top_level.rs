//! Markup, and a file's top level, that look like another language's code.

use crate::assert_correct;

correct! {
    /// Code in attributes and holes, and texts that only look like code.
    markup_with_code_and_texts_like_code_has_no_error: [
        (
            "components/A.component.lr",
            r#"import { B, Todo } from "./B.component"
component A(Todo todo, List<Todo> todos, number a, number b, string name) {
  mut number count = 0
  mut boolean open = false
  derived Todo made = Todo { title: "a", done: a < b }
  <div class="a > b, x = 1, new Foo()" hidden=@{a > b}>
    <button on:click=@{() => count = 1}>+</button>
    <button on:click=@{() => { count = 1 }}>+</button>
    <button on:click=@{() => { count = 1; open = !open }}>+</button>
    <button on:click=@{() => count += 1}>a > b</button>
    <button on:click=@{() => {
      count += 1
      open = a < b
    }} disabled=@{a < b || count > 3}>x -> y</button>
    <B todo=@{Todo { title: "a", done: true }} on:changed=@{() => count = 2} max=@{if (a > b) a else b} />
    <B todo=@{made} on:changed=@{() => {}} max=@{a - 1} />
    @if (a > b) { <p>a > b</p> } else if (a < b && b > 1) { <p>b</p> } else { <p>c = d</p> }
    @for (Todo t of todos; key t.title) { <p>@t.title @{if (t.done && a > b) "x" else "y"} and not in new</p> }
    <p>@{if (todos.filter((Todo t) => t.done).length > 1) "many" else "few"} @{if (a > b) "more" else "less"} @{count -1}</p>
    <p>x = 1, a -> b, \{ y = 2 \}, new Todo() \{ Title = "b" \}, user->name</p>
    @match (a) { 1 => <p>one</p>; _ => <p>@name</p> }
  </div>
}
"#,
        ),
        (
            "components/B.component.lr",
            r#"record Todo { string title, boolean done }
component B(Todo todo, (() => void) changed, number max) {
  <p on:click=@{changed}>@todo.title @max</p>
}
"#,
        ),
    ],

    /// Behind a `(`, a `:` or a `,` two slashes are JavaScript's pattern in code only. In a text, in the end of a
    /// tag, in a path and in a style they're what they always were.
    slashes_outside_of_code_have_no_error: [
        (
            "components/A.component.lr",
            r#"component A(number a, number b, string href) {
  <p title="(/a/b, /c/)">Open (/a/b/) or [/a/], as in: /etc/hosts, /usr/bin = /bin/ && /lib/ => /a/</p>
  <p>(/day: @{a / b / 2}, @{b}/@{a}/)</p>
  <p><a href="/a/b">km/h, 24/7/365</a><br /><img src="/a/b.png" alt="/" /><a href=@{"/a/@{b}/"}>c</a></p>
  <div>@if (a / b / 2 > 1) { <p>(/a/)<br />, /b/</p> } else { <p>/</p> }</div>
  style {
    .a { background: url(/a/b.png); grid-area: 1 / 2 / 3; aspect-ratio: 16 / 9; }
    .b { mask: url("/a/b.svg"), url(/c/d.svg); font: 1rem/1.5 serif; }
  }
}
"#,
        ),
        (
            "routes/users/page.lr",
            r#"<!-- (/users/) -->
page Users() {
  <p>/users/</p>
}
"#,
        ),
        ("routes/a/[b]/page.lr", "page Day(string b) { <p>@b</p> }\n"),
        ("static/a/b.png", ""),
    ],

    /// "Elements that HTML never closes, the `void_name`s like `<br>`, `<img>` and `<input>`, count as closed
    /// straight away" (Language specification → Markup → Tags, rule 3). This page has all 13 of them.
    elements_that_html_never_closes_have_no_error: [(
        "routes/museum/page.lr",
        r##"page Museum() {
  <base href="/museum/">
  <article itemscope>
    <meta itemprop="name" content="The museum">
    <link itemprop="url" href="/museum">
    <p>First line<br>and a very<wbr>long<wbr>word</p>
    <hr>
    <img src="/plan.png" alt="The rooms" usemap="#rooms">
    <map name="rooms"><area shape="rect" coords="0,0,9,9" href="/museum/hall" alt="The hall"></map>
    <video controls>
      <source src="/tour.mp4" type="video/mp4">
      <track src="/tour.vtt" kind="captions" label="English">
    </video>
    <embed src="/plan.pdf" type="application/pdf">
    <table><colgroup><col span="2"><col></colgroup><tbody><tr><td>Hall</td><td>1</td></tr></tbody></table>
    <label>Name <input name="visitor"></label>
  </article>
}
"##,
    ),
    ("routes/museum/hall/page.lr", "page Hall() { <h1>The hall</h1> }\n"),
    ("static/plan.png", ""),
    ("static/tour.mp4", ""),
    ("static/tour.vtt", ""),
    ("static/plan.pdf", "")],

    /// "Type arguments and type parameters open on the line of the name they belong to" (Language specification →
    /// Lexical structure → Statements and line breaks), so `Plan.Pro` with `<Button>save` below it is no type and name.
    an_element_below_a_value_on_a_line_of_its_own_has_no_error: [
        (
            "components/plans.component.lr",
            r#"import { Button } from "./button.component"
union Plan = Free | Pro
component Plans(boolean paid) {
  Plan best =
    Plan.Pro
  <Button>save</Button>
  derived Plan shown = if (paid) best else
    Plan.Free
  <Button>cancel</Button>
  match (shown) {
    Pro => <p>You have everything.</p>
    Free => <p>You have the basics.</p>
  }
}
"#,
        ),
        (
            "components/button.component.lr",
            "component Button(Markup children) {\n  <button>@{children}</button>\n}\n",
        ),
    ],

    records_maps_and_methods_at_a_files_top_level_have_no_error: [(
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
    )],
}

/// "None of the words is a keyword, so a value or a function of yours may have the name" (Language
/// specification → Lexical structure → Operators and punctuation). So the `<Duration>` behind `not` is no tag,
/// in an attribute over several lines too, whose end is found by reading ahead.
#[test]
fn a_function_named_like_an_operator_is_called_with_a_type_in_an_attribute_over_several_lines() {
    for (code, file) in functions_named_like_operators() {
        println!("{code}");
        assert_correct(&[(IN_A_COMPONENT, &file)]);
    }
}

/// Where [`functions_named_like_operators`] stand.
pub(crate) const IN_A_COMPONENT: &str = "components/A.component.lr";

/// Calls of functions that are named like operators, each with the component that it stands in.
pub(crate) fn functions_named_like_operators() -> Vec<(String, String)> {
    let in_the_file = "function number not<T>(string text) { return text.length }\n";
    let in_a_lambda =
        "run(() => { function number §<T>(T x) { return size(\"w\") }; return §<string>(\"w\") })";
    let calls = [
        (in_the_file, "§<Duration>(\"w\")", &["not"][..]),
        (
            in_the_file,
            "sum(1, §<Duration>(\"w\"), last: §<Todo>(\"w\"))",
            &["not"],
        ),
        ("", in_a_lambda, &["of", "and", "or", "in", "as", "not"]),
    ];
    let with_each_name =
        |(declared, code, names): (&'static str, &'static str, &'static [&str])| {
            names
                .iter()
                .map(move |name| (declared, code.replace('§', name)))
        };
    let in_a_component = |(declared, code): (&str, String)| {
        let file = format!(
            r#"record Todo {{ string title }}
{declared}function number sum(number first, number second, number last) {{ return first + second + last }}
function number size(string text) {{ return text.length }}
function number run(() => number go) {{ return go() }}
component A() {{
  <p title="a
  @{{{code}}}">b</p>
}}
"#
        );
        (code, file)
    };
    let calls = calls.into_iter().flat_map(with_each_name);
    calls.map(in_a_component).collect()
}
