//! A value taken apart with TypeScript's type after it: `{ title }: Props<{ size: number }>`. "The
//! names in it count as declared, so their uses give no error of their own" (Language specification →
//! Declarations → The order of parts). The names in its type are fields and parameters of the type,
//! and declare nothing. The type is part of the one error, so nothing in it is looked up.

use laros_diagnostics::Code;

use crate::{Expected, assert_declares, assert_errors, assert_undeclared, error, unknown};

const LR: &str = "lib/a.lr";

/// Types that name `wrong1`, as a field, a parameter or a part of one, with braces, a `<` or a `=>`
/// around it. No project here declares the types they name.
const TYPES: [&str; 11] = [
    "Missing<{ wrong1: string }>",
    "Missing<string, List<{ wrong1: { a: string } }>>",
    "Missing & { wrong1: string }",
    "{ wrong1: string } | null",
    "{ wrong1: string }[]",
    "[{ wrong1: string }, Missing]",
    "(wrong1: string) => void",
    "({ wrong1 }: { wrong1: string }) => { a: string }",
    "() => { wrong1: string }",
    "{\n  wrong1: string\n  b?: number\n}",
    "Missing<\n  { wrong1: string }\n>",
];

/// The one error over `written`, which stands for a parameter, with the advice `fix`.
fn apart(written: &str, fix: &str) -> Expected {
    let quoted = if written.contains('\n') {
        "{ … }"
    } else {
        written
    };
    error(
        Code::S108,
        &format!("`{quoted}` can't stand in for a parameter, which is a type and a name"),
        fix,
    )
}

const READ_FIELDS: &str =
    "Write a type and a name, like `Point point`, and read its fields in the body, like `point.x`.";

/// Each place of a parameter, with `§` for it and `¤` where names are read.
const PARAMETERS: [&str; 5] = [
    "function void f(§) { log.info(¤) }\n",
    "function void f() {\n  function void g(number n, §) { log.info(n, ¤) }\n  g(1)\n}\n",
    "record R { string s }\nimpl R { function void f(§) { log.info(self.s, ¤) } }\n",
    "function void f(List<string> l) { l.forEach((§) => log.info(¤)) }\n",
    "function void f(List<string> l) {\n  l.forEach((§, number n) => { log.info(n, ¤) })\n}\n",
];

#[test]
fn only_the_names_before_the_type_are_declared_by_a_parameter() {
    for ty in TYPES {
        for parts in ["{ id, title: heading }", "{ 0: id, 1: heading }"] {
            let written = format!("{parts}: {ty}");
            for place in PARAMETERS {
                let marked = format!("«{written}»");
                assert_declares(
                    (LR, place),
                    (&marked, "number other"),
                    "«id», «heading»",
                    &[apart(&written, READ_FIELDS)],
                );
                let wrong = place.replace('§', &marked).replace('¤', "id, «wrong1»");
                assert_errors(
                    &[(LR, &wrong)],
                    &[apart(&written, READ_FIELDS), unknown("wrong1", None)],
                );
            }
        }
    }
}

/// Each declaration whose parameters are props: its file, its header up to the `(`, and its body
/// with `¤` where a name is shown.
const WITH_PROPS: [(&str, &str, &str); 3] = [
    (
        "components/card.component.lr",
        "component Card",
        "{ <p>@{[¤]}</p> }\n",
    ),
    (
        "pages/index.page.lr",
        "page Home",
        "{\n  <p>a</p>\n  <p>@{[¤]}</p>\n}\n",
    ),
    (
        "pages/index.layout.lr",
        "layout Frame",
        "{ <p>@{[¤]}</p> }\n",
    ),
];

#[test]
fn only_the_names_before_the_type_are_declared_by_props() {
    for (written, params) in [
        (
            "{ id, title: heading }: PropsWithChildren<{ id: string; wrong1: string }>",
            "string id, string title",
        ),
        (
            "{ id, title: heading }: { id: string } & { title: string; wrong1: string }",
            "string id, string title",
        ),
        (
            "{ id, heading }: (wrong1: string) => void",
            "string id, string heading",
        ),
        ("{ 0: id, 1: heading }", "string id, string heading"),
    ] {
        for (path, header, body) in WITH_PROPS {
            let fix = format!("Write a parameter for each prop, like `{header}({params})`.");
            let marked = format!("«{written}»");
            let text = format!("{header}(§) {body}");
            assert_declares(
                (path, &text),
                (&marked, "number other"),
                "«id», «heading»",
                &[apart(written, &fix)],
            );
            let wrong = text.replace('§', &marked).replace('¤', "id, «wrong1»");
            assert_errors(
                &[(path, &wrong)],
                &[apart(written, &fix), unknown("wrong1", None)],
            );
        }
    }
}

/// A constant of a file is known in all of it, and one of a body below it.
#[test]
fn only_the_names_before_the_type_are_declared_by_a_constant() {
    let has_no_const = || {
        error(
            Code::S156,
            "Laros has no `const`",
            "Give the value a type and a name first, and read its fields from it, like `todo.id`.",
        )
    };
    for ty in TYPES {
        let declaration = format!("«const» {{ id, title: heading }}: {ty} = make()");
        for text in [
            "§\nfunction void f() { log.info(¤, «wrong1») }\nfunction List<string> make() { return [] }\n",
            "function void f() {\n  §\n  log.info(¤, «wrong1»)\n}\nfunction List<string> make() { return [] }\n",
        ] {
            assert_declares(
                (LR, text),
                (&declaration, ""),
                "«id», «heading»",
                &[has_no_const(), unknown("wrong1", None)],
            );
        }
    }
}

/// The bracket is a second mistake, on a line of its own here, and the names are known in the body all
/// the same.
#[test]
fn the_names_before_a_type_are_declared_where_the_list_is_not_closed() {
    let written = "{ id }: Missing<{ wrong1: string }>";
    let source =
        format!("function void f(\n  «{written}»,\n  number n«» {{ log.info(id, n, «wrong1») }}\n");
    let missing = error(Code::S020, "expected `)`, found `{`", "Add `)` here.");
    assert_errors(
        &[(LR, &source)],
        &[
            apart(written, READ_FIELDS),
            missing,
            unknown("wrong1", None),
        ],
    );
    assert_undeclared(&[(LR, "function void f() { log.info(«id») }\n")]);
}
