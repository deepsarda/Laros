//! Correct code whose names and forms are those of another language's mistake: a type of the program's
//! own called `Array` or `Integer`, a record's value, a test with `is`, and lambdas. "A type of yours with
//! such a name is found first, as ever" (Language specification → Declarations → Scope).

use crate::assert_no_errors;

/// Names that another language, React or the browser has for a type, which a program may declare.
const NAMES: [&str; 40] = [
    "Any",
    "Array",
    "ArrayList",
    "Boolean",
    "CSSProperties",
    "ChangeEvent",
    "Char",
    "Class",
    "Dict",
    "Dictionary",
    "Dispatch",
    "Double",
    "Exception",
    "FC",
    "Float",
    "FormEvent",
    "Func",
    "HTMLDivElement",
    "HashMap",
    "HashSet",
    "Int",
    "Integer",
    "Long",
    "MouseEvent",
    "Node",
    "Number",
    "Object",
    "Omit",
    "Option",
    "Partial",
    "Pick",
    "ReactElement",
    "ReactNode",
    "ReadonlyArray",
    "Readonly",
    "Record",
    "RegExp",
    "String",
    "Vec",
    "Void",
];

/// Every place of a type, and the values that are written with its name. `§` is the type.
const USES: &str = concat!(
    "record Other { §? inner, List<§> all }\n",
    "union Either = type § | type Other\n",
    "function §? first(List<§> all, Map<string, §> named, (§) => § change) {\n",
    "  § made = § { title: \"a\", done: true }\n",
    "  mut §? found = null\n",
    "  for (§ one of all) { found = change(one) }\n",
    "  List<string> titles = all.map((§ one) => one.title)\n",
    "  return found ?? made\n",
    "}\n",
    "function string titleOf(Either e) {\n",
    "  if (e is §) { return e.title }\n",
    "  return match (e) {\n",
    "    § own => own.title\n",
    "    Other o => \"\"\n",
    "  }\n",
    "}\n",
    "component Show(§ a) {\n",
    "  mut §? b = null\n",
    "  <p>@{a.title}</p>\n",
    "}\n",
);

#[test]
fn a_type_that_the_file_declares_may_be_called_like_another_languages() {
    for name in NAMES {
        println!("{name}");
        let file = format!("record § {{ string title, boolean done }}\n{USES}");
        assert_no_errors(&[("components/a.component.lr", &file.replace('§', name))]);
    }
}

#[test]
fn a_type_that_the_file_imports_may_be_called_like_another_languages() {
    for name in NAMES {
        println!("{name}");
        let file = format!("import {{ § }} from \"../lib/b\"\n{USES}");
        assert_no_errors(&[
            ("components/a.component.lr", &file.replace('§', name)),
            (
                "lib/b.lr",
                &format!("record {name} {{ string title, boolean done }}\n"),
            ),
        ]);
    }
}

/// With type arguments, however many the other language's type takes.
#[test]
fn a_type_of_the_files_own_with_type_parameters_may_be_called_like_another_languages() {
    for name in [
        "Array", "Dict", "HashMap", "HashSet", "Option", "Record", "Vec",
    ] {
        println!("{name}");
        let one = concat!(
            "record §<T> { T first }\n",
            "function T firstOf<T>(§<T> a, List<§<string>> all) { return a.first }\n",
            "function §<number> made() {\n",
            "  §<number> a = § { first: 1 }\n",
            "  return a\n",
            "}\n",
        );
        let two = concat!(
            "record §<A, B> { A first, B second }\n",
            "function A firstOf<A, B>(§<A, B> a, §<string, List<number>> b) { return a.first }\n",
        );
        for file in [one, two] {
            assert_no_errors(&[("lib/a.lr", &file.replace('§', name))]);
        }
    }
}

#[test]
fn records_tests_lambdas_comparisons_and_cases_as_laros_writes_them_have_no_error() {
    let file = concat!(
        "record Circle { number r }\n",
        "record Square { number side }\n",
        "union Shape = type Circle | type Square\n",
        "union Plan = Free | Team(number seats)\n",
        "function number area(Shape s, List<Shape> all, number low, number high) {\n",
        "  Circle c = Circle { r: 1 }\n",
        "  number new = Circle { r: 2 }.r\n",
        "  if (s is Circle && s.r > low) { return s.r + new }\n",
        "  boolean both = s is Circle || s is Square\n",
        "  boolean between = low < high && high > (low)\n",
        "  List<Shape> round = all.filter((Shape one) => one is Circle)\n",
        "  List<number> sizes = round.map((Shape one) => if (one is Circle) one.r else high - low)\n",
        "  round.forEach((Shape one) => { log.info(\"@{one is Square}\") })\n",
        "  boolean last = s is Circle\n",
        "  c.r\n",
        "}\n",
        "function string named(Plan p) {\n",
        "  Plan other = Plan.Team(1)\n",
        "  if (p == Plan.Free || p == other) { return \"a::b\" }\n",
        "  return match (p) {\n",
        "    Plan.Free => \"free\"\n",
        "    Plan.Team(n) => \"@{n}\"\n",
        "  }\n",
        "}\n",
        "component Show(Shape s) {\n",
        "  <button on:click=@{() => log.info(\"a\")}>\n",
        "    @if (s is Circle) { <b>@{s.r}</b> }\n",
        "    @match (s) {\n",
        "      Circle found => <b>@{found.r}</b>\n",
        "      Square other => <i>@{other.side}</i>\n",
        "    }\n",
        "  </button>\n",
        "}\n",
    );
    assert_no_errors(&[("components/a.component.lr", file)]);
}

/// `static` is no keyword, so a value may have the name, and a line that ends with it is over: what's
/// below it declares a function (Lexical structure → Operators and punctuation).
#[test]
fn a_value_called_static_above_a_function_has_no_error() {
    let constants = concat!(
        "number static = 1\n",
        "number z = static\n",
        "function number f() { return z }\n",
        "number y = static\n",
        "export function number g() { return f() + y }\n",
    );
    let parameters = concat!(
        "function number g(number static) {\n",
        "  number x = static\n",
        "  function number h() { return x }\n",
        "  return h()\n",
        "}\n",
        "component A(number static) {\n",
        "  number w = static\n",
        "  function number h() { return w }\n",
        "  <p>@{h() + g(1)}</p>\n",
        "}\n",
    );
    assert_no_errors(&[
        ("lib/a.server.lr", constants),
        ("components/a.component.lr", parameters),
    ]);
}

/// Right as they stand: a value beside its type, whose name or whose own type arguments stand in brackets,
/// and a comparison, whose `<` opens none.
#[test]
fn a_typed_value_with_type_arguments_or_with_a_comparison_has_no_error() {
    for declaration in [
        "Map<string, number> m = make<string, number>(1)",
        "mut List<Map<string, number>> m = [make<string, number>(1)]",
        "boolean m = a < b",
        "List<boolean> m = [a < b, b > a]",
        "Map<string, dom.HTMLElement> m = make<string, dom.HTMLElement>(1)",
        "mut List<dom.HTMLElement> m = []",
        "Map<dom.HTMLElement, dom.Event> m = {}",
    ] {
        println!("{declaration}");
        let file = format!(
            "function Map<K, V> make<K, V>(number n) {{ return {{}} }}\nfunction void f(number a, number b) {{\n  {declaration}\n  log.info(m, a, b)\n}}\n"
        );
        assert_no_errors(&[("lib/a.lr", &file)]);
    }
}
