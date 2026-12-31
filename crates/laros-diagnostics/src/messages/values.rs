//! Values. What a value, a test and a lambda are made of.

messages! {
    F009 {
        holes: [name, later],
        text: "The default of `«name»` uses `«later»`, which comes after it",
        help: ["Move `«later»` in front of `«name»`."],
    }
    F010 {
        holes: [name, function, later],
        text: "`«name»` calls `«function»`, and that uses `«later»`, which only gets its value further below",
        help: ["Move the line with `«later»` above this one."],
    }
    F011 {
        holes: [],
        text: "Both sides of the `|` have to make the same names, because the code after the arrow uses them",
        help: [
            "If both sides hold the same kind of value, give it the same name, for example: `Circle(size) | Square(size) => size`.",
            "If they don't, give each side a case of its own.",
            "If you don't need one of them, write `_` in its place, for example: `Rect(size, _) | Square(size) => size`.",
            "If you don't need any, write just the cases, for example: `Rect | Square => \"shape\"`.",
        ],
    }
    F055 {
        Directly {
            holes: [name],
            text: "`«name»` can't use itself in its first value, because it doesn't have one yet",
            help: [
                "If it's a function that calls itself, write it with `function`, for example: `function void «name»() { … }`.",
                "Otherwise, give it something else to start with.",
            ],
        }
        // `Instant time = time.now()` means the standard library's `time`.
        StandardName {
            holes: [name],
            text: "`«name»` can't use itself in its first value, because it doesn't have one yet",
            help: ["To use Laros's own `«name»` here, give yours another name, for example: `«name»Value`."],
        }
        ThroughAFunction {
            holes: [name, function],
            text: "`«name»` calls `«function»`, and that uses `«name»`, which doesn't have a value yet",
            help: ["Give it something else to start with."],
        }
    }
    // A constant at the top of a file. The chain says how it gets back to itself.
    F067 {
        // `number rate = rate * 2`
        Itself {
            holes: [name],
            text: "The value of `«name»` needs `«name»` itself, so it can't be worked out",
            help: ["Write a value that doesn't use `«name»`."],
        }
        // `function` is the last one on the way: `function number base() { return rate / 2 }`.
        InFunction {
            holes: [name, function],
            text: "The value of `«name»` needs `«name»` itself, so it can't be worked out",
            help: ["If `«function»` needs a value from outside, give it a parameter. Otherwise write a value there that doesn't need `«name»`."],
        }
        // `other` is the last one on the way: `number gross = net * 1.2`.
        InConstant {
            holes: [name, other],
            text: "The value of `«name»` needs `«name»` itself, so it can't be worked out",
            help: ["Give `«name»` or `«other»` a value that doesn't need the other."],
        }
    }
    S017 {
        BelowAStatement {
            holes: [],
            text: "This line starts with a `-`, and Laros can't tell what that belongs to",
            help: [
                "To subtract, put the `-` at the end of the line above.",
                "To start with a negative number, put it in parentheses, for example: `(-1)`.",
            ],
            quick_fix: 0 => "moves the `-` up",
        }
        // No value starts there, so it can only subtract.
        BelowAField {
            holes: [],
            text: "This line starts with a `-`, and Laros can't tell what that belongs to",
            help: ["To subtract, put the `-` at the end of the line above."],
            quick_fix: 0 => "moves the `-` up",
        }
    }
    S018 {
        holes: [sign],
        text: "`??` and `«sign»` can't stand next to each other without parentheses",
        help: ["Put them around the part that comes first, for example: `(a ?? b) «sign» c` or `a ?? (b «sign» c)`."],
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
        BetweenCases {
            holes: [],
            text: "The cases of a `match` don't have commas between them",
            help: ["Take the commas out, and put each case on a line of its own. On one line, write a `;` between them."],
        }
        SeveralCases {
            holes: [],
            text: "Laros puts a `|` between cases, not a comma",
            help: ["To handle several cases at once, write for example: `Pro | Team => \"paid\"`."],
        }
    }
    S094 {
        If {
            holes: [],
            text: "This `if` gives you a value, so it also has to say what you get otherwise",
            help: [
                "To give a value in both cases, add an `else`, for example: `if (done) \"yes\" else \"no\"`.",
                "To get nothing otherwise, write `else null`.",
            ],
        }
        IfInALambda {
            holes: [],
            text: "This `if` gives you a value, so it also has to say what you get otherwise",
            help: [
                "To do something only sometimes, put the `if` in braces, for example: `() => { if (open) { save() } }`.",
                "To give a value in both cases, add an `else`, for example: `() => if (open) \"yes\" else \"no\"`.",
                "To get nothing otherwise, write `else null`.",
            ],
        }
        IfInPageText {
            holes: [],
            text: "This `if` gives you a value, so it also has to say what you get otherwise",
            help: [
                "To show something only sometimes, use `@if`, for example: `@if (done) { <p>Done</p> }`.",
                "To show one of two values, add an `else`, for example: `@{if (done) \"yes\" else \"no\"}`.",
            ],
        }
        Loop {
            holes: [],
            text: "A `for` doesn't give you a value",
            help: [
                "To make a list from another one, use `map`, for example: `names.map((string name) => name.trim())`.",
                "To work something out in a loop, put the `for` on the lines above, and use its result here.",
            ],
        }
    }
    S108 {
        LoopWithBraces {
            holes: [],
            text: "Laros doesn't take a value apart into several names",
            help: ["Take one record at a time, for example: `for (User user of users) { … }`. You get its fields after a dot, for example: `user.name`."],
        }
        LoopWithBracesInPageText {
            holes: [word],
            text: "Laros doesn't take a value apart into several names",
            help: ["Take one record at a time, for example: `«word» (User user of users; key user.id) { … }`. You get its fields after a dot, for example: `user.name`."],
        }
        LoopWithSquareBrackets {
            holes: [],
            text: "Laros doesn't take a value apart into several names",
            help: [
                "For a map, go through its entries, for example: `for (MapEntry<string, number> entry of ages.entries) { … }`. You get `entry.key` and `entry.value`.",
                "For a list and its positions, go through the numbers, for example: `for (number i of List.range(0, names.length)) { … }`. You get each item with `names[i] ?? \"\"`, because a list may have none at that position.",
                "For a list of records, take one record at a time, for example: `for (User user of users) { … }`. You get its fields after a dot.",
            ],
        }
        LoopWithSquareBracketsInPageText {
            holes: [word],
            text: "Laros doesn't take a value apart into several names",
            help: [
                "For a map, go through its entries, for example: `«word» (MapEntry<string, number> entry of ages.entries; key entry.key) { … }`. You get `entry.key` and `entry.value`.",
                "For a list and its positions, go through the numbers, for example: `«word» (number i of List.range(0, names.length); key i) { … }`. You get each item with `names[i] ?? \"\"`, because a list may have none at that position.",
                "For a list of records, take one record at a time, for example: `«word» (User user of users; key user.id) { … }`. You get its fields after a dot.",
            ],
        }
        Braces {
            holes: [],
            text: "Laros doesn't take a value apart into several names",
            help: ["To get a field, write it after a dot, for example: `user.name`."],
        }
        SquareBrackets {
            holes: [],
            text: "Laros doesn't take a value apart into several names",
            help: ["To get an item of a list, write its position, for example: `names[0]`."],
        }
        ParameterWithBraces {
            holes: [],
            text: "Laros doesn't take a value apart into several names",
            help: ["Write one name there, with its type in front, and get its fields after a dot, for example: `(User user) => user.name`."],
        }
        ParameterWithSquareBrackets {
            holes: [],
            text: "Laros doesn't take a value apart into several names",
            help: ["Write one name there, with its type in front, and get each item by its position, for example: `(List<string> names) => names[0]`."],
        }
        Component {
            holes: [example],
            text: "Laros doesn't take a value apart into several names",
            help: ["Write each one with its type in the parentheses, for example: `«example»`."],
        }
    }
    S140 {
        holes: [],
        text: "Types in `< >` can only follow the name of a function or of a type",
        help: ["Take them out, or put them right behind the name, for example: `json.parse<Todo>(text)`."],
    }
    S145 {
        holes: [],
        text: "There should be an arrow after the parentheses",
        help: ["Write `=>` between them and what comes out, for example: `(number price) => price * 2`."],
        quick_fix: 0 => "writes `=>`",
    }
    S147 {
        SeveralThings {
            holes: [],
            text: "A case without braces holds only one thing",
            help: ["Put everything that belongs to it in braces, for example: `Free => { log.info(\"free\"); 0 }`."],
        }
        Return {
            holes: [],
            text: "This `match` gives you a value, so a `return` in a case needs braces",
            help: [
                "To leave the function here, put them around it, for example: `1 => { return \"one\" }`.",
                "To give back what the whole `match` gives you, write the `return` in front of it, for example: `return match (count) { 1 => \"one\"; _ => \"many\" }`.",
            ],
        }
    }
    S154 {
        holes: [],
        text: "This can't be changed, because it's only a value",
        help: [
            "To change something, write a variable, a field or an item of a list in front of the `=`, for example: `todos[0].done = true`.",
            "To compare the two, write `==` inside a test, for example: `if (count == 5) { … }`.",
        ],
    }
    S155 {
        holes: [],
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
        quick_fix: 0 => "takes the parentheses out",
    }
    S173 {
        Test {
            holes: [],
            text: "`=` changes a variable. It doesn't compare",
            help: ["Write `==` instead."],
            quick_fix: 0 => "writes `==`",
        }
        TestWithACall {
            holes: [],
            text: "`=` changes a variable. It doesn't compare",
            help: [
                "To compare the two, write `==` instead.",
                "To change it and then test it, change it on a line of its own, and test it on the next one, for example: `if (line != null) { … }`. In a loop, both go inside, at the start.",
            ],
            quick_fix: 0 => "writes `==`",
        }
        Field {
            holes: [kind],
            text: "A «kind» has a `:` after its name, not a `=`",
            help: ["Write `:` instead."],
            quick_fix: 0 => "writes `:`",
        }
        Key {
            holes: [],
            text: "A key has a `:` after it, not a `=`",
            help: ["Write `:` instead."],
            quick_fix: 0 => "writes `:`",
        }
        Setting {
            holes: [],
            text: "A setting has a `:` after its name, not a `=`",
            help: ["Write `:` instead."],
            quick_fix: 0 => "writes `:`",
        }
        SettingWithABlock {
            holes: [name],
            text: "`«name»` is a block, and a block doesn't have a `=` in front",
            help: ["Take out the `=`, for example: `auth { login: \"/login\" }`."],
            quick_fix: 0 => "takes out the `=`",
        }
        InsideAValue {
            holes: [],
            text: "Changing a variable doesn't give you a value back in Laros",
            help: ["Put it on the line above, and use the variable here."],
        }
    }
    S176 {
        Variable {
            holes: [],
            text: "You can't make a variable inside a test",
            help: ["Make it on the line above, and test it here, for example: `if (name != null) { … }`."],
        }
        IfLet {
            holes: [],
            text: "Laros doesn't have `if let`",
            help: [
                "To check that something isn't `null`, put it in a variable, and test that one, for example: `string? current = name`, and then `if (current != null) { … }`. Inside the braces, `current` can't be `null` any more.",
                "To look inside a case, use a `match`, for example: `match (shape) { Circle(radius) => radius; Square(side) => side }`.",
            ],
        }
        WhileLet {
            holes: [],
            text: "Laros doesn't have `while let`",
            help: ["Get the value inside the loop, and stop when there's none, for example: `while (true) { string? line = next(); if (line == null) { break } }`. Below that, `line` can't be `null` any more."],
        }
    }
    S200 {
        ListAsACase {
            holes: [],
            text: "A `match` can't look inside a list",
            help: [
                "To see if it's empty, use an `if`, for example: `if (names.isEmpty) { … }`.",
                "To see how long it is, look at the length, for example: `match (names.length) { 0 => \"none\"; 1 => \"one\"; _ => \"many\" }`.",
                "To use its first item, write it behind a dot, for example: `names.first`. For an empty list that's `null`.",
            ],
        }
    }
    S201 {
        FieldWithoutAValue {
            holes: [name],
            text: "Each field needs its name, a `:` and its value, even when the variable has the same name",
            help: ["Write `«name»: «name»`."],
            quick_fix: 0 => "writes `:` and the name once more, for each of them",
        }
        NameAloneInAMap {
            holes: [name],
            text: "Braces without a type in front make a map, and each entry of a map needs a key, a `:` and a value",
            help: [
                "To make a record, write its type in front, and a value for each field, for example: `Todo { title: title }`.",
                "To give a package an object, write the name twice, for example: `{ «name»: «name» }`.",
                "To make a map, write the key in quotes, for example: `{ \"«name»\": «name» }`.",
                "To give a function values with names, leave the braces out, for example: `log.info(\"saved\", «name»: «name»)`.",
            ],
        }
        NameAloneInAnInsertion {
            holes: [name],
            text: "Braces without a type in front make a map, and each entry of a map needs a key, a `:` and a value",
            help: [
                "To insert the value, leave out the inner braces: `@{«name»}`.",
                "To make a record, write its type in front, and a value for each field, for example: `Todo { title: title }`.",
                "To make a map, write the key in quotes, for example: `{ \"«name»\": «name» }`.",
                "To give a function values with names, leave the braces out, for example: `log.info(\"saved\", «name»: «name»)`.",
            ],
        }
    }
    S203 {
        holes: [],
        text: "A case can't have a test in front of its arrow",
        help: ["Put it in an `if` behind the arrow, for example: `number n => if (n > 1) \"many\" else \"one\"`. The `else` covers everything else for this case, since no other case gets a turn after it."],
    }
    S205 {
        Variable {
            holes: [line],
            text: "`await` only works in a `derived`",
            help: ["Make this one: `derived «line»`."],
            quick_fix: 0 => "writes `derived` in front",
        }
        // In a function or a test.
        NotNeeded {
            holes: [],
            text: "`await` isn't needed here",
            help: ["Laros waits by itself, so take it out."],
            quick_fix: 0 => "takes it out",
        }
        AnywhereElse {
            holes: [],
            text: "`await` only works in a `derived`",
            help: [
                "To show the value, make a variable for it, for example: `derived Post post = await getPost(slug)`.",
                "To wait for something in a handler, run it as an action, for example: `action(() => addTodo(text))`.",
            ],
        }
        // In the value of one of its variables.
        InAStore {
            holes: [],
            text: "A `store` can't wait, so it can't have an `await`",
            help: ["Keep the `Async`, for example: `derived Async<number> count = getCount()`, and use `match` where you show it."],
        }
    }
}
