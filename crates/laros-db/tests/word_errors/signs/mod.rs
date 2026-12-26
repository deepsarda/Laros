//! The signs of other languages around a value, like `a =! b`, `count++` and `user!.name`, wherever
//! people write them (`docs/errors.md`, How a message is tested): each is the one error of its row, at
//! the sign, and what stands around it has none.
//!
//! What's expected is always what people see, one error for a line.

mod colon_equals_for_a_colon;
mod correct_lookalikes;
mod declared_with_colon_equals;
mod in_statements;
mod in_values;
mod on_one_line;
mod question_mark_and_colon;
mod thin_arrows;

use std::ops::Range;

use laros_diagnostics::words::{Place, RowId, row};

use super::{File, Fixed, Found, Wrong, assert_all, error_of_row, unmarked, without_fix};

const LR: &str = "lib/a.lr";
const COMPONENT: &str = "components/a.component.lr";

/// What each program has at its top, so that only the sign is wrong in it.
const DECLARED: &str = "\
record User { string name; number age }
impl User { function string greet() { return self.name } }
User user = User { name: \"Ada\", age: 36 }
User? maybe = null
string? nick = null
List<number>? some = null
List<number> counts = [1, 2]
number width = 4
number height = 3
boolean open = true
boolean ready = false
function void save() { log.info(\"saved\") }
function User find() { return user }
";

/// A sign as people write it: its place and its word in the table, and code with the sign in `«…»`.
type Sign<'s> = (Place, &'s str, &'s str);

fn row_of((place, word, _): Sign<'_>) -> RowId {
    row(word, place).unwrap_or_else(|| panic!("no row for {word} at {place:?}"))
}

/// `file` with `code` in place of its `§`, below what's declared, and the marks of the code.
fn program(file: &str, code: &str) -> (String, Vec<Range<usize>>) {
    unmarked(&format!("{DECLARED}{}", file.replace('§', code)))
}

/// Checks that `sign` in each of `files` is the one error of its row, and that its quick fix, if the row has
/// one for every place, leaves a program with no error.
#[track_caller]
fn check_sign(wrong: &mut Wrong, files: &[File<'_>], sign: Sign<'_>) {
    let (_, word, code) = sign;
    for &(path, file) in files {
        let (text, marks) = program(file, code);
        let [mark] = &marks[..] else {
            panic!("one mark is wanted: {text}");
        };
        let expected = error_of_row(row_of(sign), word, &text, mark.clone());
        if let Some(fixed) = &expected.fixed {
            wrong.check_shown((path, &fixed.text), &[]);
        }
        wrong.check_shown((path, &text), &[expected]);
    }
}
