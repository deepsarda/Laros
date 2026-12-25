//! Values. What a value, a test and a lambda are made of.

messages! {
    F009 {
        holes: [name, later, what, r#where],
        text: "the default of `«name»` reads `«later»`, «what» written after it",
        help: ["Move `«later»` before `«name»`, or work the value out in «where»."],
    }
    F010 {
        holes: [name, function, later],
        text: "`«name»` is set by calling «function», which reads `«later»`, declared below",
        help: ["Move `«later»` above `«name»`."],
    }
    F011 {
        holes: [these, those],
        text: "this alternative binds «these», but the first one binds «those»: the alternatives of an or-pattern must bind the same names, so its arm can use them whichever one matched",
        help: ["Bind the same names in every alternative, or give this alternative an arm of its own."],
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
        text: "the value of `«name»` reads `«name»` itself, which has no value yet",
        help: ["Give `«name»` a first value that doesn't need it."],
    }
    S017 {
        holes: [fix],
        text: "this line starts with `-`, which could subtract from the line above or start a new value",
        help: ["«fix»"],
    }
    S018 {
        holes: [sign, code, left, right],
        text: "`??` and `«sign»` can't be mixed without parentheses: «code» could mean two things",
        help: ["Write «left», or «right»."],
    }
    S023 {
        holes: [arrow, value],
        text: "an arm's value is code already, so @{ } isn't needed here",
        help: ["Write the value itself: «arrow» «value»."],
    }
    S034 {
        holes: [word],
        text: "@ only switches to code inside markup, and here you're in code already",
        help: ["Write `«word»` without the `@`."],
    }
    S062 {
        holes: [],
        text: "this place is code already, so @{ } isn't needed here",
        help: ["Write the expression directly without `@{ }`."],
    }
    S071 {
        holes: [fix],
        text: "a comma can't stand between `match` arms: arms are items on lines",
        help: ["«fix»"],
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
        text: "`«types»` can't stand here: type arguments go right after a function's name",
        help: ["Call the function by its name, like `name«types»(…)`, or remove `«types»`."],
    }
    S145 {
        holes: [found, parameters, body],
        text: "a lambda's parameters are followed by `=>`, and here `«found»` follows them",
        help: ["Write «parameters» => «body»."],
    }
    S146 {
        holes: [statement],
        text: "`«statement»` is a statement, which an arm holds only in braces",
        help: ["Put it in braces, like: => { «statement» }"],
    }
    S147 {
        holes: [found, fix],
        text: "an arm without braces holds one thing, and `«found»` is left over",
        help: ["«fix»"],
    }
    S154 {
        holes: [found],
        text: "`«found»` can't be assigned to",
        help: ["Assign to a variable, or to a field or an item of one, like `todos[0].done = true`."],
    }
    S155 {
        holes: [found, before, tested],
        text: "`«found»` can't be assigned to: where `«before»` is `null`, there's nothing to change",
        help: ["Test the value first, like `if («tested» != null)`, and write `.` there."],
    }
    S170 {
        holes: [],
        text: "a pattern can't follow `is`",
        help: ["To look inside a case, use `match`. To compare with a whole value, use `==`."],
    }
    S173 {
        Test {
            holes: [fix],
            text: "`=` gives a variable a value. It doesn't compare",
            help: ["«fix»"],
        }
        Argument {
            holes: [fix],
            text: "a named argument takes `:`, not `=`",
            help: ["«fix»"],
        }
        Field {
            holes: [fix],
            text: "a field takes `:`, not `=`",
            help: ["«fix»"],
        }
        Key {
            holes: [fix],
            text: "a map's entry takes `:`, not `=`",
            help: ["«fix»"],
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
        text: "a condition can't declare a variable",
        help: ["Declare `«name»` on the line above, and test it here."],
    }
}
