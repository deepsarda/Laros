//! "Map keys and set elements are values that `==` compares" (Language specification → Types → Collections, rule 4).
//! What a literal says of its keys is in [`crate::keys_in_braces`], and what `==` compares in [`crate::equality`].

use laros_diagnostics::messages::T011;

use crate::programs::{Around, Says, assert_rows};

const IN_SHOW: Around = Around {
    path: "lib/a.lr",
    item: "show",
    before: "\
newtype UserId(string)
union Color = Red | Green
record Place { number x; number y }
record Handler { string name; () => void run }
function Map<K, List<T>> byKey<T, K>(List<T> items, (T) => K key) { return items.groupedBy(key) }
function Map<K, V> merged<K, V>(Map<K, V> a, Map<K, V> b) { return a }
function number size<K>(Map<K, number> counts) { return counts.length }
function void show(() => void go, List<() => void> steps, List<Handler> handlers, Place spot, List<Place> places, Map<Place, string> names) {
  ",
    after: "\n}\n",
};

/// A record with a function in one of its fields.
const HANDLER: &str = "two `Handler` values, because the field `run` is a function";

fn key(what: &str) -> Vec<Says> {
    vec![T011::MapKey { what }.into()]
}

fn item(what: &str) -> Vec<Says> {
    vec![T011::SetItem { what }.into()]
}

#[test]
fn a_written_map_or_set_has_keys_or_items_that_can_be_compared() {
    assert_rows(
        IN_SHOW,
        &[
            // Any value will do beside the key.
            (
                "Map<string, () => void> byName = { \"a\": go }",
                &[
                    "\"a\": string",
                    "go: () => void",
                    "{ \"a\": go }: Map<string, () => void>",
                ],
            ),
            // Compared part by part: a record, a union, a list, a newtype and a date.
            ("Map<Place, string> all = {}", &["{}: Map<Place, string>"]),
            (
                "Map<Place, string> one = { (spot): \"here\" }",
                &[
                    "spot: Place",
                    "\"here\": string",
                    "{ (spot): \"here\" }: Map<Place, string>",
                ],
            ),
            ("Map<Color, UserId> all = {}", &["{}: Map<Color, UserId>"]),
            (
                "Map<List<UserId>, PlainDate?> all = {}",
                &["{}: Map<List<UserId>, PlainDate?>"],
            ),
            (
                "Set<Place> one = Set(spot)",
                &["spot: Place", "Set(spot): Set<Place>"],
            ),
            // A list keeps what a set can't.
            (
                "List<() => void> kept = steps",
                &["steps: List<() => void>"],
            ),
        ],
        vec![
            ("Map<«() => void», string> all = {}", key("functions")),
            ("Map<«Markup», string> all = {}", key("`Markup` values")),
            ("Set<«() => void»> all = Set()", item("functions")),
            ("Set<«Regex»> all = Set()", item("`Regex` values")),
            ("Map<«Handler», string> all = {}", key(HANDLER)),
            (
                "Map<string, Set<«Markup»>> all = {}",
                item("`Markup` values"),
            ),
            // One mistake, one error.
            (
                "Map<«() => void», string> one = { (go): \"a\" }",
                key("functions"),
            ),
            ("Set<«() => void»> one = Set(go)", item("functions")),
        ],
    );
}

/// "The error stands at a call whose result would be a map or a set with a key or an item that `==` can't compare."
#[test]
fn a_call_that_would_make_such_a_map_or_set_is_an_error() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "number n = places.groupedBy((Place p) => p).length",
                &[
                    "places: List<Place>",
                    "p: Place",
                    "(Place p) => p: (Place) => Place",
                    "places.groupedBy((Place p) => p): Map<Place, List<Place>>",
                    "places.groupedBy((Place p) => p).length: number",
                ],
            ),
            (
                "number n = handlers.groupedBy((Handler h) => h.name).length",
                &[
                    "handlers: List<Handler>",
                    "h: Handler",
                    "h.name: string",
                    "(Handler h) => h.name: (Handler) => string",
                    "handlers.groupedBy((Handler h) => h.name): Map<string, List<Handler>>",
                    "handlers.groupedBy((Handler h) => h.name).length: number",
                ],
            ),
            (
                "number n = byKey(places, (Place p) => p.x).length",
                &[
                    "places: List<Place>",
                    "p: Place",
                    "p.x: number",
                    "(Place p) => p.x: (Place) => number",
                    "byKey(places, (Place p) => p.x): Map<number, List<Place>>",
                    "byKey(places, (Place p) => p.x).length: number",
                ],
            ),
            (
                "number n = merged(names, names).length",
                &[
                    "names: Map<Place, string>",
                    "names: Map<Place, string>",
                    "merged(names, names): Map<Place, string>",
                    "merged(names, names).length: number",
                ],
            ),
            (
                "number n = size({ (spot): 1 })",
                &[
                    "spot: Place",
                    "1: number",
                    "{ (spot): 1 }: Map<Place, number>",
                    "size({ (spot): 1 }): number",
                ],
            ),
        ],
        vec![
            (
                "number n = «handlers.groupedBy((Handler h) => h.run)».length",
                key("functions"),
            ),
            (
                "number n = «byKey(handlers, (Handler h) => h.run)».length",
                key("functions"),
            ),
            ("number n = «Set(go)».length", item("functions")),
            ("number n = size(«{ (go): 1 }»)", key("functions")),
        ],
    );
}

/// "A type parameter may be a key or an item where the function's signature has it as one."
#[test]
fn a_type_parameter_is_a_key_only_where_the_signature_has_it_as_one() {
    const WITH_A_MAP: Around = Around {
        path: "lib/a.lr",
        item: "merged",
        before: "function Map<K, V> merged<K, V>(Map<K, V> a, Map<K, V> b) {\n  ",
        after: "\n  return a\n}\n",
    };
    const WITH_A_LIST: Around = Around {
        path: "lib/a.lr",
        item: "first",
        before: "function T? first<T>(List<T> items) {\n  ",
        after: "\n  return items[0]\n}\n",
    };
    assert_rows(
        WITH_A_MAP,
        &[(
            "Map<K, V> all = {}; Set<K> seen = Set()",
            &["{}: Map<K, V>", "Set(): Set<K>", "a: Map<K, V>"],
        )],
        vec![
            // Only `K` is one.
            (
                "Set<«V»> seen = Set()",
                item("two `V` values, because `V` can be any type, a function too"),
            ),
        ],
    );
    assert_rows(
        WITH_A_LIST,
        &[(
            "List<T> seen = []",
            &["[]: List<T>", "items: List<T>", "0: number", "items[0]: T?"],
        )],
        vec![(
            "Set<«T»> seen = Set()",
            item("two `T` values, because `T` can be any type, a function too"),
        )],
    );
}

#[test]
fn a_set_made_from_a_list_or_another_set_has_items_that_can_be_compared() {
    const WITH_WORDS: Around = Around {
        before: "\
record Place { number x; number y }
record Handler { string name; () => void run }
function void show(() => void go, List<() => void> steps, List<Handler> handlers, List<Place> places, Set<string> words) {
  ",
        ..IN_SHOW
    };
    assert_rows(
        WITH_WORDS,
        &[
            (
                "number n = Set.from(places).length",
                &[
                    "Set: no type",
                    "places: List<Place>",
                    "Set.from(places): Set<Place>",
                    "Set.from(places).length: number",
                ],
            ),
            (
                "number n = words.map((string w) => w.length).length",
                &[
                    "words: Set<string>",
                    "w: string",
                    "w.length: number",
                    "(string w) => w.length: (string) => number",
                    "words.map((string w) => w.length): Set<number>",
                    "words.map((string w) => w.length).length: number",
                ],
            ),
        ],
        vec![
            ("number n = «Set.from(steps)».length", item("functions")),
            ("number n = «Set.from(handlers)».length", item(HANDLER)),
            (
                "number n = «words.map((string w) => go)».length",
                item("functions"),
            ),
        ],
    );
}
