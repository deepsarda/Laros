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

            // A string's quotes, after "uses" or "not in".

            /// `'…'`.
            SingleQuotes => "single quotes",
            /// `` `…` ``.
            Backticks => "backticks",

            // What else to change in a string in backticks over several lines (`S186`), after the
            // sentence about its quotes.

            // What makes a `\u{…}` escape name no character, after "is".

            // What a `\` stands before that starts no escape (`S009`).

            // A prefixed number's base (Language specification → Lexical structure → Literals →
            // Numbers).

            /// Before "number".
            AHexNumber => "a hex",
            /// Before "number".
            ABinaryNumber => "a binary",
            /// Before "number".
            AnOctalNumber => "an octal",
            /// The digits a hex number takes.
            HexDigits => "the digits 0 to 9 and a to f",
            /// The digits a binary number takes.
            BinaryDigits => "the digits 0 and 1",
            /// The digits an octal number takes.
            OctalDigits => "the digits 0 to 7",
        }
    };
}
