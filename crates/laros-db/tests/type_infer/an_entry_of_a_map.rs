//! `MapEntry { key: …, value: … }` (API reference → 1.1 and 1.5). Its types are those of its two values.

use laros_diagnostics::messages::T011;

use crate::programs::{Around, Says, assert_rows, does_not_fit};

const IN_SHOW: Around = Around {
    path: "lib/a.lr",
    item: "show",
    before: "record Place { number x; number y }\nfunction void show(() => void go, Place spot, List<string> names) {\n  ",
    after: "\n}\n",
};

#[test]
fn an_entry_takes_its_types_from_its_key_and_its_value() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "MapEntry<string, number> e = MapEntry { key: \"Asha\", value: 21 }",
                &[
                    "\"Asha\": string",
                    "21: number",
                    "MapEntry { key: \"Asha\", value: 21 }: MapEntry<string, number>",
                ],
            ),
            // With nothing that says which types it wants.
            (
                "Place key = MapEntry { key: spot, value: true }.key",
                &[
                    "spot: Place",
                    "true: boolean",
                    "MapEntry { key: spot, value: true }: MapEntry<Place, boolean>",
                    "MapEntry { key: spot, value: true }.key: Place",
                ],
            ),
            (
                "Map<string, number> ages = Map.from([MapEntry { key: \"Asha\", value: 21 }])",
                &[
                    "Map: no type",
                    "\"Asha\": string",
                    "21: number",
                    "MapEntry { key: \"Asha\", value: 21 }: MapEntry<string, number>",
                    "[MapEntry { key: \"Asha\", value: 21 }]: List<MapEntry<string, number>>",
                    "Map.from([MapEntry { key: \"Asha\", value: 21 }]): Map<string, number>",
                ],
            ),
            (
                "Map<string, number> lengths = Map.from(names.map((string s) => MapEntry { key: s, value: s.length }))",
                &[
                    "Map: no type",
                    "names: List<string>",
                    "s: string",
                    "s: string",
                    "s.length: number",
                    "MapEntry { key: s, value: s.length }: MapEntry<string, number>",
                    "(string s) => MapEntry { key: s, value: s.length }: (string) => MapEntry<string, number>",
                    "names.map((string s) => MapEntry { key: s, value: s.length }): List<MapEntry<string, number>>",
                    "Map.from(names.map((string s) => MapEntry { key: s, value: s.length })): Map<string, number>",
                ],
            ),
        ],
        vec![
            (
                "MapEntry<string, number> e = MapEntry { key: \"Asha\", value: «\"21\"» }",
                vec![mismatch("number", "string")],
            ),
            (
                "Map<string, number> ages = «Map.from([MapEntry { key: \"Asha\", value: \"21\" }])»",
                vec![mismatch("Map<string, number>", "Map<string, string>")],
            ),
            (
                "number n = «MapEntry { key: \"Asha\", value: \"21\" }.value»",
                vec![mismatch("number", "string")],
            ),
            // The map compares its keys, and an entry alone compares nothing.
            (
                "number n = «Map.from([MapEntry { key: go, value: 1 }])».length",
                vec![T011::MapKey { what: "functions" }.into()],
            ),
        ],
    );
}

fn mismatch(expected: &str, found: &str) -> Says {
    does_not_fit(found, expected).into()
}
