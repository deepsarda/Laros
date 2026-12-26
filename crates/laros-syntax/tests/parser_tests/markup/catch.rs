//! `@catch`, an error boundary's fallback (Language specification → Markup → Control flow →
//! @catch): "`@catch` is allowed only as the last child of a `<Boundary>`. Anywhere else, code
//! included, it's one error at the `@`", and "neither `err` nor `ctx` takes a written type". Its
//! two names are both written: `CatchBlock = "@catch" "(" identifier "," identifier ")" Block`.
//! Its place in code has its tests in `code_around_markup`.

use laros_diagnostics::messages::{S127, S128};

use super::{incomplete, without_parentheses};
use crate::{Diag, Entry, assert_errors, assert_parse, assert_tree, at, diag};

/// The error over `written`, a `@catch`'s parentheses that don't hold its two names. The quick fix writes
/// the `names` there.
fn not_two_names(input: &str, written: &str, names: &str) -> Diag {
    diag(S127 {}, at(input, written, 0), written).safe(&format!("({names})"))
}

macro_rules! names {
    ($($name:ident: $input:literal, $written:literal, $fix:literal;)*) => {$(
        #[test]
        fn $name() {
            let input = $input;
            assert_errors(
                Entry::Content,
                input,
                &[not_two_names(input, $written, $fix)],
            );
        }
    )*};
}

names! {
    a_catch_with_no_names: "<Boundary>@catch () { x }</Boundary>\n", "()", "error, ctx";
    a_catch_with_one_name: "<Boundary>@catch (e) { x }</Boundary>\n", "(e)", "e, ctx";
    a_catch_with_three_names: "<Boundary>@catch (e, c, d) { x }</Boundary>\n", "(e, c, d)", "e, c";
    a_catch_with_a_trailing_comma: "<Boundary>@catch (e, c,) { x }</Boundary>\n", "(e, c,)",
        "e, c";
    a_catch_with_a_trailing_comma_at_a_lines_end:
        "<Boundary>@catch (\n  e,\n  c,\n) { x }</Boundary>\n", "(\n  e,\n  c,\n)", "e, c";
    a_catch_with_one_name_and_a_comma: "<Boundary>@catch (e,) { x }</Boundary>\n", "(e,)",
        "e, ctx";
    a_catch_with_two_commas_between_its_names:
        "<Boundary>@catch (e,, c) { x }</Boundary>\n", "(e,, c)", "e, c";
    a_catch_with_a_type: "<Boundary>@catch (AppError e) { x }</Boundary>\n", "(AppError e)",
        "e, ctx";
    a_catch_with_two_types: "<Boundary>@catch (AppError e, Context c) { x }</Boundary>\n",
        "(AppError e, Context c)", "e, c";
}

/// With no parentheses it's the typo of Back to code with @, rule 3. Its quick fix writes them where both
/// names are there.
#[test]
fn a_catch_with_no_parentheses_is_one_error() {
    let two_names = "<Boundary>@catch e, c { x }</Boundary>\n";
    assert_errors(
        Entry::Content,
        two_names,
        &[without_parentheses(two_names, "@catch", "e, c")],
    );
    let no_names = "<Boundary>@catch { x }</Boundary>\n";
    assert_parse(
        "catch_with_no_parentheses_and_no_names",
        Entry::Content,
        no_names,
        &[incomplete(no_names, "@catch")],
    );
}

fn misplaced(input: &str, nth: usize) -> Diag {
    diag(S128 {}, at(input, "@catch", nth), "@catch")
}

macro_rules! misplaced {
    ($($(#[$note:meta])* $name:ident: $input:literal;)*) => {$(
        $(#[$note])*
        #[test]
        fn $name() {
            let input = $input;
            assert_errors(Entry::Content, input, &[misplaced(input, 0)]);
        }
    )*};
}

misplaced! {
    a_catch_with_nothing_around_it: "@catch (err, ctx) { <p>x</p> }\n";
    a_catch_in_another_element: "<div>@catch (err, ctx) { x }</div>\n";
    /// Its parent is the `<div>`: being further out, the boundary isn't its element.
    a_catch_in_an_element_of_a_boundary:
        "<Boundary><div>@catch (err, ctx) { x }</div></Boundary>\n";
    /// `<boundary>` is an HTML name, and no `<Boundary>`.
    a_catch_in_a_boundary_with_a_small_letter: "<boundary>@catch (err, ctx) { x }</boundary>\n";
    a_catch_before_an_element: "<Boundary>@catch (err, ctx) { x }<p>y</p></Boundary>\n";
    a_catch_before_text: "<Boundary>@catch (err, ctx) { x } y</Boundary>\n";
    a_catch_before_an_insertion: "<Boundary>@catch (err, ctx) { x }@{y}</Boundary>\n";
    /// The second one is last, so the first is the one that's out of place.
    a_catch_before_another: "<Boundary>@catch (err, ctx) { x }@catch (e, c) { y }</Boundary>\n";
}

/// "Anywhere else, code included, it's one error at the `@`": its names are part of what goes.
#[test]
fn a_misplaced_catch_with_no_names_is_one_error() {
    let input = "<div>@catch () { x }</div>\n";
    assert_parse(
        "misplaced_catch_with_no_names",
        Entry::Content,
        input,
        &[misplaced(input, 0)],
    );
}

/// The `@catch` is last: the text after it is what stands where its block's `{` should.
#[test]
fn a_catch_with_no_braces_is_one_error_at_it() {
    let input = "<Boundary>@catch (err, ctx) x</Boundary>\n";
    assert_errors(Entry::Content, input, &[incomplete(input, "@catch")]);
}

/// Last with only white space and comments after it, alone in its boundary, after every kind of
/// child, over lines, and in a boundary inside another. An `@catch` that starts no fallback, in
/// an address or before a tag, is text.
#[test]
fn a_catch_last_in_its_boundary_is_clean() {
    assert_parse(
        "catches_last_in_their_boundaries",
        Entry::Content,
        concat!(
            "<Boundary>\n",
            "  <Orders />\n",
            "  @catch (err, ctx) {\n",
            "    <p>@{ctx.errorId}</p>\n",
            "  }\n",
            "  <!-- c -->\n",
            "</Boundary>\n",
            "<Boundary>@if (a) { x }<Boundary>@catch (e, c) { y }</Boundary>@catch\n",
            "(e, c)\n",
            "{ z }</Boundary>\n",
            "<p>me@catch.com \\@catch (x) @catch</p>\n",
        ),
        &[],
    );
}

#[test]
fn a_catchs_names_on_lines_of_their_own_are_clean() {
    assert_parse(
        "catchs_names_on_lines_of_their_own",
        Entry::Content,
        "<Boundary>@catch (\n  e,\n  c\n) { x }</Boundary>\n",
        &[],
    );
}

/// The errors above are the same with every form. A tree is kept once for each way the parser recovers.
#[test]
fn the_whole_trees_of_catch() {
    for (name, entry, input) in [
        (
            "a_catch_with_no_names",
            Entry::Content,
            "<Boundary>@catch () { x }</Boundary>\n",
        ),
        (
            "a_catch_with_a_type",
            Entry::Content,
            "<Boundary>@catch (AppError e) { x }</Boundary>\n",
        ),
    ] {
        assert_tree(name, entry, input);
    }
}
