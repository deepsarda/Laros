//! Types in the code of an `@{ }`: a constant's, a call's type arguments, the one after `is`, a
//! pattern's and a lambda parameter's. Their `<` is never a tag ("Where a type is written, `<` after
//! its name opens type arguments": Language specification → Markup → Where a tag can start, rule 2),
//! and the code reads the same on several lines as on one ("Every other line break is white space":
//! Lexical structure → Statements and line breaks), in content and as an attribute's value. "An
//! insertion's expression is used, so in `@{ }` they open there only where a constant's declaration
//! follows, a type and then a name" (rule 2), and anything else is a comparison or a call.

use crate::reads_as::without_trivia;
use crate::{Entry, assert_parse, check};

/// The code of an insertion on one line, and the same code with line breaks in it.
type OnLines = (&'static str, &'static [&'static str]);

const CODE: [OnLines; 11] = [
    (
        "Post b = c; d is R<number>",
        &[
            "Post b\n= c; d is R<number>",
            "Post b =\n  c\n  d is R<number>",
            "Post b\n  = c\n  d\n  is R<number>",
        ],
    ),
    (
        "List<Post> posts = all(); posts.length",
        &[
            "List<Post> posts\n  = all()\n  posts.length",
            "\n  List<Post> posts = all()\n  posts.length\n",
            "List<\n    Post\n  > posts = all()\n  posts.length",
        ],
    ),
    (
        "Map<string, List<number>> m = { \"a\": [1] }; m.size",
        &[
            "Map<string,\n  List<number>> m = { \"a\": [1] }\n  m.size",
            "Map<string, List<number>> m\n  = {\n    \"a\": [1]\n  }\n  m.size",
        ],
    ),
    (
        "number a = 1; Result<number, E> r = load(a); r is Ok<number>",
        &["number a = 1\n  Result<number, E> r\n  = load(a)\n  r is Ok<number>"],
    ),
    (
        "api.get<Rate>(url)",
        &[
            "api\n  .get<Rate>(url)",
            "api.get<Rate>(\n    url\n  )",
            "api.\n  get<Rate>(url)",
        ],
    ),
    (
        "first<Map<string, number>>(a).title",
        &[
            "first<Map<string, number>>(a)\n  .title",
            "first<Map<string,\n  number>>(a).title",
        ],
    ),
    (
        "d is R<number> && ready",
        &[
            "d is R<number>\n  && ready",
            "d\n  is R<number> &&\n  ready",
        ],
    ),
    (
        "if (d is List<number>) { 1 } else { 2 }",
        &[
            "if (d is List<number>)\n  { 1 }\n  else { 2 }",
            "if (d is List<number>) {\n    1\n  } else {\n    2\n  }",
            "if (d\n  is List<number>) { 1 } else { 2 }",
        ],
    ),
    (
        "match (d) { R<number> r => r.x; _ => 1 }",
        &["match (d) {\n    R<number> r => r.x\n    _ => 1\n  }"],
    ),
    (
        "xs.map((List<number> x) => x.size)",
        &[
            "xs.map((List<number> x) =>\n    x.size)",
            "xs.map((\n    List<number> x\n  ) => x.size)",
            "xs\n  .map((List<number> x) => x.size)",
        ],
    ),
    (
        "(Map<string, number> m, List<Post> p) => p",
        &["(Map<string, number> m,\n  List<Post> p) => p"],
    ),
];

/// `code` inserted in content, and as an attribute's value.
fn inserted(code: &str) -> [String; 2] {
    [
        format!("<p>@{{ {code} }}</p>\n<i>b</i>\n"),
        format!("<p title=@{{ {code} }} id=\"c\">x</p>\n<i>b</i>\n"),
    ]
}

/// Every form on one line, whose trees the forms over lines are compared with below.
#[test]
fn types_in_the_code_of_an_insertion_are_types_in_content_and_in_attributes() {
    let mut in_content = String::new();
    let mut unquoted = String::new();
    let mut quoted = String::new();
    for (code, _) in CODE {
        in_content += &format!("<p>@{{ {code} }}</p>\n");
        unquoted += &format!("<p title=@{{ {code} }}>x</p>\n");
        quoted += &format!("<p title=\"a @{{ {code} }}\">x</p>\n");
    }
    for (name, input) in [
        ("types_in_an_insertion", &in_content),
        ("types_in_an_attributes_insertion", &unquoted),
        ("types_in_a_quoted_values_insertion", &quoted),
    ] {
        assert_parse(name, Entry::Content, input, &[]);
    }
}

#[test]
fn an_insertions_code_with_types_reads_the_same_over_lines_as_on_one() {
    for (on_one_line, over_lines) in CODE {
        let whole = inserted(on_one_line);
        for code in over_lines {
            for (broken, whole) in inserted(code).iter().zip(&whole) {
                for broken in [broken.clone(), broken.replace('\n', "\r\n")] {
                    let whole = check(Entry::Content, whole);
                    let checked = check(Entry::Content, &broken);
                    assert_eq!(checked.diags, [], "{broken:?}");
                    assert_eq!(
                        words(&without_trivia(&checked.root())),
                        words(&without_trivia(&whole.root())),
                        "{broken:?} isn't read as {on_one_line:?}"
                    );
                }
            }
        }
    }
}

/// The lines of a tree without the text between two elements, which holds the line's end.
fn words(tree: &[String]) -> Vec<&str> {
    tree.iter()
        .map(String::as_str)
        .filter(|line| !line.contains("MARKUP_TEXT"))
        .collect()
}

/// Comparisons of a name in lowercase, which no type's name is. The last two stand after a constant.
const COMPARISONS: [&str; 7] = [
    "high < b",
    "high < task.priority",
    "high < Low",
    "high < 3",
    "high < b && c",
    "number b = 1; high < b",
    "\n  number b = 1\n  high < b\n",
];

/// `code` inserted in content, as an attribute's value, and in a quoted one, which ends with its
/// line.
fn compared(code: &str) -> Vec<String> {
    let mut lines = vec![
        format!("<p>@{{{code}}}</p>\n"),
        format!("<p title=@{{{code}}}>x</p>\n"),
    ];
    if !code.contains('\n') {
        lines.push(format!("<p title=\"a @{{{code}}}\">x</p>\n"));
    }
    lines
}

#[test]
fn a_comparison_is_the_value_of_its_insertion() {
    let input: String = COMPARISONS.iter().flat_map(|code| compared(code)).collect();
    assert_parse("comparisons_in_an_insertion", Entry::Content, &input, &[]);
}

/// `High` could be a type, and no name follows what would be its type arguments. The tree is the
/// one that `high` has above, to the byte.
#[test]
fn a_comparison_in_an_insertion_can_start_with_an_uppercase_name() {
    for input in COMPARISONS.iter().flat_map(|code| compared(code)) {
        let uppercase = input.replace("high", "High");
        let checked = check(Entry::Content, &uppercase);
        assert_eq!(checked.diags, [], "{uppercase:?}");
        assert_eq!(
            format!("{:#?}", checked.root()),
            format!("{:#?}", check(Entry::Content, &input).root()).replace("high", "High"),
            "{uppercase:?}"
        );
    }
}

/// A name after the type arguments makes them a constant's type, and a `(` makes them a call's
/// (rule 3).
#[test]
fn type_arguments_of_an_uppercase_name_in_an_insertion_belong_to_a_constant_or_a_call() {
    let input: String = ["List<Todo> a = b; a.length", "Set<number>(xs).size"]
        .iter()
        .flat_map(|code| compared(&format!(" {code} ")))
        .collect();
    assert_parse(
        "type_arguments_of_an_uppercase_name_in_an_insertion",
        Entry::Content,
        &input,
        &[],
    );
}
