//! "Two lookups also see names declared below them": one inside a function of a body sees all of
//! that body's functions, and one inside `head` all its declarations (Compiler → 10. The front end
//! → Name resolution → Scopes inside a body). A declaration there with the wrong first letter is
//! still declared (Language specification → Lexical structure → Names, rule 7), so a use above it has
//! no error of its own.

use crate::{assert_errors, assert_no_errors, assert_reported, wrong_letter};

/// A file, with `§` where a name declared below is used, and marks around the declaration's own.
struct Used {
    path: &'static str,
    file: &'static str,
    kind: &'static str,
    wrong: &'static str,
    right: &'static str,
}

const USED_ABOVE: [Used; 4] = [
    Used {
        path: "components/a.store.lr",
        file: concat!(
            "store Cart {\n",
            "  function number twice() { return §() * 2 }\n",
            "  function number «name»() { return 1 }\n",
            "}\n",
        ),
        kind: "a function",
        wrong: "Date",
        right: "date",
    },
    Used {
        path: "components/a.component.lr",
        file: concat!(
            "component A() {\n",
            "  function number twice() { return §() * 2 }\n",
            "  function number «name»() { return 1 }\n",
            "  <p>@{twice()}</p>\n",
            "}\n",
        ),
        kind: "a function",
        wrong: "Date",
        right: "date",
    },
    Used {
        path: "routes/page.lr",
        file: concat!(
            "page Home() {\n",
            "  head { title: §.trim() }\n",
            "  string «name» = \"a\"\n",
            "  <p>a</p>\n",
            "}\n",
        ),
        kind: "a variable",
        wrong: "Label",
        right: "label",
    },
    Used {
        path: "routes/page.lr",
        file: concat!(
            "page Home() {\n",
            "  head { title: §() }\n",
            "  function string «name»() { return \"a\" }\n",
            "  <p>a</p>\n",
            "}\n",
        ),
        kind: "a function",
        wrong: "Date",
        right: "date",
    },
];

#[test]
fn a_use_above_a_misnamed_declaration_has_no_error() {
    for used in USED_ABOVE {
        let file = used.file.replace('§', used.wrong);
        let file = file.replace("«name»", &format!("«{}»", used.wrong));
        assert_errors(
            &[(used.path, &file)],
            &[wrong_letter(used.kind, used.right).rewritten_as(used.right)],
        );
        let file = used.file.replace('§', used.right);
        assert_no_errors(&[(used.path, &file.replace("«name»", used.right))]);
    }
}

/// So the test above says that the declaration counts.
#[test]
fn a_use_of_a_name_that_nothing_declares_is_an_error() {
    for used in USED_ABOVE {
        for name in [used.wrong, used.right] {
            let file = used.file.replace('§', name).replace("«name»", "other");
            assert_reported(&[(used.path, &file)], name, 1);
        }
    }
}
