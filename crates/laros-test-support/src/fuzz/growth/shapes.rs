//! The shapes whose growth is measured: what nests, closed and unclosed, and what repeats, in
//! code, types, markup, strings, CSS and comments, well formed and refused.

use super::Shape;

/// A construct that nests: before, open n times, middle, close n times, after, each
/// repetition opening `levels` of the language's nesting levels.
pub(super) const fn nest(name: &'static str, levels: usize, parts: [&'static str; 5]) -> Shape {
    let [before, open, middle, close, after] = parts;
    Shape {
        name,
        levels,
        before,
        open,
        middle,
        close,
        after,
    }
}

/// A construct written in a row: before, the item n times, after.
pub(super) const fn row(name: &'static str, [before, item, after]: [&'static str; 3]) -> Shape {
    nest(name, 0, [before, item, "", "", after])
}

/// What opens a body to write statements in, or markup.
const BODY: &str = "function void f(boolean a) {\n";
const UI: &str = "component C(boolean a) {\n";
const TEXT: &str = "component C(boolean a) {\n<p>";
const CSS: &str = "component C() {\nstyle {\n";

/// Every construct alone, and the pairs of two that were slow once.
#[must_use]
pub fn shapes() -> Vec<Shape> {
    constructs()
        .chain(COMBINED)
        .chain(OPEN_IN_A_HOLE)
        .chain(BEHIND_A_STATEMENTS_WORD)
        .chain(TOO_MANY_IN_A_CALLBACK)
        .chain(LOOKED_AT_FROM_EACH_LEVEL)
        .chain(READ_WITH_A_TYPE)
        .chain(REPEATED)
        .copied()
        .collect()
}

/// Every construct.
pub(super) fn constructs() -> impl Iterator<Item = &'static Shape> {
    [
        NESTED,
        NESTED_MARKUP,
        UNCLOSED,
        CHAINS,
        DECLARATIONS,
        LISTS,
        MARKUP,
        REFUSED,
    ]
    .into_iter()
    .flatten()
}

/// Code that nests, whole.
#[rustfmt::skip]
const NESTED: &[Shape] = &[
    nest("parentheses", 1, ["number a = ", "(", "1", ")", "\n"]),
    nest("lists", 1, ["List<T> a = ", "[", "1", "]", "\n"]),
    nest("maps", 1, ["T a = ", "{ \"a\": ", "1", " }", "\n"]),
    nest("record literals", 1, ["T a = ", "T { a: ", "1", " }", "\n"]),
    nest("calls", 1, ["number a = ", "f(1, ", "1", ")", "\n"]),
    nest("indexes", 1, ["number a = ", "b[", "1", "]", "\n"]),
    nest("type arguments", 1, ["", "List<", "T", ">", " a = 1\n"]),
    nest("type arguments of another language", 1, ["", "Array<\n", "T", ">", " a = 1\n"]),
    nest("type arguments of a call", 1, ["number a = f<", "List<", "T", ">", ">(1)\n"]),
    nest("calls with type arguments", 1, ["number a = ", "f<T>(", "1", ")", "\n"]),
    nest("function types", 1, ["function void f(", "(", "T", ") => void", " a) {}\n"]),
    nest("comparisons in parentheses", 1, ["number a = ", "(A < ", "1", ")", "\n"]),
    nest("blocks", 1, [BODY, "if (a) {\n", "g()\n", "}\n", "}\n"]),
    nest("blocks of an else", 1, [BODY, "if (a) {} else {\n", "g()\n", "}\n", "}\n"]),
    nest("functions in functions", 1, ["", "function void f() {\n", "g()\n", "}\n", ""]),
    nest("lambdas with a block", 1, ["T a = ", "() => { return ", "1", " }", "\n"]),
    nest("lambdas as arguments", 1, ["T a = ", "f((T x) => ", "x", ")", "\n"]),
    nest("matches", 1, ["T a = ", "match (b) { _ => ", "1", " }", "\n"]),
    nest("patterns", 1, ["T a = match (b) {\n", "A(", "_", ")", " => 1\n}\n"]),
    nest("string holes", 1, ["string a = ", "\"@{", "1", "}\"", "\n"]),
    nest("string holes with two pairs of braces", 2, ["string a = ", "\"@{{ ", "1", " }}\"", "\n"]),
    nest("comments", 0, ["", "<!-- a ", "", " -->", "\n"]),
];

/// Markup and CSS that nest, whole.
#[rustfmt::skip]
const NESTED_MARKUP: &[Shape] = &[
    nest("elements", 1, [UI, "<p>", "text", "</p>", "\n}\n"]),
    nest("components", 1, [UI, "<Card>\n", "text", "</Card>", "\n}\n"]),
    nest("markup holes", 2, [UI, "<p>@{", "1", "}</p>", "\n}\n"]),
    nest("attribute holes", 2, [UI, "<Card a=@{", "1", "}></Card>", "\n}\n"]),
    nest("markup ifs", 2, [UI, "<p>@if (a) {\n", "1", "\n}</p>", "\n}\n"]),
    nest("markup fors", 2, [UI, "<p>@for (T b of c; key b.id) {\n", "1", "\n}</p>", "\n}\n"]),
    nest("CSS blocks", 1, [CSS, ".a {\n", "color: red;\n", "}\n", "}\n}\n"]),
    nest("CSS functions", 1, [CSS, ".a { b: calc(", "1px", "); }", "\n}\n}\n"]),
];

/// What nests, never closed.
#[rustfmt::skip]
const UNCLOSED: &[Shape] = &[
    nest("unclosed parentheses", 1, ["number a = ", "(", "", "", ""]),
    nest("unclosed parentheses on lines", 1, ["number a = ", "(\n", "1", "", "\n"]),
    nest("unclosed lists", 1, ["List<T> a = ", "[", "", "", ""]),
    nest("unclosed maps", 1, ["T a = ", "{ \"a\": ", "", "", ""]),
    nest("unclosed braces", 1, ["T a = ", "{", "", "", ""]),
    nest("unclosed record literals", 1, ["T a = ", "T { a: ", "", "", ""]),
    nest("unclosed calls", 1, ["number a = ", "f(", "", "", ""]),
    nest("unclosed arguments", 1, ["number a = ", "f(1, ", "", "", ""]),
    nest("unclosed indexes", 1, ["number a = ", "b[", "", "", ""]),
    nest("unclosed type arguments", 1, ["", "List<", "", "", ""]),
    nest("unclosed type arguments of a call", 1, ["number a = f<", "List<", "", "", ""]),
    nest("unclosed type arguments in a value", 1, ["number a = ", "A<", "", "", ""]),
    nest("unclosed lambdas", 1, ["T a = ", "() => { ", "", "", ""]),
    nest("unclosed parameter lists", 1, ["T a = ", "(T x, ", "", "", ""]),
    nest("unclosed blocks", 1, [BODY, "if (a) {\n", "", "", ""]),
    nest("unclosed conditions", 1, [BODY, "if (", "", "", ""]),
    nest("unclosed functions", 1, ["", "function void f() {\n", "", "", ""]),
    nest("unclosed matches", 1, ["T a = ", "match (b) { _ => ", "", "", ""]),
    nest("unclosed string holes", 1, ["string a = ", "\"@{", "", "", ""]),
    nest("unclosed comments", 0, ["", "<!-- ", "", "", ""]),
    nest("unclosed elements", 1, [UI, "<p>", "", "", ""]),
    nest("unclosed tags", 1, [UI, "<p ", "", "", ""]),
    nest("unclosed markup holes", 2, [UI, "<p>@{", "", "", ""]),
    nest("unclosed attribute holes", 2, [UI, "<Card a=@{", "", "", ""]),
    nest("unclosed quoted attribute holes", 2, [UI, "<Card a=\"@{", "", "", ""]),
    nest("unclosed markup ifs", 2, [UI, "<p>@if (a) {\n", "", "", ""]),
    nest("unclosed CSS blocks", 1, [CSS, ".a {\n", "", "", ""]),
    nest("closers of other brackets", 1, [BODY, "g(", "1", " ] }", "\n"]),
];

/// Values and statements one after another, with no counted nesting.
#[rustfmt::skip]
const CHAINS: &[Shape] = &[
    row("a sum", ["number a = 1", " + 1", "\n"]),
    row("a chain of ??", ["number a = b", " ?? b", "\n"]),
    row("comparisons", ["boolean a = b", " == b", "\n"]),
    row("type tests", ["boolean a = b", " is T && b", "\n"]),
    row("negations", ["boolean a = ", "!", "b\n"]),
    row("minuses", ["number a = ", "- ", "b\n"]),
    row("awaits", ["number a = ", "await ", "b\n"]),
    row("raises", ["number a = ", "raise ", "b\n"]),
    row("method calls", ["number a = b", ".f()", "\n"]),
    row("field reads", ["number a = b", "?.c", "\n"]),
    row("calls of calls", ["number a = f", "()", "\n"]),
    row("question marks", ["number a = f()", "?", "\n"]),
    row("lambdas", ["T a = ", "(T x) => ", "1\n"]),
    nest("if values in then-branches", 0, ["T a = ", "if (b) ", "1", " else 2", "\n"]),
    row("else if values", ["T a = if (b) 1", " else if (b) 1", " else 2\n"]),
    row("if values with no else", ["T a = ", "if (b) ", "1\n"]),
    row("else ifs", [BODY, "if (a) {} else ", "{}\n}\n"]),
    row("else ifs in markup", [TEXT, "@if (a) {} else ", "if (a) {}</p>\n}\n"]),
    row("an else if chain in markup", ["component C(boolean a) {\n<p>@if (a) {}", " else if (a) {}", "</p>\n}\n"]),
    row("statements", [BODY, "g()\n", "}\n"]),
    row("statements on one line", [BODY, "g(); ", "}\n"]),
    row("statement ifs", [BODY, "if (a) {}\n", "}\n"]),
    row("locals", [BODY, "number b# = 1\n", "}\n"]),
    row("locals of one name", [BODY, "number b = 1\n", "}\n"]),
    row("locals that read a local", [BODY, "number b# = b0\n", "}\n"]),
    row("undeclared names", [BODY, "b#\n", "}\n"]),
    row("one undeclared name", [BODY, "b\n", "}\n"]),
    row("comparisons with a type's name", [BODY, "if (A < b) {}\n", "}\n"]),
    row("statements that compare a type's name", [BODY, "A < b\n", "}\n"]),
    row("comparisons that read as calls", [BODY, "g(A < B, C > (d))\n", "}\n"]),
];

/// Declarations and imports.
#[rustfmt::skip]
const DECLARATIONS: &[Shape] = &[
    row("functions", ["", "function void f#() {}\n", ""]),
    row("functions of one name", ["", "function void f() {}\n", ""]),
    row("values", ["", "number a# = 1\n", ""]),
    row("exports", ["", "export number a# = 1\n", ""]),
    row("imports", ["", "import { a# } from \"./b\"\n", ""]),
    row("component declarations", ["", "component C#() { <C# /> }\n", ""]),
    row("records", ["", "record R# { number a }\n", ""]),
    row("state", [UI, "mut number b# = 1\n", "}\n"]),
    row("derived values that read a state", [UI, "derived number b# = b0\n", "}\n"]),
    row("functions of a component", [UI, "function void f#() { f0() }\n", "}\n"]),
];

/// Items with commas or lines between them.
#[rustfmt::skip]
const LISTS: &[Shape] = &[
    row("list items", ["List<number> a = [", "1, ", "]\n"]),
    row("arguments", ["number a = f(", "1, ", "1)\n"]),
    row("named arguments", ["number a = f(", "b#: 1, ", "c: 1)\n"]),
    row("compared arguments", ["number a = f(", "A < B, ", "1)\n"]),
    row("map entries", ["T a = { ", "\"b#\": 1, ", "\"c\": 1 }\n"]),
    row("fields of a literal", ["T a = T { ", "b#: 1, ", "c: 1 }\n"]),
    row("parameters", ["function void f(", "T a#, ", "T b) {}\n"]),
    row("parameters of one name", ["function void f(", "T a, ", "T a) {}\n"]),
    row("parameters of a lambda", ["T b = (", "T a#, ", "T b) => 1\n"]),
    row("values in parentheses", ["T b = (", "a#, ", "b)\n"]),
    row("type arguments in a row", ["Map<", "T, ", "T> a = 1\n"]),
    row("type parameters", ["function void f<", "T#, ", "U>() {}\n"]),
    row("types in a clause", ["function void f() uses ", "T#, ", "U {}\n"]),
    row("clauses", ["function void f()", " uses T#", " {}\n"]),
    row("fields", ["record R {\n", "number a#\n", "}\n"]),
    row("fields of one name", ["record R {\n", "number a\n", "}\n"]),
    row("cases", ["union U = A", " | A#", "\n"]),
    row("case fields", ["union U = A(", "number a#, ", "number b)\n"]),
    row("named cases with a named field", ["union U = A", " | @named(\"b#\") B#(@named(\"c#\") number c)", "\n"]),
    row("named fields", ["record R {\n", "@named(\"b#\") number a#\n", "}\n"]),
    nest("types in a union", 0, ["", "record R# { number a }\n", "union U = type string", " | type R#", "\n"]),
    row("methods", ["impl R {\n", "function void f#() {}\n", "}\n"]),
    row("imported names", ["import { ", "a#, ", "b } from \"./c\"\n"]),
    row("match arms", ["T a = match (b) {\n", "A# => 1\n", "}\n"]),
    row("alternatives", ["T a = match (b) {\nA", " | A#", " => 1\n}\n"]),
    row("attributes", ["", "@public ", "function void f() {}\n"]),
    row("attributes with arguments", ["", "@allow(a) ", "function void f() {}\n"]),
    row("attributes of a raw route", ["", "@get(\"/a\") ", "function void f() {}\n"]),
    row("cases with an attribute", ["union U = B", " | @status(404) A#", "\n"]),
    row("arguments of an attribute", ["@reads(", "T#, ", "T) function void f() {}\n"]),
    row("design tokens", ["tokens {\n", "a# { b: 1px }\n", "}\n"]),
    row("config entries", ["config {\n", "a#: 1\n", "}\n"]),
];

/// Markup, strings, CSS and comments in a row.
#[rustfmt::skip]
const MARKUP: &[Shape] = &[
    row("sibling elements", [UI, "<p>x</p>\n", "}\n"]),
    row("void elements", [UI, "<br>", "\n}\n"]),
    row("child elements", [TEXT, "<b>x</b>", "</p>\n}\n"]),
    row("child ifs", [TEXT, "@if (a) {}\n", "</p>\n}\n"]),
    row("child holes", [TEXT, "@{a} ", "</p>\n}\n"]),
    row("values in two pairs of braces", [TEXT, "@{{ a }} ", "</p>\n}\n"]),
    row("second pairs of braces that stay open", [TEXT, "@{{ a ", "</p>\n}\n"]),
    row("words", [TEXT, "word ", "</p>\n}\n"]),
    row("escaped at signs", [TEXT, "\\@", "</p>\n}\n"]),
    row("escaped insertions", [TEXT, "\\@{", "</p>\n}\n"]),
    row("backslashes before a sign", [TEXT, "\\", "{</p>\n}\n"]),
    row("entities", [TEXT, "&amp; ", "</p>\n}\n"]),
    row("tag attributes", ["component C() {\n<p", " a#=\"1\"", "></p>\n}\n"]),
    row("tag attributes of one name", ["component C() {\n<p", " a", "></p>\n}\n"]),
    row("holes of an attribute", ["component C(T a) {\n<p id=\"", "@{a}", "\"></p>\n}\n"]),
    row("names in braces of an attribute", ["component C(T a) {\n<p id=\"", "{a}", "\"></p>\n}\n"]),
    row("backslashes of an attribute", ["component C(T a) {\n<p id=\"", "\\", "@{a}\"></p>\n}\n"]),
    row("escapes", ["string a = \"", "\\n", "\"\n"]),
    row("holes of a string", ["string a = \"", "@{b}", "\"\n"]),
    row("second pairs of braces that stay open in a string", ["string a = \"", "@{{ b ", "\"\n"]),
    row("lines of a string", ["string a = \"\"\"\n", "text\n", "\"\"\"\n"]),
    row("CSS rules", [CSS, ".a#, b > c { color: red }\n", "}\n}\n"]),
    row("CSS declarations", ["component C() {\nstyle {\n.a {\n", "color: red;\n", "}\n}\n}\n"]),
    row("CSS urls", ["component C() {\nstyle {\n.a {\n", "b: url(c.png);\n", "}\n}\n}\n"]),
    row("comments in a row", ["", "<!-- a -->\n", ""]),
    row("comments above a declaration", ["", "<!-- a -->\n", "number a = 1\n"]),
    row("comments in code", ["number a = ", "<!-- a --> ", "1\n"]),
    row("blank lines", ["number a = 1\n", "\n", "number b = 1\n"]),
    row("spaces", ["number a =", " ", "1\n"]),
    row("one long name", ["number a = ", "b", "\n"]),
    row("wide characters and undeclared names on a line", [BODY, "\"éééééééé\" + b; ", "\n}\n"]),
];

/// What the language refuses, over and over: each is an error to find, place and print.
#[rustfmt::skip]
const REFUSED: &[Shape] = &[
    row("stray parentheses", [BODY, ") ", "\n}\n"]),
    row("stray braces", ["", "} ", "\n"]),
    row("stray braces on lines", ["", "}\n", ""]),
    row("stray closing tags", [UI, "</p>\n", "}\n"]),
    row("stray elses", [BODY, "else ", "\n}\n"]),
    row("stray ats", [BODY, "@if ", "\n}\n"]),
    row("commas", ["number a = f(", ",", ")\n"]),
    row("dots with no name", ["number a = b", ". ", "\n"]),
    row("less-thans", ["number a = b", " <", "\n"]),
    row("less-thans in markup", [TEXT, "< ", "</p>\n}\n"]),
    row("names in a row", ["number a = ", "b ", "\n"]),
    row("types in a row", [BODY, "T ", "\n}\n"]),
    row("types in a row at the top", ["", "T ", "\n"]),
    row("strings with no end", [BODY, "\"a\n", "}\n"]),
    row("strings of several lines with no end", ["string a = ", "\"\"\"a ", ""]),
    row("JavaScript's holes of a string", ["string a = \"", "${b}", "\"\n"]),
    row("JavaScript's holes of a path", ["import \"", "${b}", "\"\n"]),
    row("JavaScript's holes of a pattern", [BODY, "match (a) { \"${b}\" => 1 }\n", "}\n"]),
    row("JavaScript's holes of page text", [TEXT, "${a} ", "</p>\n}\n"]),
    row("JavaScript's escaped holes of a string", ["string a = \"", "\\${b", "\"\n"]),
    row("backquotes", [BODY, "`a` ", "\n}\n"]),
    row("letters no name may hold", [BODY, "é ", "\n}\n"]),
    row("null characters", [BODY, "\0", "\n}\n"]),
    row("strict equalities", ["boolean a = b", " === b", "\n"]),
    row("conditionals", ["number a = b", " ? 1 : b", "\n"]),
    row("nested conditionals", ["number a = ", "b ? ", "1\n"]),
    row("increments", [BODY, "a++\n", "}\n"]),
    row("shifts", ["number a = b", " >> b", "\n"]),
    row("spreads", ["T a = [", "...b, ", "]\n"]),
    row("records with no comma between them", ["T a = [\n", "{ b: 1 }\n", "]\n"]),
    row("records with no comma in a list left open", ["T a = [\n", "{ b: 1 }\n", ""]),
    row("records with every second comma missing", ["T a = [\n", "{ b: 1 }\n{ b: 1 },\n", "]\n"]),
    row("line comments", ["", "// a\n", ""]),
    row("block comments", ["number a = ", "/* a */ ", "1\n"]),
    row("function words", ["", "function ", "\n"]),
    row("import words", ["", "import ", "\n"]),
    row("export words", ["", "export ", "\n"]),
    row("component words", ["", "component ", "\n"]),
    row("union words", ["", "union ", "\n"]),
    row("assignments", [BODY, "a = ", "\n}\n"]),
    row("colons", ["T a = { ", "b: ", "1 }\n"]),
    row("numbers with a letter", [BODY, "1x ", "\n}\n"]),
    row("ats of CSS", [CSS, "@media ", "\n}\n}\n"]),
    row("CSS closers", [CSS, ") ", "}\n}\n"]),
    row("CSS quotes", [CSS, "\"c\n", "}\n}\n"]),
];

/// Two constructs, one after the other or in turns, that took time quadratic in the text while each
/// alone didn't.
///
/// One text that's known to take more than linear time isn't here: calls around holes of strings,
/// each closed in the right order, with a line below that's indented deeper, or
/// `"number a = " + "g(" * n + "\"@{" * n + "1" + " ) }" * n + "\n      x\n"`. Its time per level grows
/// about threefold up to the nesting limit and no further, since what's past the limit isn't read
/// as code. So the whole text stays at about 0.1 s in a debug build. Without the deeper line it's
/// linear.
#[rustfmt::skip]
const COMBINED: &[Shape] = &[
    nest("blank lines before a sum", 0, ["number a =\n", "\n", "1", " + 1", "\n"]),
    nest("comments before a sum", 0, ["number a = ", "<!-- a -->", "1", " + 1", "\n"]),
    nest("spaces before arguments", 0, ["number a =\n", " ", "f(", "(1),", ")\n"]),
    nest("holes in a list before closing tags", 2, ["T a = [", "@{", "", "0x</p>", "]\n"]),
    nest("lambdas before equals signs", 0, [BODY, "(a) => ", "", " = ", "\n}\n"]),
    nest("type tests of unclosed calls", 1, [BODY, " is f(a: ", "", "", "\n}\n"]),
    row("backquotes before comparisons in a hole", ["component A() {\n  <p>@{ ", "`A< ", " }</p>\n}\n"]),
    row("comparisons in a hole", ["component A() {\n  <p>@{ ", "A<b ", " }</p>\n}\n"]),
    row("strings of a hole that goes on below", ["component C() {\n<p>@{f(", "\"a @{b}\", ", "1)\n.g(<b>x</b>)}</p>\n}\n"]),
    row("strings below a hole left open", ["component C() {\n<p>@{a\nb ", "\"c @{d}\" ", "</p>\n}\n"]),
    row("holes left open above a string", [TEXT, "@{a\nb \"c } d\" ", "</p>\n}\n"]),
    nest("strings of a page's hole in each other", 1, [TEXT, "@{\"", "1", "\"}", "</p>\n}\n"]),
    nest("elements in the strings of page holes", 3, [UI, "<p>@{\"@{", "1", "}\"}</p>", "\n}\n"]),
    nest("strings of several lines in page holes left open", 1, [TEXT, "@{ \"\"\"\" ", "@{ \"", "", ""]),
    row("returns behind && on a component's first line", ["component A() {", "&&return ", "\n}\n"]),
    row("slashes in brackets, each of which could open a pattern", ["T a = b", "[,/]", "\n"]),
];

/// What each line leaves open in a string's hole or in braces. A search for where that ends once went on
/// to the end of the file, for each line again, and stopped the parser on the longest.
#[rustfmt::skip]
const OPEN_IN_A_HOLE: &[Shape] = &[
    row("block comments that open in a string's hole", [BODY, "a(\"@{/* }\")\n", "}\n"]),
    row("comments that open in a string's hole", [BODY, "a(\"@{<!-- }\")\n", "}\n"]),
    row("line comments that open in a string's hole", [BODY, "a(\"@{// }\")\n", "}\n"]),
    row("elements that open in a string's hole", [BODY, "a(\"@{<p>\")\n", "}\n"]),
    row("tags that open in a string's hole", [BODY, "a(\"@{<p \")\n", "}\n"]),
    row("comments that open in a loop's header", [BODY, "for (\"@{<!-- }\") { }\n", "}\n"]),
    row("comments that open in a returned string", [UI, "return \"@{<!-- }\"\n", "}\n"]),
    row("comments that open in a pattern's default", [BODY, "const { k = \"@{<!-- }\" } = x\n", "}\n"]),
    row("block comments that open in a pattern's default", [BODY, "const { k = \"@{/* }\" } = x\n", "}\n"]),
    row("comments that open in a lambda's pattern", [BODY, "g(({ a: \"@{<!-- }\" }) => b)\n", "}\n"]),
    row("block comments that open in a lambda's pattern", [BODY, "g(({ a: \"@{/* }\" }) => b)\n", "}\n"]),
    row("comments that open in an attribute", [BODY, "<p a={{<!-- }\n", "}\n"]),
    row("block comments that open in an attribute", [BODY, "<p a={{/* }\n", "}\n"]),
    row("attributes that open in a pattern's default", [BODY, "const { k = \"@{<p a=\" }\"\n", "}\n"]),
    row("attributes that open in a lambda's pattern", [BODY, "g(({ a: \"@{<p a=\" }\"\n", "}\n"]),
    row("tags that open in an unclosed pattern", [BODY, "const { k = \"@{<p \n", "}\n"]),
    row("tags that open in an unclosed map", [BODY, "a({ \"k\": \"@{<p \n", "}\n"]),
];

/// Text in the parentheses behind a word that starts a statement in another language. With a block behind
/// them it's that statement, and with none a call, so each call has its `)` looked for before it's read.
///
/// Of an element, 1,000 bytes are read ahead at most. The ones that nest have a text that makes each level long,
/// so that the smaller of the two texts to time is past that bound too.
#[rustfmt::skip]
const BEHIND_A_STATEMENTS_WORD: &[Shape] = &[
    row("calls named catch with a string", [BODY, "catch(\") {\")\n", "}\n"]),
    row("calls named catch with an open quote", [BODY, "catch(\")\n", "}\n"]),
    row("calls named catch with an element", [BODY, "catch(<p>\") \\{</p>)\n", "}\n"]),
    row("calls named catch with an open element", [BODY, "catch(<p>\") \\{)\n", "}\n"]),
    row("calls named catch with an open tag", [BODY, "catch(<p \n", "}\n"]),
    row("calls named catch with an open attribute", [BODY, "catch(<p a=\"@{b}\n", "}\n"]),
    row("calls named catch with an element in braces", [BODY, "catch({ \"a\": <p>\") \\{</p> })\n", "}\n"]),
    row("strings of a call named catch", ["function void f() {\ncatch(", "\") {\", ", "1)\n}\n"]),
    row("open quotes of a call named catch", ["function void f() {\ncatch(", "\" ", ")\n}\n"]),
    row("open quotes on lines of a call named catch", ["function void f() {\ncatch(", "\"\n", ")\n}\n"]),
    row("elements of a call named catch", ["function void f() {\ncatch(", "<p>\") \\{</p>, ", "1)\n}\n"]),
    row("holes of an element in a call named catch", ["function void f() {\ncatch(<p a=\"", "@{b(\") {\")}", "\">c</p>)\n}\n"]),
    nest("calls named catch in each other", 1, [BODY, "catch(", "\") {\"", ")", "\n}\n"]),
    nest("calls named catch in strings", 2, [BODY, "catch(\"@{", "1", "}\")", "\n}\n"]),
    nest("calls named catch in elements", 3, [BODY, "catch(<p>text of a page that makes this level a long one @{", "1", "}</p>)", "\n}\n"]),
    nest("unclosed calls named catch in elements", 3, [BODY, "catch(<p>text of a page that makes this level a long one @{", "", "", ""]),
];

/// A `)` too many in a callback over several lines. What tells is the line where the callback closes, which
/// is looked for below the `)`, past every line and every blank one between them.
#[rustfmt::skip]
const TOO_MANY_IN_A_CALLBACK: &[Shape] = &[
    row("parentheses too many in a callback", ["function void f() {\ng(() => {\n", "  h(1))\n\n", "})\n}\n"]),
    nest("callbacks in each other with a parenthesis too many", 2, [BODY, "g(() => {\n", "h(1)", "\nh(1))\n})", "\n}\n"]),
];

/// What's looked at from each level, for 1,000 bytes or so at most. If no look used what another one has found,
/// the time would grow with the square of the text up to that length, and no further. So that shows only where
/// the smaller text is shorter. With 4 levels each, there are 30 of them in it, and 240 in the larger one.
///
/// The strings nest no deeper, however many there are. They say 4 only for that length.
#[rustfmt::skip]
const LOOKED_AT_FROM_EACH_LEVEL: &[Shape] = &[
    nest("callbacks in lists in each other with a parenthesis too many", 4, [BODY, "g([[() => {\n", "h(1)", "\nh(1))\n}]])", "\n}\n"]),
    nest("strings in holes left open in each other", 4, ["component A() {\n", "{@{ \"\"\"\" ", "", "", ""]),
];

/// Values that hold a value whose type depends on what's around it, in each other. Read twice at each level, once
/// alone and once with the type, the value in the middle would be read again and again: twice as often with each level.
///
/// Each of these is read in a place of its own, and there's one for each. A case like `Low` can't be read before its
/// type is known, which leads to more of those places than a number does.
#[rustfmt::skip]
const READ_WITH_A_TYPE: &[Shape] = &[
    nest("cases with a ?? in each other", 1, ["T a = ", "Low ?? (", "1", ")", "\n"]),
    nest("lists of cases", 1, ["List<T> a = ", "[Low, ", "Low", "]", "\n"]),
    nest("lists of cases whose type is nowhere", 1, [BODY, "[Low, ", "Low", "]", "\n}\n"]),
    nest("matches with a block in an arm", 2, ["T a = ", "match (b) { A => Low, _ => { ", "1", " } }", "\n"]),
    nest("if values with a block behind a ??", 1, [BODY, "Low ?? if (b) { ", "Low", " } else Low", "\n}\n"]),
    nest("calls of a generic function", 1, ["function T first<T>(T a) { return a }\nnumber a = ", "first(", "1", ")", "\n"]),
    nest("lambdas of a method of a list", 1, ["List<number> b = [1]\nT a = ", "b.map((number x) => ", "1", ")", "\n"]),
];

/// The same name again and again in one declaration. Each but the first has an error, whose place was
/// once found by counting from the declaration's start.
#[rustfmt::skip]
const REPEATED: &[Shape] = &[
    row("one setting", ["config {\n", "a: 1\n", "}\n"]),
    row("one setting of a block", ["config {\nb {\n", "a: 1\n", "}\n}\n"]),
    row("one variable of env", ["config {\nenv {\n", "string a\n", "}\n}\n"]),
    row("one field", ["record R {\n", "string a\n", "}\n"]),
    row("one case", ["union U = B", " | A", "\n"]),
    row("one field of a case", ["union U = B(", "string a, ", "string b)\n"]),
    row("one parameter", ["function void f(", "string a, ", "string b) {}\n"]),
    row("one type parameter", ["function void f<", "T, ", "U>() {}\n"]),
    row("one group of tokens", ["tokens {\n", "a { b: 1px }\n", "}\n"]),
    row("one token", ["tokens {\na {\n", "b: 1px\n", "}\n}\n"]),
    row("one imported name", ["import { ", "a, ", "b } from \"~/a\"\n"]),
    row("one declaration", ["", "number a = 1\n", ""]),
    row("one name in a body", [BODY, "number a = 1\n", "}\n"]),
    row("one attribute", ["component C() {\n<p ", "id=\"a\" ", ">b</p>\n}\n"]),
];
