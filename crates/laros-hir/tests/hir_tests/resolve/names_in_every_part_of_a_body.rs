//! A name declared nowhere is an error wherever a body can write one (Language specification →
//! Declarations → Scope): the places that are easily missed, since the code around them resolves
//! without them. And the or-patterns and lost names that make no error, or one, by a hair.

use laros_diagnostics::Code;

use super::marked::{Shown, errors, unmarked};

/// The error of the name `name` at `at`, declared nowhere and near no other name.
fn unknown(at: std::ops::Range<usize>, name: &str) -> Shown {
    (
        Code::F007,
        at,
        format!("`{name}` isn't declared"),
        String::from("Check the spelling, or declare or import it."),
    )
}

/// Each name marked `«like this»` is declared nowhere, and there's no other error.
#[track_caller]
fn assert_unknown(path: &str, marked: &str) {
    let (src, places) = unmarked(marked);
    let expected: Vec<Shown> = places
        .into_iter()
        .map(|at| unknown(at.clone(), &src[at]))
        .collect();
    assert_eq!(errors(path, &src), expected, "{src}");
}

/// "A tagged string is a call into a package" (Lexical structure → Tagged strings, rule 4), so
/// its tag is a name in scope like any other's callee.
#[test]
fn the_tag_of_a_tagged_string_is_looked_up() {
    assert_unknown(
        "lib/a.lr",
        concat!(
            "function void f(number id) {\n",
            "  log.info(«zzz»\"a\")\n",
            "  log.info(«yyy»\"a ${id} ${«xxx»}\")\n",
            "  log.info(«www»\"\"\"\n",
            "    a\n",
            "    \"\"\")\n",
            "}\n",
        ),
    );
}

/// The arguments of an attribute on a declaration inside a body are code of that body: on a
/// value, whichever block declares it, and on a function.
#[test]
fn the_arguments_of_an_attribute_inside_a_body_are_looked_up() {
    assert_unknown(
        "lib/c.component.lr",
        concat!(
            "component C(number low) {\n",
            "  @check(low, «zzz») mut number x = 1\n",
            "  @check(«yyy») function void g(number n) {\n",
            "    @check(n, «xxx») mut number y = 1\n",
            "    @check(n, «www») function void h() { }\n",
            "  }\n",
            "  <p>@{x}</p>\n",
            "}\n",
        ),
    );
    assert_unknown(
        "lib/a.store.lr",
        "store S {\n  @check(«zzz») local mut number x = 1\n}\n",
    );
    assert_unknown(
        "lib/a.lr",
        "function void f() {\n  @check(«zzz») mut number x = 1\n  @check(«yyy») function void g() { }\n}\n",
    );
}

/// The alternatives of an or-pattern bind the same names (Patterns): a nested or-pattern binds what each of
/// its alternatives does, so it counts once, wherever it stands in the alternatives around it.
#[test]
fn an_or_pattern_nested_in_an_alternative_binds_its_names_for_that_one() {
    let f = |pattern: &str| {
        format!(
            "function number f(Shape s) {{\n  return match (s) {{\n    {pattern} => x\n    _ => 0\n  }}\n}}\n"
        )
    };
    for pattern in [
        "C(A(x, _) | B(x, _), _) | A(x, _)",
        "A(x, _) | C(A(x, _) | B(x, _), _)",
        "C(A(x, _) | B(x, _), _) | C(B(x, _) | A(x, _), _)",
        "C(D(A(x) | B(x)) | A(x), _) | A(x, _)",
    ] {
        assert_eq!(errors("lib/a.lr", &f(pattern)), [], "{pattern}");
    }
    let (src, places) = unmarked(&f("C(A(x, y) | B(x, y), _) | «A(x, _)»"));
    let differs = (
        Code::F011,
        places[0].clone(),
        String::from(
            "this alternative binds `x`, but the first one binds `x` and `y`: the alternatives of \
             an or-pattern must bind the same names, so its arm can use them whichever one matched",
        ),
        String::from(
            "Bind the same names in every alternative, or give this alternative an arm of its own.",
        ),
    );
    assert_eq!(errors("lib/a.lr", &src), [differs]);
}

/// "While a declaration the name could mean has lost its own name to an error …, an unknown name
/// in its scope gets no error of its own" (Compiler → 10. The front end → Scopes inside a body,
/// item 4). Past the block there's no such declaration, however many of them it held.
#[test]
fn a_block_whose_declarations_lost_their_names_silences_nothing_after_it() {
    let lost = "mut number «=» 0";
    for block in [
        format!("if (ok) {{ {lost}; zzz() }}"),
        format!("if (ok) {{ {lost}; {lost}; zzz() }}"),
        format!("if (ok) {{ {lost}; {lost}; {lost}; zzz() }}"),
        format!("if (ok) {{ {lost}; if (ok) {{ {lost}; {lost} }}; zzz() }}"),
    ] {
        let marked = format!("function void f(boolean ok) {{\n  {block}\n  «zzz»()\n}}\n");
        let (src, mut places) = unmarked(&marked);
        let after = places.pop().expect("the name after the block");
        let no_name = |at| {
            (
                Code::S020,
                at,
                String::from("expected a name, found `=`"),
                String::from("Add a name here."),
            )
        };
        let mut expected: Vec<Shown> = places.into_iter().map(no_name).collect();
        expected.push(unknown(after, "zzz"));
        assert_eq!(errors("lib/a.lr", &src), expected, "{src}");
    }
}
