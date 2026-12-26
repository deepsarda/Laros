//! `string name?`, as TypeScript has it, where Laros has `string? name`. The `?` is the one thing too much,
//! so the parser goes on behind it as behind the name. Where else it stands, and what the quick fix leaves,
//! is tested in `laros-db`.

use laros_diagnostics::messages::S199;

use crate::{Diag, Entry, assert_parse, at, diag};

#[test]
fn the_tree_of_question_marks_behind_a_name() {
    let input = concat!(
        "record R { string a?; List<R> b? = [] }\n",
        "union U = N | T(number? c?, number d)\n",
        "function void f(\n",
        "  string e?,\n",
        "  (number) => string g?,\n",
        "  number h,\n",
        ") {\n",
        "  mut string i? = null\n",
        "  l.map((number j?) => j)\n",
        "}\n",
        "component C(string k?, number m) { <p>@{k}</p> }\n",
    );
    // The `?` behind `name`, and behind its type what the quick fix moves there.
    let error = |name: &str| -> Diag {
        let mark = at(input, &format!(" {name}?"), 0);
        diag(S199::QuestionMark {}, mark.end - 1..mark.end, "?")
    };
    let moved = |name: &str| -> Diag {
        let error = error(name);
        let behind_the_type = error.at.start - name.len() - 1;
        let over = behind_the_type..error.at.end;
        error.safe_over(over, &format!("? {name}"))
    };
    assert_parse(
        "question_marks_behind_a_name",
        Entry::File,
        input,
        &[
            moved("a"),
            error("c").safe(""),
            moved("e"),
            error("g"),
            moved("i"),
            moved("j"),
            moved("k"),
        ],
    );
}
