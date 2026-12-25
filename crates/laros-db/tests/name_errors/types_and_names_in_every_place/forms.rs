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
    /// The type comes after the name.
    Order,
    /// A type stands before the name and after it. The first is the one that stays.
    Twice,
    /// A type as TypeScript writes it, and as Laros does.
    Type(&'static str, &'static str),
    /// Types joined with `|`, and the members of the union to declare for them.
    Joined(&'static str, &'static str),
    /// A record or a list's items written where a type goes, and the record to declare for it.
    Record(&'static str, &'static str),
    /// A word that starts a declaration elsewhere, and nothing here.
    Word(&'static str),
    /// A type made out of others: joined with `&`, or with names of fields in it, which are no
    /// types.
    Fields(&'static str),
    /// A type of TypeScript's that makes another out of the one in its `< >`.
    Made(&'static str),
    /// A word that names no type in any language.
    NoType(&'static str),
    /// Another language's name for a type, and Laros's.
    Named(&'static str, &'static str),
    /// Another language's name for a type that Laros has none of.
    Nameless(&'static str),
    /// A type that already has a `?`, with the marks written after it.
    Marks(&'static str, &'static str),
    /// `void`, which no variable has.
    Void,
}

impl Form {
    /// Whether `let` or `var` declares it, which a value that may change is.
    pub(super) fn changes(&self) -> bool {
        self.written.starts_with("let ") || self.written.starts_with("var ")
    }

    /// Whether it's a word and a name alone, like `const a`, so no type is written in it.
    pub(super) fn names_no_type(&self) -> bool {
        matches!(self.slip, Slip::Word(word) if self.written.trim_start_matches(word) == " a")
    }

    /// Whether it joins texts alone, as `"x" | "y"` does. The union declared for it holds no data, so
    /// it has a text form (API reference → 5.2 The text-form rule).
    pub(super) fn joins_texts(&self) -> bool {
        matches!(self.slip, Slip::Joined(types, _) if types.starts_with('"'))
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

use Slip::{
    Fields, Joined, Made, Marks, Named, Nameless, NoType, Order, Record, Twice, Type, Void, Word,
};

const NAMED: Slip = Record("{ name: string }", "record Value { string name }");
const PAIR: Slip = Record(
    "[string, number]",
    "record Value { string first; number second }",
);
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
    form("int a", Named("int", "number"), "number a"),
    form("int? a", Named("int", "number"), "number? a"),
    form("float a", Named("float", "number"), "number a"),
    form("Number a", Named("Number", "number"), "number a"),
    form("bool a", Named("bool", "boolean"), "boolean a"),
    form("Boolean a", Named("Boolean", "boolean"), "boolean a"),
    form("str a", Named("str", "string"), "string a"),
    form("char a", Named("char", "string"), "string a"),
    form("String a", Named("String", "string"), "string a"),
    form("Array<string> a", Named("Array<string>", "List<string>"), "List<string> a"),
    form("Array<int> a", Named("Array<int>", "List<number>"), "List<number> a"),
    form("Vec<string> a", Named("Vec<string>", "List<string>"), "List<string> a"),
    form("ArrayList<string> a", Named("ArrayList<string>", "List<string>"), "List<string> a"),
    form("Record<string, number> a", Named("Record<string, number>", "Map<string, number>"), "Map<string, number> a"),
    form("Dict<string, number> a", Named("Dict<string, number>", "Map<string, number>"), "Map<string, number> a"),
    form("Dictionary<string, number> a", Named("Dictionary<string, number>", "Map<string, number>"), "Map<string, number> a"),
    form("HashMap<string, number> a", Named("HashMap<string, number>", "Map<string, number>"), "Map<string, number> a"),
    form("HashMap<string, int> a", Named("HashMap<string, int>", "Map<string, number>"), "Map<string, number> a"),
    form("HashSet<string> a", Named("HashSet<string>", "Set<string>"), "Set<string> a"),
    form("Readonly<string> a", Named("Readonly<string>", "string"), "string a"),
    form("List<Vec<string>> a", Named("Vec<string>", "List<string>"), "List<List<string>> a"),
    form("Pick<User, \"s\"> a", Fields("Pick<User, \"s\">"), "string a").beside(TWO_RECORDS),
    form("Omit<User, \"s\"> a", Fields("Omit<User, \"s\">"), "string a").beside(TWO_RECORDS),
    form("Omit<User, \"s\" | \"t\"> a", Fields("Omit<User, \"s\" | \"t\">"), "string a").beside(TWO_RECORDS),
    form("List<Pick<User, \"s\">> a", Fields("Pick<User, \"s\">"), "List<string> a").beside(TWO_RECORDS),
    form("User & Admin a", Fields("User & Admin"), "string a").beside(TWO_RECORDS),
    form("User & Admin & Team a", Fields("User & Admin & Team"), "string a").beside(THREE_RECORDS),
    form("List<User & Admin> a", Fields("User & Admin"), "List<string> a").beside(TWO_RECORDS),
    form("Partial<User> a", Made("Partial<User>"), "string a").beside(TWO_RECORDS),
    form("List<int> a", Named("int", "number"), "List<number> a"),
    form("Map<string, int> a", Named("int", "number"), "Map<string, number> a"),
    form("any a", Nameless("any"), "string a"),
    form("unknown a", Nameless("unknown"), "string a"),
    form("object a", Nameless("object"), "string a"),
    form("string?? a", Marks("string", "??"), "string? a"),
    form("void a", Void, "string a"),
];

/// The forms that write the type after the name, or a word before both.
#[rustfmt::skip]
pub(super) const OTHERS: &[Form] = &[
    form("a: string", Order, "string a"),
    form("a:string", Order, "string a"),
    form("a?: string", Order, "string? a"),
    form("a: string?", Order, "string? a"),
    form("a: string[]", Order, "List<string> a"),
    form("a: string[]?", Order, "List<string>? a"),
    form("a?: string[]", Order, "List<string>? a"),
    form("a: string | null", Order, "string? a"),
    form("a: string | undefined", Order, "string? a"),
    form("a: Array<string>", Order, "List<string> a"),
    form("a: Vec<string>", Order, "List<string> a"),
    form("a: Record<string, number>", Order, "Map<string, number> a"),
    form("a: Record<string, any>", Order, "Map<string, string> a").of_anything(),
    form("a: Pick<User, \"s\">", Fields("Pick<User, \"s\">"), "string a").beside(TWO_RECORDS),
    form("a: User & Admin", Fields("User & Admin"), "string a").beside(TWO_RECORDS),
    form("const a: User & Admin", Fields("User & Admin"), "string a").beside(TWO_RECORDS),
    form("let User & Admin a", Fields("User & Admin"), "string a").beside(TWO_RECORDS),
    form("a: Partial<User>", Fields("Partial<User>"), "string a").beside(TWO_RECORDS),
    form("const a: Omit<User, \"s\" | \"t\">", Fields("Omit<User, \"s\" | \"t\">"), "string a").beside(TWO_RECORDS),
    form("let a: Pick<User, \"s\">", Fields("Pick<User, \"s\">"), "string a").beside(TWO_RECORDS),
    form("a: Readonly<string>", Order, "string a"),
    form("const a: Record<string, number>", Word("const"), "Map<string, number> a"),
    form("let a: Record<string, any>", Word("let"), "Map<string, string> a").of_anything(),
    form("a: int", Order, "number a"),
    form("a: String", Order, "string a"),
    form("a: () => string", Order, "() => string a"),
    form("a: any", Order, "string a").of_anything(),
    form("a: unknown", Order, "string a").of_anything(),
    form("a: object", Order, "string a").of_anything(),
    form("a: any[]", Order, "List<string> a").of_anything(),
    form("string a: string", Twice, "string a"),
    form("string a: number", Twice, "string a"),
    form("List<string> a: string[]", Twice, "List<string> a"),
    form("string? a: string | null", Twice, "string? a"),
    form("a: string | number", Joined("string | number", "string | number"), "Value a"),
    form("a: string | number | null", Joined("string | number | null", "string | number"), "Value? a"),
    form("a: User | Admin", Joined("User | Admin", "type User | type Admin"), "Value a").beside(TWO_RECORDS),
    form("a: \"x\" | \"y\"", Joined("\"x\" | \"y\"", "X | Y"), "Value a"),
    form("a: \"1\" | \"2\"", Joined("\"1\" | \"2\"", "First | Second"), "Value a"),
    form("a: \"b) {\" | \"c | d\"", Joined("\"b) {\" | \"c | d\"", "B | CD"), "Value a"),
    form("a: \"draft\" | \"sent\" | null", Joined("\"draft\" | \"sent\" | null", "Draft | Sent"), "Value? a"),
    form("a: { name: string }", NAMED, "Value a"),
    form("a?: { name: string }", NAMED, "Value? a"),
    form("a: { name: string } | null", NAMED, "Value? a"),
    form("a: [string, number]", PAIR, "Value a"),
    form("a: void", Void, "string a"),
    form("const a", Word("const"), "string a"),
    form("const string a", Word("const"), "string a"),
    form("const string[] a", Word("const"), "List<string> a"),
    form("const a: string", Word("const"), "string a"),
    form("const a: string[]", Word("const"), "List<string> a"),
    form("const a: any", Word("const"), "string a").of_anything(),
    form("const a: string | number", Joined("string | number", "string | number"), "Value a"),
    form("const string | number a", Joined("string | number", "string | number"), "Value a"),
    form("const a: { name: string }", NAMED, "Value a"),
    form("let a", Word("let"), "string a"),
    form("let string a", Word("let"), "string a"),
    form("let a: string", Word("let"), "string a"),
    form("let a: any", Word("let"), "string a").of_anything(),
    form("let a: string | number", Joined("string | number", "string | number"), "Value a"),
    form("let a: [string, number]", PAIR, "Value a"),
    form("var a", Word("var"), "string a"),
    form("var string a", Word("var"), "string a"),
    form("var a: string", Word("var"), "string a"),
    form("readonly string a", NoType("readonly"), "string a"),
    form("readonly string[] a", NoType("readonly"), "List<string> a"),
    form("readonly a: string", NoType("readonly"), "string a"),
    form("final string a", NoType("final"), "string a"),
    form("final a: string", NoType("final"), "string a"),
];
