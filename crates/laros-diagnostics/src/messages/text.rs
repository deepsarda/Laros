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
        holes: [found, digits, rest],
        text: "`«found»` isn't a number, because letters follow the last digit",
        help: [
            "To write a number, leave the letters out.",
            "To multiply two things, put a `*` between them: `«digits» * «rest»`.",
            "To write a text, or a unit that Laros doesn't have, put it in quotes: `\"«found»\"`.",
            "To use it as a name, start it with a letter, for example: `item2`.",
        ],
    }
    S011 {
        holes: [found, right],
        text: "`«found»` has a `_` that isn't between two digits",
        help: ["Write `«right»`."],
    }
    S012 {
        holes: [found, right],
        unsaid: "«found»",
        text: "There should be a digit in front of the point",
        help: ["Write `«right»`."],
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
        holes: [found, unit, right],
        unsaid: "«found» «right»",
        text: "Laros doesn't have a unit called `«unit»`",
        help: ["For a length of time, use `ms`, `s`, `m`, `h` or `d`, for example: `5s`."],
    }
    S049 {
        holes: [found, unit, right],
        text: "`«found»` isn't a number. Units are case-sensitive, and `«unit»` isn't one",
        help: ["Write `«right»`."],
    }
    S050 {
        holes: [found, right],
        text: "`«found»` isn't a number: the prefix is lowercase",
        help: ["Write `«right»`."],
    }
    S051 {
        holes: [found, fix],
        text: "`«found»` has a leading zero, which older JavaScript read as octal",
        help: ["«fix»"],
    }
    S052 {
        holes: [found, example],
        text: "`«found»` isn't a number: no digit follows its prefix",
        help: ["Write the digits after it, like `«example»`."],
    }
    S053 {
        holes: [found, wrong, what, kind, digits],
        text: "`«found»` isn't a number: `«wrong»` isn't «what»",
        help: ["«kind» number uses «digits», and takes no unit."],
    }
    S054 {
        holes: [found, right],
        text: "`«found»` needs a digit after its decimal point",
        help: ["Write `«right»`."],
    }
    S060 {
        holes: [],
        text: "An address with a space, a quote or a `(` in it needs quotes",
        help: ["Put them around it, for example: `url(\"/my file.png\")`."],
    }
    S141 {
        holes: [what, fix],
        unsaid: "«what» «fix»",
        text: "Laros can't read this rate",
        help: ["Write a number, the word `per` and a length of time, for example: `10 per 1m`. For a single minute it's still `1m`, not `m`."],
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
        holes: [found, right],
        unsaid: "«found»",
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
