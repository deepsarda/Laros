//! What a store's functions do for whoever calls them: "a store's summary holds one more for each function that stands
//! straight in its block, by the function's name, and a call of one crosses as a call of any other function does" (Compiler
//! → 13. The fact engine → Summaries).

use crate::apps::errors_of;
use crate::errors_through_functions::check;
use crate::printers::summary_of;
use crate::routes::project;

const CART: (&str, &str) = (
    "ui/cart.store.lr",
    "\
store Cart {
  mut List<string> teas = []
  derived number count = teas.length
  function void add(string tea) { teas.append(tea) }
  function void addTwice(string tea) {
    add(tea)
    add(tea)
  }
  function number pieces() { return teas.length }
  function number counted() { return count }
  function number most() { return 10 }
}
",
);

/// Each summary that's printed for the store, by its name, with its lines about what the code does.
#[test]
fn the_summary_of_a_store_has_one_more_for_each_of_its_functions() {
    let db = project(&[CART]);
    assert_eq!(errors_of(&db), [""; 0]);
    let printed = summary_of(&db, "Cart");
    let does = printed.lines().filter_map(|line| {
        let line = line.split_whitespace().collect::<Vec<_>>().join(" ");
        let shown = ["summary(", "does.ops ", "does.in_request ", "does.ctx_ops "];
        shown.iter().any(|it| line.starts_with(it)).then_some(line)
    });
    let wanted = [
        ("Cart", "none"),
        ("Cart.add", "State"),
        ("Cart.addTwice", "State"),
        ("Cart.pieces", "none"),
        ("Cart.counted", "none"),
        ("Cart.most", "none"),
    ];
    let wanted = wanted.iter().flat_map(|(name, does)| {
        [
            format!("summary({name})"),
            format!("does.ops {does}"),
            format!("does.in_request {does}"),
            format!("does.ctx_ops {does}"),
        ]
    });
    assert_eq!(does.collect::<Vec<_>>(), wanted.collect::<Vec<_>>());
}

/// The way leads into the store, down to the line that changes the field.
#[test]
fn an_effect_and_a_derived_value_cannot_call_a_function_that_changes_the_store() {
    let shown = "\
import { Cart } from \"~/ui/cart.store\"
component Badge() uses Cart {
  function number added() {
    Cart.addTwice(\"x\")
    return 1
  }
  effect { Cart.add(\"x\") }
  derived number bad = added()
  <button on:click=@{() => Cart.add(\"y\")}>@{bad}</button>
}
";
    let told = "\
E001 ui/badge.component.lr:7 An `effect` can't change state, but this one calls `Cart.add`, which changes `teas`
  teas.append(tea) in `add` ui/cart.store.lr:4
  Cart.add(\"x\") in `Badge` ui/badge.component.lr:7
E001 ui/badge.component.lr:8 A `derived` can't change state, but this one calls `added`, which changes `teas`
  teas.append(tea) in `add` ui/cart.store.lr:4
  add(tea) in `addTwice` ui/cart.store.lr:6
  Cart.addTwice(\"x\") in `added` ui/badge.component.lr:4
  added() in `Badge` ui/badge.component.lr:8
";
    check(&[CART, ("ui/badge.component.lr", shown)], told);
}

/// "`derived` keeps what's worked out from state": a plain value would stay at what the store held first.
#[test]
fn a_value_worked_out_by_a_function_of_the_store_needs_derived_if_the_function_reads_state() {
    let shown = "\
import { Cart } from \"~/ui/cart.store\"
component Badge() uses Cart {
  number many = Cart.pieces()
  number most = Cart.most()
  number counted = Cart.counted()
  derived number right = Cart.pieces()
  <p>@{many} of @{most}, now @{right}, or @{counted}</p>
}
";
    let told = "\
T032 ui/badge.component.lr:3 `many` calls `Cart.pieces()`, which reads `teas`. That can change, so `many` would go stale
  teas in `pieces` ui/cart.store.lr:9
  Cart.pieces() in `Badge` ui/badge.component.lr:3
T032 ui/badge.component.lr:5 `counted` calls `Cart.counted()`, which reads `count`. That can change, so `counted` would go stale
  count in `counted` ui/cart.store.lr:10
  Cart.counted() in `Badge` ui/badge.component.lr:5
";
    check(&[CART, ("ui/badge.component.lr", shown)], told);
}
