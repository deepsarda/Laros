//! An interface lists function signatures and an `impl` its functions (`InterfaceDecl =
//! "interface" type_identifier "{" Lines(FunctionSig) "}"`, Language specification → Types →
//! Interfaces). In the interface, `Self` stands for the type that implements it; the `impl` writes
//! that type's own name (rule 1).

use laros_syntax::SyntaxKind;

use crate::{Entry, assert_parse};

#[test]
fn self_in_an_interfaces_signatures_parses_as_a_type() {
    let input = concat!(
        "interface Shape {\n",
        "  function number area()\n",
        "  function Self scaled(number by)\n",
        "  function boolean same(Self other)\n",
        "}\n",
    );
    let checked = assert_parse("interface_with_self", Entry::File, input, &[]);
    assert_eq!(checked.count(SyntaxKind::INTERFACE_DECL), 1);
    assert_eq!(checked.count(SyntaxKind::PARAM), 2);
}

#[test]
fn an_impl_of_an_interface_parses_its_functions_types() {
    let input = concat!(
        "impl Shape for Square {\n",
        "  function Square scaled(number by) { return x }\n",
        "  function boolean same(Square other) { return true }\n",
        "}\n",
    );
    let checked = assert_parse("impl_of_an_interface", Entry::File, input, &[]);
    assert_eq!(checked.count(SyntaxKind::IMPL_DECL), 1);
    assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 2);
}
