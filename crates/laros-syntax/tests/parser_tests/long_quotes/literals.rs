//! Codes that quote a string or a number.

use laros_diagnostics::Code;

use super::super::Entry::File;
use super::{Row, assert_rows, row};

pub(super) const ROWS: &[Row] = &[
    row(
        Code::S006,
        File,
        "x = «'NAME'»\n",
        "strings use double quotes, and QUOTE uses single ones",
        "Write \"NAME\". laros fix writes it.",
    )
    .safe("\"NAME\""),
    row(
        Code::S006,
        File,
        "x = «`NAME ${a} b`»\n",
        "strings use double quotes, and QUOTE uses backticks",
        "Write \"NAME @{a} b\". laros fix writes it.",
    )
    .safe("\"NAME @{a} b\""),
    row(
        Code::S008,
        File,
        "x = \"«\\u{DIGITS}»\"\n",
        "QUOTE is too long, with more than six hex digits",
        "Write a character's code point, from 1 to 6 hex digits, at most 10FFFF and outside D800 to DFFF.",
    ),
    row(
        Code::S010,
        File,
        "x = «1NAME»\n",
        "`QUOTE` isn't a number: a letter or `_` can't follow its last digit",
        "Put a space or an operator between them, like `1 * NAME`.",
    ),
    row(
        Code::S011,
        File,
        "x = «1__DIGITS»\n",
        "`QUOTE` has a `_` that isn't between two digits",
        "Write `1_DIGITS`.",
    ),
    row(
        Code::S012,
        File,
        "x = «.DIGITS»\n",
        "`QUOTE` needs a digit before its decimal point",
        "Write `0.DIGITS`.",
    ),
    row(
        Code::S013,
        File,
        "number «ÉNAME» = 1\n",
        "`QUOTE` isn't a name: a name's letters are a to z and A to Z",
        "Rename it with the letters a to z and A to Z.",
    ),
    row(
        Code::S043,
        File,
        "x = «'NAME»\n",
        "strings use double quotes, and QUOTE uses single ones",
        "Write it between double quotes, closed where the string ends.",
    ),
    row(
        Code::S043,
        File,
        "x = «`NAME»\n",
        "strings use double quotes, and QUOTE uses backticks",
        "Write it between double quotes, closed where the string ends, or between `\"\"\"` if its text has several lines.",
    ),
    row(
        Code::S044,
        File,
        "x = «'NAME\\1'»\n",
        "strings use double quotes, and QUOTE uses single ones",
        "Write it between double quotes, and check its escapes: there, only \\\\, \\\", \\@, \\{, \\}, \\n, \\r, \\t, \\0 and \\u{…} are escapes.",
    ),
    row(
        Code::S045,
        File,
        "x = «`NAME ${`b`} c`»\n",
        "strings use double quotes, and QUOTE uses backticks",
        "Write it between double quotes, and the code in it as Laros code, in @{…}.",
    ),
    row(
        Code::S049,
        File,
        "x = «1DIGITSKB»\n",
        "`QUOTE` isn't a number. Units are case-sensitive, and `KB` isn't one",
        "Write `1DIGITSkB`.",
    ),
    row(
        Code::S051,
        File,
        "x = «0DIGITS»\n",
        "`QUOTE` has a leading zero, which older JavaScript read as octal",
        "Write `DIGITS`.",
    ),
    row(
        Code::S053,
        File,
        "x = «0bDIGITS»\n",
        "`QUOTE` isn't a number: `2` isn't a binary digit",
        "A binary number uses only 0 and 1, and takes no unit.",
    ),
    // The fix line has the number twice, so here it's one of 110 digits.
    row(
        Code::S054,
        File,
        "x = «12345678901234567890123456789012345678901234567890123456789012345678901234567890123456789012345678901234567890.»\n",
        "`QUOTE` needs a digit after its decimal point",
        "Write `12345678901234567890123456789012345678901234567890123456789012345678901234567890123456789012345678901234567890.0` or `12345678901234567890123456789012345678901234567890123456789012345678901234567890123456789012345678901234567890`.",
    ),
    row(
        Code::S107,
        File,
        "union Size = «DIGITS»\n",
        "`QUOTE` isn't a name: a name can't start with a digit",
        "Write a name that starts with a letter.",
    ),
    row(
        Code::S119,
        File,
        "tokens { space { gap: «4 NAME» } }\n",
        "`QUOTE` isn't a token's value, which is a string, or a number with or without a CSS unit",
        "Write `\"4 NAME\"`.",
    ),
    row(
        Code::S141,
        File,
        "Rate r = «0xDIGITS» per 1m\n",
        "`QUOTE` isn't a decimal number, and a rate counts in one",
        "Write the rate as `… per 1m`.",
    ),
    row(
        Code::S171,
        File,
        "x = f(«DIGITS s»)\n",
        "a unit touches its number, and `QUOTE` has a blank between them",
        "Write `DIGITSs`.",
    )
    .safe("DIGITSs"),
    row(
        Code::S183,
        File,
        "x = «https://example.com/NAME»\n",
        "`QUOTE` is a text, and its quotes are missing",
        "Write \"https://example.com/NAME\".",
    ),
    row(
        Code::S048,
        File,
        "x = «DIGITSmin»\n",
        "`QUOTE` isn't a number. `min` isn't a unit",
        "A duration ends in `ms`, `s`, `m`, `h` or `d`. Write `DIGITSm`.",
    ),
    row(
        Code::S187,
        File,
        "Button a = styled.button«`NAME`»\n",
        "strings use double quotes, and QUOTE uses backticks",
        "Write a call, styled.button(\"NAME\"): only a single name tags a string.",
    ),
];

#[test]
fn an_error_in_a_very_long_literal_quotes_100_characters_of_it() {
    assert_rows(ROWS);
}
