//! Codes that quote a string or a number.

use laros_diagnostics::{
    NoteId,
    messages::{
        S008, S010, S011, S012, S013, S048, S049, S051, S053, S054, S119, S141, S171, S183,
    },
};

use super::super::Entry::File;
use super::{Row, assert_rows, row};

pub(super) fn rows() -> Vec<Row> {
    vec![
        row(S008 { found: "QUOTE" }, File, "x = \"«\\u{DIGITS}»\"\n"),
        row(
            S010 {
                found: "QUOTE",
                digits: "1",
                rest: "NAME",
            },
            File,
            "x = «1NAME»\n",
        ),
        row(
            S011 {
                found: "QUOTE",
                right: "1_DIGITS",
            },
            File,
            "x = «1__DIGITS»\n",
        ),
        row(
            S012 {
                found: "QUOTE",
                right: "0.DIGITS",
            },
            File,
            "x = «.DIGITS»\n",
        ),
        row(
            S013::OtherLetters { found: "QUOTE" },
            File,
            "number «ÉNAME» = 1\n",
        ),
        row(
            S049 {
                found: "QUOTE",
                unit: "KB",
                right: "1DIGITSkB",
            },
            File,
            "x = «1DIGITSKB»\n",
        ),
        row(
            S051 {
                found: "QUOTE",
                fix: NoteId::WriteTheNumber.with(["DIGITS"]),
            },
            File,
            "x = «0DIGITS»\n",
        ),
        row(
            S053 {
                found: "QUOTE",
                wrong: "2",
                what: NoteId::ABinaryDigit,
                kind: NoteId::ABinaryNumber,
                digits: NoteId::BinaryDigits,
            },
            File,
            "x = «0bDIGITS»\n",
        ),
        // The fix line has the number twice, so here it's one of 110 digits.
        row(
            S054 {
                found: "QUOTE",
                right: "12345678901234567890123456789012345678901234567890123456789012345678901234567890123456789012345678901234567890.0` or `12345678901234567890123456789012345678901234567890123456789012345678901234567890123456789012345678901234567890",
            },
            File,
            "x = «12345678901234567890123456789012345678901234567890123456789012345678901234567890123456789012345678901234567890.»\n",
        ),
        row(
            S013::StartsWithADigit {
                found: "QUOTE",
                example: "Item2",
            },
            File,
            "record «DIGITS» { string a }\n",
        ),
        row(
            S119 {
                found: "QUOTE",
                right: "\"4 NAME\"",
            },
            File,
            "tokens { space { gap: «4 NAME» } }\n",
        ),
        row(
            S141 {
                what: NoteId::ARateCountsInDecimal.with(["QUOTE"]),
                fix: NoteId::WriteTheRate.with(["…", "1m"]),
            },
            File,
            "Rate r = «0xDIGITS» per 1m\n",
        ),
        row(
            S171 {
                found: "QUOTE",
                right: "DIGITSs",
            },
            File,
            "x = f(«DIGITS s»)\n",
        )
        .safe("DIGITSs"),
        row(S183::Address {}, File, "x = «https://example.com/NAME»\n")
            .safe("\"https://example.com/NAME\""),
        row(
            S048 {
                found: "QUOTE",
                unit: "min",
                right: "DIGITSm",
            },
            File,
            "x = «DIGITSmin»\n",
        ),
    ]
}

#[test]
fn an_error_in_a_very_long_literal_quotes_100_characters_of_it() {
    assert_rows(&rows());
}
