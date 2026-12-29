//! What `[i]` reads (API reference → 1.11 `Bytes`).

use laros_diagnostics::messages::T024;

use crate::programs::{Around, assert_rows};

const IN_SHOW: Around = Around {
    path: "lib/a.lr",
    item: "show",
    before: "function void show(Bytes bytes) {\n",
    after: "\n}\n",
};

#[test]
fn one_byte_is_read_by_its_index_and_cannot_be_set() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "number? first = bytes[0]",
                &["bytes: Bytes", "0: number", "bytes[0]: number?"],
            ),
            (
                "number first = bytes[0] ?? 0",
                &[
                    "bytes: Bytes",
                    "0: number",
                    "bytes[0]: number?",
                    "0: number",
                    "bytes[0] ?? 0: number",
                ],
            ),
        ],
        vec![(
            "mut Bytes b = bytes\n«b[0]» = 1",
            vec![T024::NotIndexable { found: "Bytes" }.into()],
        )],
    );
}
