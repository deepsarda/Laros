//! A store's state, derived values and functions (Language specification → Declarations → Stores): in a component, a page
//! and a layout that say `uses Theme`, and in the store itself, where they need no name in front.

use laros_diagnostics::Arg;
use laros_diagnostics::messages::T015;

use crate::rows_in_a_project::InProject;

use super::{mismatch, missing_argument, near_member, no_member};

const THEME: &str = "\
record Person { string name; number age }

store Theme {
  mut string mode = \"light\"
  mut Person? person = null
  mut List<string> recent = []
  number most = 5
  derived boolean isDark = mode == \"dark\"

  function void toggle() { mode = if (isDark) \"light\" else \"dark\" }
  function void pick(string name, boolean keep = true) {
    mode = name
    if (keep) { recent.append(name) }
  }
  function number left() { return most - recent.length }
}
";

const COMPONENT: InProject<'static> = InProject {
    path: "components/theme-button.component.lr",
    item: "ThemeButton",
    before: "import { Theme } from \"~/lib/theme.store\"\ncomponent ThemeButton() uses Theme {",
    after: "}\n",
    beside: &[("lib/theme.store.lr", THEME)],
    without_a_type: &[],
};

#[test]
fn a_component_reads_the_fields_of_a_store() {
    COMPONENT.assert_types(&[
        (
            "derived string now = Theme.mode",
            &["Theme: Theme", "Theme.mode: string"],
        ),
        (
            "derived boolean dark = Theme.isDark",
            &["Theme: Theme", "Theme.isDark: boolean"],
        ),
        (
            "number most = Theme.most",
            &["Theme: Theme", "Theme.most: number"],
        ),
        (
            "derived string? last = Theme.recent[0]",
            &[
                "Theme: Theme",
                "Theme.recent: List<string>",
                "0: number",
                "Theme.recent[0]: string?",
            ],
        ),
        (
            "derived number many = Theme.recent.length",
            &[
                "Theme: Theme",
                "Theme.recent: List<string>",
                "Theme.recent.length: number",
            ],
        ),
        (
            "derived string? name = Theme.person?.name",
            &[
                "Theme: Theme",
                "Theme.person: Person?",
                "Theme.person?.name: string?",
            ],
        ),
        (
            "<p>@{Theme.mode}</p>",
            &["Theme: Theme", "Theme.mode: string"],
        ),
    ]);
}

#[test]
fn a_component_calls_the_functions_of_a_store() {
    COMPONENT.assert_types(&[
        (
            "derived number left = Theme.left()",
            &["Theme: Theme", "Theme.left(): number"],
        ),
        (
            "<button on:click=@{() => Theme.toggle()}>Dark</button>",
            &[
                "Theme: Theme",
                "Theme.toggle(): void",
                "() => Theme.toggle(): () => void",
            ],
        ),
        (
            "<button on:click=@{() => Theme.pick(\"dark\")}>Dark</button>",
            &[
                "Theme: Theme",
                "\"dark\": string",
                "Theme.pick(\"dark\"): void",
                "() => Theme.pick(\"dark\"): () => void",
            ],
        ),
        (
            "function void dark() { Theme.pick(\"dark\", keep: false) }",
            &[
                "Theme: Theme",
                "\"dark\": string",
                "false: boolean",
                "Theme.pick(\"dark\", keep: false): void",
            ],
        ),
    ]);
}

#[test]
fn a_page_and_a_layout_read_a_store_like_a_component() {
    let page = InProject {
        path: "routes/page.lr",
        item: "Home",
        before: "import { Theme } from \"~/lib/theme.store\"\npage Home() uses Theme {",
        ..COMPONENT
    };
    let layout = InProject {
        path: "routes/layout.lr",
        item: "Root",
        before: "import { Theme } from \"~/lib/theme.store\"\nlayout Root(Markup children) uses Theme {",
        after: "<main>@{children}</main>\n}\n",
        ..COMPONENT
    };
    for (around, behind) in [(page, vec![]), (layout, vec!["children: Markup"])] {
        let types = |own: [&'static str; 2]| [own.to_vec(), behind.clone()].concat();
        around.assert_types(&[
            (
                "derived string now = Theme.mode",
                &types(["Theme: Theme", "Theme.mode: string"]),
            ),
            (
                "derived number left = Theme.left()",
                &types(["Theme: Theme", "Theme.left(): number"]),
            ),
        ]);
        around.assert_mistakes(vec![(
            "derived string now = «Theme.mod»",
            near_member("Theme", "mod", "mode"),
            "derived string now = Theme.mode",
        )]);
    }
}

#[test]
fn a_store_reads_its_own_members_without_its_name() {
    let store = InProject {
        path: "lib/cart.store.lr",
        item: "Cart",
        before: "\
record Line { string name; number price; number count }

store Cart {
  mut List<Line> lines = []
  mut Line? last = null",
        after: "}\n",
        beside: &[],
        without_a_type: &[],
    };
    let first = ["[]: List<Line>", "null: Line?"];
    let rows: [(&str, &[&str]); 4] = [
        (
            "derived number many = lines.length",
            &["lines: List<Line>", "lines.length: number"],
        ),
        // One derived value from another.
        (
            "derived number many = lines.length\nderived boolean isEmpty = many == 0",
            &[
                "lines: List<Line>",
                "lines.length: number",
                "many: number",
                "0: number",
                "many == 0: boolean",
            ],
        ),
        (
            "function string name() { return last?.name ?? \"\" }",
            &[
                "last: Line?",
                "last?.name: string?",
                "\"\": string",
                "last?.name ?? \"\": string",
            ],
        ),
        (
            "function void add(Line line) {\n  lines.append(line)\n  last = line\n}",
            &[
                "lines: List<Line>",
                "line: Line",
                "lines.append(line): void",
                "last: Line?",
                "line: Line",
            ],
        ),
    ];
    let rows = rows.map(|(row, types)| (row, [&first, types].concat()));
    store.assert_types(&rows.each_ref().map(|(row, types)| (*row, &types[..])));
    store.assert_mistakes(vec![
        (
            "derived number many = «lines.lenght»",
            near_member("List<Line>", "lenght", "length"),
            "derived number many = lines.length",
        ),
        (
            "derived string many = «lines.length»",
            mismatch("number", "string"),
            "derived number many = lines.length",
        ),
        (
            "function void clear() { last = «lines» }",
            mismatch("List<Line>", "Line?"),
            "function void clear() { last = null }",
        ),
    ]);
}

#[test]
fn a_member_that_a_store_does_not_have() {
    COMPONENT.assert_mistakes(vec![
        (
            "derived string now = «Theme.mdoe»",
            near_member("Theme", "mdoe", "mode"),
            "derived string now = Theme.mode",
        ),
        (
            "derived boolean dark = «Theme.isdark»",
            near_member("Theme", "isdark", "isDark"),
            "derived boolean dark = Theme.isDark",
        ),
        (
            "<button on:click=@{() => «Theme.togle»()}>Dark</button>",
            near_member("Theme", "togle", "toggle"),
            "<button on:click=@{() => Theme.toggle()}>Dark</button>",
        ),
        // Nothing's near.
        (
            "derived string now = «Theme.colour»",
            no_member("Theme", "colour"),
            "derived string now = Theme.mode",
        ),
        (
            "<button on:click=@{() => «Theme.reset»()}>Light</button>",
            no_member("Theme", "reset"),
            "<button on:click=@{() => Theme.pick(\"light\")}>Light</button>",
        ),
        // A name inside a function of the store isn't a member of it.
        (
            "derived string now = «Theme.keep»",
            no_member("Theme", "keep"),
            "derived string now = Theme.mode",
        ),
        // The value that a field holds.
        (
            "derived number many = «Theme.recent.lenght»",
            near_member("List<string>", "lenght", "length"),
            "derived number many = Theme.recent.length",
        ),
    ]);
}

#[test]
fn a_member_of_a_store_used_as_another_type() {
    COMPONENT.assert_mistakes(vec![
        (
            "derived number now = «Theme.mode»",
            mismatch("string", "number"),
            "derived string now = Theme.mode",
        ),
        (
            "derived string name = «Theme.recent[0]»",
            mismatch("string?", "string"),
            "derived string name = Theme.recent[0] ?? \"\"",
        ),
        (
            "derived string left = «Theme.left()»",
            mismatch("number", "string"),
            "derived number left = Theme.left()",
        ),
        (
            "derived string now = «Theme.mode()»",
            T015::NotCallable { found: "string" }.into(),
            "derived string now = Theme.mode",
        ),
    ]);
}

#[test]
fn a_wrong_argument_for_a_function_of_a_store() {
    COMPONENT.assert_mistakes(vec![
        (
            "function void dark() { Theme.pick(«1») }",
            mismatch("number", "string"),
            "function void dark() { Theme.pick(\"dark\") }",
        ),
        (
            "function void dark() { «Theme.pick()» }",
            missing_argument("pick", "name"),
            "function void dark() { Theme.toggle() }",
        ),
        (
            "function void dark() { «Theme.toggle(\"dark\")» }",
            T015::WrongArgCount {
                callee: "toggle",
                expected: "0 arguments",
                found: Arg::Count(1),
            }
            .into(),
            "function void dark() { Theme.pick(\"dark\") }",
        ),
        (
            "function void dark() { Theme.pick(\"dark\", keep: «\"no\"») }",
            mismatch("string", "boolean"),
            "function void dark() { Theme.pick(\"dark\", keep: false) }",
        ),
        (
            "function void dark() { Theme.pick(\"dark\", «kept»: false) }",
            T015::UnknownArgName {
                callee: "pick",
                name: "kept",
                left: "`keep:`",
            }
            .into(),
            "function void dark() { Theme.pick(\"dark\", keep: false) }",
        ),
        (
            "<button on:click=@{() => Theme.pick(«Theme.isDark»)}>Dark</button>",
            mismatch("boolean", "string"),
            "<button on:click=@{() => Theme.pick(Theme.mode)}>Dark</button>",
        ),
    ]);
}
