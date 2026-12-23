//! The code table's S rows from S001 to S046 — Syntax: lexical, parser and structural
//! validation errors. The rest of the S rows are in `syntax_s047_to_s092.rs`.
//!
//! One link of the chain `code/mod.rs` calls `define_codes!` through: this file's rows are
//! appended to the rows before them, in table order, and handed to the next macro named.

macro_rules! syntax_codes_s001_to_s046 {
    ($next:ident $(, $rest:ident)* ; $($rows:tt)*) => {
        $next! {
            $($rest),* ;
            $($rows)*
            S001 {
                meaning: "invalid UTF-8 byte sequence in source file",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "this file isn't valid UTF-8: byte {0} at line {1} isn't part of any character",
                fix: "Save the file as UTF-8. Until then, each broken byte sequence reads as U+FFFD.",
                explain: "A source file is read as UTF-8. Each broken byte sequence reads as one U+FFFD, the replacement character, as browsers and editors read it, and the rest of the file is read as usual, so one bad byte costs this one error.",
            }
            S002 {
                meaning: "character in code that starts no token and no other code names",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` can't stand in code",
                fix: "Remove this character.",
                explain: "Only characters belonging to valid Laros tokens may appear outside strings, comments, and markup text.",
            }
            S003 {
                meaning: "JavaScript `//` comment, or closed `/* */` one, whose text carries over to `<!-- -->`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` doesn't start a comment. A comment is written <!-- -->, in code, markup and styles alike",
                fix: "Put the text between <!-- and -->. `laros fix` does this.",
                explain: "Laros uses HTML-style `<!-- -->` comments everywhere: in code, markup, and style blocks.",
            }
            S004 {
                meaning: "unclosed `<!--` comment running to end of file",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "this <!-- is never closed, so the comment runs to the end of the file",
                fix: "Close it with -->. A <!-- inside a comment opens another one, which needs its own -->.",
                explain: "Comments nest in Laros and every `<!--` must be matched by a closing `-->`.",
            }
            S005 {
                meaning: "stray `-->` comment terminator outside a comment",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "--> ends a comment, and no comment is open here",
                fix: "Remove it, or add the <!-- it was meant to close.",
                explain: "Outside markup text, `-->` is only valid as the closing delimiter of an open `<!--` comment.",
            }
            S006 {
                meaning: "closed string in single quotes or backticks whose text carries over to double quotes",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "strings use double quotes, and {0} uses {1}",
                fix: "Write {2}. laros fix writes it.",
                explain: "Laros strings always use double quotes (`\"...\"` or `\"\"\"...\"\"\"`).",
            }
            S007 {
                meaning: "unclosed single-line string literal or interpolation hole at line break",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "this string isn't closed before the end of its line",
                fix: "Close it with `\"`, or use `\\n` or a `\"\"\"` string for text that spans lines.",
                explain: "A single-line string must close before the end of its line: a `\"\"\"` string is the one that spans lines.",
            }
            S008 {
                meaning: "invalid Unicode escape sequence `\\u{...}`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "{0} is {1}",
                fix: "Write a character's code point, from 1 to 6 hex digits, at most 10FFFF and outside D800 to DFFF.",
                explain: "Unicode escapes `\\u{...}` must specify 1 to 6 hex digits representing a valid Unicode scalar value.",
            }
            S009 {
                meaning: "unknown string escape sequence",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "{0} isn't an escape",
                fix: "Write \\{0} for a backslash and {1}. The escapes are \\\\, \\\", \\$, \\n, \\r, \\t, \\0 and \\u{{…}}.",
                explain: "Only the standard Laros escape sequences are recognized inside string literals.",
            }
            S010 {
                meaning: "letter or `_` directly after a number, making no unit",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` isn't a number: a letter or `_` can't follow its last digit",
                fix: "Put a space or an operator between them, like `{1} * {2}`.",
                explain: "A number ends at its last digit or its unit: a letter or `_` directly after it is part of no token.",
            }
            S011 {
                meaning: "underscore `_` not between two digits in number literal",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` has a `_` that isn't between two digits",
                fix: "Write `{1}`.",
                explain: "Numeric separators `_` may appear only between two digits.",
            }
            S012 {
                meaning: "decimal number with no digit before its decimal point (`.5`)",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` needs a digit before its decimal point",
                fix: "Write `{1}`.",
                explain: "A decimal number has a digit before its `.`: `0.5`, never `.5`.",
            }
            S013 {
                meaning: "non-ASCII character in identifier",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` isn't a name: a name's letters are a to z and A to Z",
                fix: "Rename it with the letters a to z and A to Z.",
                explain: "A name in code holds the letters a to z and A to Z, digits and `_`, and doesn't start with a digit. A tag's name also holds `-`, like `my-widget`, and an attribute's name `-` and `:`, like `aria-label` and `on:click`. No name holds any other letter: `café` isn't one. Text for people goes in strings and in markup, which hold all of Unicode.",
            }
            S014 {
                meaning: "JavaScript `===` or `!==`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` is JavaScript's. Laros's `{1}` always compares values",
                fix: "Write a {1} b.",
                explain: "Laros has no `===` or `!==`: its `==` and `!=` always compare values.",
            }
            S015 {
                meaning: "unescaped `<` in markup text that starts neither a tag nor a comment",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "a < in text always starts a tag or a comment, and this one starts neither",
                fix: "Write &lt; for the character{0}.",
                explain: "A literal `<` inside markup text must be written as `&lt;`.",
            }
            S016 {
                meaning: "unquoted CSS `url(` not closed on its line",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "this url( is never closed, so it ends at the end of its line",
                fix: "Close it with ) on the same line: {0}.",
                explain: "An unquoted CSS `url(` ends at its line's end when no `)` closes it there.",
            }
            S017 {
                meaning: "leading `-` on a new line after a complete statement",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "this line starts with `-`, which could subtract from the line above or start a new value",
                fix: "{0}",
                explain: "Because line breaks terminate statements, a leading `-` after a complete statement is ambiguous.",
            }
            S018 {
                meaning: "`??` mixed with `&&` or `||` without parentheses",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`??` and `{0}` can't be mixed without parentheses: a ?? b {0} c could mean two things",
                fix: "Write a ?? (b {0} c), or (a ?? b) {0} c.",
                explain: "Laros requires explicit parentheses when combining `??` with `&&` or `||`.",
            }
            S019 {
                meaning: "nesting exceeds 1,000 levels deep",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "this code nests more than 1,000 levels deep, counting brackets, blocks and elements together",
                fix: "Move part of it into a function or a component of its own.",
                explain: "Nesting of brackets, blocks, type arguments, elements, and holes is bounded at 1,000 levels.",
            }
            S020 {
                meaning: "expected syntax token or expression missing",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "expected {0}, found {1}",
                fix: "{2}",
                explain: "An expected token, expression, pattern, type, or declaration part was missing or unexpected.",
            }
            S021 {
                meaning: "unclosed delimiter, block, or element tag",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "this `{0}` is never closed",
                fix: "Close it with {1}.",
                explain: "Every opening bracket, block brace, or non-void element tag must be closed.",
            }
            S022 {
                meaning: "stray closing delimiter or unmatched closing tag",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "this `{0}` closes nothing: no `{1}` is open here",
                fix: "Remove it, or add the `{1}` it was meant to close.",
                explain: "A closing delimiter or closing tag appeared with no matching opening construct.",
            }
            S023 {
                meaning: "`@{ }` used in code mode instead of markup",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "an arm's value is code already, so @{{ }} isn't needed here",
                fix: "Write the value itself: {0} {1}.",
                explain: "`@{ }` switches from markup to code and is only valid inside markup content or quoted attribute values.",
            }
            S024 {
                meaning: "bare text at top level of a component, page, or layout body",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` is text in the wrong place: a body's top level is code",
                fix: "Put it inside a tag, like <p>{0}</p>, or write it as a string: \"{0}\".",
                explain: "Top-level bodies of components, pages, and layouts are code mode; raw text must be inside an element or string.",
            }
            S025 {
                meaning: "keyword of markup, an `@if`'s `else` included, not followed by its construct",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` looks like {1} without {2}",
                fix: "Write `{3}`. To show the text \"{4}\", write `{5}`.",
                explain: "In a tag's content, `@if`, `@for`, `@match` and `@catch` are followed by their parentheses and block, and the `else` after an `@if`'s block by its own block, or by an `if` with its condition in parentheses. To show the word as text, write `@@if`, or `@{\"else\"}` right after an `@if`'s block.",
            }
            S026 {
                meaning: "`@else` does not follow an `@if` block",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "this @else doesn't follow an @if block, so there's nothing for it to continue",
                fix: "Write `else` after the closing }} of an @if, with no text between them. To show the text \"@else\", write `@@else`.",
                explain: "An `else` continues the `@if` whose block it follows, with only spaces, line breaks and comments between them, and takes no `@`.",
            }
            S027 {
                meaning: "`head` block must appear first in a page or layout body",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "head must come first in a page's or a layout's body, and here something stands above it",
                fix: "Move head { … } to the top of the body.",
                explain: "A page or layout body may contain at most one `head` block, and it must come first.",
            }
            S028 {
                meaning: "`style` block must appear last and at most once in a body",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "style must come last in a body, and here something stands below it",
                fix: "Move style { … } to the end of the body, and keep one style block per body.",
                explain: "A component, page, or layout body may have at most one `style` block, and it must appear last.",
            }
            S029 {
                meaning: "multiple `head` blocks in a single page or layout body",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "a page or layout can have only one `head` block",
                fix: "Merge the entries into a single `head { ... }` block at the top of the body.",
                explain: "Only one `head` block is allowed per page or layout body.",
            }
            S030 {
                meaning: "invalid multi-line `\"\"\"` string formatting or mixed indentation",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "text follows the opening \"\"\" on its line, and a \"\"\" string starts on the next line",
                fix: "Move the text to the line below the \"\"\".",
                explain: "A multi-line `\"\"\"` string's text starts on the line after its opening `\"\"\"`.",
            }
            S031 {
                meaning: "`@{ }` block holds a state declaration, an assignment or a loop",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "a @{ } block holds constants and then its value, so `{0}` can't stand here. Code inside markup can't change variables",
                fix: "Compute what you need above the markup, or change it in a handler, like on:click=@{{() => count += 1}}.",
                explain: "Code inside markup is pure, so a `@{ }` block declares no state, assigns nothing and runs no loop.",
            }
            S032 {
                meaning: "value declaration missing initializer",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` has no starting value",
                fix: "Give it one, like {1} = {2}.",
                explain: "Every value declaration except a `url mut` field with a nullable type requires an explicit starting value.",
            }
            S033 {
                meaning: "`head` block anywhere but directly in a page or layout body",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "head can only stand at the top of a page's or a layout's body, and this one is inside {0}",
                fix: "Move head { … } to the top of a page's or a layout's body.",
                explain: "A `head` sets a page's metadata, so it stands directly in a page's or a layout's body and nowhere else.",
            }
            S034 {
                meaning: "`@if`, `@else`, `@for` or `@match` written with `@` in code",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "@ only switches to code inside markup, and here you're in code already",
                fix: "Write `{0}` without the `@`.",
                explain: "Outside a tag's content, `if`, `else`, `for` and `match` take no `@`.",
            }
            S035 {
                meaning: "a feature that ships later, written in v1",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` ships later, so it isn't available in this version",
                fix: "In v1 an app has one language: write its text in markup.",
                explain: "A `messages` block, for an app in more than one language, is designed in full and reserved in v1: writing one is an error until it ships.",
            }
            S036 {
                meaning: "`style` block anywhere but directly in a component, page or layout body",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "style can only stand at the end of a component's, a page's or a layout's body, and this one is inside {0}",
                fix: "Move style { … } to the end of a component's, a page's or a layout's body.",
                explain: "A `style` block styles the markup of the body it ends, so it stands directly in a component's, a page's or a layout's body and nowhere else.",
            }
            S037 {
                meaning: "typographic quote in code, where strings use `\"`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` can't stand in code: it's a typographic quote, and strings use `\"`",
                fix: "Write \"…\", with straight quotes.",
                explain: "A quote pasted from a document, like `“`, starts no string: Laros strings use the straight `\"`.",
            }
            S038 {
                meaning: "invisible or control character in code, named by its code point",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "U+{0}, {1}, can't stand in code",
                fix: "Remove it.",
                explain: "A character that prints as nothing, a control character, or a byte-order mark past a file's start belongs to no token of code.",
            }
            S039 {
                meaning: "space character other than a space or a tab in code",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "U+{0}, {1}, can't stand in code",
                fix: "Replace it with an ordinary space.",
                explain: "Code is separated by spaces and tabs only: a non-breaking space or another Unicode space belongs to no token.",
            }
            S040 {
                meaning: "carriage return not followed by a line feed in code",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "U+000D, a lone carriage return, can't stand in code",
                fix: "Use LF (`\\n`) or CRLF (`\\r\\n`) line endings.",
                explain: "A line ends with `\\n` or `\\r\\n`: a lone carriage return ends no line and belongs to no token.",
            }
            S041 {
                meaning: "JavaScript `/*` comment never closed",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` doesn't start a comment. A comment is written <!-- -->, in code, markup and styles alike",
                fix: "Put the text between <!-- and -->, and close it with --> where the comment ends.",
                explain: "Laros comments are written `<!-- -->`. A `/*` never closed runs to the end of the file, so where it was meant to end is for you to say.",
            }
            S042 {
                meaning: "JavaScript comment whose text holds `<!--` or `-->`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` doesn't start a comment. A comment is written <!-- -->, in code, markup and styles alike",
                fix: "Put the text between <!-- and -->, without the <!-- or --> it holds: inside a comment, those open or end one.",
                explain: "Laros comments are written `<!-- -->`, and inside one a `<!--` opens another and a `-->` ends it, so this comment's text can't be carried over as it is.",
            }
            S043 {
                meaning: "string in single quotes or backticks never closed",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "strings use double quotes, and {0} uses {1}",
                fix: "Write it between double quotes, closed where the string ends.",
                explain: "Laros strings use double quotes. This one also never closes, so where it was meant to end is for you to say.",
            }
            S044 {
                meaning: "string in single quotes or backticks whose escapes mean something else in Laros",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "strings use double quotes, and {0} uses {1}",
                fix: "Write it between double quotes, and check its escapes: there, only \\\\, \\\", \\$, \\n, \\r, \\t, \\0 and \\u{{…}} are escapes.",
                explain: "Laros strings use double quotes, and this one holds an escape that another language reads one way and Laros another, so it can't be carried over for certain.",
            }
            S045 {
                meaning: "string in backticks holding `${…}` code, or Python's `f'{…}'`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "strings use double quotes, and {0} uses {1}",
                fix: "Write it between double quotes, and the code in each ${{…}} as Laros code.",
                explain: "Laros strings use double quotes, and the code in a template's `${…}` is JavaScript, which only you can write again as Laros. So is the code in an `f'{…}'`, which is Python.",
            }
            S046 {
                meaning: "`${` or `@{` hole not closed on its line",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "this `{0}` isn't closed on its line",
                fix: "Put the expression on one line, or compute it into a constant first.",
                explain: "A hole in a string or a one-line `@{` ends at its line: its `}` stands on the line it opens.",
            }
        }
    };
}
