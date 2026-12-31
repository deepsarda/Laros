//! Records, maps, lambdas, comparisons and calls that look like another language's.

correct! {
    /// A record stands where C# writes `new`, and a lambda in a component may assign the component's state, with
    /// braces or without.
    records_lists_and_lambdas_in_every_place_have_no_error: [
        (
            "lib/a.lr",
            r#"record Tag { string name }
record Todo { string title, boolean done, List<Tag> tags }
record Handler { (() => void) run, ((number) => number) twice }
function void take(Todo todo) {}
function void takes(Todo a, number n, Todo b) {}
function void run(() => void go) {}
function void each(List<number> l, (number) => void go) {}
function number pick(number a, number b, boolean c) { return a }
function void f(Todo todo, List<Todo> todos, List<number> xs, number a, number b, number c, Map<string, number> m, string? maybe) {
  take(Todo { title: "a", done: true, tags: [] })
  take(Todo {
    title: "a"
    done: true
    tags: [Tag { name: "x" }, Tag { name: "y" }]
  })
  take(Todo { title: "a", done: true, tags: [], })
  take(todo: Todo { title: "a", done: a < b, tags: [Tag { name: "x" }] })
  takes(Todo { title: "a", done: true, tags: [] }, 1, Todo { title: "b", done: !true, tags: [] })
  takes(a: Todo { title: "a", done: true, tags: [] }, n: 1, b: Todo { title: "b", done: false, tags: [] })
  takes(
    Todo { title: "a", done: true, tags: [] },
    a + 1,
    Todo { title: "b", done: false, tags: [] },
  )
  log.info("a", title: Todo { title: "a", done: true, tags: [] }.title)
  log.info("a", title: (Todo { title: "a", done: true, tags: [] }).title)
  Todo made = Todo { title: "a", done: a > b, tags: [] }
  mut Todo other = Todo { title: "a", done: a < b && b > c, tags: [] }
  other = Todo { title: "b", done: true, tags: [] }
  List<Todo> all = [Todo { title: "a", done: true, tags: [] }, made, other]
  Map<string, Todo> named = { "a": Todo { title: "a", done: true, tags: [] }, "b": made }
  Map<string, () => void> actions = { "a": () => log.info("a"), "b": () => { log.info("b") } }
  if (todo == Todo { title: "a", done: true, tags: [] }) { log.info("same") }
  run(() => {})
  run(() => log.info("a"))
  Handler h = Handler { run: () => log.info("x"), twice: (number x) => x * 2 }
  Handler k = Handler {
    run: () => { log.info("x") }
    twice: (number x) => { x * 2 }
  }
  List<number> d = xs.map((number x) => x * 2).filter((number x) => x > 1 && x < 9)
  List<Todo> made2 = xs.map((number x) => Todo { title: "a", done: x > 1, tags: [] })
  List<Map<string, number>> maps = xs.map((number x) => { "a": x })
  List<string> titles = todos.filter((Todo t) => t.done).map((Todo t) => t.title)
  log.info("all", made: made, all: all, named: named, d: d, made2: made2, maps: maps, titles: titles)
}
"#,
        ),
        (
            "ui/changes.component.lr",
            r#"import { each, run } from "~/lib/a"
component Changes(List<number> xs, number a, number b) {
  mut number n = 0
  function void change() {
    run(() => n = 1)
    run(() => { n = 1 })
    run(() => { n = 1; log.info("x") })
    run(() => {
      n = 1
      n += 1
    })
    run(go: () => n = 1)
    run(go: () => { n = a })
    run(go: () => {
      n = a
      run(() => { n = b })
    })
    run(() => run(() => n = 2))
    each(xs, (number x) => n = x)
    each(xs, (number x) => { n = x })
    each(l: xs, go: (number x) => { n = x * 2 })
  }
  <button on:click=@{() => change()}>@{n}</button>
}
"#,
        ),
    ],

    /// C#'s layout: "where a `{` on the next line holds a field's `name:` first, or nothing, it goes on with
    /// the type above it" (Language specification → Lexical structure → Statements and line breaks).
    a_records_braces_on_the_line_below_its_type_have_no_error_in_any_place: [
        (
            "lib/todos.lr",
            r#"record Todo {
  string id
  string title = ""
}
record Box<T> { T value }
record Blank { }
record Outer {
  Todo inner = Todo
  {
    id: "o"
  }
  number other = 1
}
Todo first = Todo
{
  id: "a",
  title: "First"
}
function Todo make(string id, string title)
{
  Todo t = Todo
  {
    id: id,
    title: title
  }
  return t
}
function Todo returned(string id)
{
  return Todo
  {
    id: id
    title: "x"
  }
}
function List<Todo> places(string id, boolean isNew)
{
  mut Todo t = first
  t = Todo
  {
    id: id
  }
  (Todo) => Todo copy = (Todo old) => Todo
  {
    id: old.id
  }
  Box<number> box = Box
  {
    value: 1
  }
  Blank blank = Blank
  {
  }
  Outer outer = Outer
  {
    inner: Todo
    {
      id: "i"
    }
    other: box.value
  }
  Todo either = if (isNew) Todo
  {
    id: "n"
  }
  else Todo
  {
    id: "e"
  }
  log.info("made", blank: blank, outer: outer)
  return [copy(t), either, returned(id: id), Todo
  {
    id: "l"
  }]
}
"#,
        ),
        (
            "ui/card.component.lr",
            r#"import { Todo } from "~/lib/todos"
component Card(Todo todo = Todo
{
  id: "c"
})
{
  mut Todo mine = Todo
  {
    id: todo.id
  }
  <p>@{mine.title}</p>
}
"#,
        ),
    ],

    /// `raise` fits "anywhere a value or markup is expected" (Language specification → Expressions → raise and
    /// notFound), so a lambda in a lambda can end in one. Both belong to a body that the page shows. A lambda that
    /// another one gives back has no page, so it can't raise (Effects and contexts, "Functions as values", rule 2).
    a_lambda_in_a_lambda_that_raises_has_no_error: [(
        "components/files.component.lr",
        r#"union Fault = Missing | Locked
component Files(List<string> names, RequestError<Fault> broken) {
  (string) => Markup shown = (string name) => {
    () => Markup missing = () => raise broken
    return if (name.isEmpty) missing() else <b>@{name}</b>
  }
  for (string name of names; key name) {
    <p>@{shown(name)}</p>
  }
}
"#,
    )],

    /// `g(a < b, c > (d))` compares twice: `a` isn't a generic function.
    comparisons_beside_brackets_and_commas_have_no_error: [(
        "lib/a.lr",
        r#"function boolean g(boolean x, boolean y) { return x }
function number one(boolean x) { return 1 }
function void f(number a, number b, number c, number d, List<number> l) {
  boolean p = a < b
  boolean q = a < b && c > d
  boolean r = (a < b) == (c > d)
  boolean s = g(a < b, c > d)
  boolean t = g(a < b, c > (d))
  boolean u = g(a<b, c>d)
  boolean v = g(x: a < b, y: c > d)
  boolean w = a < -b || a > -c
  boolean x = a - 1 > b
  boolean y = a -1 >b
  boolean z = a > b - 1 && b > 1
  boolean aa = l[0] == a || a <= b && b >= c
  List<boolean> many = [a < b, c > d, a<b, c>d]
  Map<string, boolean> m = { "a": a < b, "b": c > d }
  if (a < b) { log.info("a") }
  if (a<b && c>d) { log.info("a") }
  if (a < b || c > d) { log.info("a") } else if (a > b) { log.info("b") } else { log.info("c") }
  while (a > b) { log.info("x") }
  number e = if (a < b) c else d
  number k = if (a > b) a - b else -b
  number minus = a - -b
  number i = one(a < b) - one(c > d)
  number j = a-b
  number n = a -b
  log.info("all", p: p, q: q, r: r, s: s, t: t, u: u, v: v, w: w, x: x, y: y, z: z, aa: aa, many: many, m: m, e: e, k: k, minus: minus, i: i, j: j, n: n)
}
"#,
    )],

    /// Two divisions on a line, with each kind of value in front, look like JavaScript's pattern between slashes.
    divisions_in_a_row_have_no_error: [(
        "lib/a.server.lr",
        r#"import { steps } from "step-counter"
record Box { number width }
function Result<number, string> load() { return Ok(1) }
function Result<number, string> f(number a, number b, List<number> l, Box box, Duration t) {
  number c = a / b / 2
  number d = (a) / 2 / b
  number e = (a + b) / 2 / (b / 2)
  number g = -a / 2 / b
  number h = (l[0] ?? 1) / 2 / a
  number i = f2(a) / 2 / f2(b / 2)
  number j = load()? / 2 / a
  number k = box.width / 2 / box.width
  number m = 100 / 2 / 5
  Duration n = 6s / 2 / 3
  number o = 10pct / 2pct / 3
  number p = "a, b".length / 2 / a
  number q = Box { width: 1 }.width / 2 / a
  number r = match (a) { 1 => a / 2 / b; _ => b / 2 / a }
  number s = steps.return / 2 / b
  number u = steps. return / 2 / b
  number w = a <!-- (or b, --> / 2 / b
  number x = a
    / 2
    / b
  List<number> y = [a / 2 / b, a/2/b, a /2/ b]
  Map<string, number> z = { "a": a / 2 / b, "/": b / 2 / a }
  if (a / 2 / b > 1 && b / 2 / a > 1) { log.info("halves", of: "@{a / 2 / b} of /a/b") }
  log.info("a", c: c / 2 / a, d: d, e: e, g: g, h: h, i: i, j: j, k: k, m: m, n: n, o: o, p: p, q: q, r: r)
  log.info("b", s: s, u: u, w: w, x: x, y: y, z: z, t: t / 2 / 3)
  return Ok(a / 2 / b)
}
function number f2(number n) { return n }
"#,
    )],

    /// A named argument's `:` stands beside comparisons, texts that hold a `:`, and lambdas.
    named_arguments_have_no_error: [(
        "lib/a.lr",
        r#"union Size = Small | Large
record Box { number w, string label }
function number area(number w, number h = 1, string label = "", boolean on = false, List<number> xs = [], (() => void)? then = null) { return w }
function void f(number a, number b, number w) {
  number c = area(w: 1)
  number d = area(w: a, h: b)
  number e = area(w: w, h: w)
  number g = area(a, h: b, label: "x: y = z")
  number i = area(a, on: a < b, xs: [a, b])
  number j = area(a, xs: xs2(n: 1))
  number k = area(w: area(w: 1, h: 2), h: area(w: 2))
  number l = area(
    w: 1,
    h: 2,
  )
  number m = area(1, then: () => { log.info("a") })
  number n = area(1, then: () => log.info("a"), h: 2)
  number o = area(w: if (a > b) a else b, h: -a)
  number p = area(w: (a), on: !(a > b), h: a - b)
  number q = area(1, on: a == b)
  number r = area(1, on: a != b && a <= b)
  log.info("all", c: c, d: d, e: e, g: g, i: i, j: j, k: k, l: l, m: m, n: n, o: o, p: p, q: q, r: r)
}
function List<number> xs2(number n) { return [n] }
"#,
    )],

    generic_types_indexes_and_minus_signs_have_no_error: [(
        "lib/a.lr",
        r#"record Todo { string title }
function void f(List<number> xs, number a, number b, (number) => number g, List<List<number>> grid, List<Todo> todos) {
  Set<string> s = Set<string>()
  Set<string> s2 = Set("a", "b")
  Set<number> s3 = Set.from(xs)
  List<number> l = []
  List<number> r = List.range(0, xs.length - 1)
  number c = g(a)
  number d = g(g(a) - 1)
  number e = (grid[a] ?? [])[b] ?? 0
  number h = ((grid[a - 1] ?? [])[b + 1] ?? 0) - ((grid[0] ?? [])[0] ?? 0)
  mut List<List<number>> cells = grid
  cells[a - 1][b + 1] = -1
  number i = (a - b) * (a + b)
  number j = -(a) - (-b)
  number k = xs[xs.length - 1] ?? 0
  number m = xs.map((number x) => x - 1)[0] ?? 0
  (number) => number twice = (number x) => x * 2
  () => void nothing2 = () => {}
  List<(number) => number> fs = [(number x) => x, twice, (number x) => { x }]
  List<string> titles = [Todo { title: "a" }.title, "b"]
  List<List<number>> nested = [[1, 2], [a, b], []]
  string t = "@{a - b} @{if (a > b) "x" else "y"} @{Todo { title: "a" }.title}"
  string u = "a -> b, a => b, not a in b, { x = 1 }, new Todo()"
  log.info("all", s: s, s2: s2, s3: s3, l: l, r: r, c: c, d: d, e: e, h: h, i: i, j: j, k: k, m: m, titles: titles, nested: nested, cells: cells, t: t, u: u, todos: todos)
}
"#,
    )],

    /// `Set<string,>()` is a call with one type, and no comparison with a comma behind it.
    a_comma_behind_the_last_type_has_no_error: [(
        "lib/a.lr",
        r#"function Set<string> none() {
  return Set<string,>()
}
function Map<string, number,> counts(
  List<
    string,
  > words,
) {
  return {}
}
"#,
    )],

    /// The lambdas that assign stand in a component, which owns its state "from everything in its body" (Language
    /// specification → Statements → Assignment, rule 4), and so do the timers.
    lambdas_and_braces_as_arguments_have_no_error: [
        (
            "lib/a.lr",
            r#"record Opts { (() => void) done, List<number> xs }
function void go(Opts o) {}
function void two((() => void) a, (() => void) b) {}
function void many(Map<string, List<number>> m, (number, number) => number f2) {}
function void f(number a) {
  many({ "a": [1, 2], "b": [] }, (number x, number y) => x - y)
  many(m: { "a": [a - 1] }, f2: (number x, number y) => { x - y })
  many({}, (number x, number y) => if (x > y) x else y)
}
"#,
        ),
        (
            "ui/changes.component.lr",
            r#"import { Opts, go, two } from "~/lib/a"
component Changes(number a, number b) {
  mut number n = 0
  function void change() {
    go(Opts { done: () => n = 1, xs: [1, 2] })
    go(Opts { done: () => { n = 1 }, xs: [] })
    go(Opts {
      done: () => {
        n = a
      }
      xs: [a, b]
    })
    two(() => n = 1, () => n = 2)
    two(() => { n = 1 }, () => { n = 2 })
    two(a: () => n = 1, b: () => { n = 2 })
    two(
      () => {
        n = 1
      },
      () => {
        n = 2
      },
    )
    after (1s) { n = 1 }
    every (1s) { n = n + 1 }
  }
  <button on:click=@{() => change()}>@{n}</button>
}
"#,
        ),
    ],

    /// An `await` stands anywhere in the value of a `derived` (Language specification → Expressions → await,
    /// rule 1), and the call that an action runs needs none (Calls, rule 7).
    awaits_in_every_place_of_a_deriveds_value_have_no_error: [
        (
            "routes/blog/[slug]/[open]/page.lr",
            r#"import { Post, addTodo, getPost, getPosts, getRate } from "~/lib/posts.server"
page Blog(string slug, boolean open) {
  derived Post post = await getPost(slug)
  derived number rate = 1 + (await getRate(slug)) * 2
  derived number both = await getRate(slug) / await getRate(post.title)
  derived string title = (await getPost(slug)).title.trim()
  derived Post chosen = if (open) { await getPost(slug) } else { await getPost("tea") }
  derived Post short = if (open) await getPost(slug) else await getPost("tea")
  derived number matched = match (open) { true => await getRate(slug); false => 1 }
  derived List<string> titles = (await getPosts()).map((Post one) => one.title)
  derived number behind = titles.filter((string one) => one != slug).length + await getRate(slug)
  derived List<Post> all = [await getPost(slug), await getPost("tea")]
  derived string text = "@{(await getPost(slug)).title}: @{await getRate(slug)}"
  Async<Post> loading = getPost(slug)
  derived Post loaded = await loading
  Action<void, void> add = action(() => addTodo(slug))
  <button on:click=@{() => add.run()}>Add</button>
  <h1>@{post.title} @{rate + both + matched + behind} @{title} @{chosen.title} @{short.title}</h1>
  <p>@{titles.join(", ")} @{all.length} @{text} @{loaded.title}</p>
}
"#,
        ),
        (
            "routes/blog/layout.lr",
            r#"import { getRate } from "~/lib/posts.server"
layout Blog(Markup children) {
  derived number rate = await getRate("tea")
  <main>@rate @{children}</main>
}
"#,
        ),
        (
            "lib/posts.server.lr",
            r#"record Post { string title }
@public
expose function Post getPost(string slug) { return Post { title: slug } }
@public
expose function List<Post> getPosts() { return [getPost("tea"), getPost("coffee")] }
@public
expose function number getRate(string slug) { return getPost(slug).title.length }
@public
expose function void addTodo(string text) { log.info("todo", text: text) }
"#,
        ),
    ],
}
