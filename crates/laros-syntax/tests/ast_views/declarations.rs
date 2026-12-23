//! The types of a declaration that a token tells apart: an `impl`'s interface and target,
//! split at `for` (`ImplDecl = "impl" [ TypeName "for" ] TypeName …`, Language specification → Types → Interfaces),
//! a function type's parameters and return type, split at `=>` (`FunctionType = "(" List(Type)
//! ")" "=>" ( Type | "void" )`, Types → Writing types), and whether a function returns `void`.

use laros_syntax::ast::{FunctionDecl, ImplDecl, Param, Type};

use crate::{all, clean_file, text};

#[test]
fn an_impl_for_a_type_has_an_interface_and_a_target() {
    let parse = clean_file(concat!(
        "impl Comparable for Version { }\n",
        "impl Version { }\n",
        "impl geo.Comparable for geo.Point { }\n",
    ));
    let impls: Vec<(Option<String>, Option<String>)> = all::<ImplDecl>(&parse)
        .iter()
        .map(|decl| {
            (
                decl.interface().map(|t| text(&t)),
                decl.target().map(|t| text(&t)),
            )
        })
        .collect();
    assert_eq!(
        impls,
        [
            (
                Some(String::from("Comparable")),
                Some(String::from("Version"))
            ),
            (None, Some(String::from("Version"))),
            (
                Some(String::from("geo.Comparable")),
                Some(String::from("geo.Point"))
            ),
        ]
    );
}

/// A type's text and kind: `NameType number`.
fn describe(ty: &Type) -> String {
    let kind = match ty {
        Type::NameType(_) => "NameType",
        Type::NullableType(_) => "NullableType",
        Type::FunctionType(_) => "FunctionType",
        Type::ParenType(_) => "ParenType",
    };
    format!("{kind} {}", text(ty))
}

#[test]
fn a_function_types_parameters_come_before_its_arrow_and_its_return_type_after() {
    let parse = clean_file(concat!(
        "function void g(",
        "(number, string) => boolean a, ",
        "() => void b, ",
        "(number) => number? c, ",
        "((number) => string, boolean) => void d, ",
        "(number) => (string) => boolean e, ",
        "(List<(number) => void>) => Async<void> f",
        ") {}\n",
    ));
    let params: Vec<(String, Vec<String>, Option<String>)> = all::<Param>(&parse)
        .iter()
        .map(|param| {
            let Some(Type::FunctionType(ty)) = param.ty() else {
                panic!("a function type");
            };
            (
                text(&param.name_def().expect("a name")),
                ty.params().iter().map(describe).collect(),
                ty.return_type().as_ref().map(describe),
            )
        })
        .collect();
    let row = |name: &str, params: &[&str], ret: &str| {
        (
            name.to_owned(),
            params.iter().map(|p| (*p).to_owned()).collect::<Vec<_>>(),
            Some(ret.to_owned()),
        )
    };
    assert_eq!(
        params,
        [
            row(
                "a",
                &["NameType number", "NameType string"],
                "NameType boolean"
            ),
            row("b", &[], "NameType void"),
            // `Type = BaseType [ "?" ]`: the `?` belongs to the return type.
            row("c", &["NameType number"], "NullableType number?"),
            row(
                "d",
                &["FunctionType (number) => string", "NameType boolean"],
                "NameType void"
            ),
            row(
                "e",
                &["NameType number"],
                "FunctionType (string) => boolean"
            ),
            row(
                "f",
                &["NameType List<(number) => void>"],
                "NameType Async<void>"
            ),
        ]
    );
}

#[test]
fn only_a_void_return_type_makes_a_function_return_void() {
    let parse = clean_file(concat!(
        "function void a() {}\n",
        "function number b() { return 1 }\n",
        "function string? c() { return null }\n",
        "function Async<void> d() { return e() }\n",
        "function (number) => void e() { return (number n) => {} }\n",
    ));
    let returns: Vec<(String, bool)> = all::<FunctionDecl>(&parse)
        .iter()
        .map(|decl| (text(&decl.name_def().expect("a name")), decl.returns_void()))
        .collect();
    assert_eq!(
        returns,
        [
            (String::from("a"), true),
            (String::from("b"), false),
            (String::from("c"), false),
            (String::from("d"), false),
            (String::from("e"), false),
        ]
    );
}
