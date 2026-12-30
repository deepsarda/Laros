//! The type of a lambda that nothing says, as in `items.map((Item i) => …)`: it's that of its values (Language
//! specification → Expressions → Lambdas, rule 5).

mod its_other_values;
mod its_try;

use crate::programs::Around;

const OF_A_LIST: Around = Around {
    path: "lib/a.lr",
    item: "work",
    before: "\
record Item { string name; number count; string? note }
record Line { string text; number count }
union LineError = Empty | TooMany(number most) | Refused
union Broken = type LineError | Late
union SendError = Offline
union AppError = type LineError | type SendError | Closed
function Result<Line, LineError> check(Item i) { return Ok(Line { text: i.name, count: i.count }) }
function Result<string, LineError> short(string text) { return Ok(text) }
function Result<Line, Broken> later(Line line) { return Ok(line) }
function Result<Line, SendError> send(Line line) { return Ok(line) }
function void work(List<Item> items) {
  ",
    after: "\n}\n",
};
