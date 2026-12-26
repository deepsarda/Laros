//! Codes that quote a type, or a declaration for its type.

use laros_diagnostics::messages::{G008, S085, S104, S113, S198};

use super::super::Entry::{Body, File};
use super::{Row, assert_rows, row};

pub(super) fn rows() -> Vec<Row> {
    vec![
        row(
            G008::Other { r#type: "QUOTE" },
            File,
            "config { env { «TYPE[]?» a } }\n",
        ),
        row(
            S085::Plain {
                name: "a",
                example: "TYPE a = []",
            },
            Body,
            "«TYPE» ⟦a⟧\n",
        )
        .not_safe_behind(" = []"),
        row(
            S104::Variable {
                right: "string NAME",
            },
            File,
            "«NAME: string» = \"\"\n",
        )
        .safe("string NAME"),
        row(
            S113 { name: "QUOTE" },
            File,
            "x = «TYPENAME»⟦<string>⟧ { value: 1 }\n",
        )
        .safe(""),
        row(
            S198::LimitElsewhere { name: "QUOTE" },
            File,
            "union Shape<A> ⟦where «NAME» is Named⟧ = Dot\n",
        )
        .taken_out_with_the_space_before(),
    ]
}

#[test]
fn an_error_in_a_very_long_type_quotes_100_characters_of_it() {
    assert_rows(&rows());
}
