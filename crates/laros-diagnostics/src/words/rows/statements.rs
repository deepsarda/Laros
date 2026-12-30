//! Words that start a statement, or an arm of a `match`, in another language (Language specification →
//! Statements → Statements of other languages). The parser asks for them where Laros's own grammar has
//! failed, so a function of the reader's own may have any of these names.

use crate::words::Place::{Arm, Statement};
use crate::words::Topic::{
    self, Conditions, Errors, Loops, Maps, Null, OtherLanguages, Tests, Values, Waiting,
};
use crate::words::{ReadAs, WordRow};

use super::{COPY, ELSE_IF, HAND_ON, LACKS, NOT_NEEDED, RETURN};

const ONLY_IN_A_TEST: &str = "`«word»` only works in a `test`";
const PANIC_IF: &str = "To stop because something is badly wrong, use `panic`, for example: `if (count < 0) { panic(\"no count\") }`.";

const fn word(
    words: &'static [&'static str],
    wrong: &'static str,
    topic: Topic,
    help: &'static [&'static str],
) -> WordRow {
    WordRow::new(words, Statement, wrong, topic, help)
}

#[rustfmt::skip]
pub(super) const ROWS: &[WordRow] = &[
    word(&["elif", "elseif", "elsif"], LACKS, Conditions, &[
        ELSE_IF,
    ]).swap("else if").reads(ReadAs::ElseIf),
    // `unless (a == b)` would become `if (!a == b)`.
    word(&["unless"], LACKS, Conditions, &[
        "Use `if`, put a `!` in front and the whole test in parentheses, for example: `if (!(a == b)) { … }`.",
    ]).reads(ReadAs::If),
    word(&["then"], NOT_NEEDED, Conditions, &[
        "Take it out. The code goes in braces right after the test. A value goes there without braces, for example: `if (open) \"yes\" else \"no\"`.",
    ]).own_fix(),
    word(&["switch"], "Laros calls this a `match`, not a `switch`", Topic::Match, &[
        "Write each case with an arrow after it, for example: `match (plan) { Free => \"free\"; Pro => \"pro\" }`. You don't need `break`, because only one case ever runs.",
    ]).reads(ReadAs::Match),
    WordRow::new(&["case"], Arm, "You don't need `case` in a `match`", Topic::Match, &[
        "Take it out, and write an arrow instead of the `:`, for example: `Free => \"free\"`.",
        "For several at once, put a `|` between them, for example: `Pro | Team => \"paid\"`.",
    ]),
    WordRow::new(&["default"], Arm, "A `match` doesn't have a `default`", Topic::Match, &[
        "To handle all other texts or numbers at once, use `_`, for example: `_ => \"other\"`.",
        "For the cases of a union, write every case out. Then Laros tells you when one is missing.",
    ]),
    word(&["foreach"], LACKS, Loops, &[
        "Use `for`, and put the type in front of the name, for example: `for (Task task of tasks; key task.id) { … }`.",
    ]).reads(ReadAs::For),
    word(&["until"], LACKS, Loops, &[
        "Use `while`, put a `!` in front and the whole test in parentheses, for example: `while (!(a == b)) { … }`.",
    ]).reads(ReadAs::While),
    word(&["loop"], LACKS, Loops, &[
        "Use a `while` that never ends by itself, for example: `while (true) { … }`. You get out of it with `break`.",
    ]).reads(ReadAs::Block),
    word(&["do"], LACKS, Loops, &[
        "Use a `while` that never ends by itself, and get out of it with `break`, for example: `while (true) { …; if (!open) { break } }`.",
    ]).reads(ReadAs::Block),
    word(&["goto"], LACKS, OtherLanguages, &[
        "To run something again, use a loop, for example: `while (true) { … }`.",
        "To leave a loop early, use `break`. To skip to its next round, use `continue`.",
        RETURN,
    ]).reads(ReadAs::Value),
    word(&["catch", "try"], "Laros doesn't have `try` and `catch`", Errors, &[
        "A function that can fail gives back either its result or an error. Handle both with a `match`, for example: `match (load()) { Ok(todo) => todo.title; Err(error) => \"failed\" }`.",
        "To pass the error on to whoever called you, put a `?` after the call, for example: `load()?`.",
    ]).reads(ReadAs::Try),
    // It wins over the row of what's thrown, like `Error` in `throw new Error("…")`.
    word(&["throw"], LACKS, Errors, &[
        "To say that something went wrong, give the error back, for example: `return Err(NotFound)`. Whoever calls the function then decides what to do.",
        HAND_ON,
        PANIC_IF,
    ]).reads(ReadAs::Value),
    word(&["assert"], ONLY_IN_A_TEST, Tests, &[
        PANIC_IF,
        "To check your code, put the `assert` in a test, for example: `test \"adds\" { assert 1 + 1 == 2 }`.",
    ]).reads(ReadAs::Value),
    word(&["mock"], ONLY_IN_A_TEST, Tests, &[
        "To try your code with made-up data, put it in a test, for example: `test \"shows an error\" { mock listTodos => Pending(why: Offline) }`.",
    ]).reads(ReadAs::Value),
    word(&["provide"], ONLY_IN_A_TEST, Tests, &[
        "Everywhere else, a function says what it needs with `requires`, for example: `expose function List<Todo> mine() requires Viewer { … }`.",
    ]).reads(ReadAs::Value),
    word(&["yield"], LACKS, Waiting, &[
        "To give back a whole list, fill it in a loop and `return` it at the end.",
        "To give back one piece after the other while the function still runs, let it give a `Stream`, and hand over each piece with `send`.",
    ]).reads(ReadAs::Value),
    word(&["del", "delete"], LACKS, Maps, &[
        "To take something out of a map, use `remove`, for example: `prices.remove(key)`.",
        "To take something out of a list, use `removeAt` and its position, for example: `names.removeAt(0)`.",
        "To empty a field or a variable that can be `null`, set it to `null`, for example: `name = null`.",
    ]).reads(ReadAs::Value),
    // C#'s `todo with { … }`, and Python's `with open(…) as f`.
    word(&["with"], "You can't use `with` like this in Laros", Values, &[
        COPY,
        "To use a value in the lines below, put it in a variable first, for example: `Todo todo = load()`.",
    ]).reads(ReadAs::Value),
    // The type isn't guessed.
    word(&["let", "var"], NOT_NEEDED, Values, &[
        "Start with the type instead, and put `mut` in front if it changes later, for example: `mut number total = 0`.",
    ]).reads(ReadAs::Declaration).yielding(),
    word(&["auto", "const", "val"], NOT_NEEDED, Values, &[
        "Start with the type instead, for example: `number total = 0`. It can't change later, unless you put `mut` in front.",
    ]).reads(ReadAs::Declaration).yielding(),
    word(&["final"], NOT_NEEDED, Values, &[
        "Take it out. A value can't change anyway, unless you put `mut` in front.",
    ]).swap(""),
    word(&["let … else"], LACKS, Null, &[
        "Put the value in a variable of its own, and then check that for `null`, for example: `string? found = name`, and below it `if (found == null) { return }`. After these two lines, `found` can't be `null` any more.",
        "If a call can fail, put a `?` after it to pass the error on, for example: `string text = load()?`.",
    ]).reads(ReadAs::Declaration),
    // Asked for only where a `{` is open.
    word(&["end"], "In Laros, a block ends with a `}`", OtherLanguages, &[
        "Write `}` instead of `end`.",
    ]),
];
