//! How the terminal lays out an error's chain (API reference → 20.3 Diagnostics, its row "One
//! message shape"): "The chain sits between the first line and the fix: its first link two
//! spaces in from the fix, each later link behind `→ `, two spaces further in, and each link's
//! note three spaces past the end of the longest link, so the notes line up", each line ending
//! with its own `(path:line)`; and a merged error's count, `and 149 more`, is "a chain's last
//! line" (Compiler → 12. Diagnostics, `Arg::Count`), printed only when the row's own text
//! doesn't name the count.
//!
//! The examples are the spec's own, which print with `error: ` and no paths: here each is
//! printed in the one message shape, its prefix `error[F010]: ` six characters wider, and each
//! line ends with its place.

use laros_base::FilePath;
use laros_diagnostics::{
    Code, JsonRange, PlacedDiagnostic, PlacedLink, SettledSeverity, render_terminal,
};

fn link(text: &str, note: &str, file: &str, line: u32) -> PlacedLink {
    PlacedLink {
        text: String::from(text),
        note: String::from(note),
        file: FilePath::new(file).unwrap(),
        line,
        column: 3,
    }
}

fn error(
    message: &str,
    fix: &str,
    file: &str,
    line: u32,
    chain: Vec<PlacedLink>,
) -> PlacedDiagnostic {
    PlacedDiagnostic {
        code: Code::F010,
        severity: SettledSeverity::Error,
        lint: None,
        message: String::from(message),
        fix: String::from(fix),
        file: Some(FilePath::new(file).unwrap()),
        range: Some(JsonRange {
            line,
            column: 3,
            end_line: line,
            end_column: 9,
        }),
        source_line: None,
        chain,
        more: 0,
        count_in_text: false,
    }
}

/// The graph → 16. Errors: one rule → What every message is made of, case 6's example: the notes
/// line up three spaces past the longest link, counted in characters, so the `…` in the first
/// link counts as one.
#[test]
fn a_chains_notes_line_up_past_its_longest_link_counted_in_characters() {
    let diag = error(
        "TodoItem awaits getAssignee, and its row can be one .optimistic creates, which must show at once",
        "Write match on getAssignee(t.assignee) with a Pending arm, so a new row shows before its data arrives.",
        "routes/todos/todo-item.component.lr",
        9,
        vec![
            link(
                "add.run(n).optimistic(todos, …)",
                "Optimistic.create(Todo { … }) adds a row to todos",
                "routes/todos/page.lr",
                14,
            ),
            link(
                "@for (Todo t of todos)",
                "a row of TodoItem",
                "routes/todos/page.lr",
                20,
            ),
            link(
                "TodoItem",
                "derived User who = await getAssignee(t.assignee)",
                "routes/todos/todo-item.component.lr",
                9,
            ),
        ],
    );
    assert_eq!(
        render_terminal(&[diag]),
        concat!(
            "error[F010]: TodoItem awaits getAssignee, and its row can be one .optimistic creates, which must show at once (routes/todos/todo-item.component.lr:9).\n",
            "               add.run(n).optimistic(todos, …)   Optimistic.create(Todo { … }) adds a row to todos (routes/todos/page.lr:14)\n",
            "                 → @for (Todo t of todos)        a row of TodoItem (routes/todos/page.lr:20)\n",
            "                 → TodoItem                      derived User who = await getAssignee(t.assignee) (routes/todos/todo-item.component.lr:9)\n",
            "             Write match on getAssignee(t.assignee) with a Pending arm, so a new row shows before\n",
            "             its data arrives.\n",
            "1 error\n",
            "Read more: laros explain F010\n",
        )
    );
}

/// The graph → 16. Errors: one rule → What every message is made of, the `getMe` example: a start
/// shorter than the link after it.
#[test]
fn a_short_first_link_takes_its_notes_column_from_the_longer_link_after_it() {
    let diag = error(
        "getMe can hand a Pii to a visitor who isn't signed in",
        "Test Viewer itself, not id, which is made from it: match (Viewer) { null => null  Viewer v => … }.",
        "lib/me.server.lr",
        4,
        vec![
            link("getMe", "@public, uses Viewer?", "lib/me.server.lr", 3),
            link("User.email", "Pii<string>", "lib/user.lr", 7),
        ],
    );
    assert_eq!(
        render_terminal(&[diag]),
        concat!(
            "error[F010]: getMe can hand a Pii to a visitor who isn't signed in (lib/me.server.lr:4).\n",
            "               getMe            @public, uses Viewer? (lib/me.server.lr:3)\n",
            "                 → User.email   Pii<string> (lib/user.lr:7)\n",
            "             Test Viewer itself, not id, which is made from it: match (Viewer) { null => null\n",
            "             Viewer v => … }.\n",
            "1 error\n",
            "Read more: laros explain F010\n",
        )
    );
}

/// A merged error's count is the chain's last line, before the fix; a row whose text names
/// the count prints no such line.
#[test]
fn a_merged_errors_count_is_the_chains_last_line_unless_its_text_names_it() {
    let mut diag = error(
        "ThemeButton uses Theme, and no <Theme> is rendered above it on /",
        "Render <Theme> above Toolbar, in the layout.",
        "lib/theme-button.component.lr",
        2,
        vec![
            link(
                "Toolbar",
                "renders ThemeButton",
                "lib/toolbar.component.lr",
                5,
            ),
            link(
                "ThemeButton",
                "uses Theme",
                "lib/theme-button.component.lr",
                2,
            ),
        ],
    );
    diag.more = 149;
    assert_eq!(
        render_terminal(std::slice::from_ref(&diag)),
        concat!(
            "error[F010]: ThemeButton uses Theme, and no <Theme> is rendered above it on / (lib/theme-button.component.lr:2).\n",
            "               Toolbar           renders ThemeButton (lib/toolbar.component.lr:5)\n",
            "                 → ThemeButton   uses Theme (lib/theme-button.component.lr:2)\n",
            "               and 149 more\n",
            "             Render <Theme> above Toolbar, in the layout.\n",
            "1 error\n",
            "Read more: laros explain F010\n",
        )
    );

    diag.count_in_text = true;
    assert_eq!(
        render_terminal(&[diag]),
        concat!(
            "error[F010]: ThemeButton uses Theme, and no <Theme> is rendered above it on / (lib/theme-button.component.lr:2).\n",
            "               Toolbar           renders ThemeButton (lib/toolbar.component.lr:5)\n",
            "                 → ThemeButton   uses Theme (lib/theme-button.component.lr:2)\n",
            "             Render <Theme> above Toolbar, in the layout.\n",
            "1 error\n",
            "Read more: laros explain F010\n",
        )
    );
}
