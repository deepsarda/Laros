//! Real programs with mistakes, from their text to what the terminal prints, whole: each error at
//! its line, with marks under what its first line talks about (`docs/errors.md`, What an error
//! looks like; API reference → 20.3 Diagnostics, What's printed).
//!
//! Where the marks stand for every kind of text is tested with the renderer, in
//! `laros-diagnostics`. Here it's that each kind of file, and each stage that finds errors, hands
//! it the right line.

use laros_base::FilePath;
use laros_db::{LarosDb, placed_diagnostics};
use laros_diagnostics::{CommandKind, render_terminal};

fn set(db: &mut LarosDb, path: &str, text: &str) {
    db.set_file(FilePath::new(path).expect("a valid path"), text);
}

/// What `laros check` prints for a project of `files`, each a path and its text.
fn check(files: &[(&str, &str)]) -> String {
    let mut db = LarosDb::new();
    for (path, text) in files {
        set(&mut db, path, text);
    }
    render_terminal(&placed_diagnostics(&db, CommandKind::Check))
}

/// Errors of the parser and of name resolution, in a file indented with tabs.
#[test]
fn mistakes_in_a_function_are_marked_behind_its_tabs() {
    let text = concat!(
        "record Item { string name, number price }\n",
        "\n",
        "function number total(List<Item> items) {\n",
        "\tmut number sum = 0\n",
        "\tfor (Item item of items) {\n",
        "\t\tif (item.price = 0) { continue }\n",
        "\t\tsum += item.price * rate\n",
        "\t}\n",
        "\treturn sum\n",
        "}\n",
    );
    assert_eq!(
        check(&[("lib/cart.lr", text)]),
        concat!(
            "error[S173]: `=` changes a variable. It doesn't compare (lib/cart.lr:6).\n",
            "           6 |     if (item.price = 0) { continue }\n",
            "             |                    ^\n",
            "             Write `==` instead.\n",
            "error[F007]: There's nothing called `rate` here (lib/cart.lr:7).\n",
            "           7 |     sum += item.price * rate\n",
            "             |                         ^^^^\n",
            "             - To use a variable, make it on a line above, for example: `number rate = 0`.\n",
            "             - To get it from outside, write it in the parentheses of the function or the component,\n",
            "               for example: `(number rate)`.\n",
            "             - To use something from another file or a package, import it at the top, for example:\n",
            "               `import { rate } from \"~/lib/words\"`.\n",
            "2 errors\n",
            "Read more: laros explain S173\n",
        )
    );
}

/// Markup whose text is Hindi and an emoji: a name in it, a closing tag right behind it, and an
/// attribute behind another's value.
#[test]
fn mistakes_in_markup_are_marked_behind_hindi_and_an_emoji() {
    let text = concat!(
        "page Home() {\n",
        "  <h1>नमस्ते 👋 @{nme}</h1>\n",
        "  <h2>नमस्ते 👋</h3>\n",
        "  <p title=\"字典\" title=\"b\">Hi</p>\n",
        "}\n",
    );
    assert_eq!(
        check(&[("routes/page.lr", text)]),
        concat!(
            "error[F007]: There's nothing called `nme` here (routes/page.lr:2).\n",
            "           2 |   <h1>नमस्ते 👋 @{nme}</h1>\n",
            "             |                 ^^^\n",
            "             - To use a variable, make it on a line above, for example: `number nme = 0`.\n",
            "             - To get it from outside, write it in the parentheses of the function or the component,\n",
            "               for example: `(number nme)`.\n",
            "             - To use something from another file or a package, import it at the top, for example:\n",
            "               `import { nme } from \"~/lib/words\"`.\n",
            "error[S122]: `</h3>` doesn't match `<h2>`, the tag it should close (routes/page.lr:3).\n",
            "           3 |   <h2>नमस्ते 👋</h3>\n",
            "             |              ^^^^^\n",
            "             Write `</h2>` instead.\n",
            "error[S129]: This tag already has a `title` (routes/page.lr:4).\n",
            "           4 |   <p title=\"字典\" title=\"b\">Hi</p>\n",
            "             |                   ^^^^^\n",
            "             Keep one of them.\n",
            "3 errors\n",
            "Read more: laros explain F007\n",
        )
    );
}

/// Language specification → Markup → Text, rule 1: the errors of a name in braces, of an `if` without its `@`,
/// and of a `}` alone, each with all that it can mean.
#[test]
fn bare_braces_and_an_if_without_its_at_are_marked_in_a_page() {
    let text = concat!(
        "page Home(string name, boolean late) {\n",
        "  <h1>Hello {name}</h1>\n",
        "  <p>\n",
        "    if (late) { <b>Hurry</b> }\n",
        "  </p>\n",
        "  <p>:-}</p>\n",
        "}\n",
    );
    assert_eq!(
        check(&[("routes/[name]/[late]/page.lr", text)]),
        concat!(
            "error[S191]: Without an `@` in front, these braces would just be text (routes/[name]/[late]/page.lr:2).\n",
            "           2 |   <h1>Hello {name}</h1>\n",
            "             |             ^^^^^^\n",
            "             - To insert a value, write `@{name}` instead.\n",
            "             - To keep the braces as text, put a `\\` in front of each: `\\{` and `\\}`.\n",
            "error[S192]: This `if` would show up on your page as text (routes/[name]/[late]/page.lr:4).\n",
            "           4 |     if (late) { <b>Hurry</b> }\n",
            "             |     ^^\n",
            "             - If it's code, put an `@` in front: `@if`.\n",
            "             - If it's part of your text, put a `\\` in front of each brace: `\\{` and `\\}`.\n",
            "error[S191]: This brace would show up on your page (routes/[name]/[late]/page.lr:6).\n",
            "           6 |   <p>:-}</p>\n",
            "             |        ^\n",
            "             - If it's left over, take it out.\n",
            "             - If it belongs to a value, write all of the value, for example: `@{name}`.\n",
            "             - To show the brace itself, put a `\\` in front: `\\{` or `\\}`.\n",
            "3 errors\n",
            "Read more: laros explain S191\n",
        )
    );
}

/// A setting written twice, beside a mistake in the design tokens; and one that's misspelled, in a
/// config that's right around it.
#[test]
fn mistakes_in_the_config_and_in_the_design_tokens_show_their_lines() {
    let config = concat!(
        "config {\n",
        "  publicUrl: \"https://shoes.example\"\n",
        "  publicUrl: \"https://shop.example\"\n",
        "}\n",
    );
    let tokens = "tokens {\n  color {\n    ink: \"#111\",,\n    brand: \"#f00\"\n  }\n}\n";
    assert_eq!(
        check(&[("tokens.lr", tokens), ("app.config.lr", config)]),
        concat!(
            "error[F048]: `publicUrl` is set twice (app.config.lr:3).\n",
            "           3 |   publicUrl: \"https://shop.example\"\n",
            "             |   ^^^^^^^^^\n",
            "             Keep one of them. The first one is on line 2.\n",
            "error[S020]: `,` doesn't fit here (tokens.lr:3).\n",
            "           3 |     ink: \"#111\",,\n",
            "             |                 ^\n",
            "             - If it's left over, take it out.\n",
            "             - If something is missing in front of it, write that first.\n",
            "2 errors\n",
            "Read more: laros explain F048\n",
        )
    );

    let misspelled = concat!(
        "config {\n",
        "  navigation { keptPages: 5 }\n",
        "  publicUlr: \"https://shoes.example\"\n",
        "}\n",
    );
    assert_eq!(
        check(&[("app.config.lr", misspelled)]),
        concat!(
            "error[G001]: `config` doesn't have a setting called `publicUlr` (app.config.lr:3).\n",
            "           3 |   publicUlr: \"https://shoes.example\"\n",
            "             |   ^^^^^^^^^\n",
            "             Did you mean `publicUrl`?\n",
            "1 error\n",
            "Read more: laros explain G001\n",
        )
    );
    // Written as the message says, it's right.
    let corrected = misspelled.replace("publicUlr", "publicUrl");
    assert_eq!(check(&[("app.config.lr", &corrected)]), "");
}

/// Imports, and the files themselves: an error about a file's name or its folder has no line of
/// it to show.
#[test]
fn mistakes_between_files_show_the_import_and_those_about_a_file_show_no_line() {
    assert_eq!(
        check(&[
            (
                "routes/page.lr",
                concat!(
                    "import { prise } from \"../lib/prices\"\n",
                    "import { sizes } from \"../lib/size\"\n",
                    "page Home() { <p>@{prise(1)} @{sizes}</p> }\n",
                ),
            ),
            (
                "lib/prices.lr",
                "function number price(number id) { return id }\n",
            ),
            ("routes/shop/Page.lr", "page Shop() { <p>Shoes</p> }\n"),
            ("db/shop/orders.lr", "record Order { string id }\n"),
        ]),
        concat!(
            "error[F016]: The folder `db/` can't have folders inside it (db/shop/orders.lr).\n",
            "             - If it's a file for the database, move it directly into `db/`.\n",
            "             - If it isn't, move it to another place, for example to `lib/`.\n",
            "error[F028]: There's nothing called `prise` in `lib/prices.lr` (routes/page.lr:1).\n",
            "           1 | import { prise } from \"../lib/prices\"\n",
            "             |          ^^^^^\n",
            "             Did you mean `price`?\n",
            "error[F002]: There's no file at `../lib/size` (routes/page.lr:2).\n",
            "           2 | import { sizes } from \"../lib/size\"\n",
            "             |                       ^^^^^^^^^^^^^\n",
            "             - If the file is somewhere else, change the path. A path that starts with `~/` begins\n",
            "               at the top folder of your project, and one with `./` in the folder of this file.\n",
            "             - If you haven't made the file yet, make it: `lib/size.lr`.\n",
            "             - To import a package from npm, write only its name, for example: `\"nanoid\"`.\n",
            "error[F020]: Laros doesn't see that this is a page, because its name is `Page.lr` and not `page.lr` (routes/shop/Page.lr).\n",
            "             Call it `page.lr`. Capital letters matter in the names of files.\n",
            "4 errors\n",
            "Read more: laros explain F016\n",
        )
    );
}

/// As a Windows editor may save it: a byte-order mark first, and `\r\n` at each line's end.
#[test]
fn a_file_saved_by_a_windows_editor_shows_its_lines_without_what_it_adds() {
    let text = "\u{feff}string name =\u{a0}\"Asha\"\r\nstring greeting = “Hi”\r\n";
    assert_eq!(
        check(&[("lib/names.lr", text)]),
        concat!(
            "error[S038]: This looks like a normal space, but it's a different character, `U+00A0` (lib/names.lr:1).\n",
            "           1 | string name =�\"Asha\"\n",
            "             |              ^\n",
            "             Write a normal space instead. The other one often comes along when you paste code from\n",
            "             a website or a document.\n",
            "error[S037]: This is a curly quote `“`, and Laros only knows the straight one, `\"` (lib/names.lr:2).\n",
            "           2 | string greeting = “Hi”\n",
            "             |                   ^^^^\n",
            "             Write `\"` instead. Documents and chats turn quotes into curly ones by themselves.\n",
            "2 errors\n",
            "Read more: laros explain S038\n",
        )
    );
}

#[test]
fn a_mistake_over_several_lines_is_marked_to_the_end_of_its_first() {
    assert_eq!(
        check(&[(
            "lib/letter.lr",
            "string letter = `Dear\n  customer`\nnumber a = 1\n"
        )]),
        concat!(
            "error[S186]: Text over several lines goes between two `\"\"\"` in Laros, not between backticks (lib/letter.lr:1).\n",
            "           1 | string letter = `Dear\n",
            "             |                 ^^^^^\n",
            "             Put the first `\"\"\"` at the end of the line above the text, and the last one on a line\n",
            "             of its own below it. Inside, a value goes in `@{ }`.\n",
            "1 error\n",
            "Read more: laros explain S186\n",
        )
    );
}

/// The file ends right behind the `+`, with no line break: what's missing is marked there.
#[test]
fn a_value_missing_at_the_files_end_is_marked_behind_the_last_character() {
    assert_eq!(
        check(&[("lib/a.lr", "number a = 1 +")]),
        concat!(
            "error[S065]: There should be a value after this `+` (lib/a.lr:1).\n",
            "           1 | number a = 1 +\n",
            "             |               ^\n",
            "             - If you haven't finished the line, write the value.\n",
            "             - If the `+` is left over, take it out.\n",
            "1 error\n",
            "Read more: laros explain S065\n",
        )
    );
}

/// A long line of data with a sequence in it that would clear the terminal.
#[test]
fn a_long_line_with_an_escape_sequence_is_cut_and_shows_it() {
    let before = "\"red\", ".repeat(40);
    let text =
        format!("List<string> colors = [{before}\"\u{1b}[2J\", blue, \"green\"]\nnumber a = 1\n");
    assert_eq!(
        check(&[("lib/colors.lr", &text)]),
        concat!(
            "error[F007]: There's nothing called `blue` here (lib/colors.lr:1).\n",
            "           1 | … \"red\", \"red\", \"red\", \"red\", \"red\", \"red\", \"red\", \"red\", \"red\", \"red\", \"red\", \"�[2J\", blue, \"green\"]\n",
            "             |                                                                                        ^^^^\n",
            "             - To use the text itself, put it in quotes: `\"blue\"`.\n",
            "             - To use a variable, make it on a line above, for example: `string blue = \"tea\"`.\n",
            "             - To get it from outside, write it in the parentheses of the function or the component,\n",
            "               for example: `(string blue)`.\n",
            "             - To use something from another file or a package, import it at the top, for example:\n",
            "               `import { blue } from \"~/lib/words\"`.\n",
            "1 error\n",
            "Read more: laros explain F007\n",
        )
    );
}

/// A lone carriage return is an error of its own, and the line goes on behind it.
#[test]
fn a_carriage_return_that_ends_no_line_is_marked_in_its_line() {
    assert_eq!(
        check(&[("lib/a.lr", "number a = 1\rnumber b = 2\n")]),
        concat!(
            "error[S038]: This line ends with a character that Laros doesn't take for a line break, `U+000D` (lib/a.lr:1).\n",
            "           1 | number a = 1�number b = 2\n",
            "             |             ^\n",
            "             Write an ordinary line break instead. In most editors you can change all line endings\n",
            "             of the file at once, to LF.\n",
            "1 error\n",
            "Read more: laros explain S038\n",
        )
    );
}

/// A message quotes code, strings and paths of the project, and a path is printed behind it.
/// None lets a character through that acts on the terminal: `†` stands for each of them.
#[test]
fn what_an_error_quotes_can_not_act_on_the_terminal() {
    const PROJECTS: [(&str, &str); 14] = [
        ("lib/a.lr", "import { a } from \"./b†c\"\n"),
        ("lib/a.lr", "import { a } from \"./b†c.lr\"\n"),
        ("lib/a.lr", "import { a } from \"../../b†c\"\n"),
        ("lib/a.lr", "import \"./b†c\"\n"),
        ("lib/a.lr", "string s = 'b†c'\n"),
        ("lib/a.lr", "string s = `b†c`\n"),
        ("lib/a.lr", "string s = \"b†c\n"),
        ("lib/a.lr", "string s = \"b†c\" + nope\n"),
        ("lib/a.lr", "number a = †1\n"),
        (
            "routes/page.lr",
            "page Home() {\n  <p title=\"b†c\" title=\"d\">b†c</q>\n}\n",
        ),
        (
            "routes/page.lr",
            "page Home() {\n  <p title=b†c>b†c</p>\n}\n",
        ),
        ("db/b†c/orders.lr", "record Order { string id }\n"),
        ("static/b†c.lr", "number a = 1\n"),
        ("lib/b†c.lr", "number a = nope\n"),
    ];
    let is_dangerous = |ch: char| {
        ch.is_control() && ch != '\n'
            || matches!(ch, '\u{61c}' | '\u{200e}' | '\u{200f}')
            || matches!(ch, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
    };
    let mut let_through = Vec::new();
    for (path, text) in PROJECTS {
        for dangerous in [
            "\u{1b}[2J",
            "\u{7}",
            "\r",
            "\u{9b}2J",
            "\u{202e}",
            "\u{61c}",
            "\u{2066}",
        ] {
            let [path, text] = [path, text].map(|part| part.replace('†', dangerous));
            let printed = check(&[(&path, &text)]);
            assert_ne!(printed, "", "{path:?}: {text:?}");
            if printed.contains(is_dangerous) {
                let_through.push(format!("{path:?}: {text:?} prints\n{printed:?}\n"));
            }
        }
    }
    assert!(let_through.is_empty(), "{}", let_through.concat());
}

/// "A clean run prints nothing", also where the text holds all that errors have trouble with.
#[test]
fn a_project_with_no_mistakes_prints_nothing() {
    let home = concat!(
        "\u{feff}import { greeting } from \"../lib/names\"\r\n",
        "page Home() {\r\n",
        "\t<h1 title=\"字典\">नमस्ते 👋 @{greeting}</h1>\r\n",
        "}",
    );
    assert_eq!(
        check(&[
            ("routes/page.lr", home),
            ("lib/names.lr", "string greeting = \"“Hi”\"\n"),
            ("tokens.lr", "tokens { color { ink: \"#111\" } }\n"),
        ]),
        ""
    );
}

/// An edit of a comment changes no error and moves none, and still the line that's shown is the new
/// one: before the edit, after it, and once the error's own line has moved.
#[test]
fn after_an_edit_an_error_shows_the_line_as_it_is_now() {
    let mut db = LarosDb::new();
    let mut check_again = |text: &str| {
        set(&mut db, "lib/a.lr", text);
        render_terminal(&placed_diagnostics(&db, CommandKind::Check))
    };
    let expected = |line: u32, source: &str| {
        format!(
            concat!(
                "error[F007]: There's nothing called `rate` here (lib/a.lr:{line}).\n",
                "           {line} | {source}\n",
                "             |            ^^^^\n",
                "             - To use the text itself, put it in quotes: `\"rate\"`.\n",
                "             - To use a variable, make it on a line above, for example: `string rate = \"tea\"`.\n",
                "             - To get it from outside, write it in the parentheses of the function or the component,\n",
                "               for example: `(string rate)`.\n",
                "             - To use something from another file or a package, import it at the top, for example:\n",
                "               `import {{ rate }} from \"~/lib/words\"`.\n",
                "1 error\n",
                "Read more: laros explain F007\n",
            ),
            line = line,
            source = source
        )
    };
    assert_eq!(
        check_again("number a = rate <!-- old -->\n"),
        expected(1, "number a = rate <!-- old -->")
    );
    assert_eq!(
        check_again("number a = rate <!-- new -->\n"),
        expected(1, "number a = rate <!-- new -->")
    );
    assert_eq!(
        check_again("\nnumber a = rate <!-- new -->\n"),
        expected(2, "number a = rate <!-- new -->")
    );
}
