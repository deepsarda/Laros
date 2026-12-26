//! "A misspelled keyword that starts a statement or a declaration, like `retrun a` or `whlie (a)`,
//! is one compile error too, which names the keyword" (Language specification → Statements →
//! Statements of other languages). What follows the word reads as it does after the keyword, and
//! "it's a guess, so `laros fix` leaves it to you".

use laros_diagnostics::messages::S189;
use laros_diagnostics::words::Place::Between;
use laros_syntax::SyntaxKind;

use super::no_value;
use crate::around::{assert_none, differs};
use crate::correct_holes::left_open::assert_an_error;
use crate::{Diag, Entry, assert_errors, assert_parse, at, check, diag, of_word};

/// The error at `word`, which starts at `start` and is nearest to `keyword`.
pub(super) fn misspelled(start: usize, word: &str, keyword: &str) -> Diag {
    diag(
        S189 {
            found: word,
            near: keyword,
        },
        start..start + word.len(),
        word,
    )
    .not_safe(keyword)
}

/// A keyword, misspellings within a third of their letters, and what may follow it. A swap of two
/// neighbours counts as one edit (Compiler → 12. Diagnostics → A nearest name).
pub(super) type Misspelled = (
    &'static str,
    &'static [&'static str],
    &'static [&'static str],
);

/// What starts a statement of a body.
const STATEMENTS: [Misspelled; 10] = [
    (
        "return",
        &["retrun", "reutrn", "retur", "rturn", "returnn"],
        &[
            "§ a",
            "§ f(1)",
            "§ a.b + 1",
            "§ 1",
            "§ \"a\"",
            "§ !a",
            "§ <p>a</p>",
            "§ { \"a\": 1 }",
            "§ Todo { a: 1 }",
            "§ if (a) 1 else 2",
            "§ (number n) => n",
        ],
    ),
    (
        "raise",
        &["rasie", "raize", "riase"],
        &["§ a", "§ NotFound(1)", "§ \"a\""],
    ),
    ("await", &["awiat", "awit"], &["§ f()", "§ a.b(1)"]),
    (
        "while",
        &["whlie", "wihle", "whiel", "wile"],
        &["§ (a) { b() }", "§ (a && b()) {\n  c()\n}"],
    ),
    (
        "for",
        &["fro", "foor"],
        &[
            "§ (Todo t of l) { b(t) }",
            "§ (Todo t of l; key t.id) {\n  b(t)\n}",
        ],
    ),
    (
        "if",
        &["fi", "iff"],
        &[
            "§ (a) { b() }",
            "§ (a) {\n  b()\n} else {\n  c()\n}",
            "§ (a) { b() } else if (c) { d() }",
        ],
    ),
    (
        "match",
        &["mathc", "macth", "mtach"],
        &[
            "§ (a) { 1 => b(); _ => c() }",
            "§ (a) {\n  B(c) => c\n  _ => 1\n}",
        ],
    ),
    (
        "mut",
        &["mtu", "umt"],
        &["§ number a = 1", "§ Todo? a = f()", "§ List<Todo> a = []"],
    ),
    (
        "function",
        &["fucntion", "funtion", "funciton", "functoin", "fuction"],
        &["§ void f() { a() }", "§ number f(number n) { return n }"],
    ),
    (
        "every",
        &["evrey", "evry"],
        &["§(5s) { a() }", "§ (5s) { a() }"],
    ),
];

/// What starts a declaration of a component's body.
const OF_A_COMPONENT: [Misspelled; 5] = [
    (
        "effect",
        &["effcet", "efect"],
        &["§ { a() }", "§ {\n  a()\n} cleanup { b() }"],
    ),
    (
        "mount",
        &["muont", "moutn"],
        &["§ Chart c = a(1)", "§ Chart c = a(1) cleanup { b() }"],
    ),
    ("ref", &["rfe", "reff"], &["§ CanvasElement c"]),
    ("after", &["atfer", "afer"], &["§(3s) { a() }"]),
    (
        "everyFrame",
        &["everyFarme", "everFrame", "everyframe"],
        &["§(Duration dt) { a(dt) }"],
    ),
];

/// What starts a declaration of a file.
const DECLARATIONS: [Misspelled; 14] = [
    (
        "import",
        &["improt", "imprt", "ipmort", "inport"],
        &[
            "§ { a } from \"./b\"",
            "§ { A, b as c } from \"d\"",
            "§ * as a from \"./b\"",
        ],
    ),
    (
        "export",
        &["exprot", "exprt", "epxort"],
        &[
            "§ function void f() { a() }",
            "§ record A { string s }",
            "§ number a = 1",
            "§ component A() { <p>a</p> }",
        ],
    ),
    (
        "expose",
        &["exopse", "expsoe", "expoes"],
        &["§ function number f() { return 1 }"],
    ),
    (
        "function",
        &["fucntion", "funtion", "funciton", "functoin", "fuction"],
        &[
            "§ void f() { a() }",
            "§ List<Todo>? f(number n = 1) {\n  return a\n}",
        ],
    ),
    (
        "component",
        &["componnet", "compnent", "compoment", "Component"],
        &["§ A(number n) {\n  <p>a</p>\n}"],
    ),
    (
        "page",
        &["pgae", "paeg", "pag", "Page"],
        &["§ A() {\n  <p>a</p>\n}"],
    ),
    (
        "layout",
        &["layuot", "layot", "Layout"],
        &["§ A(Markup children) {\n  <p>a</p>\n}"],
    ),
    (
        "record",
        &["recrod", "recod", "rcord", "reocrd", "Record"],
        &[
            "§ A { string s; number n }",
            "§ A<T> {\n  T t\n  List<T> l = []\n}",
        ],
    ),
    (
        "union",
        &["unoin", "uinon", "unin", "Union"],
        &["§ A = B | C", "§ A =\n  | B(number n)\n  | C"],
    ),
    (
        "store",
        &["stroe", "sotre", "stor", "Store"],
        &["§ A {\n  mut number n = 1\n  function void f() { n += 1 }\n}"],
    ),
    (
        "interface",
        &["interfce", "interace", "intreface"],
        &["§ A {\n  function void f()\n}"],
    ),
    (
        "impl",
        &["ipml", "imp"],
        &["§ A for B {\n  function void f() { a() }\n}"],
    ),
    ("newtype", &["newtpye", "netype"], &["§ A(string)"]),
    ("test", &["tets", "tset"], &["§ \"a\" { b() }"]),
];

/// Asserts that every misspelling is its one error in each of `around`, whose `¶` each line stands
/// at, and that the rest reads as with the keyword.
#[track_caller]
pub(super) fn assert_one_error_each(words: &[Misspelled], around: &[(Entry, &str)]) {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for &(keyword, misspellings, lines) in words {
        for line in lines {
            for &(entry, text) in around {
                let text = text.replace('¶', line);
                for word in misspellings {
                    all += 1;
                    wrong.extend(differs((entry, &text), word, keyword, |start| {
                        misspelled(start, word, keyword)
                    }));
                }
            }
        }
    }
    assert_none(&wrong, all);
}

#[test]
fn a_misspelled_keyword_at_a_statements_start_is_one_error_that_names_the_keyword() {
    assert_one_error_each(
        &STATEMENTS,
        &[
            (Entry::Body, "¶\nz = 1\n"),
            (Entry::Body, "a()\n\n¶\n\nz = 1\n"),
            (Entry::Body, "if (a) {\n  ¶\n}\nz = 1\n"),
            (Entry::Body, "f(() => {\n  a()\n  ¶\n}, 1)\nz = 1\n"),
            (
                Entry::File,
                "function void g() {\n  ¶\n  a()\n}\nrecord Below { string s }\n",
            ),
        ],
    );
}

#[test]
fn a_misspelled_keyword_at_a_declarations_start_in_a_component_is_one_error_that_names_it() {
    assert_one_error_each(
        &OF_A_COMPONENT,
        &[(
            Entry::File,
            "component C() {\n  number n = 1\n  ¶\n  <p>x</p>\n}\nrecord Below { string s }\n",
        )],
    );
}

#[test]
fn a_misspelled_keyword_at_a_declarations_start_in_a_file_is_one_error_that_names_the_keyword() {
    assert_one_error_each(
        &DECLARATIONS,
        &[
            (Entry::File, "¶\nrecord Below { string s }\n"),
            (
                Entry::File,
                "import { d } from \"./d\"\n\n¶\n\nfunction void below() { }\n",
            ),
        ],
    );
}

/// `export` and an attribute come before a declaration's own word.
#[test]
fn a_misspelled_keyword_after_an_export_or_an_attribute_is_the_same_error() {
    let after_export: Vec<Misspelled> = DECLARATIONS
        .into_iter()
        .filter(|(keyword, ..)| {
            ["function", "component", "record", "union", "store"].contains(keyword)
        })
        .collect();
    assert_one_error_each(
        &after_export,
        &[(Entry::File, "export ¶\nrecord Below { string s }\n")],
    );
    let expose: Vec<Misspelled> = DECLARATIONS
        .into_iter()
        .filter(|(keyword, ..)| *keyword == "expose")
        .collect();
    assert_one_error_each(
        &expose,
        &[
            (Entry::File, "@public ¶\nrecord Below { string s }\n"),
            (
                Entry::File,
                "@public @fresh(5m)\n¶\nrecord Below { string s }\n",
            ),
        ],
    );
}

#[test]
fn the_errors_of_misspelled_keywords() {
    let input = concat!(
        "improt { a } from \"./a\"\n",
        "recrod Todo { string title }\n",
        "fucntion Todo f(Todo t) {\n",
        "  whlie (a(t)) { b() }\n",
        "  retrun t\n",
        "}\n",
        "record Below { string s }\n",
    );
    let error = |word: &str, keyword| misspelled(at(input, word, 0).start, word, keyword);
    let checked = assert_errors(
        Entry::File,
        input,
        &[
            error("improt", "import"),
            error("recrod", "record"),
            error("fucntion", "function"),
            error("whlie", "while"),
            error("retrun", "return"),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::RECORD_DECL), 2);
}

/// `retn` is two edits from `return`, and a name of four letters takes one at most, so it's a type
/// like any other word, and `a` a declaration that stops after its name.
#[test]
fn a_word_too_far_from_every_keyword_gets_no_guess() {
    for word in ["retn", "rtrn2", "banana"] {
        let input = format!("{word} a\nz = 1\n");
        let declared = format!("{word} a");
        let expected = [no_value(declared.len(), &declared, None)];
        assert_eq!(check(Entry::Body, &input).diags, expected, "{input:?}");
    }
}

/// Where a line hasn't the usual shape of a keyword's, its error may be one in general words.
#[test]
fn a_misspelled_keyword_that_is_not_looked_up_still_has_an_error() {
    for input in [
        "x = iff (a) 1 else 2\n",
        "x = if (a) 1 else iff (b) 2 else 3\n",
        "x = if (a) b esle (c)\n",
        "if (a) { b() } esle (c) { d() }\n",
        "if (a) { b() }\nesle\n{ c() }\n",
        "@iff (a) { b() }\n",
        "@mtach (a) { 1 => b(); _ => c() }\n",
    ] {
        assert_an_error(Entry::Body, input);
    }
}

/// `**` in what follows is a mistake of its own, here on a line of its own.
#[test]
fn a_mistake_in_what_follows_a_misspelled_keyword_is_still_an_error() {
    for (input, word, keyword) in [
        ("retrun f(\n  a ** 2\n)\nz = 1\n", "retrun", "return"),
        ("whlie (\n  a ** 2\n) { b() }\nz = 1\n", "whlie", "while"),
        ("fi (a) {\n  b(c ** 2)\n}\nz = 1\n", "fi", "if"),
    ] {
        let expected = [
            misspelled(0, word, keyword),
            of_word("**", Between, at(input, "**", 0)),
        ];
        assert_eq!(check(Entry::Body, input).diags, expected, "{input:?}");
    }
}

/// A name of yours may be a letter away from a keyword, and a line that's whole with it is no
/// mistake.
#[test]
fn names_like_a_misspelled_keyword_are_no_error_where_a_name_may_stand() {
    assert_parse(
        "names_like_misspelled_keywords_in_a_body",
        Entry::Body,
        concat!(
            "whlie(a)\n",
            "whlie (a)\n",
            "{ \"b\": 1 }\n",
            "retrun()\n",
            "retrun\n",
            "retrun (a)\n",
            "retrun[0] = 1\n",
            "retrun.a()\n",
            "retrun -a\n",
            "fro = fi + 1\n",
            "Mathc a = f(fro: 1)\n",
            "z = 1\n",
        ),
        &[],
    );
    // Types that differ from a keyword only in their capital.
    assert_parse(
        "types_named_like_a_keyword_with_a_capital",
        Entry::File,
        concat!(
            "record Page { string title }\n",
            "Page home = Page { title: \"a\" }\n",
            "function Page load(Page first) { mut Page next = first; return next }\n",
        ),
        &[],
    );
    assert_parse(
        "names_like_misspelled_keywords_in_a_file",
        Entry::File,
        concat!(
            "record Recrod { string unoin; Stroe tets }\n",
            "Recrod recrod = Recrod { unoin: \"a\", tets: b }\n",
            "function void whlie(number fro) { fro(fro) }\n",
            "component Pgae(Recrod retrun) { <p>@{retrun.unoin}</p> }\n",
        ),
        &[],
    );
}
