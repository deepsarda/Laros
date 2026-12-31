//! Texts and amounts that aren't the value they should be, and values that have no text form.

messages! {
    T040 {
        Unreadable {
            holes: [text, r#type, example],
            text: "Laros can't read `«text»` as the `«type»` that goes here",
            help: ["Write it like this: `\"«example»\"`."],
        }
        PathForUrl {
            holes: [path],
            text: "`«path»` is a path, and a `Url` is the whole address of a site",
            help: [
                "For another site, write all of it, for example: `https://example.com«path»`.",
                "For a file or a page of your app, a `Link` holds the path. `http.browser` takes one, and `http` on a server doesn't.",
            ],
        }
        UrlScheme {
            holes: [scheme],
            text: "A `Url` starts with `https://` or `http://`, and this one with `«scheme»:`",
            help: [
                "Write the whole address of a website, for example: `https://example.com`.",
                "For an address like `mailto:hi@example.com`, use a `Link` instead of a `Url`.",
            ],
        }
        UrlFromValue {
            holes: [],
            text: "A `Url` in quotes starts with `https://` or `http://` written out, and not with a value",
            help: [
                "To add a path to an address that you have, use `with`, for example: `base.with(path: \"/v1/orders\")`.",
                "To read a whole address from a text, write `Url.parse(text)`, which is `null` when it isn't one.",
            ],
        }
        NearRole {
            holes: [name, near],
            text: "There's no role called `«name»`",
            help: ["Did you mean `«near»`?"],
        }
        NoRole {
            holes: [name],
            text: "There's no role called `«name»`",
            help: [
                "Write the role that the element has, for example: `button`, `link` or `heading`.",
                "An `<input>` for text is a `textbox`, a `<select>` is a `combobox`, and an `<img>` is an `img`.",
            ],
        }
        NearZone {
            holes: [name, near],
            text: "There's no time zone called `«name»`",
            help: [
                "Did you mean `«near»`?",
                "If your city has none of its own, write the one that its clocks follow, for example: `Asia/Kolkata` for Mumbai.",
            ],
        }
        NoZone {
            holes: [name],
            text: "There's no time zone called `«name»`",
            help: [
                "Write its area and a big city in it, for example: `America/New_York` or `Asia/Kolkata`.",
                "For the time that servers use, write `UTC`.",
            ],
        }
        Month {
            holes: [month],
            text: "There's no month «month»",
            help: ["The year comes first, then the month, then the day, for example: `2026-10-03` is 3 October."],
        }
        Day {
            holes: [date, days],
            text: "`«date»` doesn't exist, because that month has «days» days",
            help: ["Write a day from 01 to «days»."],
        }
        Time {
            holes: [time],
            text: "There's no time «time»",
            help: ["Hours go from 00 to 23, and minutes and seconds from 00 to 59, for example: `09:30`."],
        }
        PatternSetOpen {
            holes: [],
            text: "The `[` in this pattern is never closed",
            help: [
                "If it starts a set of characters, write `]` where the set ends, for example: `regex(\"^[a-z]+$\")`.",
                "To look for a `[` itself, write `\\\\[`.",
            ],
        }
        PatternGroupOpen {
            holes: [],
            text: "The `(` in this pattern is never closed",
            help: [
                "If it starts a group, write `)` where the group ends, for example: `regex(\"^(ab)+$\")`.",
                "To look for a `(` itself, write `\\\\(`.",
            ],
        }
        PatternClosesNothing {
            holes: [sign],
            text: "This pattern has a `«sign»` that closes nothing",
            help: [
                "If it's left over, take it out.",
                "To look for a `«sign»` itself, write `\\\\«sign»`.",
            ],
        }
        PatternNothingToRepeat {
            holes: [sign],
            text: "The `«sign»` in this pattern has nothing in front of it that can repeat",
            help: [
                "To allow any text there, write a `.` in front: `.«sign»`.",
                "To look for a `«sign»` itself, write `\\\\«sign»`.",
            ],
        }
        PatternBrace {
            holes: [],
            text: "A `{` in a pattern needs the number of times that something repeats",
            help: [
                "For exactly four digits, for example, write: `regex(\"^\\\\d{4}$\")`.",
                "To look for a `{` itself, write `\\\\{`, and `\\\\}` for the other one.",
            ],
        }
        PatternBackslash {
            holes: [behind],
            text: "`\\\\«behind»` doesn't mean anything in a pattern",
            help: ["To look for a `«behind»` itself, write it without the backslashes."],
        }
        PatternRangeWithSet {
            holes: [set],
            text: "`«set»` stands for many characters, so a `-` next to it can't make a range",
            help: ["To look for a `-` itself, put it last in the `[ ]`, for example: `[\\\\w.-]`."],
        }
        // `[a-Z]`.
        PatternLetters {
            holes: [range],
            text: "`«range»` doesn't work in a pattern, because capital letters come before small ones",
            help: ["For all letters, write both: `a-zA-Z`."],
        }
        PatternRangeBackwards {
            holes: [range, turned],
            text: "`«range»` is the wrong way round in a pattern",
            help: [
                "If you mean everything from one to the other, start with the one that comes first: `«turned»`.",
                "To look for a `-` itself, write `\\\\-`.",
            ],
        }
        PatternUnreadable {
            holes: [rest],
            text: "Laros can't read this pattern from `«rest»` on",
            help: [
                "If it comes from another language, look up how JavaScript writes that part. Patterns in Laros are the same as in JavaScript.",
                "To look for a sign itself, write `\\\\` in front of it, for example: `\\\\(`.",
            ],
        }
    }
    T047 {
        holes: [group],
        text: "`«group»` is plain text here, so it's put in as it's written",
        help: [
            "To use what the pattern found, pass a function, for example: `text.replaceAll(pattern, with: (RegexMatch m) => m.groups[0] ?? \"\")`.",
            "If you mean the text itself, say why: `@allow(groupReferenceInText, \"reason\")`.",
        ],
    }
    T041 {
        holes: [currency],
        text: "`«currency»` isn't used any more, and this makes a new amount in it",
        help: [
            "To make an amount in today's money, use a currency that's still used, for example: `Money(500, Eur)`.",
            "If you do need the old one, say why, in front of the function or the constant that this is in: `@allow(withdrawnCurrency, \"your reason\")`.",
        ],
    }
    T042 {
        Json {
            holes: [what, verb],
            text: "«what» can't be «verb»",
            help: ["Only data can, like a `string`, a `number`, a date, a record or a list of those."],
        }
        JsonField {
            holes: [ty, verb, field, inner],
            text: "`«ty»` can't be «verb», because the field `«field»` is «inner»",
            help: ["Leave `«field»` out, for example with a record that has only the fields you need."],
        }
        Text {
            holes: [what, place],
            text: "«what» has no text form, so it can't be «place»",
            help: ["Use what can be written as one text, like an id, a `number`, a date or a union whose cases hold nothing."],
        }
        Amount {
            holes: [place],
            text: "An amount of money has no text form, so it can't be «place»",
            help: ["Take the amount as a `string`, and make it with `Money.of`, for example: `Money.of(input.price, Inr)`."],
        }
        ListInAForm {
            holes: [field, item],
            text: "The field `«field»` of a form can't be a list",
            help: ["For a group of checkboxes, use a `Set`, for example: `Set<«item»> «field»`."],
        }
    }
}
