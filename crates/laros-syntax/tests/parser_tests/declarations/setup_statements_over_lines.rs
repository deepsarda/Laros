//! A setup statement (`SetupStatement = Target ( Call { { "." identifier | "[" Expression "]" } Call
//! } | "=" Expression )`, `Target = identifier { "." identifier | "[" Expression "]" }`, Language
//! specification → Modules → Imports and Statements → Grammar) that goes on below: "a line that starts with a token that only ever
//! continues what came before it continues the line above" (Lexical structure → Statements and line
//! breaks, rule 2). Its target may be a word that starts a declaration elsewhere, since these are
//! "keywords only in the position shown" (Lexical structure → Keywords → Contextual keywords).

use laros_diagnostics::Code;

use crate::reads_as::{assert_goes_on, without_trivia};
use crate::{Entry, assert_parse, check, diag};

const TARGETS: [&str; 5] = ["Chart", "Chart.defaults", "a.b.c", "a[\"k\"]", "a[\"k\"].b"];

/// Each word that is a keyword only at the start of a top-level declaration.
const DECLARATION_WORDS: [&str; 19] = [
    "component",
    "page",
    "layout",
    "store",
    "record",
    "union",
    "interface",
    "impl",
    "newtype",
    "test",
    "collection",
    "metric",
    "tag",
    "config",
    "cookie",
    "session",
    "theme",
    "tokens",
    "messages",
];

/// The contextual keywords of other places.
const OTHER_WORDS: [&str; 29] = [
    "after",
    "every",
    "everyFrame",
    "response",
    "as",
    "assert",
    "mock",
    "provide",
    "cleanup",
    "derived",
    "source",
    "effect",
    "mount",
    "ref",
    "env",
    "from",
    "head",
    "key",
    "local",
    "url",
    "of",
    "per",
    "public",
    "reports",
    "requires",
    "uses",
    "where",
    "style",
    "type",
];

#[test]
fn a_line_that_starts_with_a_dot_goes_on_with_the_target_above() {
    for target in TARGETS.into_iter().chain(OTHER_WORDS) {
        for line in [".c()", ".c = 1", ".c[0].d(1)", ".c.d = e()"] {
            assert_goes_on(Entry::File, target, line);
        }
    }
}

#[test]
fn a_line_that_starts_with_an_equals_sign_goes_on_with_the_target_above() {
    for target in TARGETS.into_iter().chain(OTHER_WORDS) {
        for line in ["= 1", "= c()", "= \"x\""] {
            assert_goes_on(Entry::File, target, line);
        }
    }
}

#[test]
fn a_target_named_as_a_declarations_word_goes_on_below_too() {
    for word in DECLARATION_WORDS {
        for line in [".c()", ".c = 1", ".c[0].d(1)", "= 1", "= c()"] {
            assert_goes_on(Entry::File, word, line);
        }
        let field = format!("{word}.title");
        for line in ["= \"x\"", ".c()", ".c = 1"] {
            assert_goes_on(Entry::File, &field, line);
        }
    }
}

/// The value of a setup statement, or of a constant, goes on as any value does. A `?.` and a
/// binary operator stand only in it: a target has neither.
#[test]
fn a_value_goes_on_below_with_a_dot_or_an_operator() {
    for start in ["a.b =", "string a =", "export string a ="] {
        for value in ["c", "c.d", "c()", "c[0]", "\"x\"", "store", "page", "type"] {
            for line in [
                ".d",
                ".d(1)",
                "?.d",
                "?",
                "?? d",
                "+ d",
                "* d",
                "/ d",
                "== d",
                "!= d",
                "< d",
                ">= d",
                "&& d",
                "|| d",
                "is D",
                "is List<D>",
            ] {
                assert_goes_on(Entry::File, &format!("{start} {value}"), line);
            }
        }
        assert_goes_on(Entry::File, start, "c");
        assert_goes_on(Entry::File, start, "store");
        assert_goes_on(Entry::File, &format!("{start} if (c) 1"), "else 2");
        assert_goes_on(Entry::File, &format!("{start} c +"), "d");
    }
    assert_goes_on(Entry::File, "string a", "= \"x\"");
    assert_goes_on(Entry::File, "export", "string a = \"x\"");
}

/// "Calls may be chained, on one line or with each `.` starting a line of its own" (Declarations →
/// The order of parts, rule 5 of a setup statement).
#[test]
fn a_line_that_starts_with_a_dot_goes_on_with_the_call_above() {
    for call in [
        "a()",
        "a.b(c)",
        "a[\"k\"](c)",
        "a.b(c).d(e)",
        "a.b(c)[0].d()",
        "a()()",
        "page(c)",
        "type.of(c)",
    ] {
        for line in [
            ".f()",
            ".f(g).h()",
            ".f.g(h)",
            ".f[0](g)",
            ".f()()",
            ".for(g)",
            ".from(g).where(h)",
        ] {
            assert_goes_on(Entry::File, call, line);
        }
    }
}

#[test]
fn a_chain_with_each_dot_on_a_line_of_its_own_reads_as_on_one_line() {
    let on_one_line = check(
        Entry::File,
        "library.use(plugin).use(other, options).plugins[0].start(() => { run() }, 1)\nend()\n",
    );
    let input = concat!(
        "library\n",
        "  .use(plugin)\n",
        "  <!-- the second needs the first -->\n",
        "  .use(\n",
        "    other,\n",
        "    options,\n",
        "  )\n",
        "\n",
        "  .plugins[\n",
        "    0\n",
        "  ]\n",
        "  <!-- it runs\n",
        "       once -->\n",
        "  .\n",
        "  start(() => {\n",
        "    run()\n",
        "  }, 1) <!-- the last call -->\n",
        "end()\n",
    );
    let checked = check(Entry::File, input);
    assert_eq!(on_one_line.diags, []);
    assert_eq!(checked.diags, []);
    let without_the_last_comma = |tree: Vec<String>| -> Vec<String> {
        tree.into_iter()
            .filter(|line| line.trim_start() != "COMMA \",\"")
            .collect()
    };
    assert_eq!(
        without_the_last_comma(without_trivia(&checked.root())),
        without_the_last_comma(without_trivia(&on_one_line.root()))
    );
}

/// "A chain ends in a call", over lines too: every line of it is the one mistake.
#[test]
fn a_chain_over_lines_that_ends_in_no_call_is_one_error_over_all_its_lines() {
    for (chain, quoted) in [
        ("library.use(plugin)\n  .name", "library.use(plugin) .name"),
        (
            "library\n  .use(plugin)\n  .name = \"a\"",
            "library .use(plugin) .name = \"a\"",
        ),
        (
            "library\n  .use(plugin)\n  ?.start(options)",
            "library .use(plugin) ?.start(options)",
        ),
        (
            "library\n  .use(plugin)\n  .start(options)\n  ?? other",
            "library .use(plugin) .start(options) ?? other",
        ),
    ] {
        let input = format!("{chain}\nrecord Below {{ string s }}\n");
        let checked = check(Entry::File, &input);
        assert_eq!(
            checked.diags,
            [diag(
                Code::S072,
                0..chain.len(),
                chain,
                &format!(
                    "a file's top level holds declarations and setup statements, so `{quoted}` \
                     can't stand here"
                ),
                "Move it into the component or function that uses it.",
            )],
            "{input:?}"
        );
        let items: Vec<String> = checked
            .root()
            .children()
            .map(|item| item.text().to_string())
            .collect();
        assert_eq!(items, [chain, "record Below { string s }"], "{input:?}");
    }
}

#[test]
fn setup_statements_with_each_part_on_a_line_of_its_own() {
    assert_parse(
        "setup_statements_over_lines",
        Entry::File,
        concat!(
            "Chart\n",
            "  .defaults\n",
            "  .font.size = 12\n",
            "sentry[\"browser\"]\n",
            "\n",
            "  <!-- the key is public -->\n",
            "  .init(\n",
            "    \"key\",\n",
            "    sampleRate: 0.5,\n",
            "  )\n",
            "i18n.options =\n",
            "  load()\n",
            "    .language\n",
            "    ?.name\n",
            "    ?? \"en\"\n",
            "map.zoom = small\n",
            "  + 1\n",
            "  * 2\n",
            "map.style = if (dark) \"night\"\n",
            "  else \"day\"\n",
            "source\n",
            "  .start()\n",
            "record Below { string s }\n",
        ),
        &[],
    );
}
