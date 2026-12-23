//! The code table's S rows from S047 on — Syntax: lexical, parser and structural validation
//! errors. A new S row goes at the end of this file.
//!
//! One link of the chain `code/mod.rs` calls `define_codes!` through: this file's rows are
//! appended to the rows before them, in table order, and handed to the next macro named.

macro_rules! syntax_codes_s047_to_s092 {
    ($next:ident $(, $rest:ident)* ; $($rows:tt)*) => {
        $next! {
            $($rest),* ;
            $($rows)*
            S047 {
                meaning: "quoted attribute value never closed",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "this attribute value is never closed",
                fix: "Close it with `\"`.",
                explain: "A quoted attribute value runs to its closing `\"`, on the same line or a later one. When the next `\"` can't be the one that closes it, the value was left open, and it ends at its line.",
            }
            S048 {
                meaning: "duration written with a word for its unit (`5min`)",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` isn't a number. `{1}` isn't a unit",
                fix: "A duration ends in `ms`, `s`, `m`, `h` or `d`. Write `{2}`.",
                explain: "A duration's unit is one of `ms`, `s`, `m`, `h` and `d`, written right after its number.",
            }
            S049 {
                meaning: "unit written in the wrong letter case (`10KB`)",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` isn't a number. Units are case-sensitive, and `{1}` isn't one",
                fix: "Write `{2}`.",
                explain: "Units are case-sensitive: `kB` is a size, and `KB` is no unit.",
            }
            S050 {
                meaning: "number prefix `0X`, `0B` or `0O` in uppercase",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` isn't a number: the prefix is lowercase",
                fix: "Write `{1}`.",
                explain: "A hex, binary or octal number starts with a lowercase `0x`, `0b` or `0o`.",
            }
            S051 {
                meaning: "decimal number with a leading zero",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` has a leading zero, which older JavaScript read as octal",
                fix: "{1}",
                explain: "A decimal number starts with a digit other than `0` unless it is `0` itself, so `007` can't be misread as octal.",
            }
            S052 {
                meaning: "number prefix `0x`, `0b` or `0o` with no digit after it",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` isn't a number: no digit follows its prefix",
                fix: "Write the digits after it, like `{1}`.",
                explain: "A hex, binary or octal number has at least one digit after its prefix.",
            }
            S053 {
                meaning: "prefixed number holding a digit its base doesn't have",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` isn't a number: `{1}` isn't {2}",
                fix: "{3} number uses {4}, and takes no unit.",
                explain: "A hex number takes the digits 0 to 9 and a to f, a binary one 0 and 1, an octal one 0 to 7, and none takes a unit.",
            }
            S054 {
                meaning: "decimal point with no digit after it (`5.`)",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` needs a digit after its decimal point",
                fix: "Write `{1}`.",
                explain: "A decimal number has a digit after its `.`: `5.0`, never `5.`.",
            }
            S055 {
                meaning: "JavaScript `++` or `--`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` is JavaScript's, and Laros has no {1}",
                fix: "Write x {2} 1.",
                explain: "Laros has no `++` or `--`: `+= 1` and `-= 1` say the same.",
            }
            S056 {
                meaning: "JavaScript `**`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`**` is JavaScript's, and Laros has no exponent operator",
                fix: "Write math.pow(a, b).",
                explain: "Laros has no `**`: `math.pow` raises a number to a power.",
            }
            S057 {
                meaning: "JavaScript bitwise XOR, NOT or shift operator",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` is JavaScript's {1} operator, which Laros doesn't have",
                fix: "Use functions in `math` for bitwise operations.",
                explain: "Laros has no `^`, `~`, `<<`, `>>` or `>>>`: functions in `math` do what they do.",
            }
            S058 {
                meaning: "JavaScript bitwise `&` or `|` between two values",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` is JavaScript's bitwise {1} operator, which Laros doesn't have",
                fix: "Use functions in `math` for bitwise operations, or `{0}{0}` for boolean {1}.",
                explain: "Laros has no bitwise `&` or `|`: functions in `math` do what they do, and `&&` and `||` are the boolean operators.",
            }
            S059 {
                meaning: "JavaScript conditional `? :`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`c ? a : b` is JavaScript's, and Laros has no ? : operator",
                fix: "{0}",
                explain: "Laros has no `? :`: an `if` with an `else` is a value. As a statement, its branches need braces: `if (c) { a } else { b }`.",
            }
            S060 {
                meaning: "unquoted CSS `url(…)` holding a space, a quote or a `(`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "{0} holds {1}, which an address outside quotes can't",
                fix: "Put the address in quotes: {2}.",
                explain: "An unquoted CSS `url(…)` can't hold a space, a quote or a `(`: an address with one goes in quotes.",
            }
            S061 {
                meaning: "closing tag with no element of its name open",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "</{0}> closes nothing: no <{0}> is open here",
                fix: "Remove it, or add the <{0}> it was meant to close.",
                explain: "A closing tag closes the element of its name open around it, and here none is.",
            }
            S062 {
                meaning: "`@{ }` in code, outside markup and an arm's value",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "this place is code already, so @{{ }} isn't needed here",
                fix: "Write the expression directly without `@{{ }}`.",
                explain: "`@{ }` switches from markup to code, and here there's no markup to switch from.",
            }
            S063 {
                meaning: "text before a `\"\"\"` string's closing delimiter on its line",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "text precedes the closing \"\"\" on its line, and a \"\"\" closing delimiter starts its line",
                fix: "Put the closing \"\"\" on its own line.",
                explain: "A multi-line `\"\"\"` string's closing `\"\"\"` starts its line, after the indentation every line shares.",
            }
            S064 {
                meaning: "lines of a `\"\"\"` string indented one with tabs, another with spaces",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "line {0} of this string is indented with {1}, and line {2} with {3}, so they share no indentation",
                fix: "Indent every line of the string the same way: all tabs, or all spaces.",
                explain: "The indentation a multi-line `\"\"\"` string's lines share is removed, and a tab never matches spaces.",
            }
            S065 {
                meaning: "value missing after an operator, a `=`, a `:` or a keyword, or the type after `is`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "a {1} is missing after `{0}`",
                fix: "Write the {1}, or remove the `{0}`.",
                explain: "An operator, a `=` or a keyword that takes a value is followed by one, and an `is` by a type.",
            }
            S066 {
                meaning: "condition missing in an `if` or a `while` header",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "a value is missing: `{0}` tests a condition, and there's none here",
                fix: "Write the condition between the parentheses, like `{0} (done)`.",
                explain: "An `if` and a `while` test the condition between their parentheses.",
            }
            S067 {
                meaning: "statement or declaration starting on the line of the one before, with no `;` between",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` starts {1} on this line, and nothing ends the one before it: a line break or a `;` does",
                fix: "Put `{0}` on a line of its own, or write `;` before it.",
                explain: "A line break or a `;` ends a statement, so two on one line need a `;` between them.",
            }
            S068 {
                meaning: "`...` placeholder in a file",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`...` isn't valid Laros code",
                fix: "{0}",
                explain: "`...` stands for code left out only in the examples of the documentation: in a file, `todo()` marks code still to write. JavaScript's spread is written with a member that says what it does: `appendedAll` joins two lists, and `with` copies a record or a map with a change.",
            }
            S071 {
                meaning: "comma between `match` arms",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "a comma can't stand between `match` arms: arms are items on lines",
                fix: "{0}",
                explain: "A `match`'s arms are ended like statements, by a line break or a `;`.",
            }
            S072 {
                meaning: "code at a file's top level that isn't a declaration or a setup statement",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "a file's top level holds declarations and setup statements, so `{0}` can't stand here",
                fix: "Move it into the component or function that uses it.",
                explain: "A file's top level declares things, and runs only setup statements, which set up a package.",
            }
            S073 {
                meaning: "comparison at the start of a statement read as type arguments",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` isn't a type: at the start of a statement, `{1} <` opens type arguments, never a comparison",
                fix: "Write the comparison where its value is used: after `=`, in a condition, or as an argument.",
                explain: "A statement that starts with a name and a `<` declares a value of a generic type, so a comparison can't start one.",
            }
            S074 {
                meaning: "type at the start of a statement with no name after it on its line",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` declares nothing: its line ends before the name",
                fix: "Write the name on the same line, like `{0} total = 0`.",
                explain: "A declaration's type and name stand on one line.",
            }
            S075 {
                meaning: "`else` that follows no `if` block",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "this `else` doesn't follow an `if` block, so there's nothing for it to continue",
                fix: "Put it after the closing `}` of an `if`, or remove it.",
                explain: "An `else` continues the `if` whose block it directly follows.",
            }
            S076 {
                meaning: "`mock` with no function after it",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`mock` names the function it replaces, and there's none here",
                fix: "Write the function after `mock`, like `mock api.fetch => value`.",
                explain: "A `mock` in a test replaces the function it names with a value.",
            }
            S077 {
                meaning: "token that can't start a statement",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` can't start a statement",
                fix: "Remove it, or complete the statement it belongs to.",
                explain: "A statement starts with a keyword, a name, a value or a tag.",
            }
            S078 {
                meaning: "token that can't stand among a tag's attributes",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` can't stand among a tag's attributes",
                fix: "Remove it, or write an attribute: name=\"text\" or name=@{{value}}.",
                explain: "A start tag holds its name, then attributes, then `>` or `/>`.",
            }
            S079 {
                meaning: "token that can't stand in an element's content",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "unexpected `{0}` in markup",
                fix: "Remove it.",
                explain: "An element's content holds text, elements, comments, `@{ }` and the `@` keywords.",
            }
            S081 {
                meaning: "case pattern's `(` not closed before its arm's `=>`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "this `(` is never closed, so the case's fields end at the `=>`",
                fix: "Close it with `)` after the case's fields.",
                explain: "A case pattern's fields stand between its parentheses, before the arm's `=>`.",
            }
            S082 {
                meaning: "element never closed",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "<{0}> is never closed",
                fix: "Close it with `</{0}>`.",
                explain: "An element that isn't void closes with its closing tag, or with `/>`.",
            }
            S083 {
                meaning: "element left open when its parent's closing tag closes the parent",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "<{0}> is never closed: </{1}> closes the <{1}> around it first",
                fix: "Close it before the </{1}>: {2}</{0}></{1}>.",
                explain: "An element closes inside the element around it, before that element's closing tag.",
            }
            S084 {
                meaning: "element left open when an outer element's closing tag closes the outer one",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "<{0}> is never closed: </{1}> closes the <{1}> around it first",
                fix: "Close it with `</{0}>` before the </{1}>.",
                explain: "An element closes inside the elements around it, before their closing tags.",
            }
            S085 {
                meaning: "value declaration with no starting value, of a type with no example value",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` has no starting value",
                fix: "Give it one: write `= value` after `{0}`.",
                explain: "Every value declaration except a `url mut` field with a nullable type has an explicit starting value.",
            }
            S086 {
                meaning: "`&&` or `||` mixed with a `??` after it without parentheses",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`??` and `{0}` can't be mixed without parentheses: a {0} b ?? c could mean two things",
                fix: "Write (a {0} b) ?? c, or a {0} (b ?? c).",
                explain: "Laros requires explicit parentheses when combining `??` with `&&` or `||`.",
            }
            S087 {
                meaning: "value missing in a `match` header",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "a value is missing: `{0}` tests a value, and there's none here",
                fix: "Write the value between the parentheses, like `{0} (status)`.",
                explain: "A `match` tests the value between its parentheses.",
            }
            S088 {
                meaning: "value missing after an `if` value's condition",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "a value is missing: an `if` gives a value, and there's none after its condition",
                fix: "Write the value, like `if (ok) 1 else 0`.",
                explain: "An `if` used as a value gives the value after its condition, or the one after its `else`.",
            }
            S089 {
                meaning: "index missing between `[` and `]`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "a value is missing: an index goes between `[` and `]`, and there's none here",
                fix: "Write the index, like `items[0]`.",
                explain: "Indexing a list or a map takes the index or the key between `[` and `]`.",
            }
            S090 {
                meaning: "map entry with no key before its `:`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "a value is missing: a map entry starts with its key, and there's none here",
                fix: "Write the key before `:`, like `\"name\": value`.",
                explain: "Each entry of a map literal is a key, a `:` and a value.",
            }
            S092 {
                meaning: "`@{ }` block holds a statement that is neither a constant before its value nor its value",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "a @{ } block holds constants and then its value, so `{0}` can't stand here",
                fix: "Leave only constants in the block, then the value it inserts.",
                explain: "A `@{ }` block's last statement is the value it inserts, and every statement before it declares a constant.",
            }
            S093 {
                meaning: "`if` arm with no `else` in a `match` used as a value",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "this match is a value, so each arm needs one, and this `if` has no `else`",
                fix: "Add the `else`, like: else \"\".",
                explain: "Every arm of a `match` used as a value gives a value, so an `if` arm needs its `else`. An arm of a `match` that shows markup, or whose value nothing uses, needs none.",
            }
            S094 {
                meaning: "`if` used as a value with no `else`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "this `if` is a value, so it needs an `else`",
                fix: "Add the `else`, {0}.",
                explain: "An `if` used as a value needs `else`, so it has a value either way. To show markup only when a condition holds, use `@if`; to run code only then, write the `if` as a statement, in braces when it's a lambda's body.",
            }
            S095 {
                meaning: "keyword of the language written where a name goes",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` is a keyword of the language, so it can't be a name",
                fix: "Choose another name.",
                explain: "A keyword, like `if`, `match` or `number`, means one thing wherever it stands, so it can't name a value, a parameter, a field or a declaration.",
            }
            S096 {
                meaning: "JavaScript `function` expression where a value goes",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "a `function` expression is JavaScript's. In Laros, a function used as a value is a lambda",
                fix: "Write a lambda, like () => {{ … }}, with a type before each parameter.",
                explain: "`function` declares a function, on a line of its own. Where a value goes, a function is written as a lambda: `(number a) => a * 2`, or `() => { … }` with a block.",
            }
            S097 {
                meaning: "line of a `head` block that's neither a field nor a `meta(…)` or `link(…)` line",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` can't stand in head, which holds fields and meta(…) and link(…) lines",
                fix: "Write a field, like title: …, or a meta(…) or link(…) line.",
                explain: "A `head` block holds fields, like `title: post.title`, and lines that call `meta(…)` or `link(…)` by name. Every field and line is in API reference → 13.2 The head and the document.",
            }
            S098 {
                meaning: "`,` joining statements or values, as JavaScript's comma operator does",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "a `,` can't join two statements or two values: Laros has no comma operator",
                fix: "Write each statement on a line of its own, without the `,`.",
                explain: "A `,` separates the items of a list, a map or a record, and a call's arguments or a function's parameters. It never joins statements: a line break or a `;` ends one, and a declaration declares one name.",
            }
            S099 {
                meaning: "`for` arm in a `match` used as a value",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "this match is a value, so each arm needs one, and a `for` has none",
                fix: "Write a value here, or run the `for` before the `match`.",
                explain: "Every arm of a `match` used as a value gives a value, and a `for` is a statement, which has none. An arm of a `match` that shows markup, or whose value nothing uses, may be a `for`.",
            }
        }
    };
}
