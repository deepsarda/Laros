//! The code table's T rows — Types, signatures, and declarations.
//!
//! One link of the chain `code/mod.rs` calls `define_codes!` through: this file's rows are
//! appended to the rows before them, in table order, and handed to the next macro named.

macro_rules! type_codes {
    ($next:ident $(, $rest:ident)* ; $($rows:tt)*) => {
        $next! {
            $($rest),* ;
            $($rows)*
            T001 {
                meaning: "type given the wrong number of type arguments",
                severity: Error,
                explain: "A generic type takes the number of type arguments listed in its declaration, like `List<string>` or `Map<string, number>`. A plain type or a type parameter takes none.",
            }
            T002 {
                meaning: "declaration that isn't a type used where a type goes",
                severity: Error,
                explain: "Only a `record`, `union`, `newtype`, `interface`, `collection`, type parameter, or built-in type can be written where a type is expected. Functions, components, constants, and other values cannot.",
            }
            T003 {
                meaning: "constraint or `impl` names something that isn't a usable interface",
                severity: Error,
                explain: "A `where` constraint and the interface of `impl Interface for Type` must name an interface. `Live<T>` is built in and cannot be written as a constraint or implemented by hand.",
            }
            T004 {
                meaning: "type implements the same interface more than once",
                severity: Error,
                explain: "A type can have only one `impl` block for a given interface, in the file that declares the type. Put all of that interface's functions in that one block.",
            }
            T005 {
                meaning: "`impl` block written for a declaration that cannot have methods",
                severity: Error,
                explain: "Only a `record`, a `union`, or a `newtype` can have an `impl` block. Functions, components, interfaces, and other declarations cannot.",
            }
            T006 {
                meaning: "method shares its name with a field, another method, or a built-in member",
                severity: Error,
                explain: "Each member name on a type can be used only once. A method cannot share its name with a field of its record, another method in any `impl` of the type, or a built-in member such as `with` or `value`.",
            }
            T007 {
                meaning: "parameter with a default written before a parameter without one",
                severity: Error,
                explain: "Required parameters come before optional parameters with defaults so callers can pass required values first by position and optional ones by name.",
            }
            T008 {
                meaning: "recursive type has no finite value",
                severity: Error,
                explain: "A `record`, `union`, or `newtype` must be able to hold a finite value. Make a recursive field nullable (`Category? parent`), hold it in a collection (`List<Category> children`), or give the union a base case that does not hold itself.",
            }
            T009 {
                meaning: "`impl` block is missing a function listed by its interface",
                severity: Error,
                explain: "An `impl Interface for Type` block must define every function the interface lists, with the same parameter and return types once `Self` is replaced by the type.",
            }
        }
    };
}
