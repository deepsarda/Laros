//! A parameter or a constant taken apart, `({ id, title }) => …` or `const { id } = t`, is one
//! error, and "the names in it count as declared, so their uses give no error of their own"
//! (Language specification → Declarations → The order of parts). A name that isn't in it, or that
//! names a field and not a value, is reported as ever. A component's props are in
//! `components_written_as_in_react.rs`.

use laros_diagnostics::messages::S108;

use crate::{
    Expected, assert_declares, assert_errors, assert_undeclared, error, unknown, unknown_or_text,
};

const LR: &str = "lib/a.lr";

/// The one error over `parts`, which stand for a parameter.
pub(crate) fn apart(parts: &str) -> Expected {
    if parts.starts_with('{') {
        error(S108::ParameterWithBraces {})
    } else {
        error(S108::ParameterWithSquareBrackets {})
    }
}

/// `written`, a value taken apart with its type or its default behind it, with marks around the braces or
/// the brackets.
pub(crate) fn marked(written: &str) -> String {
    let mut depth = 0;
    let end = written
        .char_indices()
        .find_map(|(at, c)| {
            depth += match c {
                '{' | '[' => 1,
                '}' | ']' => -1,
                _ => 0,
            };
            (depth == 0).then_some(at + 1)
        })
        .expect("brackets that close");
    format!("«{}»{}", &written[..end], &written[end..])
}

/// Each place of a parameter, with `§` for it and `¤` where its names are read.
const PLACES: [(&str, &str); 6] = [
    (LR, "function void f(§) { log.info(¤) }\n"),
    (
        LR,
        "function void f(number n, §) {\n  if (n > 1) { log.info(¤) }\n}\n",
    ),
    (
        LR,
        "function void f() {\n  function void g(§) { log.info(¤) }\n  g()\n}\n",
    ),
    (
        LR,
        "record R { string s }\nimpl R { function void f(§) { log.info(self.s, ¤) } }\n",
    ),
    (
        LR,
        "function void f(List<string> l) { l.forEach((§) => log.info(¤)) }\n",
    ),
    (
        LR,
        "function void f(List<string> l) { l.forEach((§, number n) => { log.info(n, ¤) }) }\n",
    ),
];

#[test]
fn the_names_of_a_parameters_parts_are_declared_where_the_parameter_would_be() {
    for (written, names) in [
        ("{ id, title }", "«id», «title»"),
        ("{ id: key, title: heading }", "«key», «heading»"),
        ("{ id = \"x\", title: heading = \"y\" }", "«id», «heading»"),
        ("{ id, ...others }", "«id», «others»"),
        (
            "{ user: { name: { first }, ...others }, ids: [one, two] }",
            "«first», «others», «one», «two»",
        ),
        ("{ id }: Props", "«id»"),
        ("{ id }: { id: string }", "«id»"),
        ("{ id, title } = {}", "«id», «title»"),
        ("{\n  id,\n  title,\n}: Props", "«id», «title»"),
        ("[one, two]", "«one», «two»"),
        ("[, two = 1, ...others]", "«two», «others»"),
        ("[{ id }, [two]]: Props", "«id», «two»"),
    ] {
        for (path, place) in PLACES {
            assert_declares(
                (path, place),
                (&marked(written), "number other"),
                names,
                &[apart(written)],
            );
        }
    }
}

/// `title: heading` declares `heading`, `user: { name }` declares `name`, and the type after them
/// declares nothing.
#[test]
fn a_name_that_a_parameters_parts_dont_declare_is_unknown() {
    for (written, name) in [
        ("{ id }", "wrong1"),
        ("{ title: heading }", "title"),
        ("{ user: { name } }", "user"),
        ("{ id }: { id: string; wrong1: string }", "wrong1"),
        ("[one, two]", "wrong1"),
    ] {
        for (path, place) in PLACES {
            println!("{written} in {place}");
            let file = place
                .replace('§', &marked(written))
                .replace('¤', &format!("«{name}»"));
            assert_errors(&[(path, &file)], &[apart(written), unknown_or_text(name)]);
        }
    }
}

#[test]
fn the_names_of_a_parameters_parts_end_with_its_function() {
    assert_errors(
        &[(
            LR,
            concat!(
                "function void f(«{ id }», List<string> l) {\n",
                "  l.forEach((«[one, two]») => log.info(id, one, two))\n",
                "  log.info(id, «two»)\n",
                "}\n",
                "function void g() { log.info(«id») }\n",
            ),
        )],
        &[
            apart("{ id }"),
            apart("[one, two]"),
            unknown_or_text("two"),
            unknown_or_text("id"),
        ],
    );
}

/// What it's taken apart into has no first letter to correct: `Kind` names a field of someone
/// else's value. It's declared as it's written, and a name close to one is still unknown. Such a name
/// is reported only before a `.`: anywhere else it may be a case.
#[test]
fn a_name_in_a_parameters_parts_with_an_uppercase_letter_is_part_of_the_one_error() {
    let card = "{ title, Id = 1, ...rest }";
    let user = "{ user: { name, Role } }";
    assert_errors(
        &[
            (
                "lib/c.lr",
                &format!(
                    "function void f(«{card}») {{ log.info(title, Id.x, rest.x, «titel») }}\n"
                ),
            ),
            (
                LR,
                &format!("function string g(«{user}») {{ return name + Role.x + «user» }}\n"),
            ),
            (
                "lib/b.lr",
                concat!(
                    "function List<string> f(List<string> xs) {\n",
                    "  return xs.map((«{ id, Kind }») => id + Kind.x)\n",
                    "}\n",
                    "function void h(«{ part: C }») { log.info(C.x, «part») }\n",
                ),
            ),
        ],
        &[
            apart(card),
            unknown("titel", Some("title")),
            apart(user),
            unknown("user", None),
            apart("{ id, Kind }"),
            apart("{ part: C }"),
            unknown_or_text("part"),
        ],
    );
    assert_undeclared(&[(
        LR,
        "function void f() { log.info(«title», «Id».x, «rest».x, «name», «Role».x, «id», «Kind».x, «C».x) }\n",
    )]);
}

/// A constant of a file is known in all of it, and one of a function below it alone.
#[test]
fn the_names_of_a_constants_parts_are_declared_and_no_others() {
    for word in ["const", "let", "var"] {
        let source = concat!(
            "const «{ id, title: heading }» = make()\n",
            "function void f(List<string> t) {\n",
            "  const «[one, two]» = t\n",
            "  log.info(id, heading, one, two, «title», «wrong1»)\n",
            "}\n",
            "function void g() { log.info(id, heading, «one», «two») }\n",
            "function List<string> make() { return [] }\n",
        )
        .replace("const", word);
        assert_errors(
            &[(LR, &source)],
            &[
                error(S108::Braces {}),
                error(S108::SquareBrackets {}),
                unknown_or_text("title"),
                unknown_or_text("wrong1"),
                unknown_or_text("one"),
                unknown_or_text("two"),
            ],
        );
    }
    assert_undeclared(&[(LR, "function void g() { log.info(«id», «heading») }\n")]);
}
