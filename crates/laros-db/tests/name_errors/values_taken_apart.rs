//! A parameter or a constant taken apart, `({ id, title }) => …` or `const { id } = t`, is one
//! error, and "the names in it count as declared, so their uses give no error of their own"
//! (Language specification → Declarations → The order of parts). A name that isn't in it, or that
//! names a field and not a value, is reported as ever.

use laros_diagnostics::Code;

use crate::{Expected, assert_errors, error, unknown};

const LR: &str = "lib/a.lr";
const COMPONENT: &str = "components/a.component.lr";

/// The one error over `written`, which stands for a parameter. Its message is one line, so of several
/// lines it shows the brackets alone.
fn apart(written: &str) -> Expected {
    let quoted = if written.contains('\n') {
        "{ … }"
    } else {
        written
    };
    error(
        Code::S108,
        &format!("`{quoted}` can't stand in for a parameter, which is a type and a name"),
        if written.starts_with('{') {
            "Write a type and a name, like `Point point`, and read its fields in the body, like \
             `point.x`."
        } else {
            "Write a type and a name, like `List<string> items`, and read its items in the body, \
             like `items[0]`."
        },
    )
}

/// Each place of a parameter, with `§` for it and `¤` where its names are read.
const PLACES: [(&str, &str); 8] = [
    (LR, "function void f(«§») { log.info(¤) }\n"),
    (
        LR,
        "function void f(number n, «§») {\n  if (n > 1) { log.info(¤) }\n}\n",
    ),
    (
        LR,
        "function void f() {\n  function void g(«§») { log.info(¤) }\n  g()\n}\n",
    ),
    (
        LR,
        "record R { string s }\nimpl R { function void f(«§») { log.info(self.s, ¤) } }\n",
    ),
    (
        LR,
        "function void f(List<string> l) { l.forEach((«§») => log.info(¤)) }\n",
    ),
    (
        LR,
        "function void f(List<string> l) { l.forEach((«§», number n) => { log.info(n, ¤) }) }\n",
    ),
    (
        COMPONENT,
        "component A(«§») { <button on:click=@{() => log.info(¤)}>a</button> }\n",
    ),
    (
        COMPONENT,
        "component A(number n, «§») {\n  string all = \"${[¤]}\"\n  <p>@{all} @{n}</p>\n}\n",
    ),
];

#[test]
fn the_names_of_a_parameters_parts_are_declared_where_the_parameter_would_be() {
    for (written, names) in [
        ("{ id, title }", "id, title"),
        ("{ id: key, title: heading }", "key, heading"),
        ("{ id = \"x\", title: heading = \"y\" }", "id, heading"),
        ("{ id, ...others }", "id, others"),
        (
            "{ user: { name: { first }, ...others }, ids: [one, two] }",
            "first, others, one, two",
        ),
        ("{ id }: Props", "id"),
        ("{ id }: { id: string }", "id"),
        ("{ id, title } = {}", "id, title"),
        ("{\n  id,\n  title,\n}: Props", "id, title"),
        ("[one, two]", "one, two"),
        ("[, two = 1, ...others]", "two, others"),
        ("[{ id }, [two]]: Props", "id, two"),
    ] {
        for (path, place) in PLACES {
            println!("{written} in {place}");
            let file = place.replace('§', written).replace('¤', names);
            assert_errors(&[(path, &file)], &[apart(written)]);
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
            let marked = format!("«{name}»");
            let file = place.replace('§', written).replace('¤', &marked);
            assert_errors(&[(path, &file)], &[apart(written), unknown(name, None)]);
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
            unknown("two", None),
            unknown("id", None),
        ],
    );
}

/// What it's taken apart into has no first letter to correct: `Kind` names a field of someone
/// else's value. It's declared as it's written, and a name close to one is still unknown.
#[test]
fn a_name_in_a_parameters_parts_with_an_uppercase_letter_is_part_of_the_one_error() {
    let card = "{ title, Id = 1, ...rest }";
    let user = "{ user: { name, Role } }";
    assert_errors(
        &[
            (
                COMPONENT,
                &format!(
                    "component Card(«{card}») {{ <p>@{{title}} @{{Id}} @{{rest.x}} @{{«titel»}}</p> }}\n"
                ),
            ),
            (
                LR,
                &format!("function string g(«{user}») {{ return name + Role + «user» }}\n"),
            ),
            (
                "lib/b.lr",
                concat!(
                    "function List<string> f(List<string> xs) {\n",
                    "  return xs.map((«{ id, Kind }») => id + Kind)\n",
                    "}\n",
                    "function void h(«{ part: C }») { log.info(C, «part») }\n",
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
            unknown("part", None),
        ],
    );
}

fn has_no(word: &str, fix: &str) -> Expected {
    error(Code::S156, &format!("Laros has no `{word}`"), fix)
}

#[test]
fn the_names_of_a_constants_parts_are_declared_and_no_others() {
    for word in ["const", "let", "var"] {
        let source = concat!(
            "«const» { id, title: heading } = make()\n",
            "function void f(List<string> t) {\n",
            "  «const» [one, two] = t\n",
            "  log.info(id, heading, one, two, «title», «wrong1»)\n",
            "}\n",
            "function void g() { log.info(id, heading, «two») }\n",
            "function List<string> make() { return [] }\n",
        )
        .replace("const", word);
        assert_errors(
            &[(LR, &source)],
            &[
                has_no(
                    word,
                    "Give the value a type and a name first, and read its fields from it, like \
                     `todo.id`.",
                ),
                has_no(
                    word,
                    "Read each item on its own, like `string? one = t[0]`.",
                ),
                unknown("title", None),
                unknown("wrong1", None),
                unknown("two", None),
            ],
        );
    }
}
