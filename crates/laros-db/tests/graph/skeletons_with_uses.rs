//! The parts of a body that show another one: a component's tag, a call that gives markup, and what a `<Boundary>` holds
//! (Compiler → 14. Keys and the route graph → Part skeletons → Steps: how each part is named in its body).

use crate::apps::app;
use crate::skeletons::{FILE, check, skeleton};

/// "A use and the body it places are two steps." The body's own parts stand in the skeleton of its declaration.
#[test]
fn what_a_layout_shows_of_others_is_one_part_for_each_tag() {
    let db = app("product_page", &[]);
    let layout = [
        "takes children",
        "0 root Body ShopLayout",
        "1 use in 0 Use Header#0",
        "2 use in 0 Use CartBadge#0",
        "3 insertion in 0 Children#0",
    ];
    assert_eq!(
        skeleton(&db, "routes/layout.lr", "ShopLayout"),
        layout.join("\n")
    );
}

/// "Two `<Counter />` tags in one block are `Use Counter#0` and `#1`." A tag with a `key=` says so, and so does each row.
#[test]
fn each_tag_of_a_component_is_numbered_and_says_whether_it_has_a_key() {
    check(
        FILE,
        "It",
        "\
component It(List<string> words, string word, boolean open) {
  <Counter />
  <Card>Tea</Card>
  <Counter key=@{word} />
  <Card><Card>Tea</Card></Card>
  if (open) { <Counter /> }
  for (string w of words; key w) {
    <Counter />
    <Card key=@{w}>Tea</Card>
  }
}
component Counter() { <b>0</b> }
component Card(Markup children) { <section>@{children}</section> }
",
        &[
            "takes words, word, open",
            "0 root Body It",
            "1 use in 0 Use Counter#0",
            "2 use in 0 Use Card#0",
            "3 use in 0 Use Counter#1 keyed",
            "4 use in 0 Use Card#1",
            "5 use in 4 children: Use Card#0",
            "6 if in 0 Part if open#0",
            "7 use in 6 If then › Use Counter#0",
            "8 for in 0 Part for w#0",
            "9 use in 8 For w keyed › Use Counter#0",
            "10 use in 8 For w keyed › Use Card#0 keyed",
        ],
    );
}

/// "A call that inserts another body's markup … name = the component or function." The one that it takes as a prop has the
/// prop's name, since nobody can tell from here which function that is.
#[test]
fn a_call_that_gives_markup_is_named_by_its_function() {
    check(
        FILE,
        "It",
        "\
component It(string word, (string) => Markup cell) {
  <div>@{badge(word)}</div>
  <div>@{badge(\"Tea\")}</div>
  <div>@{cell(word)}</div>
}
function Markup badge(string text) { return <b>@{text}</b> }
",
        &[
            "takes word, cell",
            "0 root Body It",
            "1 use in 0 Use badge#0",
            "2 use in 0 Use badge#1",
            "3 use in 0 Use cell#0",
        ],
    );
}

/// "Its content and its catch arm each sit under a `Boundary` step."
#[test]
fn a_boundary_is_a_part_and_what_it_holds_stands_in_its_content() {
    check(
        FILE,
        "It",
        "\
component It(string word) {
  <Boundary>
    <p>@{word}</p>
    <p>@{word}</p>
    @catch (err, ctx) { <p>It failed.</p> }
  </Boundary>
  <Boundary><p>Tea</p> @catch (err, ctx) { <p>It failed.</p> }</Boundary>
}
",
        &[
            "takes word",
            "0 root Body It",
            "1 boundary in 0 Part Boundary#0",
            "2 element in 1 Boundary content › Part p#0",
            "3 element in 1 Boundary content › Part p#1",
            "4 boundary in 0 Part Boundary#1",
        ],
    );
    let layout = "\
layout Root(Markup children) {
  <main><Boundary>@{children} @catch (err, ctx) { <p>It failed.</p> }</Boundary></main>
}
";
    let shown = [
        "takes children",
        "0 root Body Root",
        "1 boundary in 0 Part Boundary#0",
        "2 insertion in 1 Boundary content › Children#0",
    ];
    check("routes/layout.lr", "Root", layout, &shown);
}

/// The markup that a component takes and hands on is still that of whoever wrote it.
#[test]
fn a_tag_says_which_markup_of_the_body_it_passes_on() {
    check(
        FILE,
        "It",
        "\
component It(string word, Markup note, (string) => Markup cell) {
  <Card title=@{word} footer=@{note} row=@{cell} />
  <Card title=@{word} footer=@{<i>Tea</i>} row=@{cell} />
}
component Card(string title, Markup footer, (string) => Markup row) {
  <section>
    @{row(title)}
    @{footer}
  </section>
}
",
        &[
            "takes word, note, cell",
            "0 root Body It",
            "1 use in 0 Use Card#0 footer=note row=cell",
            "2 use in 0 Use Card#1 row=cell",
        ],
    );
}

/// What an address holds is nothing that a page takes from the place where it's shown.
#[test]
fn what_a_page_shows_of_others_is_one_part_for_each_tag() {
    let db = app("product_page", &[]);
    let page = [
        "0 root Body ProductPage",
        "1 match in 0 Part match product#0",
        "2 element in 1 Arm Done#0 › Part h1#0",
        "3 await in 1 Arm Done#0 › Await stock",
        "4 element in 3 Part p#0",
        "5 use in 1 Arm Done#0 › Use AddToCart#0",
        "6 match in 0 Part match recent#0",
        "7 use in 6 Arm Done#1 › Use RecentList#0",
        "8 match in 0 Part match reviews#0",
        "9 use in 8 Arm Done#0 › Use ReviewList#0",
    ];
    let path = "routes/product/[id]/page.lr";
    assert_eq!(skeleton(&db, path, "ProductPage"), page.join("\n"));
}

#[test]
fn what_shows_when_a_boundary_fails_stands_in_its_catch_arm() {
    check(
        FILE,
        "It",
        "\
component It(string word) {
  <Boundary>
    <p>@{word}</p>
    @catch (err, ctx) {
      <p>@{ctx.errorId}</p>
      <button on:click=@{() => ctx.retry()}>Try again</button>
    }
  </Boundary>
}
",
        &[
            "takes word",
            "0 root Body It",
            "1 boundary in 0 Part Boundary#0",
            "2 element in 1 Boundary content › Part p#0",
            "3 element in 1 Boundary catch › Part p#0",
            "4 element in 1 Boundary catch › Part button#0",
        ],
    );
}
