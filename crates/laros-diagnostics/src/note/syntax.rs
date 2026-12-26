//! The notes of the S area: syntax errors' phrases.
//!
//! One link of the chain `note/mod.rs` calls `define_notes!` through: this file's notes are
//! appended to the ones before them and handed to the next macro named.

macro_rules! syntax_notes {
    ($next:ident $(, $rest:ident)* ; $($notes:tt)*) => {
        $next! {
            $($rest),* ;
            $($notes)*
            // Syntax errors' phrases (the S area).

            /// Code, in backquotes: a quoted token, or a token the parser expected.
            Quoted => "`«0»`",

            // What the parser expected, after "expected".

            /// A field of a record or a collection.
            AField => "a field",
            /// A function signature in an `interface`.
            AFunctionSignature => "a function signature",
            /// The quoted path after `from`.
            AModulePath => "a module path string",
            // What's missing after a sign or a word (`S065`).

            /// After an operator, a `=`, a `:` or a keyword.
            MissingValue => "value",
            /// After `is`, or a `<`.
            MissingType => "type",
            /// After an `@`, or the `<` of a tag.
            MissingName => "name",
            /// After the `=` or a `|` of a union.
            MissingCase => "case",
            /// After a rate's `per`.
            MissingDuration => "duration",

            // Where something is missing (`S020`): the text that its error is marked behind.

            /// A name, a keyword or a number, `«0»`.
            AfterWord => "after `«0»`",
            /// A string.
            AfterThisText => "after this text",
            /// Anything else.
            Here => "here",
            /// What stands before a `.`, where that's no name (`S020`).
            ThisValue => "this value",

            // What doesn't fit (`S020`), where it's more than a word or a sign.

            /// A string.
            ThisText => "This text",
            /// An element.
            ThisTag => "This tag",
            /// Anything else.
            This => "This",
            /// A statement of a block.
            AStatement => "a statement",
            /// A pattern.
            APattern => "a pattern",

            // A string's quotes, after "uses" or "not in".

            /// `'…'`.
            SingleQuotes => "single quotes",
            /// `` `…` ``.
            Backticks => "backticks",
            /// For a string in backticks that nothing closes (`S043`), after "closed where the string
            /// ends".
            OrBetweenTripleQuotes => ", or between `\"\"\"` if its text has several lines",

            // What stands in the place of a string's backticks when it has several lines (`S186`),
            // after "Write".

            /// The quotes alone.
            TripleQuotesForBackticks => "`\"\"\"` for each backtick",
            /// The quotes and a call around them, behind a value that tags no string.
            TripleQuotesInACall => "a call, with `(\"\"\"` for the first backtick and `\"\"\")` for the last, since only a single name tags a string",

            // What else to change in a string in backticks over several lines (`S186`), after the
            // sentence about its quotes.

            /// Its `${…}`.
            AndTheCodeInHoles => " Write the code in it as Laros code in @{…}, on one line.",
            /// Escapes that mean something else in Laros.
            AndItsEscapes => " Check its escapes: there, only \\\\, \\\", \\@, \\{, \\}, \\n, \\r, \\t, \\0 and \\u{…} are escapes.",
            /// A `"""` in its text.
            AndItsTripleQuotes => " Write a `\"\"\"` in the text as `\\\"\"\"`.",

            // What makes a `\u{…}` escape name no character, after "is".

            /// Its `}` is missing.
            EscapeNotClosed => "missing its closing `}`",
            /// It has no digit.
            EscapeWithNoDigit => "empty, with no hex digit",
            /// It has more than six digits.
            EscapeTooLong => "too long, with more than six hex digits",
            /// A character in it isn't a hex digit.
            EscapeNotHex => "written with a character that isn't a hex digit",
            /// Its value is past `10FFFF`.
            PastHighestCodePoint => "past 10FFFF, the highest Unicode code point",
            /// Its value is from `D800` to `DFFF`.
            Surrogate => "a surrogate, which isn't a character on its own",

            // What a `\` stands before that starts no escape (`S009`).

            /// A character, quoted.
            AChar => "a «0»",
            /// The end of the text.
            Nothing => "nothing",
            /// A line break.
            ALineBreak => "a line break",

            // A prefixed number's base (Language specification → Lexical structure → Literals →
            // Numbers).

            /// After "isn't".
            AHexDigit => "a hex digit",
            /// After "isn't".
            ABinaryDigit => "a binary digit",
            /// After "isn't".
            AnOctalDigit => "an octal digit",
            /// Before "number", starting a sentence.
            AHexNumber => "A hex",
            /// Before "number", starting a sentence.
            ABinaryNumber => "A binary",
            /// Before "number", starting a sentence.
            AnOctalNumber => "An octal",
            /// The digits a hex number takes.
            HexDigits => "0 to 9, a to f and A to F",
            /// The digits a binary number takes.
            BinaryDigits => "only 0 and 1",
            /// The digits an octal number takes.
            OctalDigits => "only 0 to 7",

            // What an unquoted `url(…)` can't hold (Language specification → Styles → Syntax, rule 7).

            /// A space inside the address.
            ASpace => "a space",
            /// `"`.
            ADoubleQuote => "a `\"`",
            /// `'`.
            ASingleQuote => "a `'`",
            /// `(`.
            AnOpenParen => "a `(`",

            // A `"""` string's indentation (Language specification → Lexical structure → Literals →
            // Strings).

            /// A line indented with a tab.
            ATab => "a tab",
            /// A line indented with spaces.
            Spaces => "spaces",

            // What's written in place of a number with leading zeros (`S051`).

            /// `007`: an octal number has only the digits 0 to 7.
            WriteItOrOctal => "Write `«0»`, or `0o«0»` for an octal number.",
            /// `089`, `00.5` or `007m`, which no octal number is.
            WriteTheNumber => "Write `«0»`.",

            // What's wrong with a rate, and what to write for it (`S141`).

            /// `0x5 per 1m`: `«0»` is its number.
            ARateCountsInDecimal => "`«0»` isn't a decimal number, and a rate counts in one",
            /// Its number in decimal, and its duration.
            WriteTheRate => "Write the rate as `«0» per «1»`.",
            /// `5 per minute`, or `5 per 1`.
            NoRateWithoutDuration => "`«0»` isn't a rate: a duration follows its `per`",
            /// `5 per minute`: the rate in Laros.
            WriteTheWholeRate => "Write `«0»`.",
            /// `5 per 1`: a rate as it may be meant.
            GiveTheDurationAUnit => "Write the duration with its unit, like `«0»`.",

            // What stands in place of a declaration as another language writes it (`S156`).

            /// `«0»`, what Laros has for it, and an example, `«1»`.
            WriteOneLike => "Write «0», like «1».",
            /// An `interface` that lists only fields.
            MakeItARecord => "Make it a `record`, for example: `record User { string name }`.",
            /// One that lists functions too: `«0»` is a record of the fields.
            MoveFieldsIntoARecord => "Move its fields into a record, like `«0»`.",

            // What to do with a `return` in a body that shows its markup (`S180`).

            /// Before `null`, or nothing at all.
            PutTheMarkupInAnIf => "To show nothing in some case, put the markup in an if: if (…) { <p>…</p> }.",
            /// Where the `return` is the body of an `if` or a `for` that lacks its braces.
            RemoveReturnAndAddBraces => "Remove `return`, and put the markup in braces, like: { <p>…</p> }.",
            /// In an `if` that has something below it, which would show too.
            PutWhatsBelowInAnElse => "Remove `return`, and put the markup below in an else.",
            /// The same in a `for` or in a `match` arm.
            PutWhatsBelowInItsBranch => "Remove `return`, and put the markup below into the branch it belongs to.",
            /// In a `for`, which the word stopped at its first item: `«0»` is its list.
            RemoveReturnOrFindTheItem => "Remove `return`: without it, every item shows. To show only one, find it first, like «0».find(…).",
            /// In a `while`, which shows nothing: `«0»` is `break`, in braces where it has none.
            LeaveTheLoop => "To leave the loop, write `«0»`.",
            /// The same, before markup.
            LeaveTheLoopAndShowBelow => "To leave the loop, write `«0»`. A while shows nothing, so put the markup below it, in an if: if (…) { <p>…</p> }.",
            /// In a block whose value is used, where the value isn't what stands after the word.
            TheLastLineIsTheValue => "Remove `return`: a block's value is its last line, so choose there, like: if (…) { … } else { … }.",
            /// In an `if` of an `after response` block that has lines below it, which would run too (`S184`).
            /// `«0»` says what to do with the word: remove it, or write braces in its place.
            PutTheLinesBelowInAnElse => "«0», and put the lines below in an else.",
            /// The same in a `match` arm.
            PutTheLinesBelowInTheirBranch => "«0», and put the lines below into the branch they belong to.",
            /// Before one thing or another: `«0»` is the `if` that shows the same.
            WriteTheIf => "Write «0».",
            /// The same, where `«0»` holds a call for another language's `in`: `«1»` is that call for
            /// a text.
            WriteTheIfOrInAText => "Write «0». In a text, write «1».",

            // What stands in place of code of another language.

            /// `«0»` is Laros's code for it.
            WriteInstead => "Write `«0»` instead.",
            /// What stands on an arm's line behind the one thing that it holds without braces.
            RemoveItOrPutAllInBraces => "Remove it, or put all the arm holds in braces, each statement on a line of its own.",
            /// Code to write where it lacks its parentheses or its braces.
            WriteIt => "Write `«0»`.",
            /// The same, where `«0»` holds a call for another language's `in`: `«1»` is that call for
            /// a text.
            WriteItOrInAText => "Write `«0»`. In a text, write «1».",
            /// A declaration in an arm without braces, written as in another language: `«0»` is
            /// what it is in Laros.
            PutInBraces => "Put it in braces, like: => { «0» }",
            /// The same, where it has no type.
            PutInBracesWithType => "Put it in braces with its type, like: => { «0» }",
            /// `:=` in an arm without braces: `«0»` is its statement with a `=`.
            PutInBracesWithEq => "Put it in braces with `=`, like: => { «0» }",
            /// The same, where only the reader knows the type of what it declares.
            PutInBracesWithTypeAndEq => "Put it in braces with its type and `=`, like: => { «0» }",
            /// A declaration in an `@{ }` that can't stand there, written as in another language:
            /// `«0»` is what it is in Laros, and `«1»` its name.
            WriteAboveTheMarkup => "Write `«0»` above the markup, and use `«1»` here.",
            /// The same, where only the reader knows the type.
            WriteAboveTheMarkupWithType => "Write it above the markup with its type, like `«0»`, and use `«1»` here.",

            // What to write for a value taken apart where it's declared, as in JavaScript.

            /// For a parameter `{ x, y }` (`S108`).
            ReadFieldsInTheBody => "Write a type and a name, like `Point point`, and read its fields in the body, like `point.x`.",
            /// For the props that a component takes apart (`S108`): `«0»` is its header.
            WriteAParameterForEach => "Write a parameter for each prop, like `«0»`.",
            /// The same, where the type `«1»` has the types that the header leaves out.
            WriteAParameterForEachWithTypesFrom => "Write a parameter for each prop, like `«0»`, with its type from `«1»`.",
            /// For a component written as in React, whose header leaves out the types that `«0»`
            /// has (`S179`).
            EachTypeFrom => "each prop's type from `«0»`, ",
            /// For a component written as in React that reads `«1».«0»` (`S179`), after its header.
            AndThePropAlone => ", and `«0»` for `«1».«0»`",
            /// For a parameter `[a, b]` (`S108`).
            ReadItemsInTheBody => "Write a type and a name, like `List<string> items`, and read its items in the body, like `items[0]`.",
            /// Why `string | number` is no type (`S153`).
            PipesJoinTypesInUnions => "`|` joins types only where a `union` is declared",
            /// Why `Pick<User, \"id\">` is no type (`S153`).
            NoTypeOutOfAnother => "Laros doesn't make one type out of another",
            /// For a union, a record or a tuple written where a type goes (`S153`, `S172`): its
            /// declaration, and what to write there.
            DeclareItLike => "Declare it at the file's top level, like `«0»`, and write `«1»` here.",
            /// `DeclareItLike`, in a file that may have no types of its own, like `app.config.lr`.
            DeclareItInAnotherFile => "Declare it in another file, like `«0»`, import it, and write `«1»` here.",
            /// For a type of an environment variable that text can't be read as, like a record
            /// (`S153`, `S172`): `«0»` is one that it can.
            WriteTypeWithTextForm => "An environment variable holds text, so write one type that has a text form, like `«0»`.",
            /// For a name with no type (`S103`).
            WriteItBeforeTheName => "Write it before the name, like `«0»`.",

            /// In a statement's place, where those go on over lines or have a mistake.
            WriteWithoutTheBraces => "Write what's in the braces without them.",
        }
    };
}
