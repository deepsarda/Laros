//! Codes that quote a declaration, or a part of one other than its type.

use laros_diagnostics::{
    NoteId,
    messages::{S020, S085, S100, S102, S103, S106, S109, S111, S115, S198, S202, S207},
};

use super::super::Entry::{Body, File};
use super::{Row, assert_rows, row};

pub(super) fn rows() -> Vec<Row> {
    vec![
        row(
            S020::Leftover {
                found: NoteId::Quoted.with(["QUOTE"]),
            },
            File,
            "export «@NAME» function void f() { }\n",
        ),
        row(
            S085::Plain {
                name: "QUOTE",
                example: "number NAME = 0",
            },
            Body,
            "number «NAME»\n",
        )
        .not_safe_behind(" = 0"),
        row(
            S100 {
                name: "QUOTE",
                example: "function void NAME() { … }",
            },
            File,
            "function void «NAME»();\n",
        ),
        row(S102 { name: "QUOTE" }, File, "⟦void⟧ «NAME»\n"),
        row(
            S103::FunctionWithAValue { name: "QUOTE" },
            File,
            "function «NAME»() { return 1 }\n",
        ),
        row(
            S103::Lambda { name: "QUOTE" },
            Body,
            "xs.map(«NAME» => 1)\n",
        ),
        row(
            S106::Lowercase {
                kind: NoteId::AVariable,
                right: "veryLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongType",
            },
            File,
            "number «TYPENAME» = 1\n",
        ),
        row(
            S109::Function {
                name: "QUOTE",
                record: "OTHER",
            },
            File,
            "record ‹TYPENAME› { ⟦function string «NAMETWICE»⟧() { return \"a\" } }\n",
        ),
        row(S111 { name: "QUOTE" }, File, "tag «TYPENAME»⟦()⟧\n").safe(""),
        row(S115 { found: "QUOTE" }, File, "«@check(CALLS)»\n").not_safe(""),
        row(
            S202::ParenthesesAfterAName {
                kind: "component",
                name: "QUOTE",
            },
            File,
            "component «TYPENAME»⟦⟧ { <p>a</p> }\n",
        )
        .safe("()"),
        row(
            S106::Uppercase {
                kind: NoteId::ARecord,
                right: "VeryLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongLongName",
            },
            File,
            "record «NAME» { string a }\n",
        ),
        row(
            S207::RequiresOnAComponent { value: "QUOTE" },
            File,
            "component C() ⟦requires «TYPENAME»⟧ { <p>a</p> }\n",
        ),
        row(
            S207::RequiresMaybeOnAPage { value: "QUOTE" },
            File,
            "page P() requires ⟦«TYPENAME»?⟧ { <p>a</p> }\n",
        ),
        row(
            S198::Limit { name: "QUOTE" },
            File,
            "function void f<«TYPENAME» ⟦extends { string a }⟧>(number n) { }\n",
        ),
    ]
}

#[test]
fn an_error_in_a_very_long_declaration_quotes_100_characters_of_it() {
    assert_rows(&rows());
}
