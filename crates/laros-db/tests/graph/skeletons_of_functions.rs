//! The parts that a component gets from whoever shows it: what stands between its tags or in a `<slot>`, and the functions
//! that give markup. "A `Markup` value's parts belong to the body that wrote them" (Compiler → 14. Keys and the route graph
//! → Part skeletons → Steps: how each part is named in its body).

use crate::skeletons::{FILE, check};

/// Each value is inserted at a place of its own, so the parts of one are counted without those of another.
#[test]
fn what_a_component_gets_is_counted_for_each_of_its_props() {
    check(
        FILE,
        "It",
        "\
component It(string word) {
  <Card footer=@{<p>@{word}</p>}>
    <p>@{word}</p>
    <b>@{word}</b>
    <p>@{word}</p>
  </Card>
  <Card>
    <i>@{word}</i>
    <slot footer><p>@{word}</p><p>@{word}</p></slot>
  </Card>
  <Card><Card><p>@{word}</p></Card></Card>
}
component Card(Markup children, Markup? footer = null) {
  <section>@{children}</section>
  if (footer != null) { <footer>@{footer}</footer> }
}
",
        &[
            "takes word",
            "0 root Body It",
            "1 use in 0 Use Card#0",
            "2 element in 1 footer: Part p#0",
            "3 element in 1 children: Part p#0",
            "4 element in 1 children: Part b#0",
            "5 element in 1 children: Part p#1",
            "6 use in 0 Use Card#1",
            "7 element in 6 children: Part i#0",
            "8 element in 6 footer: Part p#0",
            "9 element in 6 footer: Part p#1",
            "10 use in 0 Use Card#2",
            "11 use in 10 children: Use Card#0",
            "12 element in 11 children: Part p#0",
        ],
    );
}

/// "The body placed under every Use step (a component, a markup function, a markup lambda)" has a root of its own, and a
/// function that gives a text has none.
#[test]
fn a_function_in_a_component_that_gives_markup_has_parts_of_its_own() {
    check(
        FILE,
        "It",
        "\
component It(List<string> words, string word) {
  function Markup cell(string text, string mark = \"!\") { return <b>@{text}@{mark}</b> }
  function Markup line() { return <hr /> }
  function string loud(string text) { return \"@{text}!\" }
  <Table words=@{words} row=@{cell} />
  <Table words=@{words} row=@{(string w) => <p>@{w}@{word}</p>} last=@{line} />
  <p>@{loud(word)}</p>
  <div>@{cell(word)}</div>
}
component Table(List<string> words, (string) => Markup row, (() => Markup)? last = null) {
  for (string w of words; key w) { <li>@{row(w)}</li> }
  if (last != null) { <footer>@{last()}</footer> }
}
",
        &[
            "takes words, word",
            "0 root Body It",
            "1 use in 0 Use Table#0 row=body 5",
            "2 use in 0 Use Table#1 row=body 8 last=body 7",
            "3 element in 0 Part p#0",
            "4 use in 0 Use cell#0",
            "5 root Body cell takes text, mark",
            "6 element in 5 Part b#0",
            "7 root Body line",
            "8 root Body takes w",
            "9 element in 8 Part p#0",
        ],
    );
}

#[test]
fn a_function_inside_another_one_has_its_root_behind_that() {
    check(
        FILE,
        "It",
        "\
component It(List<string> words) {
  <Table words=@{words} row=@{(string a) => <div class=@{a}>
    <Table words=@{words} row=@{(string b) => <b>@{a}@{b}</b>} />
  </div>} />
}
component Table(List<string> words, (string) => Markup row) {
  for (string w of words; key w) { <div>@{row(w)}</div> }
}
",
        &[
            "takes words",
            "0 root Body It",
            "1 use in 0 Use Table#0 row=body 2",
            "2 root Body takes a",
            "3 element in 2 Part div#0",
            "4 use in 3 Use Table#0 row=body 5",
            "5 root Body takes b",
            "6 element in 5 Part b#0",
        ],
    );
}

/// What a function gives is markup like a component's last line, also without a tag of its own.
#[test]
fn what_a_function_returns_is_a_part_where_a_component_would_have_one() {
    check(
        FILE,
        "It",
        "\
component It(List<string> words, string word) {
  <Table words=@{words} row=@{(string w) => badge(w)} />
  <Table words=@{words} row=@{(string w) => if (w == word) <b>@{w}</b> else <i>Tea</i>} />
}
function Markup badge(string text) { return <b>@{text}</b> }
component Table(List<string> words, (string) => Markup row) {
  for (string w of words; key w) { <li>@{row(w)}</li> }
}
",
        &[
            "takes words, word",
            "0 root Body It",
            "1 use in 0 Use Table#0 row=body 3",
            "2 use in 0 Use Table#1 row=body 5",
            "3 root Body takes w",
            "4 use in 3 Use badge#0",
            "5 root Body takes w",
            "6 if in 5 Part if#0",
            "7 element in 6 If then › Part b#0",
        ],
    );
    let either = "\
function Markup it(string? text) {
  return match (text) {
    null     => <i>None</i>
    string t => <b>@{t}</b>
  }
}
";
    let shown = [
        "takes text",
        "0 root Body it",
        "1 match in 0 Part match text#0",
        "2 element in 1 Arm string#0 › Part b#0",
    ];
    check("ui/it.lr", "it", either, &shown);
}
