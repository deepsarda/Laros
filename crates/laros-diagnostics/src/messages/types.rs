//! Types. Where one stands, and what it's called.

messages! {
    S103 {
        Variable {
            holes: [name],
            text: "`«name»` doesn't have a type",
            help: ["Put one in front of the name, for example: `string databaseUrl`. For a key or a password, write `@masked` in front of that, for example: `@masked string stripeKey`."],
        }
        ServerName {
            holes: [name, ours, line],
            text: "In Laros, the variable `«name»` is called `«ours»`",
            help: ["Write its type and that name, for example: `«line»`. Laros finds `«name»` by itself. The value stays out of this file: set it on your server. On your own computer, put it in a file called `.env`."],
        }
        VariableOrParameter {
            holes: [name],
            text: "`«name»` doesn't have a type",
            help: ["Put one in front of the name, for example: `string «name»`."],
        }
        Several {
            holes: [names, first],
            text: "«names» don't have a type",
            help: ["Put one in front of each name, for example: `number «first»`."],
        }
        FunctionAndParameters {
            holes: [name],
            text: "`«name»` and what's in its parentheses don't have types yet",
            help: ["Write one in front of each name, for example: `function number add(number a, number b)`. The one in front of `add` is what the function gives back. If that's nothing, write `void`."],
        }
        Function {
            holes: [name],
            text: "`«name»` doesn't say what it gives back",
            help: [
                "If it gives something back, write the type of that in front of the name, for example: `function string «name»()`.",
                "If it gives nothing back, write `void` there, for example: `function void «name»()`.",
            ],
        }
        FunctionWithAValue {
            holes: [name],
            text: "`«name»` doesn't say what it gives back",
            help: ["Write the type of that in front of the name, for example: `function string «name»()`."],
        }
        FunctionWithNothing {
            holes: [name],
            text: "`«name»` doesn't say what it gives back",
            help: ["That's nothing, so write `void` in front of the name, for example: `function void «name»()`."],
            quick_fix: 0 => "writes `void`",
        }
        Lambda {
            holes: [name],
            text: "`«name»` doesn't have a type",
            help: ["Write it in parentheses with its type in front, for example: `(number price) => price * 2`."],
        }
    }
    S104 {
        Variable {
            holes: [right],
            text: "In Laros, the type comes in front of the name",
            help: ["Swap the two, like this: `«right»`."],
            quick_fix: 0 => "swaps the two and takes out the `:`, and does the same with the others in the same parentheses",
        }
        VariableWithALongerType {
            holes: [],
            text: "In Laros, the type comes in front of the name",
            help: ["Swap the two, for example: `List<string> names`."],
            quick_fix: 0 => "swaps the two, where the type is also a type in Laros",
        }
        Function {
            holes: [],
            text: "In Laros, every type comes in front of its name",
            help: ["Move each one there, for example: `function number add(number a, number b)`. The one in front of `add` is what the function gives back."],
            quick_fix: 0 => "swaps each type with its name, and nothing else; none where one of them isn't a type in Laros, like `number[]`",
        }
        Twice {
            holes: [right],
            text: "The type is written twice here, in front of the name and after it",
            help: ["Keep the one in front: `«right»`."],
            quick_fix: 0 => "takes the second one out",
        }
    }
}
