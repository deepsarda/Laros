//! Values. What a value, a test and a lambda are made of.

messages! {
    F009 {
        holes: [name, later, what, r#where],
        unsaid: "«what» «where»",
        text: "The default of `«name»` uses `«later»`, which comes after it",
        help: ["Move `«later»` in front of `«name»`."],
    }
    F010 {
        holes: [name, function, later],
        text: "`«name»` is set by calling «function», which reads `«later»`, declared below",
        help: ["Move `«later»` above `«name»`."],
    }
    F011 {
        holes: [these, those],
        unsaid: "«these» «those»",
        text: "Both sides of the `|` have to make the same names, because the code after the arrow uses them",
        help: [
            "If both sides hold the same kind of value, give it the same name, for example: `Circle(size) | Square(size) => size`.",
            "If they don't, give each side a case of its own.",
            "If you don't need them, write `_` in their place, for example: `Circle(_) | Square(_) => \"shape\"`.",
        ],
    }
    F012 {
        holes: [name],
        text: "the default of `«name»` reads `«name»` itself, which has no value until its default is worked out",
        help: ["Give `«name»` a default that doesn't read it, like a constant or a parameter or field written before it."],
    }
    F013 {
        holes: [name, function],
        text: "`«name»` is set by calling «function», which reads `«name»` itself, before it has a value",
        help: ["Set `«name»` without calling a function that reads `«name»`."],
    }
    F055 {
        holes: [name],
        text: "`«name»` can't use itself in its first value, because it doesn't have one yet",
        help: ["Give it something else to start with, for example: `number «name» = 0`."],
    }
    S017 {
        holes: [fix],
        unsaid: "«fix»",
        text: "This line starts with a `-`, and Laros can't tell what that belongs to",
        help: [
            "To subtract, put the `-` at the end of the line above.",
            "To start with a negative number, put it in parentheses, for example: `(-1)`.",
        ],
    }
    S018 {
        holes: [sign, code, left, right],
        unsaid: "«code» «left» «right»",
        text: "`??` and `«sign»` can't stand next to each other without parentheses",
        help: ["Put them around the part that comes first, for example: `(a ?? b) «sign» c` or `a ?? (b «sign» c)`."],
    }
    S023 {
        holes: [arrow, value],
        text: "an arm's value is code already, so @{ } isn't needed here",
        help: ["Write the value itself: «arrow» «value»."],
    }
    S034 {
        holes: [word],
        text: "You don't need the `@` here, because this is code already",
        help: ["Write `«word»` instead. The `@` is only for page text, between the tags."],
    }
    S062 {
        holes: [],
        text: "You don't need `@{ }` here, because this is code already",
        help: ["Write only what's inside it."],
    }
    S071 {
        holes: [fix],
        unsaid: "«fix»",
        text: "The cases of a `match` don't have commas between them",
        help: ["Take the commas out, and put each case on a line of its own. On one line, write a `;` between them."],
    }
    S073 {
        holes: [found, name],
        text: "`«found»` isn't a type: at the start of a statement, `«name» <` opens type arguments, never a comparison",
        help: ["Write the comparison where its value is used: after `=`, in a condition, or as an argument."],
    }
    S086 {
        holes: [sign, code, left, right],
        text: "`??` and `«sign»` can't be mixed without parentheses: «code» could mean two things",
        help: ["Write «left», or «right»."],
    }
    S093 {
        holes: [],
        text: "this match is a value, so each arm needs one, and this `if` has no `else`",
        help: ["Add the `else`, like: else \"\"."],
    }
    S094 {
        holes: [fix],
        text: "this `if` is a value, so it needs an `else`",
        help: ["Add the `else`, «fix»."],
    }
    S099 {
        holes: [],
        text: "this match is a value, so each arm needs one, and a `for` has none",
        help: ["Write a value here, or run the `for` before the `match`."],
    }
    S108 {
        holes: [found, fix],
        text: "`«found»` can't stand in for a parameter, which is a type and a name",
        help: ["«fix»"],
    }
    S140 {
        holes: [types],
        unsaid: "«types»",
        text: "Types in `< >` can only follow the name of a function or of a type",
        help: ["Take them out, or put them right behind the name, for example: `json.parse<Todo>(text)`."],
    }
    S145 {
        holes: [found, parameters, body],
        unsaid: "«found» «parameters» «body»",
        text: "There should be an arrow after the parentheses",
        help: ["Write `=>` between them and what comes out, for example: `(number price) => price * 2`."],
    }
    S146 {
        holes: [statement],
        text: "`«statement»` is a statement, which an arm holds only in braces",
        help: ["Put it in braces, like: => { «statement» }"],
    }
    S147 {
        holes: [found, fix],
        unsaid: "«found» «fix»",
        text: "A case without braces holds only one thing",
        help: ["Put everything that belongs to it in braces, for example: `Free => { log.info(\"free\"); 0 }`."],
    }
    S154 {
        holes: [found],
        unsaid: "«found»",
        text: "This can't be changed, because it's only a value",
        help: [
            "To change something, write a variable, a field or an item of a list in front of the `=`, for example: `todos[0].done = true`.",
            "To compare the two, write `==` inside a test, for example: `if (count == 5) { … }`.",
        ],
    }
    S155 {
        holes: [found, before, tested],
        unsaid: "«found» «before» «tested»",
        text: "You can't change something behind a `?.`, because there may be nothing there",
        help: [
            "For a variable of this function, check for `null` first, and then write a `.`, for example: `if (user != null) { user.name = \"Asha\" }`.",
            "For one of a component or a store, copy it first, and then set a changed copy, for example: `User? current = user`, and then `if (current != null) { user = current.with(name: \"Asha\") }`.",
        ],
    }
    S170 {
        holes: [],
        text: "`is` only checks the type or the case, so nothing can follow it in parentheses",
        help: [
            "To check only which case it is, leave the parentheses out, for example: `shape is Circle`.",
            "To look inside, use a `match`, for example: `match (shape) { Circle(radius) => radius; Square(side) => side }`.",
            "To compare with a whole value, use `==`, for example: `shape == Circle(5)`.",
        ],
    }
    S173 {
        Test {
            holes: [fix],
            unsaid: "«fix»",
            text: "`=` changes a variable. It doesn't compare",
            help: ["Write `==` instead."],
        }
        Argument {
            holes: [fix],
            unsaid: "«fix»",
            text: "A named value has a `:` after its name, not a `=`",
            help: ["Write `:` instead."],
        }
        Field {
            holes: [fix],
            unsaid: "«fix»",
            text: "A field has a `:` after its name, not a `=`",
            help: ["Write `:` instead."],
        }
        Key {
            holes: [fix],
            unsaid: "«fix»",
            text: "A key has a `:` after it, not a `=`",
            help: ["Write `:` instead."],
        }
        Setting {
            holes: [fix],
            text: "a setting takes `:`, not `=`",
            help: ["«fix»"],
        }
        InsideAValue {
            holes: [fix],
            text: "an assignment has no value of its own, so nothing can use it here",
            help: ["«fix»"],
        }
    }
    S176 {
        holes: [name],
        unsaid: "«name»",
        text: "You can't make a variable inside a test",
        help: ["Make it on the line above, and test it here, for example: `if (name != null) { … }`."],
    }
}
