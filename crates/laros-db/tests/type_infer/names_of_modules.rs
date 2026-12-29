//! A parameter or a variable may have the name of a built-in module, like `text`, `format` or `t`, and then it's
//! only that value (Language specification → Declarations → Scope, rule 3).

use laros_diagnostics::messages::T014;

use crate::programs::{Around, assert_rows};

const IN_SHOW: Around = Around {
    path: "lib/a.lr",
    item: "show",
    before: "\
record Todo { string title; boolean done }
impl Todo { function string label() { return self.title } }
record Visit { string page }
function void show(List<Todo> todos, Visit session, string name, string? random) {
  ",
    after: "\n}\n",
};

#[test]
fn a_value_named_like_a_module_has_the_members_of_its_own_type() {
    let no_member = |ty, name| T014::NoSuchMember { ty, name }.into();
    assert_rows(
        IN_SHOW,
        &[
            (
                "List<Todo> open = todos.filter((Todo t) => !t.done)",
                &[
                    "todos: List<Todo>",
                    "t: Todo",
                    "t.done: boolean",
                    "!t.done: boolean",
                    "(Todo t) => !t.done: (Todo) => boolean",
                    "todos.filter((Todo t) => !t.done): List<Todo>",
                ],
            ),
            (
                "for (Todo t of todos) { string label = t.label() }",
                &["todos: List<Todo>", "t: Todo", "t.label(): string"],
            ),
            (
                "string text = name.trim()\n  number size = text.length",
                &[
                    "name: string",
                    "name.trim(): string",
                    "text: string",
                    "text.length: number",
                ],
            ),
            (
                "string format = \"short\"\n  string shown = format.trim()",
                &[
                    "\"short\": string",
                    "format: string",
                    "format.trim(): string",
                ],
            ),
            (
                "string page = session.page",
                &["session: Visit", "session.page: string"],
            ),
            (
                "number? size = random?.length",
                &["random: string?", "random?.length: number?"],
            ),
        ],
        vec![
            // The module has a `date`, so the reader may have meant that one.
            (
                "string format = \"short\"\n  string shown = «format.date»(name)",
                vec![T014::ShadowedStdModule { name: "format" }.into()],
            ),
            // Neither module has anything of that name.
            (
                "string format = \"short\"\n  string shown = «format.owner»",
                vec![no_member("string", "owner")],
            ),
            (
                "for (Todo t of todos) { log.info(\"todo\", price: «t.price») }",
                vec![no_member("Todo", "price")],
            ),
        ],
    );
}
