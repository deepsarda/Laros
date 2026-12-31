//! A constant at the top of a file whose value needs itself, as the terminal prints it (Language specification →
//! Declarations → Constants, rule 6): one error for each ring of calls, at the first of its constants that needs itself,
//! with the code on the way back to it. It's the one error that shows a way, so every line of it is here.

use laros_db::{LarosDb, placed_diagnostics};
use laros_diagnostics::{CommandKind, render_terminal};

use crate::apps::errors_of;
use crate::routes::project;

fn check(files: &[(&str, &str)]) -> String {
    let db: LarosDb = project(files);
    render_terminal(&placed_diagnostics(&db, CommandKind::Check))
}

/// The design's own example.
#[test]
fn a_function_that_reads_the_constant_is_named_with_both_places() {
    let pricing = "number rate = base() * 2\nfunction number base() { return rate / 2 }\n";
    assert_eq!(
        check(&[("pricing.lr", pricing)]),
        "\
error[F067]: The value of `rate` needs `rate` itself, so it can't be worked out (pricing.lr:1).
           1 | number rate = base() * 2
             |        ^^^^
               base()     in `rate` (pricing.lr:1)
                 → rate   in `base` (pricing.lr:2)
             If `base` needs a value from outside, give it a parameter. Otherwise write a value
             there that doesn't need `rate`.
1 error
Read more: laros explain F067
"
    );
}

/// The way goes through two files, and a lambda and a method: each line has the place of its own code. The value stands
/// on several lines, and the line is that of the code in it.
#[test]
fn each_line_of_the_way_has_the_file_and_the_line_of_its_code() {
    let prices = "\
import { Price, withTax } from \"~/lib/tax\"

List<Price> prices = [
  Price { net: 100 },
  Price { net: 20 },
].map((Price p) => withTax(p))
";
    let tax = "\
import { prices } from \"~/lib/prices\"

record Price { number net }
impl Price {
  function number share() {
    return self.net / prices.length
  }
}

function Price withTax(Price p) {
  return Price { net: p.share() * 1.2 }
}
";
    let files = [("lib/prices.lr", prices), ("lib/tax.lr", tax)];
    assert_eq!(check(&files), "\
error[F067]: The value of `prices` needs `prices` itself, so it can't be worked out (lib/prices.lr:3).
           3 | List<Price> prices = [
             |             ^^^^^^
               withTax(p)      in `prices` (lib/prices.lr:6)
                 → p.share()   in `withTax` (lib/tax.lr:11)
                 → prices      in `share` (lib/tax.lr:6)
             If `share` needs a value from outside, give it a parameter. Otherwise write a value
             there that doesn't need `prices`.
1 error
Read more: laros explain F067
");
}

/// Two constants, or a constant and a record whose default reads it: neither is a function, so the help is another.
#[test]
fn another_constant_and_a_record_are_what_can_get_another_value() {
    let two = "number total = 100 + tax\nnumber tax = total * 0.2\n";
    assert_eq!(
        check(&[("lib/a.lr", two)]),
        "\
error[F067]: The value of `total` needs `total` itself, so it can't be worked out (lib/a.lr:1).
           1 | number total = 100 + tax
             |        ^^^^^
               tax         in `total` (lib/a.lr:1)
                 → total   in `tax` (lib/a.lr:2)
             Give `total` or `tax` a value that doesn't need the other.
1 error
Read more: laros explain F067
"
    );
    let record = "\
record Cost { number net; number total = least.net }
Cost least = Cost { net: 1 }
";
    assert_eq!(
        check(&[("lib/a.lr", record)]),
        "\
error[F067]: The value of `least` needs `least` itself, so it can't be worked out (lib/a.lr:2).
           2 | Cost least = Cost { net: 1 }
             |      ^^^^^
               Cost { net: 1 }   in `least` (lib/a.lr:2)
                 → least         in `Cost` (lib/a.lr:1)
             Give `least` or `Cost` a value that doesn't need the other.
1 error
Read more: laros explain F067
"
    );
}

/// The constant's own code names it, so there's no way to show.
#[test]
fn a_constant_that_its_own_value_names_has_no_way_to_show() {
    let shares = "List<number> shares = [50, 30].map((number part) => part / shares.sum())\n";
    assert_eq!(
        check(&[("lib/a.lr", shares)]),
        "\
error[F067]: The value of `shares` needs `shares` itself, so it can't be worked out (lib/a.lr:1).
           1 | List<number> shares = [50, 30].map((number part) => part / shares.sum())
             |              ^^^^^^
             Write a value that doesn't use `shares`.
1 error
Read more: laros explain F067
"
    );
}

/// `whole` gets back to itself through `half` too, by one call more, and that's written first.
#[test]
fn the_shortest_way_is_shown() {
    let text = "\
number whole = half() + quarter()
function number half() { return quarter() * 2 }
function number quarter() { return whole / 4 }
";
    assert_eq!(
        check(&[("lib/a.lr", text)]),
        "\
error[F067]: The value of `whole` needs `whole` itself, so it can't be worked out (lib/a.lr:1).
           1 | number whole = half() + quarter()
             |        ^^^^^
               quarter()   in `whole` (lib/a.lr:1)
                 → whole   in `quarter` (lib/a.lr:3)
             If `quarter` needs a value from outside, give it a parameter. Otherwise write a value
             there that doesn't need `whole`.
1 error
Read more: laros explain F067
"
    );
}

/// "The check reads the code, not one run of it." And what a call is given, it may run at once.
#[test]
fn a_branch_that_never_runs_and_a_function_that_a_call_gets_count() {
    let branch = "\
number rate = base(1)
function number base(number n) { return if (n > 0) n else rate }
";
    assert_eq!(
        errors_of(&project(&[("lib/a.lr", branch)])),
        ["F067 lib/a.lr:1"]
    );
    let handed_on = "\
List<string> labels = [\"Tea\", \"Mug\"].map(toLabel)
function string toLabel(string name) { return \"@{name} of @{labels.length}\" }
";
    assert_eq!(
        errors_of(&project(&[("lib/a.lr", handed_on)])),
        ["F067 lib/a.lr:1"]
    );
}

/// The files are sorted by their paths, and a file's constants stand as they're written. A second ring has an error of
/// its own, and a constant that only reads one of a ring has none.
#[test]
fn each_ring_has_one_error_at_its_first_constant() {
    let late = "\
import { first } from \"~/lib/a\"
number last = first + 1
number before = last + 1
";
    let early = "\
import { last } from \"~/lib/b\"
number reads = first + 1
number first = last + 1
number one = two()
function number two() { return three }
number three = one
";
    let db = project(&[("lib/b.lr", late), ("lib/a.lr", early)]);
    assert_eq!(errors_of(&db), ["F067 lib/a.lr:3", "F067 lib/a.lr:4"]);
}

/// `twice` holds a function that reads `total`, and making `twice` doesn't run it. `total` does.
#[test]
fn a_constant_that_holds_the_function_has_no_error_and_the_one_that_calls_it_has() {
    let text = "\
(number) => number twice = (number n) => if (n > 10) total else n * 2
number total = twice(4)
";
    assert_eq!(
        check(&[("lib/a.lr", text)]),
        "\
error[F067]: The value of `total` needs `total` itself, so it can't be worked out (lib/a.lr:2).
           2 | number total = twice(4)
             |        ^^^^^
               twice(4)    in `total` (lib/a.lr:2)
                 → total   in `twice` (lib/a.lr:1)
             Give `total` or `twice` a value that doesn't need the other.
1 error
Read more: laros explain F067
"
    );
}

#[test]
fn a_function_that_is_only_put_into_the_value_may_read_the_constant() {
    let programs = [
        (
            "each tab's `view`, the design's own example",
            "record Tab {\n  string name\n  () => Markup view\n}\n\n\
             List<Tab> tabs = [Tab { name: \"Home\", view: homeTab }, Tab { name: \"Cart\", view: cartTab }]\n\n\
             function Markup homeTab() { return <p>One of @{tabs.length} tabs</p> }\n\
             function Markup cartTab() { return <p>Your cart</p> }\n",
        ),
        (
            "a lambda in its place",
            "record Tab { string name; () => number place }\n\
             List<Tab> tabs = [Tab { name: \"Home\", place: () => tabs.length }]\n",
        ),
        (
            "a function that calls itself by the constant's name",
            "(number) => number factorial = (number n) => if (n <= 1) 1 else n * factorial(n - 1)\n",
        ),
        (
            "functions that call each other and read a constant beside them",
            "number most = 10\n\
             function boolean isEven(number n) { return n == 0 || n > most || isOdd(n - 1) }\n\
             function boolean isOdd(number n) { return n != 0 && isEven(n - 1) }\n\
             boolean isFourEven = isEven(4)\n",
        ),
    ];
    for (what, text) in programs {
        assert_eq!(
            errors_of(&project(&[("ui/a.component.lr", text)])),
            [""; 0],
            "{what}"
        );
    }
}
