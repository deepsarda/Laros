//! "It also puts each word wherever a name can stand: a variable, a parameter, a field, a member, a
//! map's key, an import, and text in a page or a string. Those give no error" (`docs/errors.md`, How a
//! message is tested). "As with the names above, one that your file declares or imports is yours" (API
//! reference → 3.10 JavaScript globals and what replaces them).
//!
//! `places.rs` has the other half: without the declaration, each of these words has its error.

use std::collections::BTreeSet;

use laros_diagnostics::words::all;
use laros_syntax::SyntaxKind;

use super::{File, assert_all};

const LR: &str = "lib/a.lr";
const OTHER: &str = "lib/b.lr";
const COMPONENT: &str = "components/a.component.lr";

fn words() -> BTreeSet<&'static str> {
    all().flat_map(|(_, row)| row.words).copied().collect()
}

/// Whether a program may call something of its own so: not `===`, `new Map` or Laros's own `null`.
fn may_be_a_name(word: &str) -> bool {
    let letters = |c: char| c.is_ascii_alphanumeric() || c == '_';
    word.starts_with(|c: char| c.is_ascii_alphabetic())
        && word.chars().all(letters)
        && !SyntaxKind::from_keyword(word).is_reserved_keyword()
}

/// Every word that's a name: of a dotted one, like `process.env`, the first part.
fn names() -> BTreeSet<&'static str> {
    let first = |word: &'static str| word.split_once('.').map_or(word, |(first, _)| first);
    let names = words().into_iter().map(first);
    names.filter(|name| may_be_a_name(name)).collect()
}

/// Every word that's a name, and of a dotted one all parts: `env` may be a member of anything.
fn names_and_members() -> BTreeSet<&'static str> {
    let names = words().into_iter().flat_map(|word| word.split('.'));
    names.filter(|name| may_be_a_name(name)).collect()
}

/// Types, components and cases start with a capital letter, and values and functions don't.
fn is_capitalized(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_uppercase())
}

/// Files that declare the value `§` and use it in every way: by itself, before a sign, before a member,
/// called, in a string, and alone on a line right before a declaration, which could read as one of
/// another language's, like `default` or `public` there.
const VALUES: [&[File<'_>]; 22] = [
    &[(
        LR,
        "function void go(number §) { log.info(§, § + 1, §.size, \"@{§}\", §.go(1)) }\n",
    )],
    &[(
        LR,
        "function void go(number a, number § = 1) {\n  §\n  log.info(a, §)\n}\n",
    )],
    &[(
        LR,
        "function void go((number) => number §) { log.info(§(1), §) }\n",
    )],
    &[(
        LR,
        "function void go() {\n  number § = 1\n  log.info(§, § == 2, [§], a: §)\n}\n",
    )],
    &[(
        LR,
        "function void go() {\n  mut number § = 1\n  § = § + 1\n  § += 2\n  log.info(§)\n}\n",
    )],
    &[(
        LR,
        "function void go(List<number> l) { for (number § of l) { log.info(§, § + 1) } }\n",
    )],
    &[(
        LR,
        "function void go(List<number> l) { l.forEach((number §) => log.info(§, § + 1)) }\n",
    )],
    &[(
        LR,
        "function number go(Result<number, string> r) { return match (r) { Ok(§) => § + 1; Err => 1 } }\n",
    )],
    &[(
        LR,
        "number § = 1\nfunction void go() { log.info(§, § + 1, §.size) }\n",
    )],
    &[(
        LR,
        "function number §(number a) { return a }\nfunction void go() {\n  §(1)\n  log.info(§(1) + §(2), §)\n}\n",
    )],
    &[(
        LR,
        "function void go() {\n  function number §(number a) { return a }\n  §(1)\n  log.info(§(1), §)\n}\n",
    )],
    &[(
        LR,
        "function string §(string s) { return s }\nfunction void go() { log.info(§\"hi\") }\n",
    )],
    &[
        (
            LR,
            "import { § } from \"./b\"\nfunction void go() {\n  §(1)\n  log.info(§(1), §)\n}\n",
        ),
        (OTHER, "function number §(number a) { return a }\n"),
    ],
    &[
        (
            LR,
            "import { other as § } from \"./b\"\nfunction void go() { log.info(§(1), §) }\n",
        ),
        (OTHER, "function number other(number a) { return a }\n"),
    ],
    &[
        (
            LR,
            "import * as § from \"./b\"\nfunction void go() { log.info(§.other(1), §.§(2)) }\n",
        ),
        (
            OTHER,
            "function number other(number a) { return a }\nfunction number §(number a) { return a }\n",
        ),
    ],
    &[(
        LR,
        "import { § } from \"react-use\"\nfunction void go() { log.info(§(1), §, §.size) }\n",
    )],
    &[(
        LR,
        "import § from \"dayjs\"\nfunction void go() { log.info(§(1), §, §.size) }\n",
    )],
    &[(
        COMPONENT,
        "component C(number §) {\n  effect { log.info(§) }\n  <p title=@{\"@{§}\"}>@{§} @{§.size}</p>\n}\n",
    )],
    &[(
        COMPONENT,
        "component C() {\n  mut number § = 1\n  derived number other = § * 2\n  <button on:click=@{() => { § = § + 1 }}>@{other}</button>\n}\n",
    )],
    &[(
        LR,
        "function void go(number §) {\n  §\n  function void other() { log.info(§) }\n  §\n  number a = 1\n  §\n  mut string b = \"b\"\n  §\n  List<number> c = [§]\n  log.info(a, b, c, other)\n}\n",
    )],
    &[(
        COMPONENT,
        "component C(Markup §) {\n  §\n  function void other() { log.info(1) }\n  §\n  mut number a = 1\n  §\n  derived number b = a * 2\n  §\n  string c = \"c\"\n  §\n  effect { log.info(a) }\n  §\n  <button on:click=@{other}>@{b} @{c}</button>\n}\n",
    )],
    &[(
        "lib/a.store.lr",
        "store S {\n  mut number § = 1\n  function void more() { § = § + 1 }\n}\nfunction void go() { log.info(S.§) }\n",
    )],
];

#[test]
fn a_value_or_a_function_that_the_file_declares_or_imports_may_have_the_word_as_its_name() {
    assert_all(|wrong| {
        for name in names().into_iter().filter(|name| !is_capitalized(name)) {
            check_named(wrong, &VALUES, name);
        }
    });
}

/// Files that declare the type, the component or the case `§`, and use it.
const TYPES: [&[File<'_>]; 13] = [
    &[(
        LR,
        "record § { number a }\nfunction § go(§ a, List<§> b, §? c) {\n  § d = § { a: 1 }\n  log.info(b, c, d)\n  return a\n}\n",
    )],
    &[(
        LR,
        "record § { number a }\nrecord Other { § inside }\nunion Either = type § | type Other\nfunction boolean go(Either e) { return e is § }\n",
    )],
    &[(
        LR,
        "union § = First | Second(number n)\nfunction § go(§ a) {\n  if (a is First) { return §.First }\n  return §.Second(1)\n}\n",
    )],
    &[(LR, "newtype §(string)\nfunction § go(§ a) { return a }\n")],
    &[(
        LR,
        "interface § { function string go() }\nrecord R { string s }\nimpl § for R { function string go() { return self.s } }\nfunction string f(§ a) { return a.go() }\n",
    )],
    &[(
        LR,
        "function § go<§>(§ a, List<§> b) {\n  log.info(b)\n  return a\n}\n",
    )],
    // A case of a union of the file's own, by itself, with a value and in a `match`.
    &[(
        LR,
        "union U = § | Other\nfunction U go(U a) {\n  log.info(a is §, U.§, [§])\n  return match (a) { § => Other; Other => § }\n}\n",
    )],
    &[(
        LR,
        "union U = §(number n) | Other\nfunction number go(U a) {\n  U b = §(1)\n  log.info(b, U.§(2), a is §)\n  return match (a) { §(n) => n; Other => 1 }\n}\n",
    )],
    &[
        (
            LR,
            "import { § } from \"./b\"\nfunction § go(§ a, List<§> b) {\n  log.info(b, § { a: 1 })\n  return a\n}\n",
        ),
        (OTHER, "record § { number a }\n"),
    ],
    &[
        (
            LR,
            "import { U } from \"./b\"\nfunction U go() { return § }\n",
        ),
        (OTHER, "union U = § | Other\n"),
    ],
    &[(
        LR,
        "import { § } from \"luxon\"\nfunction § go(§ a) {\n  log.info(§.now(), §.size, §(1))\n  return a\n}\n",
    )],
    &[(
        COMPONENT,
        "component §(string title) { <p>@{title}</p> }\ncomponent C() {\n  <§ title=\"a\" />\n  <main><§ title=\"b\"></§></main>\n}\n",
    )],
    &[
        (
            COMPONENT,
            "import { § } from \"./b.component\"\ncomponent C() { <main><§><p>a</p></§></main> }\n",
        ),
        (
            "components/b.component.lr",
            "component §(Markup children) { <div>@{children}</div> }\n",
        ),
    ],
];

#[test]
fn a_type_a_component_or_a_case_that_the_file_declares_or_imports_may_have_the_word_as_its_name() {
    assert_all(|wrong| {
        for name in names().into_iter().filter(|name| is_capitalized(name)) {
            check_named(wrong, &TYPES, name);
        }
    });
}

/// What stands behind a `.`, before a `:` or as a key belongs to the value, the call or the map.
const MEMBERS: [&[File<'_>]; 5] = [
    &[(
        LR,
        "record R {\n  number §\n  number other\n}\nfunction void go(R r, R? none) {\n  R made = { §: 1, other: 2 }\n  R also = R { §: 1, other: 2 }\n  log.info(r.§, r.§ + 1, none?.§, r.with(§: 2), made, also.§.size)\n}\n",
    )],
    &[(
        LR,
        "record R { string s }\nimpl R {\n  function number §(number a) { return a }\n  function number both() { return self.§(1) + self.§(2) }\n}\nfunction number go(R r) { return r.§(1) }\n",
    )],
    &[(
        LR,
        "function number take(number §) { return § }\nfunction void go() { log.info(take(§: 1), §: 2) }\n",
    )],
    &[(
        LR,
        "union U = A(number §) | B\nfunction number go(U a) { return match (a) { A(n) => n; B => 1 } }\n",
    )],
    &[(
        COMPONENT,
        "component Card(number §) { <p>@{§}</p> }\ncomponent C() { <Card §=@{1} /> }\n",
    )],
];

#[test]
fn a_field_a_method_an_argument_or_an_attribute_may_have_the_word_as_its_name() {
    assert_all(|wrong| {
        for name in names_and_members()
            .into_iter()
            .filter(|name| !is_capitalized(name))
        {
            check_named(wrong, &MEMBERS, name);
        }
    });
}

/// `JSON.parse` and `process.env` are read out of the file's own value, where it has one.
#[test]
fn both_parts_of_a_dotted_word_may_be_the_files_own() {
    assert_all(|wrong| {
        let dotted = words()
            .into_iter()
            .filter_map(|word| word.split_once('.'))
            .filter(|(first, member)| may_be_a_name(first) && may_be_a_name(member));
        for (first, member) in dotted {
            let uses = format!("{first}.{member}, {first}.{member}(1), {first}.{member}.size");
            let import = format!("import {{ {first} }} from \"parts\"\n");
            wrong.check_correct(&[(
                LR,
                &format!("{import}function void go() {{ log.info({uses}) }}\n"),
            )]);
            if !is_capitalized(first) {
                let file = format!(
                    "record Box {{ number {member} }}\nfunction void go(Box {first}) {{ log.info({uses}) }}\n"
                );
                wrong.check_correct(&[(LR, &file)]);
            }
        }
    });
}

/// The browser really has these, and Laros gives them behind `dom.` (API reference → 3.10 JavaScript globals and
/// what replaces them). Without it, each first word has its error.
#[test]
fn what_the_browser_has_is_right_behind_dom() {
    assert_all(|wrong| {
        for call in [
            "dom.history.back()",
            "dom.window.location.href",
            "dom.window.confirm(\"Pay?\")",
            "dom.window.alert(\"a\")",
            "dom.window.print()",
            "dom.window.addEventListener(\"resize\", () => log.info(1))",
        ] {
            wrong.check_correct(&[(
                COMPONENT,
                &format!("component C() {{\n  <button on:click=@{{() => {call}}}>a</button>\n}}\n"),
            )]);
        }
    });
}

/// A case of the library's own that another language has as a type or a global.
#[test]
fn a_case_of_the_library_may_be_the_word() {
    assert_all(|wrong| {
        wrong.check_correct(&[(
            LR,
            "function string go(Money<Inr> total) { return format.money(total, display: Symbol) }\n",
        )]);
        wrong.check_correct(&[(
            "app.config.lr",
            "config {\n  target: Node(port: 3000)\n  observability { logLevel: Error }\n}\n",
        )]);
    });
}

/// Text holds no code, whatever stands in it: a string, a map's key, a page's text, an attribute, a
/// comment and a test's name. That goes for the signs, too, but for one that ends a string or that means
/// something in a page's text: a tag, a brace and an `@`.
#[test]
fn the_word_may_stand_in_any_text() {
    const PAGE_TEXT: File<'_> = (
        COMPONENT,
        "component C() {\n  <!-- § -->\n  <h1>§</h1>\n  <p title=\"§ of the day\">a § b, §(1), §.a</p>\n  <p>§ § b</p>\n}\n",
    );
    assert_all(|wrong| {
        for word in words() {
            if !word.contains(['<', '{', '}', '@', '"']) {
                check_named(wrong, &[&[PAGE_TEXT]], word);
            }
            if word.contains('"') {
                continue;
            }
            for file in [
                (
                    LR,
                    "<!-- § §(1) §.a -->\nfunction void go() {\n  log.info(\"§\", a: \"§(1) §.a new §()\") <!-- § -->\n}\n",
                ),
                (
                    LR,
                    "function void go() {\n  Map<string, number> m = { \"§\": 1 }\n  log.info(m[\"§\"])\n}\n",
                ),
                (
                    "lib/a.test.lr",
                    "test \"§ is right\" { assert \"§\" == \"§\" }\n",
                ),
            ] {
                check_named(wrong, &[&[file]], word);
            }
        }
    });
}

/// Checks that none of `programs` has an error with `name` in place of each `§`.
fn check_named(wrong: &mut super::Wrong, programs: &[&[File<'_>]], name: &str) {
    for files in programs {
        let files: Vec<(&str, String)> = files
            .iter()
            .map(|(path, text)| (*path, text.replace('§', name)))
            .collect();
        let files: Vec<File<'_>> = files
            .iter()
            .map(|(path, text)| (*path, &text[..]))
            .collect();
        wrong.check_correct(&files);
    }
}
