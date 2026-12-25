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
            Quoted => "`{0}`",
            /// Either of two tokens the parser expected, each in backquotes.
            EitherQuoted => "`{0}` or `{1}`",
            /// Where the text ends, as "found …" names it.
            EndOfFile => "end of file",

            // The fix for something expected and not found, after the message's "found".

            /// What's missing, before the token found: `{0}` is what was expected.
            AddHere => "Add {0} here.",
            /// A token found that belongs to nothing there, like an operator where a member goes:
            /// `{0}` is the token, `{1}` what was expected.
            RemoveOrWriteInItsPlace => "Remove {0}, or write {1} in its place.",
            /// For a `,` after a `match`'s arm.
            EndTheArmWithoutComma => "Remove the `,` and put the next arm on a line of its own, or write `;` in its place.",
            /// The same, where a `;` ends the arm already.
            EndTheArmAtItsSemicolon => "Remove the `,`.",

            // The fix for a comment written as JavaScript's.

            /// One whose end is known.
            PutInCommentMarks => "Put the text between <!-- and -->. `laros fix` does this.",
            /// One whose end is a guess.
            PutInCommentMarksWhereItEnds => "Put the text between <!-- and -->, and close it with --> where the comment ends.",

            // The fix for a line that starts with `-` below a value.

            /// Among fields and other items that never start with a value.
            PutMinusAbove => "Put the `-` at the end of the line above.",
            /// Among statements, where a value stands on a line of its own: `{0}` is that value.
            PutMinusAboveOrInParentheses => "Put the `-` at the end of the line above, or write `(-{0})`.",

            // What the parser expected, after "expected".

            /// An attribute's name, after `@`.
            AnAttributeName => "an attribute name",
            /// A field of a record or a collection.
            AField => "a field",
            /// A member of a union.
            AUnionMember => "a union member",
            /// A function signature in an `interface`.
            AFunctionSignature => "a function signature",
            /// A name an import brings in.
            AnImportedName => "an imported name",
            /// The quoted path after `from`.
            AModulePath => "a module path string",
            /// A test's name, after `test`.
            ATestName => "a test name string",
            /// A type's name, after a `.` in a qualified type.
            ATypeName => "a type name",
            /// A type.
            AType => "a type",
            /// What's missing after an operator, a `=`, a `:` or a keyword (`S065`).
            MissingValue => "value",
            /// What's missing after `is` (`S065`).
            MissingType => "type",
            /// What's missing after a rate's `per` (`S065`).
            MissingDuration => "duration",
            /// A name.
            AName => "a name",
            /// A call's argument.
            AnArgument => "an argument",
            /// A pattern.
            APattern => "a pattern",
            /// The name after `.` or `?.`: a field, a method, or a member of a module, like a
            /// `db/` file or its function (Lexical structure → Keywords).
            AMemberName => "a member name",
            /// A tag's name, after `<`.
            ATagName => "a tag name",
            /// An entry of a `head` block.
            AHeadEntry => "a head entry",
            /// A setting's name in `config`.
            AConfigSetting => "a config setting's name",
            /// A design token's value, after `:`.
            ADesignTokenValue => "a design token value",
            /// A declaration in an `env` block.
            AnEnvDeclaration => "an environment declaration",
            /// A group in a `tokens` or a `theme` block.
            ATokenGroup => "a token group",
            /// An entry of a design token group.
            ATokenEntry => "a token entry",
            /// An arm of a `match`; also what holds a misplaced `head` or `style`.
            AMatchArm => "a `match` arm",
            /// A statement of a block.
            AStatement => "a statement",
            /// An item of a list literal.
            AListItem => "a list item",
            /// A key and its value in a map literal, or a field in braces with no type before them.
            AMapEntry => "a map entry",

            // What starts on the line of the one before, after "starts".

            /// A statement.
            AnotherStatement => "another statement",
            /// An import.
            AnotherImport => "another import",
            /// A declaration.
            AnotherDeclaration => "another declaration",
            /// A function in an `impl` or an `interface`.
            AnotherFunction => "another function",
            /// An arm of a `match`.
            AnotherArm => "another arm",
            /// A group of a `tokens` or a `theme` block.
            AnotherGroup => "another group",

            // What holds a misplaced `head` or `style`, after "inside" (and AComponent, AStore,
            // AFunction and AMatchArm above).

            /// An `if`, its `else` included.
            AnIf => "an `if`",
            /// A `for`.
            AFor => "a `for`",
            /// An element, its content, or code inside it.
            Markup => "markup",
            /// A block of no other kind.
            ABlock => "a block",

            // What closes an opening never closed, after "Close it with".

            /// A block's `}`.
            CloseBlock => "`}}` where its block ends",
            /// Type arguments' `>`.
            CloseTypeArguments => "`>` after its type arguments",
            /// Type arguments' `>`, on the line they all stand on: what's written, closed.
            CloseTypeArgumentsOnItsLine => "`>` on its line: {0}>",
            /// A case pattern's `)`.
            CloseCaseFields => "`)` after the case's fields",
            /// A `style` block's `}`.
            CloseCss => "`}}` where its CSS ends",
            /// An `@{` hole's `}` that spans lines.
            CloseHole => "`}}` where its code ends",
            /// A start tag's end.
            CloseStartTag => "`>` or `/>`",
            /// A `"""` string's `"""`.
            CloseMultilineString => "`\"\"\"` on its own line",

            // Characters no token takes, after "U+…," (Language specification → Lexical structure →
            // Source text).

            /// One that prints as nothing.
            InvisibleCharacter => "an invisible character",
            /// U+0000.
            NulCharacter => "a NUL character",
            /// A control character.
            ControlCharacter => "a control character",
            /// U+FEFF anywhere but a file's start.
            MisplacedByteOrderMark => "a byte-order mark that isn't the file's first character",
            /// U+00A0.
            NonBreakingSpace => "a non-breaking space",
            /// A space character other than a space or a tab.
            SpaceCharacter => "a space that isn't an ordinary one",

            // A string's quotes, after "uses".

            /// `'…'`.
            SingleQuotes => "single ones",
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
            AndTheCodeInHoles => " Write the code in it as Laros code in @{{…}}, on one line.",
            /// Escapes that mean something else in Laros.
            AndItsEscapes => " Check its escapes: there, only \\\\, \\\", \\@, \\{{, \\}}, \\n, \\r, \\t, \\0 and \\u{{…}} are escapes.",
            /// A `"""` in its text.
            AndItsTripleQuotes => " Write a `\"\"\"` in the text as `\\\"\"\"`.",

            // What makes a `\u{…}` escape name no character, after "is".

            /// Its `}` is missing.
            EscapeNotClosed => "missing its closing `}}`",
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

            // A `\` in a string that starts no escape (`S009`).

            /// `{0}` is the two.
            NoSuchEscape => "{0} isn't an escape",
            /// The same `{0}`, and what the `\` stands before.
            DoubleTheBackslash => "Write \\{0} for a backslash and {1}. The escapes are \\\\, \\\", \\@, \\{{, \\}}, \\n, \\r, \\t, \\0 and \\u{{…}}.",
            /// Of a `\$`.
            NoBackslashForADollar => "A `$` doesn't need a `\\` in front",
            WriteTheDollarAlone => "Write just the `$`.\nFor a `\\` in front of the `$`, as in a pattern, write `\\\\$`.",
            /// Of a `\${`.
            BackslashInFrontOfTheBraces => "To write the text `${{`, the `\\` goes in front of the braces, not in front of the `$`",
            EscapeBothBraces => "Write `$\\{{` and `\\}}`, for example: `\"$\\{{name\\}}\"`.\nFor a pattern that looks for the text `${{`, write `\\\\$\\\\{{` and `\\\\}}`, for example: `regex(\"\\\\$\\\\{{name\\\\}}\")`.",

            // What it stands before.

            /// A character, quoted.
            AChar => "a {0}",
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

            // The refused JavaScript operators (Language specification → Lexical structure →
            // Operators and punctuation).

            /// What `++` does.
            Increment => "increment",
            /// What `--` does.
            Decrement => "decrement",
            /// What to write for `{1}++` where its value is used: `{0}` is the assignment.
            AssignBelow => "Write {0} on a line of its own, below this one, and use `{1}` here.",
            /// The same for `++{1}`, whose value is the new one, and wherever nothing runs below the line,
            /// or not each time.
            AssignOnTheLineAbove => "Write {0} on a line of its own, above this one, and use `{1}` here.",
            /// The same in the header of a `while`, which tests `{1}`.
            AssignFirstInTheLoop => "Write {0} as the first line of the loop's block, and use `{1}` here.",
            /// The same for a `while` that tests nothing else, as in `while (i--)`: `{0}` is the test.
            WriteTheLoop => "Write while ({0}) {{ … }}, with `{1}` as the first line of the loop's block.",
            /// The same in markup, which only shows values: `{0}` is what's shown.
            AssignWhereItChanges => "Use `{0}` here, and write {1} where it changes, like in an `on:` handler.",
            /// The same in a lambda whose body is one value.
            AssignInTheLambda => "Give the lambda a body in braces, and write {0} on a line of its own in it.",
            /// The same where any other line may change what the code does: a condition decides whether the
            /// `++` runs, or its statement has the variable once more, as in `f(i++, i)`.
            AssignOnItsOwn => "Write {0} as a statement of its own: an assignment has no value.",
            /// `^`'s kind.
            BitwiseXor => "bitwise XOR",
            /// `~`'s kind.
            BitwiseNot => "bitwise NOT",
            /// `<<`, `>>` and `>>>`'s kind.
            Shift => "shift",
            /// `&`'s, as a bitwise and a boolean operator.
            And => "AND",
            /// `|`'s, as a bitwise and a boolean operator.
            Or => "OR",
            /// What to write for `&` or `|` between values that may be either: the call `{0}`, or the test
            /// `{1}` by the boolean operator.
            WriteTheCallOrTheTest => "Write {0} for whole numbers, or {1} for booleans.",

            // What an unquoted `url(…)` can't hold (Language specification → Styles → Syntax, rule 7).

            /// A space inside the address.
            ASpace => "a space",
            /// `"`.
            ADoubleQuote => "a `\"`",
            /// `'`.
            ASingleQuote => "a `'`",
            /// `(`.
            AnOpenParen => "a `(`",

            // What a keyword of markup's construct needs (Language specification → Markup → Modes →
            // Back to code with @).

            /// `@if`'s, and the `if`'s of an `else if` that continues one.
            ParensAroundCondition => "the parentheses around its condition",
            /// The `else`'s that continues an `@if`.
            ItsBraces => "its braces",
            /// The `if`'s that an `else` with a condition lacks.
            ItsIf => "its `if`",
            /// `@for`'s.
            ParensAroundHeader => "the parentheses around its header",
            /// `@match`'s.
            ParensAroundValue => "the parentheses around its value",
            /// `@catch`'s.
            ParensAroundParameters => "the parentheses around its parameters",

            // A `"""` string's indentation (Language specification → Lexical structure → Literals →
            // Strings).

            /// A line indented with a tab.
            ATab => "a tab",
            /// A line indented with spaces.
            Spaces => "spaces",

            // How an `if` used as a value gets its `else` (`S094`), after "Add the `else`,". An
            // `if` that is a lambda's body can be a statement in braces instead (Language
            // specification → Statements → Blocks and their values): it's written out from
            // the lambda's code.

            /// An `if` anywhere a value goes.
            LikeAnEmptyElse => "like: else \"\"",
            /// A lambda's body: one `if` whose branch is a value. The lambda up to its `=>`, the
            /// condition with its parentheses, and the branch, which a statement `if` takes in
            /// braces.
            IfValueInBraces => "or put the `if` in braces: {0} {{ if {1} {{ {2} }} }}",
            /// A lambda's body: an `if`, or a chain of them, whose every branch is a block. The
            /// lambda up to its `=>`, and the `if`.
            IfInBraces => "or put the `if` in braces: {0} {{ {1} }}",

            // What's written in place of a number with leading zeros (`S051`).

            /// `007`: an octal number has only the digits 0 to 7.
            WriteItOrOctal => "Write `{0}`, or `0o{0}` for an octal number.",
            /// `089`, `00.5` or `007m`, which no octal number is.
            WriteTheNumber => "Write `{0}`.",

            // What's wrong with a rate, and what to write for it (`S141`).

            /// `0x5 per 1m`: `{0}` is its number.
            ARateCountsInDecimal => "`{0}` isn't a decimal number, and a rate counts in one",
            /// Its number in decimal, and its duration.
            WriteTheRate => "Write the rate as `{0} per {1}`.",
            /// `5 per minute`, or `5 per 1`.
            NoRateWithoutDuration => "`{0}` isn't a rate: a duration follows its `per`",
            /// `5 per minute`: the rate in Laros.
            WriteTheWholeRate => "Write `{0}`.",
            /// `5 per 1`: a rate as it may be meant.
            GiveTheDurationAUnit => "Write the duration with its unit, like `{0}`.",

            // What stands in place of a `...` in a file (`S068`): for code left out, and for
            // JavaScript's spread, by where it's written, with the value it spreads.

            /// Code left out.
            RealCodeOrTodo => "Replace `...` with real code or `todo()`.",
            /// `[...{0}, x]`.
            SpreadInList => "To join lists, write {0}.appendedAll(more). To add one item, write {0}.appended(item).",
            /// `f(...{0})`.
            SpreadInCall => "Write each argument, or let the function take a list and pass {0}.",
            /// `{ ...{0}, x: 1 }`.
            SpreadInBraces => "To copy {0} with a change, use its `with`: {0}.with(name: value) for a record, {0}.with(key, value) for a map.",
            /// `(...{0}) => {0}.length`.
            SpreadInParameters => "Take a list instead, like: List<string> {0}",
            /// `(...rest)`, in a list of parameters: `{0}` is the list that takes its place.
            TakeAList => "Take a list instead, like: {0}",
            /// Anywhere else.
            SpreadElsewhere => "Write out what it stands for.",

            // What stands in place of a declaration as another language writes it (`S156`).

            /// `{0}`, what Laros has for it, and an example, `{1}`.
            WriteOneLike => "Write {0}, like {1}.",
            /// An `interface` that lists only fields.
            MakeItARecord => "Make it a `record`, for example: `record User {{ string name }}`.",
            /// One that lists functions too: `{0}` is a record of the fields.
            MoveFieldsIntoARecord => "Move its fields into a record, like `{0}`.",

            // What to do with a `return` in a body that shows its markup (`S180`).

            /// Before `null`, or nothing at all.
            PutTheMarkupInAnIf => "To show nothing in some case, put the markup in an if: if (…) { <p>…</p> }.",
            /// Where the `return` is the body of an `if` or a `for` that lacks its braces.
            RemoveReturnAndAddBraces => "Remove `return`, and put the markup in braces, like: { <p>…</p> }.",
            /// In an `if` that has something below it, which would show too.
            PutWhatsBelowInAnElse => "Remove `return`, and put the markup below in an else.",
            /// The same in a `for` or in a `match` arm.
            PutWhatsBelowInItsBranch => "Remove `return`, and put the markup below into the branch it belongs to.",
            /// In a `for`, which the word stopped at its first item: `{0}` is its list.
            RemoveReturnOrFindTheItem => "Remove `return`: without it, every item shows. To show only one, find it first, like {0}.find(…).",
            /// In a `while`, which shows nothing: `{0}` is `break`, in braces where it has none.
            LeaveTheLoop => "To leave the loop, write `{0}`.",
            /// The same, before markup.
            LeaveTheLoopAndShowBelow => "To leave the loop, write `{0}`. A while shows nothing, so put the markup below it, in an if: if (…) { <p>…</p> }.",
            /// In a block whose value is used, where the value isn't what stands after the word.
            TheLastLineIsTheValue => "Remove `return`: a block's value is its last line, so choose there, like: if (…) { … } else { … }.",
            /// In an `if` of an `after response` block that has lines below it, which would run too (`S184`).
            /// `{0}` says what to do with the word: remove it, or write braces in its place.
            PutTheLinesBelowInAnElse => "{0}, and put the lines below in an else.",
            /// The same in a `match` arm.
            PutTheLinesBelowInTheirBranch => "{0}, and put the lines below into the branch they belong to.",
            /// Before one thing or another: `{0}` is the `if` that shows the same.
            WriteTheIf => "Write {0}.",
            /// The same, where `{0}` holds a call for another language's `in`: `{1}` is that call for
            /// a text.
            WriteTheIfOrInAText => "Write {0}. In a text, write {1}.",

            // What stands in place of another language's statement, or of a word spelled wrong
            // (`S159`).

            /// `retrun a`, whose keyword is `{0}`.
            DidYouMeanTheKeyword => "Did you mean `{0}`?",
            /// `then`, before the value of an `if`.
            NoThenBeforeAValue => "Remove it: the value comes right after the condition.",
            /// `then`, before the block of an `if`.
            NoThenBeforeABlock => "Remove it: the block comes right after the condition.",
            /// `then`, before a statement with no braces around it.
            ABlockForThen => "Write a block instead: `if (a) { … }`.",
            /// `delete`, before the field `{0}`.
            SetTheFieldToNull => "Write {0} = null, if the field can be null.",
            /// `delete`, before the entry of the map `{0}` at the key `{1}`.
            RemoveTheEntry => "Write {0}.remove({1}).",
            /// `delete`, before the item of the list `{0}` at the position `{1}`.
            RemoveAtThePosition => "Write {0}.removeAt({1}).",
            /// `delete`, before a field or an item of `{0}`, which may be `null`: `{1}` removes it.
            TestForNullFirst => "Write if ({0} != null) {{ {1} }}.",
            /// `delete`, before a variable.
            NoDeleteOfAVariable => "Remove the line: a variable lasts as long as its block.",
            /// `retry(3) { save() }`, a call with a block after it, which `{0}` passes to it.
            PassTheBlockAsALambda => "Pass the block as a lambda: `{0}`.",

            // What stands in place of another language's word or operator (`S149`), and `{0}` in
            // place of its statement (`S159`).

            /// `new`, before the class `{0}`; `{1}` is the `()` that it lacks, if it does, and what
            /// goes on after that.
            CallTheClassName => "Call the class's name: {0}{1}.",
            /// `typeof`, before the value `{0}`.
            TestTheTypeWithIs => "To test the type of a value, use `is`, like: {0} is string",
            /// `as` and its type, `{0}`.
            NoCast => "Remove `{0}` where the value has that type. To test whether it does, use `is` or `match`.",
            /// `not`, `and`, `or`, `instanceof`, `<>` and `?:`, where one of Laros's has the same meaning,
            /// and `new`, before a class whose object Laros makes with the code `{0}`.
            WriteInstead => "Write `{0}` instead.",
            WriteItWithTheFieldsFor => "Write `{0}` instead, with the fields for `{1}` in it too, by their names.",
            /// TypeScript's `!` behind the name or the field path `{0}`, which may be `null`.
            TestForNullOrBug => "Test it first, like `if ({0} != null)`, or write `{0}.orBug(\"…\")`.",
            /// The same in what's assigned to, which holds no call.
            TestForNull => "Test it first, like `if ({0} != null)`.",
            /// `!` behind any other value `{0}`, which no test narrows.
            NameAndTestOrBug => "Give it a name and test that, or write `{0}.orBug(\"…\")`.",
            /// The same in what's assigned to.
            NameAndTest => "Give it a name and test that.",
            /// JavaScript's `{0}?.[0]` and `{0}?.()`: `{1}` is the same without the `?.`.
            TestForNullAndWrite => "Test it first, like `if ({0} != null)`, and write `{1}`.",
            /// The same behind a value that no test narrows: `{0}` is the index or the arguments.
            NameAndTestAndWrite => "Give it a name first, like `value`, test that, and write `value{0}`.",
            /// What's written once behind a value that would run once for each test in `{0}`, where
            /// `value` stands for it.
            NameAndWrite => "Give it a name first, like `value`, and write `{0}`.",
            /// A condition behind an arm's pattern: `{0}` is the arm with the `if` where it goes.
            WriteTheIfAfterTheArrow => "Write the `if` after the `=>`, like `{0}`.",
            /// What stands on an arm's line behind the one thing that it holds without braces.
            RemoveItOrPutAllInBraces => "Remove it, or put all the arm holds in braces, each statement on a line of its own.",
            /// `new`, before the class `{0}`, which Laros needs nothing in place of.
            WriteItWithout => "Write this code without `{0}`: Laros has none, and needs nothing in its place.",
            /// The same, where `{0}` holds a call for another language's `in`: `{1}` is that call for
            /// a text.
            WriteInsteadOrInAText => "Write `{0}` instead. In a text, write {1}.",
            /// Text where code goes: `{0}` is the text, and `{1}` what a string that shows it holds.
            PutInATagOrAString => "Put it inside a tag, like <p>{0}</p>, or write it as a string: \"{1}\".",
            /// The same, where a string would show something else. `{1}` is the tag's name.
            PutInATag => "Put it inside a tag, like <{1}>{0}</{1}>.",
            /// Code to write where it lacks its parentheses or its braces.
            WriteIt => "Write `{0}`.",
            /// The same, where `{0}` holds a call for another language's `in`: `{1}` is that call for
            /// a text.
            WriteItOrInAText => "Write `{0}`. In a text, write {1}.",
            /// A declaration in an arm without braces, written as in another language: `{0}` is
            /// what it is in Laros.
            PutInBraces => "Put it in braces, like: => {{ {0} }}",
            /// The same, where it has no type.
            PutInBracesWithType => "Put it in braces with its type, like: => {{ {0} }}",
            /// `:=` in an arm without braces: `{0}` is its statement with a `=`.
            PutInBracesWithEq => "Put it in braces with `=`, like: => {{ {0} }}",
            /// The same, where only the reader knows the type of what it declares.
            PutInBracesWithTypeAndEq => "Put it in braces with its type and `=`, like: => {{ {0} }}",
            /// A declaration in an `@{ }` that can't stand there, written as in another language:
            /// `{0}` is what it is in Laros, and `{1}` its name.
            WriteAboveTheMarkup => "Write `{0}` above the markup, and use `{1}` here.",
            /// The same, where only the reader knows the type.
            WriteAboveTheMarkupWithType => "Write it above the markup with its type, like `{0}`, and use `{1}` here.",

            // What to write for a value taken apart where it's declared, as in JavaScript.

            /// For a parameter `{ x, y }` (`S108`).
            ReadFieldsInTheBody => "Write a type and a name, like `Point point`, and read its fields in the body, like `point.x`.",
            /// For the props that a component takes apart (`S108`): `{0}` is its header.
            WriteAParameterForEach => "Write a parameter for each prop, like `{0}`.",
            /// The same, where the type `{1}` has the types that the header leaves out.
            WriteAParameterForEachWithTypesFrom => "Write a parameter for each prop, like `{0}`, with its type from `{1}`.",
            /// For a component written as in React, whose header leaves out the types that `{0}`
            /// has (`S179`).
            EachTypeFrom => "each prop's type from `{0}`, ",
            /// For a component written as in React that reads `{1}.{0}` (`S179`), after its header.
            AndThePropAlone => ", and `{0}` for `{1}.{0}`",
            /// For a parameter `[a, b]` (`S108`).
            ReadItemsInTheBody => "Write a type and a name, like `List<string> items`, and read its items in the body, like `items[0]`.",
            /// For `const { id, title } = t` (`S156`), with an example of one.
            ReadEachFieldOnItsOwn => "Read each field on its own, like `{0}`.",
            /// For `const [a, b] = t` (`S156`), with an example of one.
            ReadEachItemOnItsOwn => "Read each item on its own, like `{0}`.",
            /// For `const [count, setCount] = useState(0)` (`S156`): the declaration in Laros, and
            /// what stands there for a use of it as React writes one.
            WriteItAndItsUses => "Write `{0}`, and `{1}` for `{2}`.",
            /// Why `string | number` is no type (`S153`).
            PipesJoinTypesInUnions => "`|` joins types only where a `union` is declared",
            /// Why `Pick<User, \"id\">` is no type (`S153`).
            NoTypeOutOfAnother => "Laros doesn't make one type out of another",
            /// For a union, a record or a tuple written where a type goes (`S153`, `S172`): its
            /// declaration, and what to write there.
            DeclareItLike => "Declare it at the file's top level, like `{0}`, and write `{1}` here.",
            /// `DeclareItLike`, in a file that may have no types of its own, like `app.config.lr`.
            DeclareItInAnotherFile => "Declare it in another file, like `{0}`, import it, and write `{1}` here.",
            /// For a type of an environment variable that text can't be read as, like a record
            /// (`S153`, `S172`): `{0}` is one that it can.
            WriteTypeWithTextForm => "An environment variable holds text, so write one type that has a text form, like `{0}`.",
            /// For a name with no type (`S103`).
            WriteItBeforeTheName => "Write it before the name, like `{0}`.",
            /// For `let a = 1, b = 2` (`S156`): the declaration of each name but the last, joined by
            /// `` `, ` ``, and the last one's.
            WriteEachDeclaration => "Write a declaration for each: `{0}` and `{1}`.",
            /// For `const theme = useContext(ThemeContext)` (`S156`), with the store's name.
            ReadItFromAStore => "Read it from a `store`, with `uses {0}` in the header.",
            /// For `const fs = require("fs")` (`S156`), with the `import`.
            WriteAtTheTop => "Write `{0}` at the top of the file.",
            /// For a declaration whose form in Laros the code doesn't tell (`S156`): `{0}` is what
            /// Laros has for the function that gives its value.
            UseInstead => "Use {0}.",
            /// For `const n = len(xs)` (`S156`), whose value's type its function tells: the value in
            /// Laros, and the declaration.
            WriteItsTypeAndValue => "Write its type, and `{0}`, like `{1}`.",
            /// For `const response = fetch(url)` (`S156`): a declaration with no value, and what Laros has
            /// for the function.
            WriteItsTypeAndUse => "Write its type, like `{0}`, and use {1}.",
            /// For `const t = useEffect(…)` (`S156`): `{0}` is what Laros has for the function.
            WriteOnlyItsStatement => "Write only its statement: {0}.",
            /// What a tag named with a `:` or a `.` was meant to be named.
            WriteOneName => "Write one name, like <{0}>.",
            /// For `const { data, error } = load()` (`S156`), whose value is to run once.
            NameTheRecordFirst => "Give the value a type and a name first, and read its fields from it, like `todo.id`.",
            /// For `const [a, b] = load()` (`S156`), whose value is to run once.
            NameTheListFirst => "Give the value a type and a name first, and read its items from it, like `items[0]`.",
            /// For `for (const { id } of rows)` (`S159`): the loop to write, and a field of its item.
            ReadFieldsInTheBlock => "Write `{0}`, and read its fields in the block, like `{1}`.",
            /// For `for (const [name, age] of ages)` (`S159`): the loop to write, over a map's
            /// entries, each of them `e`.
            ReadEntryInTheBlock => "Write `{0}`, and read `e.key` and `e.value` in the block.",
            /// For `for ((todo, i) of todos)` (`S159`): the loop to write, over the indexes, and an
            /// item.
            ReadItemsByIndex => "Write `{0}`, and read each item in the block, like `{1}`.",
            /// For `for (const [i, todo] of todos.entries())` (`S159`): the two above, since a list
            /// and a map may each have it. The loop over the indexes, an item, and the loop over the
            /// entries.
            ReadByIndexOrByEntry => "For a list, write `{0}`, and read each item in the block, like `{1}`. For a map, write `{2}`, and read `e.key` and `e.value` in the block.",
            // For a loop that counts, `for (let i = 0; i < 9; i += 2)` (`S159`), and not by one:
            // what declares the counter, the `while`, and what changes the counter. A `continue`
            // skips that in a `while`, as it doesn't there.

            /// One that changes no counter.
            CountAbove => "Write `{0}` above, and `{1}` here.",
            /// One that declares no counter.
            StepInTheBlock => "Write `{0}` here, with `{1}` at the end of its block and before each `continue`.",
            CountAboveAndStepInTheBlock => "Write `{0}` above, and `{1}` here, with `{2}` at the end of its block and before each `continue`.",
            /// One that shows markup, which a `while` doesn't: the loop to write.
            MakeAListOfNumbers => "Make a list of the numbers first, and write `{0}`.",
            /// `not`, before a test of more than one part, `{0}`.
            NotInParens => "Write !({0}).",
            /// `is` before a value, or `is not` before `null`: the tested value `{0}`, `==` or `!=`,
            /// and what it's compared with.
            CompareInstead => "Write `{0} {1} {2}`.",
            /// `is not`, between the tested value `{0}` and the type `{1}`.
            NegateTheTest => "Write `!({0} is {1})`.",
            /// `in`, before the literal `{0}`, whose method that searches it is `{1}`, and after the
            /// value `{2}`.
            TestTheLiteral => "Write {0}.{1}({2}).",
            /// `not in`, between the same.
            TestTheLiteralForNone => "Write !{0}.{1}({2}).",
            /// `in`, before the list `{0}`, or before nothing, and after the value `{1}`.
            TestWhatHasIt => "Write {0}.has({1}). In a text, write {0}.includes({1}).",
            /// `not in`, between the same.
            TestThatNoneHas => "Write !{0}.has({1}). In a text, write !{0}.includes({1}).",
            /// `{0}`, where the code it's written into needs it whole.
            InParentheses => "({0})",
            /// `async`, before a lambda.
            LambdaWithoutAsync => "Write the lambda without it: one that waits needs no word for it.",
            /// `~=`, which in some languages is `!=`.
            CompareOrAssign => "To compare, write `!=`. To change a value, write `=`.",

            // What stands in the one block of its file, and what to write instead of what stands outside
            // it (`S190`).

            SettingsInConfig => "settings in `app.config.lr`",
            TokensInTokens => "design tokens in `tokens.lr`",
            WriteSettingsLike => "Write them like `config {{ target: Node() }}`.",
            WriteTokensLike => "Write them like `tokens {{ color {{ brand: \"#0a7\" }} }}`.",
            /// Of a second block.
            PutSettingsInTheFirst => "Put its settings in the first one.",
            PutTokensInTheFirst => "Put its tokens in the first one.",

            // What a `=` can't do where it stands, and what's written there (`S173`). `{0}` is the
            // left side.

            /// In a condition.
            AssignmentComparesNothing => "`=` gives a variable a value. It doesn't compare",
            /// After an argument's name.
            ArgumentTakesAColon => "a named argument takes `:`, not `=`",
            /// After a field's name.
            FieldTakesAColon => "a field takes `:`, not `=`",
            /// After a map's key.
            MapEntryTakesAColon => "a map's entry takes `:`, not `=`",
            /// After a setting's name.
            SettingTakesAColon => "a setting takes `:`, not `=`",
            /// Anywhere else.
            AssignmentHasNoValue => "an assignment has no value of its own, so nothing can use it here",
            /// For a setting with a value.
            WriteTheColon => "Write `:`.",
            /// For a setting with a `{` after the `=`, which starts a block or a map.
            WriteBraceOrColon => "Write a block's `{{` right after its name, and `:` before any other value.",
            /// `{1}` is the right side.
            WriteAComparison => "Write {0} == {1}.",
            /// `{1}` is the right side.
            WriteAColon => "Write {0}: {1}.",
            /// `{0}` is what was meant: a function that runs the statements in a map's braces, the call
            /// that works a value out, or an assignment in full.
            WriteTheCode => "Write {0}.",
            /// In an argument's braces that hold only `{0} = …`, where the value has a mistake of its own:
            /// they were meant as a block, or as a package's object.
            AssignInALambdaOrWriteAField => "Write () => {{ {0} = … }} to give `{0}` a value, or {0}: … for a field.",
            /// In a statement's place, where those go on over lines or have a mistake.
            WriteWithoutTheBraces => "Write what's in the braces without them.",
            /// The same for a `break` or a `continue`, `{0}`, whose loop a function's edge cuts off.
            ReturnOrMoveIntoTheLoop => "Return from the function, or move the {0} into the loop.",
            /// `{1}` is the operator, `=` or `+=`, and `{2}` the right side.
            AssignAbove => "Write {0} {1} {2} on a line of its own, and use `{0}` here.",
            /// `:=`, which declares a name in other languages: `{0}` is its type, `{1}` the name and
            /// `{2}` its value.
            DeclareAbove => "Write `{0} {1} = {2}` on a line of its own, and use `{1}` here.",
            /// The same, where the value isn't copied: `{0}` is as much of its type as it shows, and
            /// `{1}` the name.
            DeclareAboveWithType => "Write it on a line of its own with its type, like `{0} {1} = …`, and use `{1}` here.",

            /// How to insert a value where a `${` stands (`S193`). In React's and Svelte's pages, and in the strings
            /// of Python and Rust, the `$` of a `${price}` is one to see.
            InsertWithAnAtSign => "To insert a value, write an `@` in place of the `$`, for example: `Hello @{{name}}`.\nTo write a `$` in front of the value, use both signs, for example: `$@{{price}}`.",
            /// The same behind a `\`, which would make the `@` of an `@{` text.
            InsertBehindABackslash => "To insert a value, write `@{{ }}` instead, for example: `@{{name}}`.\nTo write a `\\` and then a value, double the `\\`, for example: `\\\\@{{name}}`.",
            /// How to write the sign itself.
            DollarAndBraceAsText => "To write the text `${{` itself, put a `\\` in front of each brace: `$\\{{` and `\\}}`.",

            // Bare braces in markup's text (`S191`): what they do there, and what to write instead.

            BracesShowUpOnThePage => "braces in page text show up on the page as written",
            /// `{0}` is the brace with its `\`.
            WriteAValueOrABrace => "Write @{{name}} for a value, or {0} for a real brace.",
            /// Behind a keyword of markup that's written to be seen: `{0}` is its word.
            BracesBehindAnEscape => "Behind `\\@{0}`, the braces need a `\\` too",
            PutABackslashInFrontOfEach => "Put one in front of each: `\\{{` and `\\}}`.",
            /// Of a name in braces that has other text beside it, between the quotes of an attribute.
            BracesAreJustText => "Without an `@` in front, these braces would just be text",
            /// `{0}` is that name.
            InsertAValue => "To insert a value, write `@{{{0}}}` instead.",
            /// Of one that's all there is between the quotes.
            AValueNeedsAnAtSign => "Between the quotes of an attribute, a value needs an `@` in front of its braces",
            /// `{0}` is that name.
            UseWithoutQuotes => "To use a value, write it without the quotes, and with an `@`: `@{{{0}}}`.",
            /// `{0}` is the whole attribute with a `\` in front of each brace.
            KeepBracesAsText => "To keep the braces as text, put a `\\` in front of each: `{0}`.",
            /// Two lines of help.
            TwoLines => "{0}\n{1}",
        }
    };
}
