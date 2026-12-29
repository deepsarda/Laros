//! A record is written by its name alone, without its type arguments, and a map in braces, in every place of
//! a value (Language specification → Expressions → Grammar).

use crate::assert_no_errors;

const LR: &str = "lib/a.lr";

/// Where an object stands, with the names of each place declared, and `¤` for the object's type.
const PLACES: [&str; 6] = [
    "function void go(number a, string b, User user) {\n  log.info(§, a, b, user)\n}\n",
    "function void go(number a, string b, User user) {\n  log.info([a, §], b, user)\n}\n",
    "function void go(number a, string b, User user) {\n  mut Any it = Any { }\n  it = §\n  log.info(it, a, b, user)\n}\n",
    "function Any go(number a, string b, User user) {\n  log.info(a, b, user)\n  return §\n}\n",
    "function void go(number a, string b, User user) {\n  ¤ it = §\n  log.info(it, a, b, user)\n}\n",
    "number a = 1\nstring b = \"c\"\nUser user = User { name: \"a\" }\n¤ it = §\n",
];

fn with(place: &str, object: &str) -> String {
    let holds_a_record = ["Page", "Pair"].iter().any(|name| object.contains(name));
    let of_type = if holds_a_record {
        "Any"
    } else {
        "Map<string, number>"
    };
    format!(
        "record User {{ string name }}\nrecord Page<T> {{ T value }}\nrecord Pair<A, B> {{ A first; B second }}\nrecord Any {{ }}\n{}",
        place.replace('¤', of_type).replace('§', object)
    )
}

/// And a function called `new` with a comparison or a map beside it.
#[test]
fn records_and_maps_as_laros_writes_them_have_no_error() {
    for place in PLACES {
        for object in [
            "Page { value: a }",
            "Pair { first: a, second: user }",
            "{ \"a\": 1 }",
            "{ (b): a, user.name: 2 }",
            "{ \"a\": { (b): 1 } }",
        ] {
            println!("{object} in {place}");
            assert_no_errors(&[(LR, &with(place, object))]);
        }
    }
    let own = concat!(
        "function number new(number n = 1) { return n }\n",
        "function void go(number a, Map<string, number> m) {\n",
        "  Page<number> page = Page { value: new() }\n",
        "  Map<string, number> sizes = { \"a\": new(), \"b\": new(a) }\n",
        "  if (new() < a) { log.info(page, sizes) }\n",
        "  if (a < new(2)) { log.info(m[\"a\"]) }\n",
        "}\n",
    );
    assert_no_errors(&[(LR, &with(own, ""))]);
}
