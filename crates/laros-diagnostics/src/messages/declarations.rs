//! Functions, records and other declarations. What each has, and what it can't have.

messages! {
    F039 {
        holes: [],
        text: "`self` is written only inside an impl, where it's the value the method was called on",
        help: ["Take the value as a parameter instead."],
    }
    F045 {
        holes: [found, file, name, kind, fix],
        text: "db.«found» reaches only the functions of «file», and «name» is «kind»",
        help: ["«fix»."],
    }
    S095 {
        holes: [name],
        text: "`«name»` is a keyword of the language, so it can't be a name",
        help: ["Choose another name."],
    }
    S100 {
        holes: [name],
        text: "`«name»` has no body",
        help: ["Write its body after its header, between `{` and `}`."],
    }
    S101 {
        holes: [what],
        text: "a function in an interface is a signature, so it can't have «what»",
        help: ["Write only `function`, its return type, its name and its parameters."],
    }
    S102 {
        holes: [name],
        text: "`«name»` can't have the type `void`: there would be nothing to put in it",
        help: ["Write the type of the value it holds, or remove `«name»`."],
    }
    S106 {
        holes: [kind, fix],
        text: "«kind» start with a lowercase letter",
        help: ["«fix»"],
    }
    S109 {
        holes: [kind, what, fix],
        text: "«kind» is a type and a name, so it can't have «what»",
        help: ["«fix»"],
    }
    S111 {
        holes: [name],
        text: "the parentheses of `«name»` have nothing in them",
        help: ["Write `«name»` without them."],
    }
    S112 {
        holes: [found, name],
        text: "only a type's name goes here, so `«found»` can't follow it",
        help: ["Write `«name»` alone."],
    }
    S113 {
        holes: [types, name],
        text: "a record is built by its name alone, so `«types»` can't stand between `«name»` and its fields",
        help: ["Declare the value with its type instead, like `«name»«types» value = «name» { … }`."],
    }
    S114 {
        holes: [kind, fix],
        text: "«kind» takes no type parameters",
        help: ["«fix»"],
    }
    S115 {
        holes: [found],
        text: "`«found»` has no declaration after it",
        help: ["Remove it, or write the declaration it belongs to after it."],
    }
    S118 {
        holes: [found, fix],
        text: "a store holds values and functions, so `«found»` can't stand in it",
        help: ["«fix»"],
    }
    S119 {
        holes: [found, right],
        text: "`«found»` isn't a token's value, which is a string, or a number with or without a CSS unit",
        help: ["Write `«right»`."],
    }
    S142 {
        holes: [name, right],
        text: "`«name»` isn't a case: a case's name starts with an uppercase letter",
        help: ["Write it as its union declares it, like `«right»`."],
    }
    S151 {
        holes: [word, right],
        text: "a value can't be declared with `«word»`",
        help: ["Write `«right»`."],
    }
    S152 {
        holes: [found, fix],
        text: "`«found»` is how TypeScript writes this type",
        help: ["«fix»"],
    }
    S172 {
        holes: [found, fix],
        text: "`«found»` isn't a type: a record is declared, and has a name",
        help: ["«fix»"],
    }
    S175 {
        holes: [fix],
        text: "An `interface` only holds functions in Laros, and this one has fields",
        help: ["«fix»"],
    }
    S177 {
        holes: [kind, fix],
        text: "«kind» start with an uppercase letter",
        help: ["«fix»"],
    }
    S178 {
        holes: [what, fix],
        text: "«what»",
        help: ["«fix»"],
    }
    S179 {
        holes: [name, kind, right, moved, rest],
        text: "`«name»` is «kind», written as in React",
        help: ["Write `«right» { … }`, with «moved»its markup in the body and no `return`«rest»."],
    }
}
