//! Statements that other languages have and Laros writes another way: `elif`, `switch`, `try`,
//! `throw` and the like. "There's no `try` and no `catch`" (Language specification → Errors), and
//! Language specification → Statements lists every statement there is. Each of the others is one
//! error at its word, which says what Laros has, and its blocks are read as statements, so nothing
//! in them is a second error.

use laros_diagnostics::{messages::S021, words::Place::Statement};
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_errors, assert_parse, at, diag, of_word};

/// The error at the `nth` `word`, whose text its row of the table has.
fn has_no(input: &str, word: &str, nth: usize) -> Diag {
    of_word(word, Statement, at(input, word, nth))
}

#[test]
fn another_languages_else_if_goes_on_with_its_chain() {
    let input = concat!(
        "if (a) { g() } elif (b) { h() } else { i() }\n",
        "if (a) { g() }\nelsif (b) { h() }\nelseif (c) { i() }\n",
        "j()\n",
    );
    let checked = assert_errors(
        Entry::Body,
        input,
        &[
            has_no(input, "elif", 0),
            has_no(input, "elsif", 0),
            has_no(input, "elseif", 0),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::ELSE_BRANCH), 4);
}

#[test]
fn another_languages_word_for_an_if_or_a_loop_reads_as_one() {
    let input = concat!(
        "unless (a) { g() } else { h() }\n",
        "until (a) { g() }\n",
        "j()\n",
    );
    assert_parse(
        "if_and_loops_of_other_languages",
        Entry::Body,
        input,
        &[has_no(input, "unless", 0), has_no(input, "until", 0)],
    );
}

#[test]
fn a_loop_with_no_header_is_one_error_and_its_block_is_read() {
    let input = concat!(
        "do { g() } while (a)\n",
        "do {\n  g()\n}\nwhile (a) { h() }\n",
        "loop { g() }\n",
        "j()\n",
    );
    // The `while` below a `do`'s `}`, with a block of its own, is a statement.
    let checked = assert_errors(
        Entry::Body,
        input,
        &[
            has_no(input, "do", 0),
            has_no(input, "do", 1),
            has_no(input, "loop", 0),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::WHILE_STMT), 1);
}

#[test]
fn a_switch_is_one_error_whatever_its_cases_hold() {
    let input = concat!(
        "switch (a) {\n  case 1:\n    g()\n    break\n  case \"b\": { h() }\n  default: i()\n}\n",
        "j()\n",
    );
    assert_errors(Entry::Body, input, &[has_no(input, "switch", 0)]);
}

#[test]
fn a_try_is_one_error_and_all_of_its_blocks_are_read() {
    let input = concat!(
        "try { g() } catch (e) { h(e) } finally { i() }\n",
        "try {\n  g()\n} catch {\n  h()\n}\n",
        "j()\n",
    );
    assert_parse(
        "try_statements",
        Entry::Body,
        input,
        &[has_no(input, "try", 0), has_no(input, "try", 1)],
    );
}

/// What stands in the parentheses goes away with the `catch`, so it's no variable with a type.
#[test]
fn a_try_whose_catch_has_a_type_is_one_error() {
    let input = "try { g() } catch (Exception e) { h(e) }\nj()\n";
    let errors = [has_no(input, "try", 0)];
    assert_parse("try_whose_catch_has_a_type", Entry::Body, input, &errors);
}

/// What another language makes to throw it, `new Error("no")`, is a part of the one mistake.
#[test]
fn a_throw_is_one_error_over_its_line() {
    let input = concat!(
        "if (a) { throw \"no\" }\n",
        "throw Error(\"no\")\n",
        "throw new Error(\"no @{n}\")\n",
        "j()\n",
    );
    assert_errors(
        Entry::Body,
        input,
        &[
            has_no(input, "throw", 0),
            has_no(input, "throw", 1),
            has_no(input, "throw", 2),
        ],
    );
}

/// A word and a name on a line start a declaration elsewhere, and no type is called `throw`.
#[test]
fn a_throw_of_a_name_is_the_same_error() {
    let input = "if (a) { throw e }\nthrow err\nj()\n";
    assert_parse(
        "throw_of_a_name",
        Entry::Body,
        input,
        &[has_no(input, "throw", 0), has_no(input, "throw", 1)],
    );
}

/// None is a keyword (Lexical structure → Keywords), so each is a name wherever its statement
/// doesn't follow it.
#[test]
fn each_word_is_a_name_everywhere_else() {
    assert_parse(
        "borrowed_words_as_names",
        Entry::Body,
        concat!(
            "number do = loop + until\n",
            "try()\n",
            "throw(do)\n",
            "until(do)\n",
            "unless(do, foreach)\n",
            "loop = elif\n",
            "x.try()\n",
        ),
        &[],
    );
}

/// With no block after it on its line, `elif(a)` below an `if` is a call, and so is the last one.
#[test]
fn a_call_of_a_function_named_elif_below_an_if_is_no_branch() {
    assert_parse(
        "calls_of_borrowed_words_below_an_if",
        Entry::Body,
        concat!(
            "if (a) { g() }\n",
            "elif(a)\n",
            "if (a) {\n  g()\n}\n",
            "elsif(a).b()\n",
            "elseif(a)\n",
            "{ \"a\": 1 }\n",
        ),
        &[],
    );
}

/// The word and the `(` are two mistakes, each at its own token, and the word comes first.
#[test]
fn another_languages_else_if_still_being_typed_is_one_error_at_its_word() {
    let input = "if (a) { g() } elif (b";
    let found = [
        has_no(input, "elif", 0),
        diag(
            S021::Bracket {
                open: "(",
                close: ")",
            },
            at(input, "(", 2),
            "(",
        ),
    ];
    let checked = assert_errors(Entry::Body, input, &found[..1]);
    assert_eq!(checked.found, found);
}

/// "Laros has no `try`" is the one error, whatever its header lacks.
#[test]
fn a_try_whose_catch_lost_its_paren_is_one_error() {
    let input = "try { g() } catch (e { h(e) } finally { i() }\nj()\n";
    assert_errors(Entry::Body, input, &[has_no(input, "try", 0)]);
}
