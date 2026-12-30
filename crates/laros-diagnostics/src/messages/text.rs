//! Characters, strings, numbers and colors. How each is written.

messages! {
    S001 {
        holes: [line],
        text: "Laros can't read a character on line «line», because the file isn't saved as UTF-8",
        help: ["Save it again as UTF-8. Most editors ask for the encoding when you save, or show it at the bottom of the window."],
    }
    S002 {
        OtherCharacter {
            holes: [found],
            text: "`«found»` doesn't mean anything here",
            help: [
                "If it's left over, take it out.",
                "To use it as text, put it in quotes: `\"«found»\"`.",
            ],
        }
        Backslash {
            holes: [],
            text: "A `\\` doesn't mean anything here",
            help: [
                "If it's left over, take it out.",
                "To go on with a line below, end this one with a sign like `+`. Laros reads on by itself then.",
                "To use it as text, put two of them in quotes: `\"\\\\\"`.",
            ],
        }
        NameWithADollar {
            holes: [name],
            text: "A name in Laros doesn't start with a `$`",
            help: ["Take it out and write just `«name»`."],
        }
    }
    S006 {
        Quotes {
            holes: [words],
            text: "Text goes in double quotes in Laros, not in «words»",
            help: ["Write a `\"` at both ends instead. You can use `@{ }` inside."],
        }
        BehindADot {
            holes: [],
            text: "Text goes in double quotes in Laros, not in backticks",
            help: ["Write it as a call, for example: `styled.button(\"color: red\")`."],
        }
    }
    S008 {
        holes: [found],
        text: "There's no character with the number in `«found»`",
        help: ["Write 1 to 6 digits between the braces, from 0 to 9 and from a to f, for example: `\\u{1F600}`. The highest one is `10FFFF`."],
    }
    S009 {
        NoSuchEscape {
            holes: [found, letter],
            text: "`«found»` doesn't mean anything in a text",
            help: [
                "To write a real backslash, double it: `\\\\«letter»`.",
                "To write just the `«letter»`, leave the `\\` out.",
                "To write a special character, use `\\n` for a line break, `\\t` for a tab, `\\\"` for a quote, `\\@{` for the text `@{`, or `\\u{1F600}` for any other.",
            ],
            quick_fix: 0 => "writes the second `\\`",
        }
        LineEnd {
            holes: [],
            text: "A `\\` at the end of a line doesn't join it with the next one",
            help: [
                "To write text over several lines, put `\"\"\"` on a line above it and on a line below it.",
                "To write a long text as one line, put it all on this line. It can be as long as you like.",
                "To write a real backslash, double it, and end the text on this line: `\\\\\"`.",
            ],
        }
        LineEndInSeveralLines {
            holes: [],
            text: "A `\\` at the end of a line doesn't join it with the next one",
            help: [
                "To write both lines as one, put them on one line here, too.",
                "To write a real backslash, double it: `\\\\`.",
            ],
            quick_fix: 1 => "writes the second `\\`",
        }
        OtherQuote {
            holes: [found, letter],
            text: "`«found»` doesn't mean anything in a text",
            help: ["Write just the `«letter»`. Only a `\"` needs a `\\` in front."],
        }
        DollarSign {
            holes: [],
            text: "A `$` doesn't need a `\\` in front",
            help: [
                "Write just the `$`.",
                "For a `\\` in front of the `$`, as in a pattern, write `\\\\$`.",
            ],
            quick_fix: 0 => "takes the `\\` out",
        }
        DollarSignAndBrace {
            holes: [],
            text: "To write the text `${`, the `\\` goes in front of the braces, not in front of the `$`",
            help: [
                "Write `$\\{` and `\\}`, for example: `\"$\\{name\\}\"`.",
                "For a pattern that looks for the text `${`, write `\\\\$\\\\{` and `\\\\}`, for example: `regex(\"\\\\$\\\\{name\\\\}\")`.",
            ],
            quick_fix: 0 => "takes the `\\` out, and writes one in front of each brace",
        }
        NumberWithoutBraces {
            holes: [digits],
            text: "The number after `\\u` goes in braces",
            help: ["Put them around it: `\\u{«digits»}`."],
        }
    }
    S010 {
        Letters {
            holes: [found, digits, rest],
            text: "`«found»` isn't a number, because letters follow the last digit",
            help: [
                "To write a number, leave the letters out.",
                "To multiply two things, put a `*` between them: `«digits» * «rest»`.",
                "To write a text, or a unit that Laros doesn't have, put it in quotes: `\"«found»\"`.",
                "To use it as a name, start it with a letter, for example: `item2`.",
            ],
        }
        CssUnit {
            holes: [found, number],
            text: "`«found»` isn't a number in code",
            help: [
                "To use it as a size on the page, put it in quotes: `\"«found»\"`.",
                "To count with it, write only the number: `«number»`.",
            ],
            quick_fix: 0 => "writes the quotes",
        }
        Underscore {
            holes: [],
            text: "This `_` isn't between two digits",
            help: ["Take it out. You can use one `_` between two digits to make a long number easier to read, for example: `1_000_000`."],
        }
        OtherDigits {
            holes: [found, kind, digits, example],
            text: "`«found»` isn't «kind» number",
            help: ["Write only «digits» after the prefix, and at least one of them, for example: `«example»`."],
        }
        BigPrefix {
            holes: [right],
            text: "The start of this number is in lowercase in Laros",
            help: ["Write `«right»` instead."],
        }
    }
    S012 {
        NoDigitInFront {
            holes: [found],
            text: "There should be a digit in front of the point",
            help: ["Write `0«found»`."],
        }
        NoDigitAfter {
            holes: [digits],
            text: "There should be a digit after the point",
            help: ["Write `«digits»` or `«digits».0`."],
        }
    }
    S013 {
        OtherLetters {
            holes: [found],
            text: "`«found»` can't be a name, because names only use the letters a to z, digits and `_`",
            help: ["Write it another way, for example: `groesse` or `size`. In a text or on a page you can use every letter there is."],
        }
        StartsWithADigit {
            holes: [found, example],
            text: "`«found»` can't be a name, because a name starts with a letter",
            help: ["Put a letter first, for example: `«example»`."],
        }
        Underscore {
            holes: [],
            text: "`_` alone can't be a name. It stands for something you don't need",
            help: [
                "To use it, give it a real name, for example: `count`.",
                "If you don't need it, start its name with a `_`, for example: `_item`.",
            ],
        }
        // `User _` in a pattern, as C# writes it.
        BehindACase {
            holes: [case],
            text: "`«case»` doesn't need the `_` behind it",
            help: ["Take it out and write just `«case»`."],
            quick_fix: 0 => "takes the `_` out",
        }
        Dash {
            holes: [right],
            text: "A name can't have a `-` in it, because Laros would subtract",
            help: ["Write the words together, each new one with a capital letter: `«right»`."],
            quick_fix: 0 => "writes the name that way",
        }
    }
    S019 {
        holes: [],
        text: "This goes more than 1,000 levels deep, and that's as far as Laros can follow",
        help: ["Move part of it into a function or a component of its own."],
    }
    S037 {
        holes: [found],
        text: "This is a curly quote `«found»`, and Laros only knows the straight one, `\"`",
        help: ["Write `\"` instead. Documents and chats turn quotes into curly ones by themselves."],
    }
    S038 {
        Invisible {
            holes: [code],
            text: "There's a character here that you can't see, `«code»`",
            help: ["Take it out. It often comes along when you paste code from a website or a chat."],
        }
        Space {
            holes: [code],
            text: "This looks like a normal space, but it's a different character, `«code»`",
            help: ["Write a normal space instead. The other one often comes along when you paste code from a website or a document."],
        }
        LineBreak {
            holes: [code],
            text: "This line ends with a character that Laros doesn't take for a line break, `«code»`",
            help: ["Write an ordinary line break instead. In most editors you can change all line endings of the file at once, to LF."],
        }
    }
    S048 {
        Time {
            holes: [unit],
            text: "Laros doesn't have a unit called `«unit»`",
            help: ["For a length of time, use `ms`, `s`, `m`, `h` or `d`, for example: `5s`."],
        }
        LetterCase {
            holes: [found, right],
            text: "Laros doesn't have a unit called `«found»`, but it does have `«right»`",
            help: ["Write `«right»` instead. Capital letters matter in units."],
        }
        Other {
            holes: [unit],
            text: "Laros doesn't have a unit called `«unit»`",
            help: [
                "For a length of time, use `ms`, `s`, `m`, `h` or `d`, for example: `500ms`.",
                "For a size, use `B`, `kB`, `MB` or `GB`, for example: `5MB`.",
                "For a percentage, use `pct`, for example: `40pct`.",
            ],
        }
    }
    S051 {
        holes: [found, right],
        text: "A number doesn't start with a `0` in Laros",
        help: [
            "To write a number, leave the `0` out: `«right»`.",
            "To write a phone number, a postcode or an id, put it in quotes: `\"«found»\"`. A number would lose its zeros.",
            "To write an octal number, start with `0o`, for example: `0o17`.",
        ],
        quick_fix: 0 => "takes the zeros out of a number with at most four digits",
    }
    S060 {
        holes: [],
        text: "An address with a space, a quote or a `(` in it needs quotes",
        help: ["Put them around it, for example: `url(\"/my file.png\")`."],
    }
    S141 {
        holes: [],
        text: "Laros can't read this rate",
        help: ["Write a number, the word `per` and a length of time, for example: `10 per 1m`. For a single minute it's still `1m`, not `m`."],
        quick_fix: 0 => "writes the `1`",
    }
    S143 {
        holes: [],
        text: "A case of a `match` has to be a fixed text, so you can't insert a value into it",
        help: [
            "To compare with a text that has a value in it, use an `if`, for example: `if (name == fullName) { … }`.",
            "To write the braces as text, put a `\\` in front of each: `\\{` and `\\}`.",
        ],
    }
    S160 {
        Path {
            holes: [],
            text: "You can't insert a value into the path of an import, because Laros reads it before any of your code runs",
            help: ["Write it out in full, for example: `\"~/lib/words\"`."],
        }
        ExportedName {
            holes: [],
            text: "You can't insert a value into the name of an export, because Laros reads it before any of your code runs",
            help: ["Write it out in full, for example: `\"$t\"`."],
        }
        TestName {
            holes: [],
            text: "You can't insert a value into the name of a test, because Laros reads it before any of your code runs",
            help: ["Write it out in full, for example: `test \"adds two numbers\"`."],
        }
    }
    S171 {
        holes: [right],
        text: "A unit comes right after its number, without a space",
        help: ["Write `«right»`."],
    }
    S183 {
        Address {
            holes: [],
            text: "This address is a text, and its quotes are missing",
            help: ["Put it in quotes, for example: `\"https://example.com\"`."],
            quick_fix: 0 => "writes the quotes",
        }
        Path {
            holes: [],
            text: "This path is a text, and its quotes are missing",
            help: ["Put it in quotes, for example: `\"~/lib/words\"`."],
            quick_fix: 0 => "writes the quotes",
        }
    }
    S185 {
        holes: [],
        text: "CSS doesn't look up a `var(…)` inside `url(…)`, so the picture would never load",
        help: ["Put the whole `url(\"…\")` in the variable, for example: `--hero: url(\"/hero.png\")`. Then write only `var(--hero)` here."],
    }
    S186 {
        holes: [],
        text: "Text over several lines goes between two `\"\"\"` in Laros, not between backticks",
        help: ["Put the first `\"\"\"` at the end of the line above the text, and the last one on a line of its own below it. Inside, a value goes in `@{ }`."],
    }
}
