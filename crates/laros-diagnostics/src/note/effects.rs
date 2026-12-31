//! The notes of the E area: what a piece of code is called, and what it does that it may not.
//!
//! One link of the chain `note/mod.rs` calls `define_notes!` through.

macro_rules! effect_notes {
    ($next:ident $(, $rest:ident)* ; $($notes:tt)*) => {
        $next! {
            $($rest),* ;
            $($notes)*
            // Who may not: "«who» can't change state, …".

            AnEffect => "An `effect`",
            AMount => "A `mount`",
            ACleanup => "A `cleanup`",
            FunctionOfAnAction => "The function of an action",
            FunctionOfAForm => "The function of a form",
            Handler => "A handler",
            Timer => "A timer",
            Markup => "A piece of markup",
            ADerived => "A `derived`",
            ASource => "A `source`",
            /// The value that a `mut` starts with, or that a plain value keeps.
            FirstValue => "The first value of `«0»`",
            /// The default of a field or a parameter.
            DefaultValue => "The default of `«0»`",
            TopConstant => "A constant at the top of a file",
            /// What a method like `filter` takes.
            FunctionFor => "The function for `«0»`",
            GroupOfAnAction => "The `by:` of an action",
            OptimisticChange => "An optimistic change",
            ValidateMethod => "A `@validate` method",
            FieldOfALog => "A field of a `log` line",
            KeptFunction => "A function that's kept",
            FunctionForAPackage => "A function that a package calls",

            // What it does: "…, but this one «does»".

            Assigns => "assigns `«0»`",
            /// With a method, like `append`.
            Changes => "changes `«0»`",
            Reads => "reads `«0»`",
            Uses => "uses `«0»`",
            Calls => "calls `«0»`",
            /// `«1»` is what follows, or what the function that it calls does.
            CallsWhich => "calls `«0»`, which «1»",
            /// The same for a constant.
            ReadsWhich => "reads `«0»`, which «1»",
            IsAServerFunction => "is a server function",
            ReadsData => "reads data",
            /// What the sentence says that nobody may: "… can't change data by itself, but this one calls `addTodo`, which
            /// does".
            DoesThat => "does",
            TakesTime => "takes time",
            /// With the name of a tag.
            WritesTag => "writes `«0»`",
            ChangesData => "changes data",
            StartsASession => "starts a session",
            ChangesTheSession => "changes the session",
            EndsTheSession => "ends the session",
            SetsTheCookie => "sets the cookie `«0»`",
        }
    };
}
