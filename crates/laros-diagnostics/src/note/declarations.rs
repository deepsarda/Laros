//! The notes of the declaration errors, S100 to S119: what stands where it can't, and the fixes
//! that differ from one case of a code to the next.
//!
//! One link of the chain `note/mod.rs` calls `define_notes!` through: this file's notes are
//! appended to the ones before them and handed to the next macro named.

macro_rules! declaration_notes {
    ($next:ident $(, $rest:ident)* ; $($notes:tt)*) => {
        $next! {
            $($rest),* ;
            $($notes)*
            // Declarations' phrases (S100 to S119).

            /// What a line of a `store` declares, after "expected".
            AValueOrFunction => "a value or a function",
            /// Where a `collection`'s files are, after "expected".
            AContentPath => "a content path string",
            /// A setting of `config`, whole: its name and its value or its block.
            AConfigEntry => "a config setting",

            // What a function in an `interface` can't have.

            /// Its body.
            ABody => "a body",
            /// The attributes before it.
            AnAttribute => "an attribute",
            /// `<T>` after its name.
            TypeParameters => "type parameters",
            /// `requires`, `uses`, `reports` or `where` after its parameters.
            AClause => "a clause",

            // What a declared name lacks before it.

            /// The type of a parameter, a field or a constant.
            Type => "type",
            /// A function's.
            ReturnType => "return type",

            // Why a token isn't a name.

            /// `_` alone.
            TheWildcard => "on its own it's the wildcard in patterns",
            /// `1a`, or a number.
            StartsWithADigit => "a name can't start with a digit",

            // What is a type and a name, and what more it was given.

            /// `number radius` in `Circle(number radius)`.
            ACaseField => "a field of a union's case",
            /// `UserId owner` in `tag Todos(UserId owner)`.
            ATagParameter => "a tag's parameter",
            /// `number a` in `(number a) => a * 2`.
            ALambdasParameter => "a lambda's parameter",
            /// `= 1` after its name.
            ADefaultValue => "a default value",
            /// `(number v)` after its name.
            ParametersOfItsOwn => "parameters of its own",
            /// The fix for a field or a tag's parameter written as a function's signature: `«0»`
            /// is it with the type of that function.
            GiveItAFunctionType => "Give it a function type, like `«0»`.",
            /// The fix for what has no place there: `«0»` is the text.
            RemoveIt => "Remove `«0»`.",

            // What a declaration extends, as in TypeScript: `«1»` is the types that it names, each in
            // backquotes.

            /// Two names or more: `«0»` is each of them but the last, joined by `` `, ` ``.
            QuotedAnd => "`«0»` and `«1»`",
            /// For a record, `«0»`.
            WithTheFieldsOf => "Write `«0»`, with the fields of «1» in it.",
            /// For an interface, `«0»`.
            WithTheFunctionsOf => "Write `«0»`, with the functions of «1» in it.",
            /// For an interface that may be a record, or need one: `«0»` is that, and `«2»` the
            /// interface.
            WithTheFieldsOrTheFunctionsOf => "Write `«0»` with the fields of «1», or `«2»` with the functions of «1».",

            /// Whose parameter it is: `(number a) => a * 2`.
            ALambda => "a lambda",

            /// `theme dark { … }`.
            ATheme => "a theme",
            /// `impl Eq for Money { … }`, whole.
            AnImpl => "an `impl`",
            /// `Paged` in `impl Paged { … }`.
            TheTypeInAnImpl => "the type in an `impl`",
            /// What does the work of a method on every `Paged<T>`.
            WriteAGenericFunction => "Write a generic function instead, like `function boolean isEmpty<T>(Paged<T> page)`.",

            // The fix for a line that can't stand in a `store`.

            /// A `ref`, a `mount` or an `effect`.
            StoreHasNoMarkup => "Move it into a component: `ref`, `mount` and `effect` need markup of their own, and a store has none.",
            /// Markup.
            MoveToAComponent => "Move it into a component, whose body holds markup.",
            /// Any other statement.
            MoveToAStoreFunction => "Move it into a function of the store.",
            /// A declaration, like a `record`.
            MoveOutOfTheStore => "Move it out of the store, to the top level of the file.",
            /// An `import`.
            MoveToTheTopOfTheFile => "Move it to the top of the file, above every declaration.",

            // What to write where a union has `null` for a member (`S020`), which its own type
            // allows, where it's used, with a `?`.

            /// `«0»` is the union's type with its `?`.
            WriteUnionsNullable => "Leave it out, and write `«0»` where a value may be `null`.",
            /// The same, where the member before it is a function: `«0»` is that one, whose result
            /// may be `null`, and `«1»` the union's type with its `?`.
            NullOfAFunctionOrUnion => "If the function returns it, write `«0»`. Otherwise leave it out, and write `«1»` where a value may be `null`.",
            /// The same, where the other members are no members either: `«0»` is the union with a
            /// case for each.
            WriteUnionAndItsNullable => "Write a union, like «0», and `«1»` where a value may be `null`.",
            /// For the `?` of a member, `type string?`: `«0»` is the union's type with its own.
            WriteUnionNullableInstead => "Leave out the `?`, and write `«0»` where a value may be `null`.",

            /// The fix for an attribute after `export`: `«0»` is the attribute, and `«1»` the word
            /// it stands after.
            WriteItBefore => "Write `«0»` before `«1»`.",

            /// The fix for a word that touches the string after it: `«0»` is the word.
            SpaceBeforeString => "Put a space after `«0»`: a name that touches a string tags it.",

            // What's wrong with a newtype that has no parentheses (S178).

            /// `newtype Email = string`.
            ABaseGoesInParentheses => "a newtype's base type goes in parentheses",
            /// `newtype Id = string | number` and `newtype Point = { x: number }`.
            ANewtypeHoldsOneType => "a newtype holds one type",

            // What stands for a word of TypeScript's, after "Write".

            /// For `export default`.
            ExportAlone => "`export` alone",
            /// For `export { a }` and `export *`.
            ExportWhereDeclared => "`export` where each name is declared",
            /// For `import type`.
            ImportAlone => "`import` alone",
            /// For the `type` before one name in an import's braces.
            TheNameAlone => "the name alone",
            /// For `async`.
            TheFunctionWithoutIt => "the function without it: one that waits needs no word for it",
            /// For any other word that says how a declaration is kept, like `private static`.
            TheDeclarationWithoutIt => "the declaration without it",

            // A variable of `env` with the name that the server has for it.

            /// For a variable of `env` with the server's name for it: how it's written in `env`, and the
            /// environment variable `«1»` that this one reads.
            WriteForVariable => "Write `«0»`: it reads the variable `«1»`.",

            // An `export` of what's declared elsewhere.

            /// The fix for `export default Card`, `export { a }` and `export *`, in a file that takes no
            /// `export`.
            RemoveNeedlessExport => "Remove it: only server, client and worker files write `export`, and an import names the file that declares what it takes.",
        }
    };
}
