//! Every way of another language to write a type and a name, one line each, with the one error it
//! is and what to write instead (Declarations → Scope, the table of a type and a name written as in
//! another language). The name is always `a`.

/// A form, and what the error says about it.
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) written: &'static str,
    pub(super) slip: Slip,
    /// The type and the name as Laros writes them. For a type that has no name in Laros, or that
    /// isn't written, it's one it may hold. `Value` is the one to declare.
    pub(super) right: &'static str,
    /// Whether `any`, `unknown` or `object` is in it, which "there's no such name" for.
    pub(super) holds_anything: bool,
    /// What the file declares for the types it names.
    pub(super) beside: &'static str,
}

/// What's wrong in a form, and the text the error is at, where that isn't all of it.
#[derive(Debug, Clone, Copy)]
pub(super) enum Slip {
    /// The type comes after the name, and is one in Laros too, or a word that Laros has another for: the quick
    /// fix swaps the two.
    Order,
    /// The type comes after the name, and Laros writes it in another way or has none like it. One that has to be
    /// declared, like `string | number`, has another error.
    OrderAlone,
    /// A type stands before the name and after it. The first is the one that stays.
    Twice,
    /// A type as TypeScript writes it, and as Laros does.
    Type(&'static str, &'static str),
    /// Types joined with `|`, and the members of the union to declare for them.
    Joined(&'static str, &'static str),
    /// A word that starts a declaration elsewhere, whose row says what to write here.
    Word(&'static str),
    /// A type made out of others: joined with `&`, or with names of fields in it, which are no
    /// types.
    Fields(&'static str),
    /// Another language's names for types, in order, each with the error of its row in the table of words.
    Named(&'static [&'static str]),
    /// A type that already has a `?`, with the marks written after it.
    Marks(&'static str),
    /// `void`, which no variable has.
    Void,
}

impl Form {
    /// Whether `let` or `var` declares it, which a value that may change is.
    pub(super) fn changes(&self) -> bool {
        self.written.starts_with("let ") || self.written.starts_with("var ")
    }

    const fn of_anything(self) -> Self {
        Self {
            holds_anything: true,
            ..self
        }
    }

    const fn beside(self, beside: &'static str) -> Self {
        Self { beside, ..self }
    }
}

const fn form(written: &'static str, slip: Slip, right: &'static str) -> Form {
    Form {
        written,
        slip,
        right,
        holds_anything: false,
        beside: "",
    }
}

use Slip::{Fields, Joined, Marks, Named, Order, OrderAlone, Twice, Type, Void, Word};

const TWO_RECORDS: &str = "record User { string s }\nrecord Admin { string s }\n";
const THREE_RECORDS: &str =
    "record User { string s }\nrecord Admin { string s }\nrecord Team { string s }\n";

/// The forms that write the type before the name, as Laros does.
#[rustfmt::skip]
pub(super) const TYPE_FIRST: &[Form] = &[
    form("string[] a", Type("string[]", "List<string>"), "List<string> a"),
    form("string[]? a", Type("string[]?", "List<string>?"), "List<string>? a"),
    form("string?[] a", Type("string?[]", "List<string?>"), "List<string?> a"),
    form("string[][] a", Type("string[][]", "List<List<string>>"), "List<List<string>> a"),
    form("string[] | null a", Type("string[] | null", "List<string>?"), "List<string>? a"),
    form("(string | null)[] a", Type("(string | null)[]", "List<string?>"), "List<string?> a"),
    form("string | null a", Type("string | null", "string?"), "string? a"),
    form("string | undefined a", Type("string | undefined", "string?"), "string? a"),
    form("int[] a", Type("int[]", "List<number>"), "List<number> a"),
    form("String[] a", Type("String[]", "List<string>"), "List<string> a"),
    form("any[] a", Type("any[]", "List<string>"), "List<string> a").of_anything(),
    form("List<string[]> a", Type("string[]", "List<string>"), "List<List<string>> a"),
    form("() => string[] a", Type("string[]", "List<string>"), "() => List<string> a"),
    form("string | number a", Joined("string | number", "string | number"), "Value a"),
    form("string | number | null a", Joined("string | number | null", "string | number"), "Value? a"),
    form("User | Admin a", Joined("User | Admin", "type User | type Admin"), "Value a").beside(TWO_RECORDS),
    form("int a", Named(&["int"]), "number a"),
    form("int? a", Named(&["int"]), "number? a"),
    form("float a", Named(&["float"]), "number a"),
    form("Number a", Named(&["Number"]), "number a"),
    form("bool a", Named(&["bool"]), "boolean a"),
    form("Boolean a", Named(&["Boolean"]), "boolean a"),
    form("str a", Named(&["str"]), "string a"),
    form("char a", Named(&["char"]), "string a"),
    form("String a", Named(&["String"]), "string a"),
    form("Array<string> a", Named(&["Array"]), "List<string> a"),
    form("Array<int> a", Named(&["Array", "int"]), "List<number> a"),
    form("Vec<string> a", Named(&["Vec"]), "List<string> a"),
    form("ArrayList<string> a", Named(&["ArrayList"]), "List<string> a"),
    form("Record<string, number> a", Named(&["Record"]), "Map<string, number> a"),
    form("Dict<string, number> a", Named(&["Dict"]), "Map<string, number> a"),
    form("Dictionary<string, number> a", Named(&["Dictionary"]), "Map<string, number> a"),
    form("HashMap<string, number> a", Named(&["HashMap"]), "Map<string, number> a"),
    form("HashMap<string, int> a", Named(&["HashMap", "int"]), "Map<string, number> a"),
    form("HashSet<string> a", Named(&["HashSet"]), "Set<string> a"),
    form("Readonly<string> a", Named(&["Readonly"]), "string a"),
    form("List<Vec<string>> a", Named(&["Vec"]), "List<List<string>> a"),
    form("Pick<User, \"s\"> a", Fields("Pick<User, \"s\">"), "string a").beside(TWO_RECORDS),
    form("Omit<User, \"s\"> a", Fields("Omit<User, \"s\">"), "string a").beside(TWO_RECORDS),
    form("Omit<User, \"s\" | \"t\"> a", Fields("Omit<User, \"s\" | \"t\">"), "string a").beside(TWO_RECORDS),
    form("List<Pick<User, \"s\">> a", Fields("Pick<User, \"s\">"), "List<string> a").beside(TWO_RECORDS),
    form("User & Admin a", Fields("User & Admin"), "string a").beside(TWO_RECORDS),
    form("User & Admin & Team a", Fields("User & Admin & Team"), "string a").beside(THREE_RECORDS),
    form("List<User & Admin> a", Fields("User & Admin"), "List<string> a").beside(TWO_RECORDS),
    form("Partial<User> a", Named(&["Partial"]), "string a").beside(TWO_RECORDS),
    form("List<int> a", Named(&["int"]), "List<number> a"),
    form("Map<string, int> a", Named(&["int"]), "Map<string, number> a"),
    form("any a", Named(&["any"]), "string a"),
    form("unknown a", Named(&["unknown"]), "string a"),
    form("object a", Named(&["object"]), "string a"),
    form("string?? a", Marks("??"), "string? a"),
    form("void a", Void, "string a"),
];

/// The forms that write the type after the name, or a word before both. The types here are a few of each
/// kind: what the error says is the same for all of them.
#[rustfmt::skip]
pub(super) const OTHERS: &[Form] = &[
    form("a: string", Order, "string a"),
    form("a:string", Order, "string a"),
    form("a?: string", Order, "string? a"),
    form("a: string?", Order, "string? a"),
    form("a: int", Order, "number a"),
    form("a: String", OrderAlone, "string a"),
    form("a: List<string>", Order, "List<string> a"),
    form("a?: List<string>", Order, "List<string>? a"),
    form("a: () => string", Order, "() => string a"),
    form("a: string[]", OrderAlone, "List<string> a"),
    form("a: string[]?", OrderAlone, "List<string>? a"),
    form("a?: string[]", OrderAlone, "List<string>? a"),
    form("a: string | null", OrderAlone, "string? a"),
    form("a: Array<string>", OrderAlone, "List<string> a"),
    form("a: Record<string, any>", OrderAlone, "Map<string, string> a"),
    form("a: any", OrderAlone, "string a"),
    form("string a: string", Twice, "string a"),
    form("string a: number", Twice, "string a"),
    form("string? a: string | null", Twice, "string? a"),
    form("const a", Word("const"), "string a"),
    form("const string a", Word("const"), "string a"),
    form("const string[] a", Word("const"), "List<string> a"),
    form("const a: string", Word("const"), "string a"),
    form("const a: string[]", Word("const"), "List<string> a"),
    form("let a", Word("let"), "string a"),
    form("let string a", Word("let"), "string a"),
    form("let a: string", Word("let"), "string a"),
    form("var a", Word("var"), "string a"),
    form("var a: string", Word("var"), "string a"),
    form("final string a", Word("final"), "string a"),
    form("final a: string", Word("final"), "string a"),
];
