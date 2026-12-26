//! A file's top level holds imports, declarations and setup statements (Language
//! specification → Declarations → The order of parts; Modules → Imports): `SetupStatement =
//! Target ( Call { { "." identifier | "[" Expression "]" } Call } | "=" Expression )`.
//! Anything else written there is one error spanning it, whatever names it uses: the grammar
//! takes a call, a chain of calls or an assignment of any target, and the names decide later.

use laros_diagnostics::{
    Arg, NoteId,
    messages::{S020, S021, S067, S072, S189},
};
use laros_syntax::SyntaxKind;

use crate::reads_as::{assert_reads_as, without_trivia};
use crate::{Diag, Entry, assert_errors, assert_parse, assert_tree, at, check, diag};

#[test]
fn calls_and_field_settings_are_setup_statements() {
    let checked = assert_parse(
        "setup_statements",
        Entry::File,
        concat!(
            "Chart.register(a, b)\n",
            "x.y = false\n",
            "env[\"x\"].y = 1\n",
            "Chart.register(\n",
            "  a,\n",
            "  b\n",
            ")\n",
            "Chart\n",
            "  .register(a)\n",
        ),
        &[],
    );
    assert_eq!(checked.count(SyntaxKind::SETUP_STMT), 5);
}

/// The error over `line`, which is no item of a file: a statement or a value.
fn to_do(input: &str, line: &str) -> Diag {
    diag(S072::ToDo {}, at(input, line, 0), line)
}

/// The error over `line`, which no component or function can hold either.
fn unfinished(input: &str, line: &str) -> Diag {
    diag(S072::Unfinished {}, at(input, line, 0), line)
}

macro_rules! not_a_setup_statement {
    ($($name:ident: $text:literal, $error:ident;)*) => {$(
        #[test]
        fn $name() {
            let input = concat!($text, "\n");
            assert_errors(Entry::File, input, &[$error(input, $text)]);
        }
    )*};
}

not_a_setup_statement! {
    a_bare_name_at_the_top_level: "foo", unfinished;
    a_compound_assignment_at_the_top_level: "count += 1", to_do;
    a_sum_at_the_top_level: "a + b", to_do;
    a_call_with_a_question_mark_at_the_top_level: "foo()?", to_do;
    a_generic_call_at_the_top_level: "Foo<Bar>(x)", to_do;
    a_record_literal_at_the_top_level: "User { name: \"x\" }", to_do;
}

/// Only a statement or a value can move into a component or a function. Words alone, a type or a sign
/// that joins two values are none there either: most likely a declaration starts with them.
#[test]
fn what_no_component_could_hold_either_is_to_be_removed_or_declared() {
    for line in ["foo bar baz", "foo: bar", "number", ", foo"] {
        assert_one_error_above_a_record(line, |input| unfinished(input, line));
    }
}

#[test]
fn a_statement_or_a_value_is_to_be_moved_to_where_one_can_stand() {
    for line in [
        "if (a) { b() }",
        "return 1",
        "[1, 2]",
        "1",
        "foo.bar",
        // The word is a variable's name here, and starts no declaration.
        "cookie ??= a",
        "metric ??= a",
        "component ??= a",
        "test ??= a",
        "config ^= a",
    ] {
        assert_one_error_above_a_record(line, |input| to_do(input, line));
    }
    let tag = "<p>a</p>";
    assert_one_error_above_a_record(tag, |input| diag(S072::Tag {}, at(input, tag, 0), tag));
}

/// What only a body holds has its error at the word that says so.
#[test]
fn a_part_of_a_body_is_one_error_at_its_first_word() {
    for (line, word) in [
        ("effect { a() }", "effect"),
        ("derived number n = 1", "derived"),
        ("ref dom.HTMLCanvasElement canvas", "ref"),
    ] {
        assert_one_error_above_a_record(line, |input| {
            diag(S072::Derived { word }, at(input, word, 0), word)
        });
    }
}

/// A variable at the top of a file never changes. The quick fix takes the `mut` out where a type and a
/// name follow it.
#[test]
fn a_mut_at_the_top_level_is_one_error_that_takes_it_out() {
    let line = "mut number n = 1";
    assert_one_error_above_a_record(line, |input| {
        diag(S072::VariableThatChanges {}, at(input, "mut", 0), "mut")
            .not_safe_over(at(input, "mut ", 0), "")
    });
}

/// It's near a word that starts a declaration, which the one error names (Statements → Statements
/// of other languages), and what follows the word is the declaration.
#[test]
fn a_misspelled_declaration_word_at_the_top_level() {
    let input = "componnt Foo() { <p>x</p> }\n";
    assert_parse(
        "a_misspelled_declaration_word_at_the_top_level",
        Entry::File,
        input,
        &[diag(
            S189 {
                found: "componnt",
                near: "component",
            },
            at(input, "componnt", 0),
            "componnt",
        )
        .not_safe("component")],
    );
}

/// "Calls may be chained", and what stands between two of them is `{ "." identifier | "["
/// Expression "]" }`: fields and indexes, or nothing.
const CHAINS: [&str; 16] = [
    "init().run()",
    "library.use(plugin).start(options)",
    "library.use(plugin).use(other).start(options)",
    "library.use(plugin).plugins.start(options)",
    "library.use(plugin).plugins.all.first.start()",
    "library.use(plugin)[\"main\"].start(options)",
    "library.use(plugin).all[0][name].hooks[size - 1].start()",
    "library.plugins[0].use(plugin).start()",
    "library.use(plugin)[0](options)",
    "library()()",
    "library(plugin)(options)()",
    "library.on(\"ready\", () => { run().stop() }).start()",
    // "A reserved word used as a member name, directly after `.` …, counts as an `identifier`."
    "library.for(plugin).if(options)",
    "library.use(plugin).return.match().function()",
    // The words that are keywords only in their own place.
    "library.from(plugin).where(options).store().page()",
    "page.record(plugin).type.is(options)",
];

/// The tree of `statements`, calls that stand in a body, with each of them the setup statement it
/// is at a file's top level.
fn as_setup_statements(statements: &str) -> Vec<String> {
    let checked = check(Entry::Body, statements);
    assert_eq!(checked.diags, [], "{statements:?}");
    without_trivia(&checked.root())
        .into_iter()
        .map(|line| match line.as_str() {
            "  EXPR_STMT" => String::from("  SETUP_STMT"),
            _ => line,
        })
        .collect()
}

#[test]
fn a_chain_of_calls_is_one_setup_statement_with_the_calls_tree() {
    for chain in CHAINS {
        for input in [
            format!("{chain}\n"),
            format!("{chain}\nend()\n"),
            format!("{chain}; {chain}\n"),
        ] {
            let checked = check(Entry::File, &input);
            assert_eq!(checked.diags, [], "{input:?}");
            assert_eq!(
                without_trivia(&checked.root()),
                as_setup_statements(&input),
                "{input:?}"
            );
        }
    }
}

/// "`library.use(plugin).start(options)`: one `SETUP_STMT` with the outer call" (Compiler → 10. The
/// front end → The parser).
#[test]
fn the_last_call_of_a_chain_holds_the_calls_before_it() {
    let checked = check(Entry::File, "library.use(plugin).start(options)\n");
    assert_eq!(checked.diags, []);
    let tree = [
        " SOURCE_FILE",
        "  SETUP_STMT",
        "   CALL_EXPR",
        "    FIELD_EXPR",
        "     CALL_EXPR",
        "      FIELD_EXPR",
        "       PATH_EXPR",
        "        NAME \"library\"",
        "       DOT \".\"",
        "       NAME \"use\"",
        "      ARG_LIST",
        "       L_PAREN \"(\"",
        "       ARG",
        "        PATH_EXPR",
        "         NAME \"plugin\"",
        "       R_PAREN \")\"",
        "     DOT \".\"",
        "     NAME \"start\"",
        "    ARG_LIST",
        "     L_PAREN \"(\"",
        "     ARG",
        "      PATH_EXPR",
        "       NAME \"options\"",
        "     R_PAREN \")\"",
    ];
    assert_eq!(without_trivia(&checked.root()), tree);
}

const BELOW: &str = "record Below { string s }";

/// Asserts that `broken`, above a record, has the one error `expected`, and that the file is
/// `broken`, whole, and the record as it is alone. Returns the kind of the first.
#[track_caller]
fn assert_one_error_above_a_record(broken: &str, expected: impl Fn(&str) -> Diag) -> SyntaxKind {
    let input = format!("{broken}\n{BELOW}\n");
    let checked = check(Entry::File, &input);
    assert_eq!(checked.diags, [expected(&input)], "{input:?}");
    let items: Vec<_> = checked.root().children().collect();
    let texts: Vec<String> = items.iter().map(|item| item.text().to_string()).collect();
    assert_eq!(texts, [broken, BELOW], "{input:?}");
    let alone = check(Entry::File, BELOW).root().children().next();
    assert_eq!(
        without_trivia(&items[1]),
        without_trivia(&alone.expect("the record")),
        "{input:?}"
    );
    items[0].kind()
}

/// "**A chain ends in a call**: `library.use(plugin).name` and `library.use(plugin).name = "a"` are
/// compile errors", and only fields and indexes stand between its calls.
#[test]
fn a_chain_that_ends_in_no_call_or_holds_anything_else_is_one_error_over_its_line() {
    for line in [
        "library.use(plugin).name",
        "library.use(plugin).name.first",
        "library.use(plugin)[0]",
        "library.use(plugin).name = \"a\"",
        "library.use(plugin).name += 1",
        "library.use(plugin)[0] = 1",
        "library.use(plugin) = 1",
        "library.use(plugin).start(options).name = \"a\"",
        "library.use(plugin)?.start(options)",
        "library.use(plugin).plugins?.start(options)",
        "library.use(plugin)?[0]()",
        "library.use(plugin).start(options)?",
        "library.use<Plugin>(plugin).start(options)",
        "library.use(plugin).start<Options>(options)",
        "library.use(plugin).start(options) + 1",
        "library.use(plugin).start(options) ?? other",
        "library.use(plugin).start(options) == other",
        "library.use(plugin).start(options) is Started",
    ] {
        let kind = assert_one_error_above_a_record(line, |input| to_do(input, line));
        assert_eq!(kind, SyntaxKind::ERROR, "{line:?}");
    }
}

/// "A declaration below an unfinished one is kept whole, with its attributes" (Compiler → 10. The front
/// end → The parser → Recovery, rule 3), and the error is right behind the `.`.
#[test]
fn a_chain_that_breaks_off_after_a_dot_is_one_error_behind_it() {
    let value = || Arg::from(NoteId::ThisValue);
    for (chain, before) in [
        ("init().", value()),
        ("library.use(plugin).", value()),
        (
            "library.use(plugin).plugins.",
            NoteId::Quoted.with(["plugins"]),
        ),
        ("library.use(plugin).start(options).", value()),
    ] {
        let end = chain.len();
        let no_member = diag(S020::AfterADot { before }, end..end, "");
        assert_one_error_above_a_record(chain, |_| no_member.clone());

        let page = "@title(\"a\") page P() { <p>a</p> }";
        let input = format!("{chain}\n{page}\n");
        let checked = check(Entry::File, &input);
        assert_eq!(checked.diags, [no_member], "{input:?}");
        let items: Vec<String> = checked
            .root()
            .children()
            .map(|item| item.text().to_string())
            .collect();
        assert_eq!(items, [chain, page], "{input:?}");
    }
}

#[test]
fn a_chain_whose_last_call_is_never_closed_is_one_error_and_the_record_below_is_whole() {
    for (chain, meant) in [
        ("init().run(", "init().run()"),
        ("library.use(plugin).start(", "library.use(plugin).start()"),
        (
            "library.use(plugin).start(options",
            "library.use(plugin).start(options)",
        ),
        (
            "library.use(plugin).start(options,",
            "library.use(plugin).start(options,)",
        ),
        ("library.use(plugin)(", "library.use(plugin)()"),
    ] {
        let open = chain.rfind('(').expect("the last call's");
        assert_reads_as(
            Entry::File,
            &format!("{chain}\n{BELOW}\n"),
            &format!("{meant}\n{BELOW}\n"),
            &[],
            &[diag(
                S021::Bracket {
                    open: "(",
                    close: ")",
                },
                open..open + 1,
                "(",
            )
            .safe_over(chain.len()..chain.len(), ")")],
        );
    }
}

/// A chain is a statement like any other: what stands after it on its line is the error of two on
/// one line, and both are whole.
#[test]
fn a_second_statement_on_a_chains_line_is_one_error_at_the_second() {
    for second in ["other.run().stop()", "string s = \"x\""] {
        let first = "library.use(plugin).start(options)";
        let input = format!("{first} {second}\n{BELOW}\n");
        let start = first.len() + 1;
        assert_reads_as(
            Entry::File,
            &input,
            &format!("{first}\n{second}\n{BELOW}\n"),
            &[],
            &[
                diag(S067::TwoThings {}, start..start + second.len(), second)
                    .not_safe_over(at(&input, " ", 0), "\n"),
            ],
        );
    }
}

/// The errors above are the same with every form. A tree is kept once for each way the parser recovers.
#[test]
fn the_whole_trees_of_setup_statements() {
    assert_tree(
        "a_compound_assignment_at_the_top_level",
        Entry::File,
        "count += 1\n",
    );
}
