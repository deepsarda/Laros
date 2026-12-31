//! What each part of a body depends on, as far as the body says it: "keeping `Read(i)` as a hole lets the route put the
//! right function part in" (Compiler → 14. Keys and the route graph → Part skeletons → A part's key formula). And what
//! makes a part ship by itself, and which parts show a read.

use laros_db::graph::skeleton::{part_skeleton, skeleton_shape};
use laros_db::{ItemId, LarosDb};
use laros_graph::skeleton::print_keys;

use crate::apps::{app, errors_of};
use crate::printers::item;
use crate::routes::project;

/// Reads of a server, each of data of its own.
const SERVER: [(&str, &str); 2] = [
    (
        "db/teas.lr",
        "\
tag Teas
tag Stocks
tag Names
@reads(Teas) function List<string> all() { return [] }
@reads(Stocks) function number left(string tea) { return tea.length }
@reads(Names) function string named(string tea) { return tea }
",
    ),
    (
        "shop/shop.server.lr",
        "\
@public expose function List<string> listTeas() { return db.teas.all()? }
@public expose function number stockOf(string tea) { return db.teas.left(tea)? }
@public expose function string nameOf(string tea) { return db.teas.named(tea)? }
",
    ),
];

/// The reads of `name` and the key of each of its parts, with one space between two words.
fn keys(db: &LarosDb, name: &str) -> String {
    let item: ItemId<'_> = item(db, name);
    let shape = skeleton_shape(db, item).expect("a declaration that shows something");
    let keys = part_skeleton(db, item).expect("a declaration that shows something");
    let text = print_keys(&shape, &keys);
    let lines = text
        .lines()
        .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "));
    lines.collect::<Vec<_>>().join("\n")
}

/// Checks the keys of the component `It`, whose project has no error.
#[track_caller]
pub(crate) fn check(shown: &str, wanted: &[&str]) {
    let text =
        format!("import {{ listTeas, nameOf, stockOf }} from \"~/shop/shop.server\"\n{shown}");
    let db = project(&[&SERVER[..], &[("ui/it.component.lr", &text)]].concat());
    assert_eq!(errors_of(&db), [""; 0], "{text}");
    assert_eq!(keys(&db, "It"), wanted.join("\n"), "{text}");
}

/// "Each part then reads its formula off its node." The `match` and the `<h1>` show the teas, and only the `<p>` waits for
/// the stock. The root has "the body's own `closed` key with no read site's".
#[test]
fn each_part_depends_on_the_read_that_it_shows_and_on_no_other() {
    check(
        "\
component It(string tea) {
  Async<List<string>> teas = listTeas()
  derived number stock = await stockOf(tea)
  match (teas) {
    Pending | Failed => <p>Loading…</p>
    Done(names)      => {
      <h1>@{names.length}</h1>
      <p>@{stock} in stock</p>
      <h2>@{tea}</h2>
    }
  }
}
",
        &[
            "read 0 listTeas Data(Teas, [])",
            "read 1 stockOf Data(Stocks, []); via_arg Bound(0 tea)",
            "key 0 Body It none",
            "key 1 Part match teas#0 (a read) Read(0 listTeas)",
            "key 2 Part h1#0 Read(0 listTeas)",
            "key 3 Await stock (a read) Read(1 stockOf); via_arg Bound(0 tea)",
            "key 4 Part p#0 Read(1 stockOf); via_arg Bound(0 tea)",
            "key 5 Part h2#0 Bound(0 tea)",
        ],
    );
}

/// The key of an awaited region "is what the awaited reads depend on, and nothing else that the `derived` is made of".
#[test]
fn what_waits_depends_on_the_answer_and_not_on_what_else_the_value_is_made_of() {
    check(
        "\
component It(string word, string tea) {
  derived string line = \"@{word} @{await nameOf(tea)}\"
  <p>@{line}</p>
}
",
        &[
            "read 0 nameOf Data(Names, []); via_arg Bound(1 tea)",
            "key 0 Body It none",
            "key 1 Await line (a read) Read(0 nameOf); via_arg Bound(1 tea)",
            "key 2 Part p#0 Read(0 nameOf), Bound(0 word); via_arg Bound(1 tea)",
        ],
    );
}

/// "`Read(i)` … into the argument half along `Argument`." The stock is asked for with a name that came from another read.
#[test]
fn a_read_that_is_asked_with_the_answer_of_another_depends_on_that_one_apart() {
    check(
        "\
component It(string tea) {
  derived string name = await nameOf(tea)
  derived number stock = await stockOf(name)
  <h1>@{name}</h1>
  <p>@{stock} in stock</p>
}
",
        &[
            "read 0 nameOf Data(Names, []); via_arg Bound(0 tea)",
            "read 1 stockOf Data(Stocks, []); via_arg Read(0 nameOf), Bound(0 tea)",
            "key 0 Body It none",
            "key 1 Await name (a read) Read(0 nameOf); via_arg Bound(0 tea)",
            "key 2 Part h1#0 Read(0 nameOf); via_arg Bound(0 tea)",
            "key 3 Await stock (a read) Read(1 stockOf); via_arg Read(0 nameOf), Bound(0 tea)",
            "key 4 Part p#0 Read(1 stockOf); via_arg Read(0 nameOf), Bound(0 tea)",
        ],
    );
}

/// "A prop a handler reads joins as a `BoundUse` with `cut: true`", also through a function of the component. What the
/// browser makes, like `count`, joins nothing, and neither does what the button beside it reads.
#[test]
fn a_button_depends_on_the_props_that_its_handler_reads_and_not_on_state() {
    check(
        "\
component It(string tea, string word) {
  mut number count = 0
  function void take() { log.info(\"Taken\", tea: tea) }
  <button on:click=@{() => log.info(\"Taken\", tea: tea)}>One</button>
  <button on:click=@{() => take()}>Two</button>
  <button on:click=@{take}>Three</button>
  <button on:click=@{() => count += 1}>Four</button>
  <button on:click=@{() => log.info(\"Counted\", count: count)}>Five</button>
  <p>@{word}</p>
}
",
        &[
            "key 0 Body It none",
            "key 1 Part button#0 Cut(0 tea) +Handler",
            "key 2 Part button#1 Cut(0 tea) +Handler",
            "key 3 Part button#2 Cut(0 tea) +Handler",
            "key 4 Part button#3 none +Handler",
            "key 5 Part button#4 none +Handler",
            "key 6 Part p#0 Bound(1 word)",
        ],
    );
}

/// "What a handler reads that a server's render computed joins the key of the part that holds the handler", in the direct
/// half: here what a read answered, which the arm calls `names`.
#[test]
fn a_button_in_an_arm_depends_on_the_answer_that_its_handler_reads() {
    check(
        "\
component It() {
  Async<List<string>> teas = listTeas()
  match (teas) {
    Pending | Failed => nothing
    Done(names)      => {
      <button on:click=@{() => log.info(\"Teas\", count: names.length)}>Say it</button>
      <button on:click=@{() => log.info(\"Nothing\")}>Say nothing</button>
    }
  }
}
",
        &[
            "read 0 listTeas Data(Teas, [])",
            "key 0 Body It none",
            "key 1 Part match teas#0 (a read) Read(0 listTeas)",
            "key 2 Part button#0 Read(0 listTeas) +Handler",
            "key 3 Part button#1 none +Handler",
        ],
    );
}

/// "It has a handler, holds a `ref`, or has `mount`, `effect` or body-level `after` code" (The ships rules, rule 2). What
/// starts with the component stands at its root, and "it adds nothing to the key of the markup around it".
#[test]
fn a_ref_a_mount_and_an_effect_say_why_a_part_ships() {
    check(
        "\
component It(string tea) {
  ref dom.HTMLVideoElement player
  mount number wide = player.videoWidth
  <video ref=@{player} aria-label=\"Tea\"></video>
  <p>@{tea}</p>
}
",
        &[
            "key 0 Body It none +Mount",
            "key 1 Part video#0 none +Ref",
            "key 2 Part p#0 Bound(0 tea)",
        ],
    );
    check(
        "\
component It(string tea) {
  effect { dom.document.title = tea }
  <p>@{tea}</p>
}
",
        &["key 0 Body It none +Effect", "key 1 Part p#0 Bound(0 tea)"],
    );
}

/// A read part is "a `match` on a live value (a read, a stream), or an awaited region". One on a value that may be `null` is
/// none, and nor are the branches and rows around what is shown. What only chooses them is in their own key.
#[test]
fn a_branch_a_row_and_a_match_on_a_plain_value_show_no_read() {
    check(
        "\
component It(List<string> all, boolean open, string? word, string tea) {
  if (open) { <p>@{tea}</p> }
  for (string t of all; key t) { <li>@{t}</li> }
  match (word) {
    null     => <b>Nothing</b>
    string w => <i>@{w}</i>
  }
}
",
        &[
            "key 0 Body It none",
            "key 1 Part if open#0 Bound(1 open)",
            "key 2 Part p#0 Bound(3 tea)",
            "key 3 Part for t#0 Bound(0 all)",
            "key 4 Part li#0 Bound(0 all)",
            "key 5 Part match word#0 Bound(2 word)",
            "key 6 Part i#0 Bound(2 word)",
        ],
    );
}

/// "`Uses` … from `key=` to the `Part`: a prop belongs to the parts of the component that read it, never to the use as a
/// whole" (13. The fact engine → The body graph, as data).
#[test]
fn what_a_component_gets_stands_below_its_tag_and_is_not_in_the_key_of_the_tag() {
    check(
        "\
component It(string tea, string word) {
  <Shown text=@{tea} />
  <Shown key=@{word} text=@{tea} />
}
component Shown(string text) { <p>@{text}</p> }
",
        &[
            "key 0 Body It none",
            "key 1 Use Shown#0 none",
            "gives 1.0 Bound(0 tea) as Param(0) (to a handler: Cut(0 tea))",
            "key 2 Use Shown#1 keyed Bound(1 word)",
            "gives 2.0 Bound(0 tea) as Param(0) (to a handler: Cut(0 tea))",
        ],
    );
}

/// "The badge's `match (cart)`" and its link depend on the cart. That `getMyCart` depends on who is signed in is the
/// function's own part, which stands in the line of the read.
#[test]
fn the_parts_of_the_cart_badge_depend_on_the_cart() {
    let db = app("product_page", &[]);
    let keys = keys(&db, "CartBadge");
    let of_parts = keys.lines().filter(|line| line.starts_with("key "));
    let wanted = [
        "key 0 Body CartBadge none",
        "key 1 Part match cart#0 (a read) Read(0 getMyCart)",
        "key 2 Part a#0 Read(0 getMyCart)",
    ];
    assert_eq!(of_parts.collect::<Vec<_>>(), wanted);
}

/// "Body-level `after` code" is a reason too, and so is `every`. It shows nothing, so it's no part itself.
#[test]
fn a_timer_that_starts_with_a_component_is_a_reason_and_no_part() {
    check(
        "\
component It(string tea) {
  mut number count = 0
  every(1s) { count += 1 }
  <p>@{tea}</p>
}
",
        &["key 0 Body It none +Timer", "key 1 Part p#0 Bound(0 tea)"],
    );
}

/// "Its lambda reads `product.id` (a prop: joins with `cut: true`), steers `add` and `cart` (live values: nothing) … So the
/// button's formula is one `BoundUse` of `product`."
#[test]
fn the_add_to_cart_button_depends_on_its_product_and_not_on_the_cart_that_it_changes() {
    let db = app("product_page", &[]);
    let keys = keys(&db, "AddToCart");
    let of_parts = keys.lines().filter(|line| line.starts_with("key "));
    let wanted = [
        "key 0 Body AddToCart none",
        "key 1 Part button#0 Cut(0 product) +Handler",
    ];
    assert_eq!(of_parts.collect::<Vec<_>>(), wanted);
}
/// "Markup that's inserted: `@{children}`, `@{row(item)}`" gets a part with "`Uses` from the value" (13. The fact engine →
/// The body graph, as data). Here that's a call, with "the callee's own key, terms filled", and "each argument's key …, used
/// or not" (Key, "How each link moves a key"). The parts inside are the function's own, and so are their keys.
#[test]
fn what_shows_the_markup_of_a_function_depends_on_the_call_and_the_parts_inside_on_what_they_show()
{
    check(
        "\
component It(string tea, string word, string other) {
  derived number stock = await stockOf(tea)
  function Markup foot(string text) { return <div><i>@{text}</i><b>@{stock}</b></div> }
  function Markup fixed(string text) { return <hr /> }
  <section>@{foot(word)}</section>
  <section>@{fixed(word)}</section>
  <p>@{other}</p>
}
",
        &[
            "read 0 stockOf Data(Stocks, []); via_arg Bound(0 tea)",
            "key 0 Body It none",
            "key 1 Await stock (a read) Read(0 stockOf); via_arg Bound(0 tea)",
            "key 2 Use foot#0 Read(0 stockOf), Bound(1 word); via_arg Bound(0 tea)",
            "gives 2.0 Bound(1 word) as Param(1) (to a handler: Cut(1 word))",
            "key 3 Use fixed#0 Bound(1 word)",
            "gives 3.0 Bound(1 word) as Param(1) (to a handler: Cut(1 word))",
            "key 4 Part p#0 Bound(2 other)",
            "key 5 Body foot none",
            "key 6 Part i#0 Bound(3 text)",
            "key 7 Part b#0 Read(0 stockOf); via_arg Bound(0 tea)",
            "key 8 Body fixed none",
        ],
    );
}
