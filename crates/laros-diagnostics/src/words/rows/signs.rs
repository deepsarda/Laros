//! Words and signs of other languages before a value, between two, behind one, and in the brackets of a
//! list, a record or a call (Language specification → Expressions → Operators of other languages). The
//! parser asks for them where no operator of Laros stands.

use crate::words::Place::{
    Before, Behind, BehindIs, Between, Call, Comment, Lambda, List, Parameter, Record, Unit,
};
use crate::words::Topic::{
    self, Comments, Components, Conditions, Effects, Functions, Lambdas, Lists, Loops, Maps,
    Methods, Null, Numbers, Records, State, Types, Values, Waiting,
};
use crate::words::WordRow;

use super::{
    ARROW, COPY, DERIVE, IN_BROWSER, IS, ITEMS, LACKS, MUT, NO_VALUE, NOT, NOT_NEEDED, TRUNC, WAITS,
};

const OF_SVELTE: &str = "`«word»` comes from Svelte, and Laros doesn't need it";
const IS_FOR_TYPES: &str = "`is` checks for a type or for a case of a union";
const ONLY_A_NAME: &str = "`?.` only works in front of a name";
const NO_PARAMETER: &str = "You don't write `«word»` as a parameter in Laros";
const OR_ELSE: &str =
    "To use something else when it's `null`, write `??`, for example: `name ?? \"none\"`.";
const IN_IMPL: &str = "In an `impl`, take it out. You can use `self` there without it.";

const fn before(
    words: &'static [&'static str],
    wrong: &'static str,
    topic: Topic,
    help: &'static [&'static str],
) -> WordRow {
    WordRow::new(words, Before, wrong, topic, help)
}

const fn between(
    words: &'static [&'static str],
    wrong: &'static str,
    topic: Topic,
    help: &'static [&'static str],
) -> WordRow {
    WordRow::new(words, Between, wrong, topic, help)
}

const fn behind(
    words: &'static [&'static str],
    wrong: &'static str,
    topic: Topic,
    help: &'static [&'static str],
) -> WordRow {
    WordRow::new(words, Behind, wrong, topic, help)
}

#[rustfmt::skip]
pub(super) const ROWS: &[WordRow] = &[
    // Before a value. `not a == b` would become `!a == b`.
    before(&["not"], LACKS, Conditions, &[NOT]),
    before(&["typeof"], LACKS, Types, &[
        IS,
        NO_VALUE,
        IN_BROWSER,
    ]),
    before(&["new"], NOT_NEEDED, Records, &[
        "For a class from a package, take it out.",
        "For a record, write its name and its fields, for example: `Todo { title: \"Buy milk\" }`.",
    ]).yielding(),
    before(&["new Map"], "You don't need `new` to make a map", Maps, &[
        "For an empty one, write `{}`.",
        "To start with some entries, write them in braces, for example: `{ \"tea\": 3 }`.",
        "If you have a list of entries, use `Map.from`, for example: `Map.from(entries)`.",
    ]),
    // `Set(names)` would be a set with one list in it.
    before(&["new Set"], "You don't need `new` to make a set", Lists, &[
        "For an empty one, write `Set()`.",
        "To start with some values, write them in the parentheses, for example: `Set(\"a\", \"b\")`.",
        "If you have a list, use `Set.from`, for example: `Set.from(names)`.",
    ]),
    before(&["async"], NOT_NEEDED, Waiting, &[WAITS]).swap(""),
    before(&["function"], "You only need `function` for a function with a name", Lambdas, &[
        ARROW,
    ]),
    before(&["|v|"], "Laros puts a function's parameters in parentheses, not between `|`", Lambdas, &[
        ARROW,
    ]),
    before(&["move", "||"], "Laros puts a function's parameters in parentheses, even when there are none", Lambdas, &[
        "Write `()`, an arrow and what it does, for example: `() => save()`.",
    ]),
    before(&["&"], NOT_NEEDED, Values, &["Take it out, and use the value itself."]).swap(""),
    before(&["&mut"], "A function can't change what you give it", Values, &[
        "Let it give back the new value, and set it yourself, for example: `names = cleaned(names)`.",
    ]),
    before(&["~"], LACKS, Numbers, &[
        "To flip all the bits of a number, use `math.bitNot`, for example: `math.bitNot(a)`.",
        TRUNC,
    ]),
    before(&["$state"], OF_SVELTE, State, &[MUT]),
    before(&["$derived"], OF_SVELTE, State, &[DERIVE]),
    before(&["$effect"], OF_SVELTE, Effects, &[
        "Put the code in an `effect` block, for example: `effect { … }`. It runs again whenever something it uses changes.",
    ]),
    before(&["$props"], OF_SVELTE, Components, &[
        "Write each one as a parameter of the component, for example: `component Card(string title) { … }`.",
    ]),
    // Between two values: tests.
    between(&["and"], LACKS, Conditions, &["Write `&&` instead."]).swap("&&"),
    between(&["or"], LACKS, Conditions, &[
        "Between two tests, write `||` instead.",
        OR_ELSE,
    ]).swap("||"),
    between(&["==="], "Laros only has `==`, not `===`", Values, &[
        "Write `==` instead. It never converts types here, so there's no need for a stricter one.",
    ]).swap("=="),
    between(&["!=="], "Laros only has `!=`, not `!==`", Values, &[
        "Write `!=` instead. It never converts types here, so there's no need for a stricter one.",
    ]).swap("!="),
    // `~=` is Lua's.
    between(&["<>", "~="], LACKS, Values, &["Write `!=` instead."]).swap("!="),
    // `a =! b` is `a = !b` to the parser, whose own quick fix would leave a mistake that no error shows.
    between(&["=!"], LACKS, Values, &[
        "To check that two things are different, write `!=` instead.",
        "To turn a `true` into a `false` and the other way round, put a space in between, for example: `open = !open`.",
    ]).swap("!="),
    between(&["instanceof"], LACKS, Types, &["Write `is` instead."]).swap("is"),
    between(&["in"], "You can't check with `in` if something is there", Lists, &[
        "Use `has`, for example: `names.has(name)`. It works for lists, sets and maps.",
        "In a text, use `includes`, for example: `text.includes(\"a\")`.",
        "To check which case of a union it is, use `is`, for example: `shape is Circle`.",
    ]),
    between(&["not in"], LACKS, Lists, &[
        "Use `has` and put a `!` in front, for example: `!names.has(name)`. It works for lists, sets and maps.",
        "In a text, do the same with `includes`, for example: `!text.includes(\"a\")`.",
    ]),
    between(&["is not"], LACKS, Types, &[
        "To check that two values are different, use `!=`, for example: `name != null`.",
        "To check that something has another type, put a `!` in front and the whole test in parentheses, for example: `!(value is string)`.",
    ]),
    WordRow::new(&["None", "nil", "null", "undefined"], BehindIs, IS_FOR_TYPES, Null, &[
        "To check for `null`, use `==`, for example: `name == null`.",
    ]),
    WordRow::new(&["\"…\""], BehindIs, IS_FOR_TYPES, Values, &[
        "To compare with a text, use `==`, for example: `plan == \"free\"`.",
        "If it's a case of a union, write its name without quotes, for example: `plan is Free`.",
    ]),
    // `json.parse(text) as User` is its most common use.
    between(&["as"], "You can't change the type of a value with `as`", Types, &[
        "If it has that type already, just take the `as` out.",
        "If it comes from JSON, say the type when you read it, for example: `json.parse<Todo>(text)`.",
        "If it could have one of several types, check which one it is, for example: `if (value is string) { … }`.",
        "To turn a number into text, put it into a string, for example: `\"@{count}\"`.",
        "To turn text into a number, use `number.parse`, for example: `number.parse(text)`.",
        "To make an id or something like it, write its type around the value, for example: `UserId(\"u_1\")`.",
    ]),
    between(&["satisfies"], NOT_NEEDED, Types, &[
        "Take it out, and write the type in front of the variable's name, for example: `Theme theme = Light`.",
    ]),
    between(&["? :"], LACKS, Conditions, &[
        "Use `if` and `else`. They can give you a value, too, for example: `if (open) \"yes\" else \"no\"`.",
    ]),
    between(&["if"], "An `if` goes in front of its values in Laros", Conditions, &[
        "Write the test first, for example: `if (open) \"a\" else \"b\"`.",
    ]),
    between(&["?:"], LACKS, Null, &["Write `??` instead."]).swap("??"),
    between(&["?->"], LACKS, Null, &["Write `?.` instead."]).swap("?."),
    // No quick fix: most uses are one of an arrow.
    between(&["->"], LACKS, Values, &[
        "To get a field or a function of a value, write `.` instead, for example: `user.name`.",
        "For a function without a name, or after a case in a `match`, write `=>` instead, for example: `(number v) => v + 1`.",
    ]),
    // The quick fix is for a case or a function of a type: `Plan::Free`.
    between(&["::"], LACKS, Values, &[
        "Write `.` instead, for example: `Plan.Free`.",
        "In front of a `<`, just take it out, for example: `json.parse<Todo>(text)`.",
        "Laros's own types need nothing in front of them, for example: `string`.",
    ]).own_fix(),
    // Numbers.
    between(&["**"], LACKS, Numbers, &["Use `math.pow`, for example: `math.pow(2, 8)`."]),
    between(&["&"], "Laros doesn't have a single `&`", Numbers, &[
        "To check two things at once, use `&&`, for example: `open && ready`.",
        "To work with bits, use `math.bitAnd`, for example: `math.bitAnd(a, b)`.",
    ]),
    between(&["|"], "Laros doesn't have a single `|` between two values", Numbers, &[
        "To check if at least one of two things is true, use `||`, for example: `open || ready`.",
        "To work with bits, use `math.bitOr`, for example: `math.bitOr(a, b)`.",
        "To check for one of two cases, write the whole test for each, for example: `plan is Free || plan is Pro`.",
    ]),
    between(&["^"], LACKS, Numbers, &[
        "To raise a number to a power, use `math.pow`, for example: `math.pow(2, 8)`.",
        "To work with bits, use `math.bitXor`, for example: `math.bitXor(a, b)`.",
    ]),
    between(&["<<"], LACKS, Numbers, &[
        "To work with bits, use `math.shiftLeft`, for example: `math.shiftLeft(a, 2)`.",
        "To add something to a list, use `append`, for example: `names.append(name)`.",
    ]),
    between(&[">>"], LACKS, Numbers, &[
        "To work with bits, use `math.shiftRight`, for example: `math.shiftRight(a, 2)`.",
    ]),
    between(&[">>>"], LACKS, Numbers, &[
        "To work with bits, use `math.shiftRightUnsigned`, for example: `math.shiftRightUnsigned(a, 2)`.",
    ]),
    between(&["..", "..="], LACKS, Loops, &[
        "To count, use `List.range`, for example: `List.range(0, 10)`. That gives you 0 to 9. To get the 10, too, write `List.range(0, 11)`.",
        "To check if a number is between two others, use `>=` and `<=`, for example: `x >= 1 && x <= 10`.",
        "To get a part of a list, use `skip` and `take`, for example: `names.skip(1).take(3)`.",
    ]),
    // Assignments.
    // The quick fix is for a variable with a type before it, and for a field: `user.name := name`.
    between(&[":="], LACKS, Values, &[
        "To make a new variable, start with its type, for example: `number total = 0`.",
        "To change one you already have, use `=`, for example: `total = 0`.",
    ]).own_fix().for_line(1),
    between(&["??="], LACKS, Null, &["Write it out, for example: `name = name ?? \"none\"`."]),
    between(&["||="], LACKS, Conditions, &[
        "Write it out, for example: `open = open || ready`.",
        "To use something else when it's `null`, write `??`, for example: `name = name ?? \"none\"`.",
    ]),
    between(&["&&="], LACKS, Conditions, &["Write it out, for example: `open = open && ready`."]),
    between(&["**="], LACKS, Numbers, &["Write it out, for example: `size = math.pow(size, 2)`."]),
    between(&["&="], LACKS, Numbers, &[
        "Write it out, for example: `flags = math.bitAnd(flags, 4)`.",
    ]),
    between(&["|="], LACKS, Numbers, &[
        "Write it out, for example: `flags = math.bitOr(flags, 4)`.",
    ]),
    between(&["^="], LACKS, Numbers, &[
        "Write it out, for example: `flags = math.bitXor(flags, 4)`.",
    ]),
    between(&["<<="], LACKS, Numbers, &[
        "Write it out, for example: `flags = math.shiftLeft(flags, 4)`.",
    ]),
    between(&[">>="], LACKS, Numbers, &[
        "Write it out, for example: `flags = math.shiftRight(flags, 4)`.",
    ]),
    between(&[">>>="], LACKS, Numbers, &[
        "Write it out, for example: `flags = math.shiftRightUnsigned(flags, 4)`.",
    ]),
    // Behind a value. The quick fix is for a line of its own.
    behind(&["++"], LACKS, Values, &[
        "To add 1, use `+=` on a line of its own, for example: `count += 1`.",
    ]).own_fix(),
    behind(&["--"], LACKS, Values, &[
        "To take 1 away, use `-=` on a line of its own, for example: `count -= 1`.",
    ]).own_fix(),
    behind(&["!"], "Laros doesn't have a `!` after a value", Null, &[
        "If you know that it's never `null` here, say why, for example: `name.orBug(\"checked before\")`.",
        "If it can be `null`, check that first, for example: `if (name != null) { … }`.",
        OR_ELSE,
        "To read a field only when there's a value, write `?.`, for example: `user?.name`.",
    ]).yielding(),
    // `onClose?.()` and `names?.[0]`.
    behind(&["?.("], ONLY_A_NAME, Null, &[
        "If it's an event of your component, just call it, for example: `closed()`. If nobody listens, nothing happens.",
        "Anything else, check for `null` first, for example: `if (save != null) { save() }`.",
    ]),
    behind(&["?.["], ONLY_A_NAME, Null, &[
        "Check for `null` first, for example: `if (names != null) { … }`.",
    ]),
    // Marked at the `!` alone. `println!(…)` has the row of its name. No quick fix: without the `!`, a value that may
    // be `null` has the next error.
    behind(&["!(", "!["], "Laros doesn't have a `!` there", Null, &[
        "If you know that it's never `null` here, say why, for example: `names.orBug(\"checked before\")`.",
        "If it can be `null`, check that first, for example: `if (names != null) { … }`.",
        "If it's a macro from Rust, take out the `!`, and call it like any other function.",
    ]).yielding(),
    behind(&["vec!"], "Laros doesn't have macros", Lists, &[
        "Write the list itself, for example: `[1, 2, 3]`.",
    ]),
    WordRow::new(&["->"], Lambda, "Laros writes this arrow with a `=`", Lambdas, &[
        "Write `=>` instead.",
    ]).swap("=>"),
    // In brackets.
    WordRow::new(&["..."], List, LACKS, Lists, &[
        "To add something at the end of a list, use `appended`, for example: `names.appended(name)`.",
        "To add something at the start, use `prepended`, for example: `names.prepended(name)`.",
        "To put two lists together, use `appendedAll`, for example: `names.appendedAll(more)`.",
        ITEMS,
        "To copy a list, just use it as it is. A value can't change behind your back.",
    ]),
    WordRow::new(&["..."], Record, LACKS, Records, &[
        COPY,
        "To copy a map and change one entry, use `with`, too, for example: `prices.with(\"tea\", 3)`.",
    ]),
    WordRow::new(&["..."], Call, LACKS, Functions, &[
        "Pass the list itself, for example: `sum(values)`.",
        "To get the largest or the smallest value, ask the list, for example: `prices.max()`.",
        "To add a whole list to another, use `appendAll`, for example: `names.appendAll(more)`.",
    ]),
    WordRow::new(&["..."], Parameter, LACKS, Functions, &[
        "Take a list instead, for example: `function number sum(List<number> values) { … }`.",
    ]),
    WordRow::new(&["&mut self"], Parameter, NO_PARAMETER, Methods, &[
        IN_IMPL,
        "To change the value, give back a changed copy, for example: `self.with(done: true)`.",
    ]),
    WordRow::new(&["&self", "self"], Parameter, NO_PARAMETER, Methods, &[
        IN_IMPL,
        "Anywhere else, give the parameter a type and a name, for example: `Todo todo`.",
    ]),
    WordRow::new(&["%"], Unit, "Laros writes a percentage with `pct`, not with `%`", Numbers, &[
        "Put `pct` right after the number, for example: `40pct`.",
    ]).own_fix(),
    WordRow::new(&["#", "/*", "//"], Comment, "A comment doesn't start with `«word»` in Laros", Comments, &[
        "Write it between `<!--` and `-->`, for example: `<!-- a comment -->`.",
    ]).own_fix(),
];
