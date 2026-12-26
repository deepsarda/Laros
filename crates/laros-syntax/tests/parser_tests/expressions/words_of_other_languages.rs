//! Operators that another language writes as a word. "None of the words is a keyword, so a value or a
//! function of yours may have the name. Where one stands as the operator, it's one compile error
//! there" (Language specification → Lexical structure → Operators and punctuation). The rest of
//! the line reads as it was meant, and the lines around it stay.

use laros_diagnostics::messages::S149;

use crate::{Diag, Entry, assert_errors, assert_parse, assert_tree, check, diag};

/// What `word`, at its first place in `input` as a word of its own, is reported as.
fn refused(input: &str, word: &str, fix: &str) -> Diag {
    let is_part = |at: usize| {
        input[at..]
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphanumeric())
    };
    let (start, _) = input
        .match_indices(word)
        .find(|&(at, _)| !(at > 0 && is_part(at - 1)) && !is_part(at + word.len()))
        .unwrap_or_else(|| panic!("no word {word:?} in {input:?}"));
    diag(S149 { word, fix }, start..start + word.len(), word)
}

/// One test for each line: one error at the word, with `$fix`, which `laros fix` applies where it
/// has a replacement.
macro_rules! word {
    ($($name:ident: $line:literal, $word:literal, $fix:literal $(, safe $safe:literal)?;)*) => {$(
        #[test]
        fn $name() {
            let input = concat!("a()\n", $line, "\nb()\n");
            let expected = refused(input, $word, $fix)$(.safe($safe))?;
            assert_errors(Entry::Body, input, &[expected]);
        }
    )*};
}

word! {
    new_before_a_call: "x = new Foo(1)", "new", "Call the class's name: Foo(1).";
    new_before_a_name: "x = new Foo", "new", "Call the class's name: Foo().";
    new_before_a_call_and_a_member_of_it: "x = new Foo(1).bar(2)", "new",
        "Call the class's name: Foo(1).bar(2).";
    new_as_a_statement: "new Foo(1)", "new", "Call the class's name: Foo(1).";
    new_in_an_argument: "f(new Foo(1), 2)", "new", "Call the class's name: Foo(1).";
    new_in_a_declaration: "Foo x = new Foo(1)", "new", "Call the class's name: Foo(1).";

    typeof_before_a_value: "x = typeof c", "typeof",
        "To test the type of a value, use `is`, like: c is string";
    typeof_in_a_comparison: "if (typeof c.d == \"string\") { e() }", "typeof",
        "Write c.d is string.";

    instanceof_in_a_value: "x = c instanceof Foo", "instanceof",
        "Write `is` instead.", safe "is";
    instanceof_in_a_condition: "if (c.d instanceof Foo) { e() }", "instanceof",
        "Write `is` instead.", safe "is";

    as_with_a_builtin_type: "x = c as number", "as",
        "Remove `as number` where the value has that type. To test whether it does, use `is` or `match`.";
    as_with_type_arguments: "x = c as List<Todo>", "as",
        "Remove `as List<Todo>` where the value has that type. To test whether it does, use `is` or `match`.";
    as_in_an_argument: "f(c as Foo, 2)", "as",
        "Remove `as Foo` where the value has that type. To test whether it does, use `is` or `match`.";
    as_in_parentheses_before_a_member: "x = (c as Foo).bar", "as",
        "Remove `as Foo` where the value has that type. To test whether it does, use `is` or `match`.";

    not_before_a_name: "x = not c", "not", "Write `!` instead.", safe "!";
    not_before_a_comparison: "x = not c == d", "not", "Write !(c == d).";
    not_before_an_is: "if (not c is Foo) { e() }", "not", "Write !(c is Foo).";
    not_in_a_condition: "if (not c.d) { e() }", "not", "Write `!` instead.", safe "!";

    and_in_a_value: "x = c and d", "and", "Write `&&` instead.", safe "&&";
    and_between_comparisons: "if (c == 1 and d > 2) { e() }", "and",
        "Write `&&` instead.", safe "&&";
    or_in_a_value: "x = c or d", "or", "Write `||` instead.", safe "||";
    or_in_a_loops_condition: "while (c or d) { e() }", "or", "Write `||` instead.", safe "||";

    async_before_a_lambda: "x = async (number n) => n", "async",
        "Write the lambda without it: one that waits needs no word for it.";
    async_before_a_lambda_with_a_block: "f(async () => { g() })", "async",
        "Write the lambda without it: one that waits needs no word for it.";
}

/// Each word is an error of its own, with a line for each, and the three together read as `!c && d || e`
/// does.
#[test]
fn three_words_in_one_condition_are_three_errors() {
    let input = "if (not c\n  and d\n  or e) { f() }\nb()\n";
    assert_errors(
        Entry::Body,
        input,
        &[
            refused(input, "not", "Write `!` instead.").safe("!"),
            refused(input, "and", "Write `&&` instead.").safe("&&"),
            refused(input, "or", "Write `||` instead.").safe("||"),
        ],
    );
}

/// In a `@{ }`, an attribute's value included, the words are an expression's too, and in markup's
/// text they are text.
#[test]
fn a_word_in_markup_is_an_error_only_where_an_expression_goes() {
    let input = concat!(
        "component C(boolean c, boolean d) {\n",
        "  <p hidden=@{c and d}>this and that, not new</p>\n",
        "}\n",
    );
    assert_errors(
        Entry::File,
        input,
        &[refused(input, "and", "Write `&&` instead.").safe("&&")],
    );
}

/// None is a keyword, so each is a value, a function, a parameter, a field and a named argument of
/// yours.
#[test]
fn the_same_words_are_names_of_your_own() {
    assert_parse(
        "words_of_other_languages_as_values",
        Entry::Body,
        concat!(
            "number new = as + or\n",
            "typeof(new)\n",
            "not = and\n",
            "not (a)\n",
            "x = f(instanceof, not)\n",
            "x = not - 1\n",
            "x = c.as.new\n",
            "f(not: 1, as: c)\n",
            "if (or && and) { new() }\n",
            "async(1)\n",
            "x = (number async) => async\n",
        ),
        &[],
    );
    assert_parse(
        "words_of_other_languages_as_declared_names",
        Entry::File,
        concat!(
            "record R { number new; string as; boolean not }\n",
            "function number or(number and, number typeof) {\n",
            "  return and + typeof\n",
            "}\n",
            "function void async() { }\n",
            "function boolean instanceof(R new) { return new.not }\n",
        ),
        &[],
    );
}

/// "A line break ends a statement" after a name, and no word here goes on from the line above
/// (Lexical structure → Statements and line breaks, rule 2).
#[test]
fn the_same_words_alone_on_a_line_take_nothing_from_the_next() {
    for word in [
        "new",
        "typeof",
        "not",
        "and",
        "or",
        "as",
        "instanceof",
        "in",
    ] {
        let input = format!("a\n{word}\nb\n");
        let checked = check(Entry::Body, &input);
        assert_eq!(checked.diags, [], "{input:?}");
        let lines: Vec<String> = checked
            .root()
            .children()
            .map(|statement| statement.text().to_string())
            .collect();
        assert_eq!(lines, ["a", word, "b"], "{input:?}");
    }
}

/// The errors above are the same with every form. A tree is kept once for each way the parser recovers.
#[test]
fn the_whole_trees_of_words_of_other_languages() {
    for (name, entry, input) in [
        (
            "as_in_parentheses_before_a_member",
            Entry::Body,
            "a()\nx = (c as Foo).bar\nb()\n",
        ),
        ("not_before_a_name", Entry::Body, "a()\nx = not c\nb()\n"),
    ] {
        assert_tree(name, entry, input);
    }
}
