//! What's printed for a whole list: each error as if it were alone, then the count and, once, how
//! to read more (`docs/errors.md`, What an error looks like; API reference → 20.3 Diagnostics,
//! What's printed).

use laros_base::FilePath;
use laros_diagnostics::{Code, PlacedDiagnostic, PlacedLink, SettledSeverity, render_terminal};

use crate::Mistake;

fn error(code: Code, message: &str, fix: &str, marked: &str) -> PlacedDiagnostic {
    let mistake = Mistake::read(marked).expect("a text with its mistake marked");
    PlacedDiagnostic {
        code,
        message: String::from(message),
        fix: String::from(fix),
        ..mistake.placed()
    }
}

fn link(text: &str, note: &str, file: &str, line: u32) -> PlacedLink {
    PlacedLink {
        text: String::from(text),
        note: String::from(note),
        file: FilePath::new(file).unwrap(),
        line,
        column: 1,
    }
}

/// "An error about a whole file or the project has no source line." The one with a chain has it
/// between its source line and its fix, each link with a place of its own.
#[test]
fn each_error_has_its_own_line_and_the_list_ends_with_the_count_and_how_to_read_more() {
    let of_the_project = PlacedDiagnostic {
        file: None,
        range: None,
        source_line: None,
        ..error(
            Code::F015,
            "the project has no page",
            "Add routes/page.lr.",
            "«»",
        )
    };
    let of_a_file = PlacedDiagnostic {
        range: None,
        source_line: None,
        ..error(Code::F020, "this file's name is wrong", "Rename it.", "«»")
    };
    let with_a_chain = PlacedDiagnostic {
        chain: vec![
            link("first", "calls later", "routes/cart/page.lr", 2),
            link("later()", "reads rate", "lib/prices.lr", 140),
        ],
        more: 3,
        ..error(
            Code::F010,
            "`first` reads `rate` too early",
            "Move `rate` up.",
            "\n\t字 = «later()»\n",
        )
    };
    let warning = PlacedDiagnostic {
        severity: SettledSeverity::Warning,
        ..error(
            Code::H002,
            "this <img> has no alt",
            "Add alt=\"...\".",
            "\n\n<p>\n«<img\n»>\n",
        )
    };
    let last = error(
        Code::S159,
        "Laros has no `elif`",
        "Write `else if`.",
        "\n\n\n\n\n\n\n\n\n  } «elif» (a) {\n",
    );
    assert_eq!(
        render_terminal(&[of_the_project, of_a_file, with_a_chain, warning, last]),
        concat!(
            "error[F015]: the project has no page.\n",
            "             Add routes/page.lr.\n",
            "error[F020]: this file's name is wrong (routes/cart/page.lr).\n",
            "             Rename it.\n",
            "error[F010]: `first` reads `rate` too early (routes/cart/page.lr:2).\n",
            "           2 |   字 = later()\n",
            "             |        ^^^^^^^\n",
            "               first         calls later (routes/cart/page.lr:2)\n",
            "                 → later()   reads rate (lib/prices.lr:140)\n",
            "               and 3 more\n",
            "             Move `rate` up.\n",
            "warning[H002]: this <img> has no alt (routes/cart/page.lr:4).\n",
            "             4 | <img\n",
            "               | ^^^^\n",
            "               Add alt=\"...\".\n",
            "error[S159]: Laros has no `elif` (routes/cart/page.lr:10).\n",
            "          10 |   } elif (a) {\n",
            "             |     ^^^^\n",
            "             Write `else if`.\n",
            "4 errors, 1 warning\n",
            "Read more: laros explain F015\n",
        )
    );
}

/// Errors aren't gathered by their line: each shows it again, with its own marks.
#[test]
fn two_errors_on_one_line_each_show_it() {
    let marked = ["a = «nope» + b\n", "a = nope + «b»\n"];
    let [first, second] =
        marked.map(|marked| error(Code::F007, "the name isn't declared", "Declare it.", marked));
    assert_eq!(
        render_terminal(&[first, second]),
        concat!(
            "error[F007]: the name isn't declared (routes/cart/page.lr:1).\n",
            "           1 | a = nope + b\n",
            "             |     ^^^^\n",
            "             Declare it.\n",
            "error[F007]: the name isn't declared (routes/cart/page.lr:1).\n",
            "           1 | a = nope + b\n",
            "             |            ^\n",
            "             Declare it.\n",
            "2 errors\n",
            "Read more: laros explain F007\n",
        )
    );
}
