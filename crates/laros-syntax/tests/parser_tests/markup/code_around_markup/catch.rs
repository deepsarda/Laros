//! "`@catch` is allowed only as the last child of a `<Boundary>`. Anywhere else, code included,
//! it's one error at the `@`: '@catch stands only inside a <Boundary>, as its last child'"
//! (Language specification → Markup → Control flow → @catch, rule 1). Its names and its block are
//! read with it, so nothing in them is a second error, and what stands below it reads as usual.

use laros_diagnostics::messages::S128;

use crate::{Entry, assert_errors, assert_parse, assert_tree, at, diag};

macro_rules! one_catch_in_code {
    ($($(#[$note:meta])* $name:ident: $input:literal;)*) => {$(
        $(#[$note])*
        #[test]
        fn $name() {
            let input = $input;
            assert_errors(
                Entry::File,
                input,
                &[diag(S128 {}, at(input, "@catch", 0), "@catch")],
            );
        }
    )*};
}

one_catch_in_code! {
    a_catch_in_a_components_body:
        "component C() {\n  @catch (err, ctx) {\n    <p>x</p>\n  }\n  <p>y</p>\n}\n";
    a_catch_in_a_functions_body:
        "function void f() {\n  @catch (err, ctx) { g() }\n  h()\n}\n";
    /// The `if`'s block is code, and the boundary isn't its element.
    a_catch_in_an_ifs_block_in_a_boundary:
        "component C(boolean a) {\n  <Boundary>@if (a) { @catch (err, ctx) { <p>x</p> } }</Boundary>\n}\n";
    a_catch_with_one_name_in_a_components_body:
        "component C() {\n  @catch (err) {\n    <p>x</p>\n  }\n}\n";
    a_catch_with_no_parentheses_in_a_components_body:
        "component C() {\n  @catch {\n    <p>x</p>\n  }\n}\n";
}

/// An attribute's `@` in code is no `@catch`.
#[test]
fn an_attribute_in_a_components_body_is_clean() {
    assert_parse(
        "attribute_in_a_components_body",
        Entry::File,
        "component C() {\n  @allow(\"x\") number a = 1\n  <p>@{a}</p>\n}\n",
        &[],
    );
}

/// The errors above are the same with every form. A tree is kept once for each way the parser recovers.
#[test]
fn the_whole_trees_of_catch() {
    assert_tree(
        "a_catch_with_no_parentheses_in_a_components_body",
        Entry::File,
        "component C() {\n  @catch {\n    <p>x</p>\n  }\n}\n",
    );
}
