//! What the parser says of a `self` among the parameters (Language specification → Types → Interfaces,
//! rule 2).

use laros_diagnostics::Code;

use super::Piece::Write;
use super::{FILE, Row, row};

pub(super) const ROWS: &[Row] = &[row(
    Code::S188,
    FILE,
    "function void f(self) { }",
    &[
        Write(
            "impl",
            FILE,
            "record R { string s }\nimpl R { function string t() { return self.s } }",
        ),
        Write(
            "self",
            FILE,
            "record R { string s }\nimpl R { function string t() { return self.s } }",
        ),
        Write(
            "Todo todo",
            FILE,
            "record Todo { string s }\nfunction void f(Todo todo) { log.info(todo) }",
        ),
    ],
)];
