//! The context that a declaration has by itself, wherever it's called from: "a body has its own context when where it's
//! written fixes one" (Compiler → 13. The fact engine → Context).

use crate::apps::errors_of;
use crate::routes::project;
use crate::summaries::{TIMERS, checked, summary_of};

#[test]
fn the_place_of_a_function_gives_it_a_context_and_most_places_give_none() {
    let db = checked(&[
        TIMERS,
        (
            "lib/of-a-server.server.lr",
            "\
function number helper() { return 1 }
@public expose function number exposed() { return helper() }
",
        ),
        (
            "db/rows.lr",
            "@reads() function List<string> all() { return [] }\n",
        ),
        (
            "lib/sums.worker.lr",
            "\
number most = 100
export function number sum(List<number> all) { return cut(all.length) }
function number cut(number n) { return if (n > most) most else n }
",
        ),
        (
            "lib/values.lr",
            "\
number base = 1
record Guest { string name }
impl Guest {
  @validate
  function List<FieldError> isNamed() {
    return if (self.name == \"\") [FieldError { field: name, message: \"Write a name\" }] else []
  }
}
",
        ),
        (
            "ui/shown.component.lr",
            "component Shown() { <p>Tea</p> }\n",
        ),
        (
            "ui/basket.store.lr",
            "store Basket { mut number count = 0 }\n",
        ),
    ]);
    let contexts = [
        ("lib/timers.lr", "plain", "none"),
        ("lib/of-a-server.server.lr", "helper", "Server"),
        ("lib/of-a-server.server.lr", "exposed", "Server"),
        ("db/rows.lr", "all", "Server"),
        ("lib/sums.worker.lr", "sum", "Worker"),
        ("lib/sums.worker.lr", "cut", "Worker"),
        ("lib/sums.worker.lr", "most", "Worker"),
        ("lib/values.lr", "base", "Pure"),
        ("lib/values.lr", "isNamed", "Pure"),
        ("ui/shown.component.lr", "Shown", "none"),
        ("ui/basket.store.lr", "Basket", "none"),
    ];
    for (file, name, context) in contexts {
        let found = &summary_of(&db, file, name)[0];
        assert_eq!(
            found,
            &("own_context".to_owned(), context.to_owned()),
            "{name}"
        );
    }
}

/// One function that waits and gives a number, and one that only gives it.
const SPEEDS: (&str, &str) = (
    "lib/speeds.lr",
    "\
function number slow() {
  sleep(1s)
  return 1
}
function number quick() { return 1 }
",
);

/// "A constant at the top of a file is `pure` code, as a field's default is" (Language specification → Declarations), and
/// so is a check of a record.
#[test]
fn a_constant_and_a_check_can_not_wait() {
    let check = "\
import { slow, quick } from \"~/lib/speeds\"
record Guest { string name; number age }
impl Guest {
  @validate
  function List<FieldError> isKnown() {
    return if (self.age > slow()) [FieldError { field: name, message: \"Write a name\" }] else []
  }
}
";
    let constant = "\
import { slow, quick } from \"~/lib/speeds\"
number rate = quick() + slow()
";
    let errors = |file: &str, text: &str| {
        let db = project(&[SPEEDS, (file, text)]);
        errors_of(&db).join(", ")
    };
    let pure = [
        ("lib/rate.lr", constant),
        // The code of a server may wait, and this runs once for all requests.
        ("lib/rate.server.lr", constant),
        ("lib/guest.lr", check),
    ];
    let right = pure.map(|(file, text)| errors(file, &text.replace("slow()", "quick()")));
    assert_eq!(right, [""; 3]);

    // A worker has nothing else to do when it reads its file, and a method that's no check is a function like others.
    assert_eq!(errors("lib/rate.worker.lr", constant), "");
    let method = "\
import { slow } from \"~/lib/speeds\"
record Guest { number age }
impl Guest { function boolean isOld() { return self.age > slow() } }
";
    assert_eq!(errors("lib/guest.lr", method), "");

    let wrong = pure.map(|(file, text)| errors(file, text));
    let lines = [
        "E003 lib/rate.lr:2",
        "E003 lib/rate.server.lr:2",
        "E003 lib/guest.lr:6",
    ];
    assert_eq!(wrong, lines);
}
