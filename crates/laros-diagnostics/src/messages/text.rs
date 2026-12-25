//! Characters, strings, numbers and colors. How each is written.

messages! {
    S001 {
        holes: [byte, line],
        text: "this file isn't valid UTF-8: byte «byte» at line «line» isn't part of any character",
        help: ["Save the file as UTF-8. Until then, each broken byte sequence reads as U+FFFD."],
    }
    S002 {
        holes: [found],
        text: "`«found»` can't stand in code",
        help: ["Remove this character."],
    }
    S006 {
        holes: [found, words, right],
        text: "strings use double quotes, and «found» uses «words»",
        help: ["Write «right». laros fix writes it."],
    }
    S008 {
        holes: [found, why],
        text: "«found» is «why»",
        help: ["Write a character's code point, from 1 to 6 hex digits, at most 10FFFF and outside D800 to DFFF."],
    }
    S009 {
        NoSuchEscape {
            holes: [found, letter],
            text: "«found» isn't an escape",
            help: ["Write \\«found» for a backslash and «letter». The escapes are \\\\, \\\", \\@, \\{, \\}, \\n, \\r, \\t, \\0 and \\u{…}."],
        }
        Dollar {
            holes: [],
            text: "A `$` doesn't need a `\\` in front",
            help: [
                "Write just the `$`.",
                "For a `\\` in front of the `$`, as in a pattern, write `\\\\$`.",
            ],
        }
        DollarAndBrace {
            holes: [],
            text: "To write the text `${`, the `\\` goes in front of the braces, not in front of the `$`",
            help: [
                "Write `$\\{` and `\\}`, for example: `\"$\\{name\\}\"`.",
                "For a pattern that looks for the text `${`, write `\\\\$\\\\{` and `\\\\}`, for example: `regex(\"\\\\$\\\\{name\\\\}\")`.",
            ],
        }
    }
    S010 {
        holes: [found, digits, rest],
        text: "`«found»` isn't a number: a letter or `_` can't follow its last digit",
        help: ["Put a space or an operator between them, like `«digits» * «rest»`."],
    }
    S011 {
        holes: [found, right],
        text: "`«found»` has a `_` that isn't between two digits",
        help: ["Write `«right»`."],
    }
    S012 {
        holes: [found, right],
        text: "`«found»` needs a digit before its decimal point",
        help: ["Write `«right»`."],
    }
    S013 {
        holes: [found],
        text: "`«found»` isn't a name: a name's letters are a to z and A to Z",
        help: ["Rename it with the letters a to z and A to Z."],
    }
    S019 {
        holes: [],
        text: "this code nests more than 1,000 levels deep, counting brackets, blocks and elements together",
        help: ["Move part of it into a function or a component of its own."],
    }
    S037 {
        holes: [found],
        text: "`«found»` can't stand in code: it's a typographic quote, and strings use `\"`",
        help: ["Write \"…\", with straight quotes."],
    }
    S038 {
        holes: [code, what],
        text: "U+«code», «what», can't stand in code",
        help: ["Remove it."],
    }
    S039 {
        holes: [code, what],
        text: "U+«code», «what», can't stand in code",
        help: ["Replace it with an ordinary space."],
    }
    S040 {
        holes: [],
        text: "U+000D, a lone carriage return, can't stand in code",
        help: ["Use LF (`\\n`) or CRLF (`\\r\\n`) line endings."],
    }
    S043 {
        holes: [found, words, or],
        text: "strings use double quotes, and «found» uses «words»",
        help: ["Write it between double quotes, closed where the string ends«or»."],
    }
    S044 {
        holes: [found, words],
        text: "strings use double quotes, and «found» uses «words»",
        help: ["Write it between double quotes, and check its escapes: there, only \\\\, \\\", \\@, \\{, \\}, \\n, \\r, \\t, \\0 and \\u{…} are escapes."],
    }
    S045 {
        holes: [found, words],
        text: "strings use double quotes, and «found» uses «words»",
        help: ["Write it between double quotes, and the code in it as Laros code, in @{…}."],
    }
    S048 {
        holes: [found, unit, right],
        text: "`«found»` isn't a number. `«unit»` isn't a unit",
        help: ["A duration ends in `ms`, `s`, `m`, `h` or `d`. Write `«right»`."],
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
        holes: [address, what, right],
        text: "«address» holds «what», which an address outside quotes can't",
        help: ["Put the address in quotes: «right»."],
    }
    S107 {
        holes: [found, why],
        text: "`«found»` isn't a name: «why»",
        help: ["Write a name that starts with a letter."],
    }
    S141 {
        holes: [what, fix],
        text: "«what»",
        help: ["«fix»"],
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
        holes: [what, in_full],
        text: "You can't insert a value into «what», because Laros reads it before any of your code runs",
        help: ["Write it out in full, for example: `«in_full»`."],
    }
    S171 {
        holes: [found, right],
        text: "a unit touches its number, and `«found»` has a blank between them",
        help: ["Write `«right»`."],
    }
    S183 {
        holes: [address, right],
        text: "`«address»` is a text, and its quotes are missing",
        help: ["Write «right»."],
    }
    S185 {
        holes: [found, property],
        text: "«found» doesn't read `«property»`: a url(…) takes its address as it's written",
        help: ["Put the whole `url(\"…\")` in the property, `«property»: url(\"…\")`, and write `var(«property»)` here."],
    }
    S186 {
        holes: [words, code, escapes, quotes],
        text: "a string over several lines stands between `\"\"\"`, and this one between backticks",
        help: ["Write «words»: the first ends its line, and the last stands on a line of its own. The indentation that all the lines share isn't part of the text.«code»«escapes»«quotes»"],
    }
    S187 {
        holes: [found, right],
        text: "strings use double quotes, and «found» uses backticks",
        help: ["Write a call, «right»: only a single name tags a string."],
    }
}
