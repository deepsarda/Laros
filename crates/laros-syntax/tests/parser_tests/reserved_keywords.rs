//! Reserved keywords can't name anything, but stay valid as member names after `.` and `?.`.
//! A keyword where a declaration's name goes is one error, and parsing reads on as if the name
//! were there.

use laros_diagnostics::Code;

use crate::reads_as::without_trivia;
use crate::{Entry, assert_parse, at, check, diag};

fn not_a_name(input: &str, keyword: &str) -> crate::Diag {
    diag(
        Code::S020,
        at(input, keyword, 0),
        keyword,
        &format!("expected a name, found `{keyword}`"),
        "Add a name here.",
    )
}

/// A keyword as a declared name, at the `nth` time `keyword` is written.
fn keyword_as_name(input: &str, keyword: &str, nth: usize) -> crate::Diag {
    diag(
        Code::S095,
        at(input, keyword, nth),
        keyword,
        &format!("`{keyword}` is a keyword of the language, so it can't be a name"),
        "Choose another name.",
    )
}

#[test]
fn a_keyword_as_a_function_name_is_one_error() {
    let input = "function number if(string s) { return 1 }\n";
    assert_parse(
        "keyword_as_function_name",
        Entry::File,
        input,
        &[keyword_as_name(input, "if", 0)],
    );
}

#[test]
fn a_keyword_as_a_parameter_name_is_one_error() {
    let input = "function number f(string return) { return 1 }\n";
    assert_parse(
        "keyword_as_parameter_name",
        Entry::File,
        input,
        &[keyword_as_name(input, "return", 0)],
    );
}

/// Three mistakes are three errors: the function's name, its parameter's, and a `return` whose
/// value is the keyword `return`. Parsing reads on past each name, so the body still parses.
#[test]
fn keywords_as_a_function_and_parameter_name_and_as_a_value_are_three_errors() {
    let input = "function number if(string return) { return return }\n";
    assert_parse(
        "keywords_as_names_and_a_value",
        Entry::File,
        input,
        &[
            keyword_as_name(input, "if", 0),
            keyword_as_name(input, "return", 0),
            diag(
                Code::S065,
                at(input, "return", 2),
                "return",
                "a value is missing after `return`",
                "Write the value, or remove the `return`.",
            ),
        ],
    );
}

#[test]
fn a_keyword_as_a_record_name_and_one_as_a_field_name_are_an_error_each() {
    let input = "record true { number false }\n";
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
    let input = "import { if } from \"./a\"\n";
    assert_parse(
        "keyword_as_imported_name",
        Entry::File,
        input,
        &[keyword_as_name(input, "if", 0)],
    );
}

/// The same in a list written one name to a line: the names around it read as they are.
#[test]
fn a_keyword_among_imported_names_on_their_own_lines_is_one_error() {
    let input = "import {\n  Todo,\n  if,\n  Item\n} from \"./a\"\n";
    assert_parse(
        "keyword_among_imported_names",
        Entry::File,
        input,
        &[keyword_as_name(input, "if", 0)],
    );
}

/// `ImportNames = identifier | "*" "as" identifier | …`: the name of a default or a whole-module
/// import, and the local name after `as`, are names too.
#[test]
fn a_keyword_as_a_default_module_or_local_import_name_is_one_error() {
    for (name, input) in [
        ("keyword_as_default_import", "import if from \"m\"\n"),
        ("keyword_as_module_import", "import * as if from \"m\"\n"),
        (
            "keyword_as_local_import_name",
            "import { x as if } from \"./a\"\n",
        ),
        (
            "keyword_renamed_on_import",
            "import { if as x } from \"./a\"\n",
        ),
    ] {
        assert_parse(name, Entry::File, input, &[keyword_as_name(input, "if", 0)]);
    }
}

#[test]
fn a_keyword_on_the_line_after_a_return_type_is_one_error() {
    let input = "function number\nreturn 1\n";
    assert_parse(
        "keyword_after_return_type",
        Entry::File,
        input,
        &[not_a_name(input, "return")],
    );
}

#[test]
fn keywords_after_a_dot_are_member_names() {
    assert_parse("keywords_as_members", Entry::Body, "x.return\ny?.if\n", &[]);
}

/// "**A setting's name in `app.config.lr`** may be a reserved word: only a name can stand there"
/// (Language specification → Keywords), on a line of its own too, where a declaration could begin.
#[test]
fn every_keyword_before_a_colon_is_a_settings_name() {
    const BELOW_A_VALUE: &str = "config {\n  app {\n    port: 1\n    §: a\n    name: b\n  }\n}\n";
    let keywords = [
        "await", "boolean", "break", "continue", "else", "export", "expose", "false", "for",
        "function", "if", "import", "is", "match", "mut", "never", "notFound", "nothing", "null",
        "number", "raise", "return", "Self", "self", "string", "true", "void", "while",
    ];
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
        for keyword in keywords {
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
        Code::S065,
        at(input, ":", 1),
        ":",
        "a type is missing after `is`",
        "Write the type, or remove the `is`.",
    );
    assert_eq!(check(Entry::File, input).diags, [missing]);
}
