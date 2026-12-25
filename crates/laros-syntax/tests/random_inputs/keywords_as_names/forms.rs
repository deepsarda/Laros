//! The forms a name can start a statement in, or stand in one, `WORD` in the name's place.

/// Values that start with the name (Expressions → Grammar).
pub(super) const VALUES: &[&str] = &[
    "WORD",
    "WORD()",
    "WORD(a)",
    "WORD(1)",
    "WORD(Pro)",
    "WORD(Plan.Pro)",
    "WORD(List<Todo>())",
    "WORD(Pro, a)",
    "WORD(a: 1)",
    "WORD(Todo { a: 1 })",
    "WORD({ \"a\": 1 })",
    "WORD([1])",
    "WORD((a))",
    "WORD((Pro))",
    "WORD(\"a\")",
    "WORD(<Card />)",
    "WORD(() => { g() })",
    "WORD((Todo a) => a)",
    "WORD(Pro)?",
    "WORD(a)?",
    "WORD(Todo { a: 1 })?",
    "WORD(Pro).x()",
    "WORD(Pro)(a)",
    "WORD(Pro) == Todo { a: 1 }",
    "WORD<Todo>(a)",
    "WORD<Todo>(Pro)",
    "WORD.x",
    "WORD.x()",
    "WORD.x(Pro)",
    "WORD.x(Todo { a: 1 })",
    "WORD.x(() => { g() })",
    "WORD.x(Pro)?",
    "WORD.x.y(a)",
    "WORD.for(a)",
    "WORD?.x",
    "WORD?.x(Todo { a: 1 })",
    "WORD?",
    "WORD[0]",
    "WORD[Pro]",
    "WORD[0].x(Pro)",
    "WORD == Todo { a: 1 }",
    "WORD != { \"a\": 1 }",
    "WORD == Pro",
    "WORD + 1",
    "WORD < b",
    "WORD > b",
    "WORD * 2 - 1",
    "WORD && a",
    "WORD ?? { \"a\": 1 }",
    "WORD is Todo",
    "WORD\"a\"",
    // A line that starts with a `.` goes on with the one above.
    "WORD\n      .x()",
    "WORD\n      .x(Pro)\n      .y",
    "WORD(Pro)\n      .x()",
];

/// Statements and values with the name inside them, where a value is expected.
pub(super) const USES: &[&str] = &[
    "g(WORD)",
    "g(a, WORD(Pro))",
    "(WORD)",
    "[WORD, WORD(Pro)]",
    "\"@{WORD} @{WORD(Pro)}\"",
    "Todo { a: WORD }",
    "!WORD",
    "a + WORD",
];

/// Constants, which any body may declare before its value.
pub(super) const CONSTANTS: &[&str] = &[
    "Todo WORD = 1",
    "Todo? WORD = a",
    "List<Todo> WORD = [Todo { a: 1 }]",
    "Todo x = WORD",
    "Todo x = WORD(Pro)",
    "Todo x = WORD == Todo { a: 1 }",
    "Todo x = if (WORD) WORD(Pro) else WORD",
    "Todo x = match (WORD) { A => WORD }",
    "Todo x = (Todo a) => WORD(a)",
];

/// Statements of any body, code's or markup's.
pub(super) const STATEMENTS: &[&str] = &[
    "mut Todo WORD = 1",
    "if (WORD == Todo { a: 1 }) { g() }",
    "if (WORD) { WORD(Pro) } else { WORD }",
    "for (Todo x of WORD; key x.id) { WORD(Pro) }",
    "match (WORD) { A => WORD(Pro) }",
];

/// The name ends its line, or a call of it does, and the next line starts with what would go on
/// from it, were it the keyword.
pub(super) const BEFORE_A_LINE: &[&str] = &[
    "WORD\n    Todo x = 1",
    "WORD\n    mut Todo x = 1",
    "WORD\n    response",
    "WORD\n    cleanup",
    "WORD(Pro)\n    Todo x = 1",
    "WORD(a)\n    Todo { a: 1 }",
    "WORD(Pro)\n    x = 1",
];

/// The word starts the line below a block, or below a declaration.
pub(super) const BELOW_A_BLOCK: &[&str] = &[
    "if (a) { g() }\n    WORD(a)",
    "if (a) { g() }\n    WORD(Pro)",
    "if (a) { g() }\n    WORD",
    "if (a) { g() } else { g() }\n    WORD(a)",
    "for (Todo x of a; key x.id) { g() }\n    WORD(a)",
    "match (a) { A => g() }\n    WORD(a)",
    "Todo x = match (a) { A => 1 }\n    WORD(a)",
    "Todo x = Todo { a: 1 }\n    WORD(a)",
    "Todo x = () => { g() }\n    WORD(a)",
];

/// Statements only code may hold: markup changes no variable, and loops only over a list.
pub(super) const CODE: &[&str] = &[
    "WORD = 1",
    "WORD = a",
    "WORD = Pro",
    "WORD = Plan.Pro",
    "WORD = (a)",
    "WORD = (Pro)",
    "WORD = Todo { a: 1 }",
    "WORD = { \"a\": 1 }",
    "WORD = [1]",
    "WORD = \"@{a}\"",
    "WORD = g()?",
    "WORD = () => { g() }",
    "WORD = (Todo a) => a",
    "WORD = <Card />",
    "WORD = <p>a</p>",
    "WORD = match (a) { A => 1 }",
    "WORD = if (a) { 1 } else { 2 }",
    "WORD = WORD",
    "WORD += 1",
    "WORD -= Todo { a: 1 }",
    "WORD *= 2",
    "WORD /= 2",
    "WORD %= 2",
    "WORD.x = 1",
    "WORD.x = Todo { a: 1 }",
    "WORD.x.y = { \"a\": 1 }",
    "WORD.x += 1",
    "WORD[0] = 1",
    "WORD[0] = Todo { a: 1 }",
    "if (a) { g() }\n    WORD = 1",
    "while (a) { g() }\n    WORD(a)",
    "while (WORD) { WORD(Pro) }",
    "return WORD",
    "return WORD(Pro)",
];

/// A file's setup statements: a call into a package, and the setting of one of its fields.
pub(super) const SETUP: &[&str] = &[
    "WORD()",
    "WORD(a)",
    "WORD(Pro)",
    "WORD(\"a\")",
    "WORD(Todo { a: 1 })",
    "WORD(() => { g() })",
    "WORD.x()",
    "WORD.x(Pro)",
    "WORD.x(Todo { a: 1 })",
    "WORD.x.y(a)",
    "WORD\n  .x()",
    "WORD\n  .x\n  .y(Pro)",
    "WORD\n  .x = Todo { a: 1 }",
    "WORD.x = 1",
    "WORD.x = Todo { a: 1 }",
    "WORD.x.y = { \"a\": 1 }",
    "WORD.x = () => { g() }",
];

/// The forms of a body of code.
pub(super) const ALL_OF_CODE: &[&[&str]] = &[
    VALUES,
    USES,
    CONSTANTS,
    STATEMENTS,
    CODE,
    BEFORE_A_LINE,
    BELOW_A_BLOCK,
];
/// The forms of a body that produces markup.
pub(super) const ALL_OF_MARKUP: &[&[&str]] = &[VALUES, USES, CONSTANTS, STATEMENTS, BELOW_A_BLOCK];
