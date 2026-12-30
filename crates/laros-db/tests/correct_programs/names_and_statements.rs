//! Names, statements and tests that look like another language's.

correct! {
    /// "None of the words is a keyword, so a value or a function of yours may have the name" (Language
    /// specification → Lexical structure → Operators and punctuation).
    names_that_are_operators_in_other_languages_have_no_error: [(
        "lib/a.lr",
        r#"record Not { number in, number as, number new, number and }
function number in(number a) { log.info("in"); return a }
function number and(number a) { log.info("and"); return a }
function number not(number a) { log.info("not"); return a }
function number typeof(number a) { return a }
function void f(number new, number of, number or, number as, number instanceof, number let, number list, number value) {
  number a = in(1)
  number b = not(1) + and(2)
  number c = or - 1
  number d = new + of - as * instanceof
  number e = in(in(1))
  Not x = Not { in: 1, as: 2, new: 3, and: 4 }
  number g = x.in + x.as + x.new + x.and
  number h = not (a) - 1
  boolean i = new < of && or > as
  List<number> j = [new, of, or, as]
  number k = typeof(1)
  number l = let + list + value
  in(1)
  not(2)
  and(in(3))
  log.info("all", a: a, b: b, c: c, d: d, e: e, g: g, h: h, i: i, j: j, k: k, l: l)
}
"#,
    )],

    /// "These words aren't keywords, so a function of yours may have one as its name" (Language
    /// specification → Statements → Statements of other languages).
    names_that_start_a_statement_in_other_languages_have_no_error: [(
        "lib/a.lr",
        r#"record Switch { boolean throw, number delete, string try, number default }
function number unless(number a) { log.info("unless"); return a }
function number until(number a) { log.info("until"); return a }
function void foreach(List<number> l, (number) => void go) {}
function void loop(() => void go) {}
function number do(number a) { log.info("do"); return a }
function number print(number a) { log.info("print"); return a }
function void f(Switch s, number elif, number func, number var, number const, number then, number end, number begin) {
  number a = unless(1) + until(2) - do(elif)
  loop(() => { log.info("a") })
  foreach([1, 2], (number x) => { log.info("x", x: x) })
  do(1)
  print(func)
  number b = s.delete + s.default - var * const
  boolean c = s.throw && s.try == "catch"
  List<number> d = [then, end, begin]
  if (c) { until(1) } else { unless(2) }
  log.info("all", a: a, b: b, c: c, d: d)
}
"#,
    )],

    /// Each refused operator holds one that Laros has: `|` between a union's members and a pattern's
    /// alternatives, `>>` that closes two types, a `?` before a `:` or a `[`, and `- -`.
    the_operators_that_stand_beside_refused_ones_have_no_error: [(
        "lib/a.lr",
        r#"record Todo { string title, boolean done }
union Shape = Circle(number r) | Square(number side) | Dot
union Item = type Todo | type Text
newtype Text(string)
function number sizeOf(Shape s) {
  return match (s) { Circle(r) | Square(r) => r; Dot => 0 }
}
function void f(List<Todo> todos, Map<string, List<List<number>>> m, string? name, number a, number b, boolean c) {
  mut number n = 0
  mut boolean on = false
  mut string label = ""
  n += 1; n -= 1; n *= 2; n /= 2; n %= 2
  on = on || c; on = on && c; label = name ?? label
  boolean d = a == b || a != b && !(a <= b)
  boolean e = !!c == !on
  number g = - -a + -(-b)
  number h = if (c) a else if (on) b else if (a > b) 1 else 2
  string i = if (name == null) "none" else "some"
  number j = (if (c) a else b) + 1
  boolean k = (name ?? "") == "a" && (c || on)
  List<List<List<number>>> l = [[[a]]]
  Map<string, Map<string, List<number>>> o = {}
  number p = ((m["a"] ?? [[1]])[0] ?? [2])[0] ?? 3
  for (number i2 of List.range(0, 3)) { n += i2 }
  for (number i2 of List.range(0, todos.length).reversed()) { log.info("todo", todo: todos[i2]) }
  while (true) {
    n += 1
    if (n > 3) { break }
  }
  log.info("all", d: d, e: e, g: g, h: h, i: i, j: j, k: k, l: l, o: o, p: p, n: n, on: on, label: label, size: sizeOf(Dot))
}
"#,
    )],

    /// A `{` after a `return` or a `(` opens a map.
    maps_returned_and_passed_have_no_error: [(
        "lib/a.lr",
        r#"record Todo { string title, boolean done }
record Point { number x, number y }
function void run(() => void go) {}
function void keep(Map<string, number> m) {}
function Map<string, number> made(string name, number a) {
  if (a > 1) { return { "a": 1 } }
  if (a > 2) { return { (name): a } }
  if (a > 3) { return { (name): a, "b": a + 1 } }
  if (a > 4) { return {} }
  return {
    "a": 1,
    (name): a,
  }
}
function Point point(number x, number y) { return Point { x: x, y: y } }
function void f(string name, number a, number b, Todo todo, List<Todo> todos, Map<string, number> m) {
  keep({ "a": 1 })
  keep({ (name): a })
  keep({ (name): a, "b": b })
  keep({})
  keep(m: { "a": if (a > b) a else b })
  keep({ "a": a, "b": if (a == b && a > 1 || false) 1 else 2 })
}
"#,
    )],

    /// An assignment is a statement in a lambda, a branch and an arm. A function's own variables can't change in
    /// a lambda, so there it's the state of a component.
    assignments_blocks_and_arms_have_no_error: [
        (
            "lib/a.lr",
            r#"record Todo { string title, boolean done }
record Point { number x, number y }
function void run(() => void go) {}
function void keep(Map<string, number> m) {}
function void f(string name, number a, number b, Todo todo, List<Todo> todos, Map<string, number> m) {
  keep({ "a": 1 })
  keep({ (name): a })
  keep({ (name): a, "b": b })
  keep({})
  keep(m: { "a": if (a > b) a else b })
  mut number x = 0
  mut number y = 0
  x = 1; y = 2
  x += y; y -= x
  x = -y
  x = if (a > b) { 1 } else { 2 }
  x = if (a > b) { y = 1; a } else { b }
  x = match (a) { 1 => 2; 2 => a - 1; _ => { y = 3; b } }
  match (a) {
    1 => { x = 2 }
    2 => { x = 3 }
    _ => {}
  }
  match (b) { 1 => x = 2; 2 => x += a; _ => {} }
  Point p = if (a > b) Point { x: 1, y: 2 } else Point { x: b, y: a }
  Point q = match (a) { 1 => Point { x: 1, y: 2 }; _ => p }
  List<Point> ps = [p, q, Point { x: x, y: y }]
  mut Map<string, number> counts = {}
  counts[name] = 1
  counts["a"] = (counts["a"] ?? 0) + 1
  mut List<number> xs = [1, 2]
  xs[0] = (xs[1] ?? 0) - (xs[0] ?? 0)
  for (Todo t of todos) { x += 1 }
  for (Todo t of todos.filter((Todo t2) => t2.done)) { x += 1 }
  for (Todo t of todos) {
    match (t.title) {
      "" => continue
      "end" => break
      _ =>
        xs[0] = x
    }
  }
  match (name) {
    "" => return
    "two" => while (x < 2) { x += 1 }
    _ => y = 4
  }
  while (x < 10 && y > -1) { x += 1 }
  Point moved = p.with(x: 2)
  Todo ticked = todo.with(done: a > b)
  log.info("all", x: x, y: y, ps: ps, moved: moved, ticked: ticked, counts: counts, xs: xs)
}
"#,
        ),
        (
            "ui/changes.component.lr",
            r#"import { run } from "~/lib/a"
component Changes(string name, number a) {
  mut number x = 0
  mut Map<string, number> counts = {}
  mut List<number> xs = [1, 2]
  function void change() {
    match (a) {
      1 => run(() => x = 4)
      _ => run(() => { x = 5 })
    }
    run(() => counts[name] = 2)
    run(() => { counts[name] = 2; xs.append(1) })
  }
  <button on:click=@{() => change()}>@{x} @{counts.length} @{xs.length}</button>
}
"#,
        ),
    ],

    /// What the errors of `instanceof`, `in` and `is null` tell to write.
    tests_with_is_has_and_null_have_no_error: [(
        "lib/a.lr",
        r#"record Todo { string title }
record Tag { string title }
union Item = type Todo | type Tag
function boolean both(boolean a, boolean b) { return a && b }
function void f(Item item, string? name, Todo? todo, List<string> l, Set<string> s, number a, number b) {
  boolean c = item is Todo || item is Tag
  boolean d = !(item is Todo)
  boolean e = item is Todo && a > b
  boolean g = both(item is Todo, item is Tag)
  boolean h = name != null && l.has(name)
  boolean i = !l.has("a") && !"abc".includes("a")
  boolean j = (name ?? "") == ""
  boolean k = (item is Todo) == (a < b)
  boolean m = name == null || !(todo is Todo)
  string n = todo?.title ?? name ?? "x"
  number o = (todo?.title ?? "a").length + 1
  if (item is Todo) { log.info("todo", title: item.title) } else if (!(item is Tag)) { log.info("a") }
  if (!l.has("a") || s.has("b")) { log.info("n", n: n) }
  number p = if (item is Todo) 1 else 2
  string q = match (item) { Todo t => t.title; Tag t => t.title }
  log.info("all", c: c, d: d, e: e, g: g, h: h, i: i, j: j, k: k, m: m, o: o, p: p, q: q)
}
"#,
    )],

    /// A postfix `?` stands before a `+`, a `)` and a `-`, and is no `? :`.
    question_marks_nullish_operators_and_matches_have_no_error: [(
        "lib/a.lr",
        r#"record Todo { string title, boolean done }
function Result<number, string> load(number a) { return Ok(a) }
function void save(Todo todo) {}
function Result<number, string> g(List<Todo> todos, number a, number b, string? name) {
  number x = load(a)?
  number y = load(if (a > b) a else b)? + 1
  number z = (load(a)? - 1) * load(b)?
  number len = name?.length ?? 0
  mut List<Todo> mine = []
  mine.append(Todo { title: "a", done: a < b })
  mine = mine.filter((Todo t) => t.title != "a")
  mine = [Todo { title: "x", done: x > y }, Todo { title: "y", done: false }]
  Todo first = mine[0] ?? Todo { title: "b", done: true }
  save(first)
  save(Todo { title: "a", done: true })
  save(
    Todo {
      title: name ?? "a"
      done: !(a > b)
    }
  )
  List<string> titles = todos.map((Todo t) => {
    save(t)
    t.title
  })
  if (a == b && !(a > 1)) { save(todos[0] ?? first) }
  if (load(a) is Ok) { log.info("a") }
  number m = match (load(a)) { Ok(v) => v; Err(e) => 0 }
  number n = match (load(a)) {
    Ok(v) => v
    Err("a") => 1
    Err(_) => 0
  }
  return Ok(x + y - z + titles.length)
}
"#,
    )],

    numbers_with_a_unit_as_a_matchs_patterns_have_no_error: [(
        "lib/a.lr",
        r#"function string share(Percent part) {
  return match (part) {
    0pct => "nothing"
    50pct => "half"
    12.5pct | 25pct => "a bit"
    _ => "some"
  }
}
function string wait(Duration time) { return match (time) { 1s => "short"; _ => "long" } }
function string file(Size size) { return match (size) { 5MB => "big"; _ => "small" } }
"#,
    )],

    /// In a case's parentheses, the cases it may hold stand below each other, each with its `|` behind it.
    cases_below_each_other_in_a_cases_parentheses_have_no_error: [(
        "lib/a.lr",
        r#"union Problem = NotFound | Expired | Forbidden | Offline | TooLarge | Other(string text)
union Page = Ready(string title) | Failed(Problem problem)
function string headline(Page page) {
  return match (page) {
    Ready(title) => title
    Failed(NotFound |
      Expired |
      Forbidden) => "This page isn't here"
    Failed(Offline |
      TooLarge) => "Try again later"
    Failed(Other(text)) => text
  }
}
"#,
    )],

    /// "An attribute's arguments see the file's scope plus the declaration's parameters" (Compiler → 10. The front
    /// end → Name resolution → Scopes inside a body), wherever the function stands.
    an_attribute_of_a_function_inside_another_one_names_its_parameter: [(
        "lib/todos.server.lr",
        r#"tag Todos(string owner)
function string all(string who) {
  @reads(Todos(owner: owner)) function string load(string owner) { return owner }
  return load(who)
}
"#,
    )],
}
