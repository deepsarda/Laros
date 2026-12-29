//! Reserved keywords can't name anything, but stay valid as member names after `.` and `?.`.
//! A keyword where a declaration's name goes is one error, and parsing reads on as if the name
//! were there.

use laros_diagnostics::{
    NoteId,
    messages::{S020, S065, S095},
};

use crate::reads_as::without_trivia;
use crate::{Entry, assert_errors, assert_parse, assert_tree, at, behind, check, diag};

/// All 30 of them (Language specification → Lexical structure → Keywords → Reserved keywords).
#[rustfmt::skip]
pub(crate) const RESERVED: [&str; 30] = [
    "async", "await", "boolean", "break", "continue", "else", "export", "expose", "false", "for",
    "function", "if", "import", "is", "match", "mut", "never", "notFound", "nothing", "null",
    "number", "raise", "return", "Self", "self", "string", "switch", "true", "void", "while",
];

/// A keyword as a declared name, at the `nth` time `keyword` is written.
fn keyword_as_name(input: &str, keyword: &str, nth: usize) -> crate::Diag {
    diag(S095 { name: keyword }, at(input, keyword, nth), keyword)
}

#[test]
fn a_keyword_as_a_function_name_is_one_error() {
    for keyword in ["if", "async", "switch"] {
        let input = format!("function number {keyword}(string s) {{ return 1 }}\n");
        assert_errors(Entry::File, &input, &[keyword_as_name(&input, keyword, 0)]);
    }
}

#[test]
fn a_keyword_as_a_parameter_name_is_one_error() {
    for keyword in ["return", "async", "switch"] {
        let input = format!("function number f(string {keyword}) {{ return 1 }}\n");
        assert_errors(Entry::File, &input, &[keyword_as_name(&input, keyword, 0)]);
    }
}

/// Three mistakes are three errors: the function's name, its parameter's, and a `return` whose
/// value is the keyword `return`. Parsing reads on past each name, so the body still parses.
#[test]
fn keywords_as_a_function_and_parameter_name_and_as_a_value_are_three_errors() {
    let input = "function number if(\n  string return) {\n  return return }\n";
    assert_parse(
        "keywords_as_names_and_a_value",
        Entry::File,
        input,
        &[
            keyword_as_name(input, "if", 0),
            keyword_as_name(input, "return", 0),
            diag(
                S065::Value {
                    sign: "return",
                    what: NoteId::MissingValue,
                },
                at(input, "return", 1).end..at(input, "return", 1).end,
                "",
            ),
        ],
    );
}

#[test]
fn a_keyword_as_a_record_name_and_one_as_a_field_name_are_an_error_each() {
    let input = "record true {\n  number false }\n";
    assert_parse(
        "keyword_as_record_name",
        Entry::File,
        input,
        &[
            keyword_as_name(input, "true", 0),
            keyword_as_name(input, "false", 0),
        ],
    );
}

/// `ImportName = ( identifier | string_lit ) [ "as" identifier ]`: a keyword is neither, so it
/// is the one error a keyword where a name goes is, and the rest of the import reads on.
#[test]
fn a_keyword_as_an_imported_name_is_one_error() {
    for (keyword, path) in [("if", "./a"), ("notFound", "~/lib/a")] {
        let input = format!("import {{ {keyword} }} from \"{path}\"\n");
        assert_errors(Entry::File, &input, &[keyword_as_name(&input, keyword, 0)]);
    }
}

/// The same in a list written one name to a line: the names around it read as they are.
#[test]
fn a_keyword_among_imported_names_on_their_own_lines_is_one_error() {
    let input = "import {\n  Todo,\n  if,\n  Item\n} from \"./a\"\n";
    assert_errors(Entry::File, input, &[keyword_as_name(input, "if", 0)]);
}

/// `ImportNames = identifier | "*" "as" identifier | …`: the name of a default or a whole-module
/// import, and the local name after `as`, are names too.
#[test]
fn a_keyword_as_a_default_module_or_local_import_name_is_one_error() {
    for input in [
        "import if from \"m\"\n",
        "import * as if from \"m\"\n",
        "import { x as if } from \"./a\"\n",
        "import { if as x } from \"./a\"\n",
    ] {
        assert_errors(Entry::File, input, &[keyword_as_name(input, "if", 0)]);
    }
}

#[test]
fn a_keyword_on_the_line_after_a_return_type_is_one_error() {
    let input = "function number\nreturn 1\n";
    assert_parse(
        "keyword_after_return_type",
        Entry::File,
        input,
        &[diag(
            S020::Name {
                kind: "function",
                example: "function void save()",
            },
            behind(input, "number", 0),
            "",
        )],
    );
}

#[test]
fn keywords_after_a_dot_are_member_names() {
    assert_parse("keywords_as_members", Entry::Body, "x.return\ny?.if\n", &[]);
}

/// A tag's attribute, a key in quotes and an outside name are no names of Laros's, so each may be such a word.
#[test]
fn keywords_as_attributes_quoted_keys_and_outside_names_have_no_error() {
    assert_parse(
        "keywords_that_name_nothing",
        Entry::File,
        concat!(
            "record R { @named(\"async\") boolean isAsync; @named(\"switch\") string light }\n",
            "Map<string, number> m = { \"async\": 1, \"switch\": 2 }\n",
            "component C() {\n",
            "  <script async src=\"/a.js\"></script>\n",
            "  <p>@{m.async} async, @{m?.switch(1)} switch</p>\n",
            "}\n",
        ),
        &[],
    );
}

/// "**A setting's name in `app.config.lr`** may be a reserved word: only a name can stand there"
/// (Language specification → Keywords), on a line of its own too, where a declaration could begin.
#[test]
fn every_keyword_before_a_colon_is_a_settings_name() {
    const BELOW_A_VALUE: &str = "config {\n  app {\n    port: 1\n    §: a\n    name: b\n  }\n}\n";
    for config in [
        "config { §: a }\n",
        "config { app { §: a }; port: 1 }\n",
        "config {\n  app {\n    §: a\n    name: b\n  }\n}\n",
        BELOW_A_VALUE,
    ] {
        let named = check(Entry::File, &config.replace('§', "theme"));
        assert_eq!(named.diags, [], "{config:?}");
        let tree = without_trivia(&named.root()).join("\n");
        assert_eq!(tree.matches("\"theme\"").count(), 1, "{tree}");
        for keyword in RESERVED {
            if keyword == "is" && config == BELOW_A_VALUE {
                continue;
            }
            let input = config.replace('§', keyword);
            let checked = check(Entry::File, &input);
            assert_eq!(checked.diags, [], "{input:?}");
            assert_eq!(
                without_trivia(&checked.root()).join("\n"),
                tree.replace("\"theme\"", &format!("\"{keyword}\"")),
                "{input:?}"
            );
        }
    }
}

/// "A line that **starts** with a token that only ever continues what came before it continues the line
/// above", and `is` is one (Language specification → Lexical structure → Statements and line breaks,
/// rule 2). No setting has that name.
#[test]
fn is_below_a_settings_value_belongs_to_that_value() {
    let input = "config {\n  port: 1\n  is: a\n}\n";
    let missing = diag(
        S065::Value {
            sign: "is",
            what: NoteId::MissingType,
        },
        at(input, "is", 0).end..at(input, "is", 0).end,
        "",
    );
    assert_eq!(check(Entry::File, input).diags, [missing]);
}

/// The errors above are the same with every form. A tree is kept once for each way the parser recovers.
#[test]
fn the_whole_trees_of_reserved_keywords() {
    assert_tree(
        "keyword_as_module_import",
        Entry::File,
        "import * as if from \"m\"\n",
    );
}
