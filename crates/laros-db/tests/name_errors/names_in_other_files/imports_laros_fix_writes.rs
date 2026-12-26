//! "`laros fix` writes the import when only one file has the name: into the braces of an import from that
//! file, in front of the other names, or else on a line above the first import, or at the very top of a file
//! with none" (Language specification → Declarations → Scope). Each comment stays beside what it's about, and
//! the file compiles afterwards.

use super::Missing::Name;
use super::{SHOP, after_an_edit, assert_compiles_as, project, shown_in, unmark, with_last};

/// What the files here may import. All of them miss `cart`.
const OTHERS: [(&str, &str); 5] = [
    (
        SHOP,
        "function number cart() { return 1 }\nfunction number total() { return 2 }\nnumber limit = 5\n",
    ),
    ("lib/b.lr", "number other = 3\n"),
    (
        "lib/shop.server.lr",
        "expose function number stock() { return 4 }\n",
    ),
    ("app/shop.lr", "number tables = 6\n"),
    ("app/hall/hall.lr", "number seats = 7\n"),
];

/// The one use of `cart`, at the end of each file.
const USE: &str = "function number f() { return «cart»() }\n";

/// Asserts that the file `path`, whose text is `before` and then [`USE`], is told of the one file with a
/// `cart`, and that `laros fix` leaves `after` in place of `before`, with no error in the project. The same
/// goes for a file whose lines end in `\r\n`.
#[track_caller]
fn assert_written(path: &str, before: &str, after: &str) {
    for line_end in ["\n", "\r\n"] {
        let in_file = |text: &str| format!("{text}{USE}").replace('\n', line_end);
        let (before, after) = (in_file(before), unmark(&in_file(after)).0);
        let files = [&OTHERS[..], &[(path, &before)]].concat();
        let shown = shown_in(&project(&files).0, &files);
        let [(at_path, at, said)] = &shown[..] else {
            panic!("one error is wanted, not {shown:?}");
        };
        assert_eq!(
            (at_path.as_str(), at.as_ref()),
            (path, unmark(&before).1.first())
        );
        // The text below says what's written and where, so here it's only that it's written, and safely.
        let edit = said.strip_prefix(&*Name.told_of("cart", &[SHOP]).words());
        let edit = edit.unwrap_or_else(|| panic!("another error: {said}"));
        assert!(
            edit.starts_with(" [writes ") && !edit.contains("[changes"),
            "{said}"
        );
        assert_eq!(
            after_an_edit(&files).as_deref(),
            Some(&*after),
            "{before:?}"
        );
        assert_compiles_as(&files, &after);
    }
}

/// What a file says at its top may be about its first declaration, so that stays right above it.
#[test]
fn a_file_with_no_import_gets_it_at_its_very_top_with_an_empty_line_below() {
    let import = "import { cart } from \"~/lib/shop\"\n\n";
    for before in [
        "",
        "number one = 1\n",
        "<!-- What `f` is for. -->\n",
        "<!-- What the file is for. -->\n\n<!-- What `f` is for. -->\n",
        "<!--\n  import { old } from \"./old\"\n-->\n",
        "\n",
        "\n\n",
        "  \n",
    ] {
        assert_written("lib/a.lr", before, &format!("{import}{before}"));
    }
}

/// A byte-order mark is one at the start of a file alone.
#[test]
fn a_byte_order_mark_stays_the_files_first_character() {
    for (before, after) in [
        (
            "\u{feff}",
            "\u{feff}import { cart } from \"~/lib/shop\"\n\n",
        ),
        (
            "\u{feff}<!-- What `f` is for. -->\n",
            "\u{feff}import { cart } from \"~/lib/shop\"\n\n<!-- What `f` is for. -->\n",
        ),
        (
            "\u{feff}import { other } from \"./b\"\n",
            "\u{feff}import { cart } from \"~/lib/shop\"\nimport { other } from \"./b\"\n",
        ),
        (
            "\u{feff}import { total } from \"./shop\"\n",
            "\u{feff}import { cart, total } from \"./shop\"\n",
        ),
    ] {
        assert_written("lib/a.lr", before, after);
    }
}

/// An import of all a file has names nothing in braces, and a file of the same name in another folder, or with
/// another ending, is another file.
#[test]
fn a_file_with_other_imports_gets_it_on_a_line_above_the_first() {
    for (path, imports) in [
        ("lib/a.lr", "import { other } from \"./b\"\n"),
        ("lib/a.lr", "import { other } from \"./b\"\n\n"),
        (
            "lib/a.lr",
            "import dayjs from \"dayjs\"\nimport { other } from \"./b\"\n",
        ),
        ("lib/a.lr", "import * as days from \"dayjs\"\n"),
        ("lib/a.lr", "import { shop } from \"shop\"\n"),
        ("lib/a.lr", "import {\n  other,\n} from \"./b\"\n"),
        (
            "lib/a.lr",
            "import { other } from \"./b\" <!-- the third -->\n",
        ),
        ("lib/a.lr", "import * as shop from \"./shop\"\n"),
        ("lib/a.lr", "import { stock } from \"./shop.server\"\n"),
        ("app/a.lr", "import { tables } from \"./shop\"\n"),
        ("app/hall/a.lr", "import { tables } from \"../shop\"\n"),
    ] {
        let above = "import { cart } from \"~/lib/shop\"\n";
        assert_written(path, imports, &format!("{above}{imports}"));
        // What stands above the first import stays there.
        let file = "<!-- What the file is for. -->\n\n";
        assert_written(
            path,
            &format!("{file}{imports}"),
            &format!("{file}{above}{imports}"),
        );
    }
}

/// However the import writes the path of that file, and wherever it stands among the others.
#[test]
fn an_import_from_that_file_gets_the_name_in_front_of_its_others() {
    for (path, module) in [
        ("lib/a.lr", "~/lib/shop"),
        ("lib/a.lr", "./shop"),
        ("lib/a.lr", "../lib/shop"),
        ("app/a.lr", "../lib/shop"),
        ("app/hall/a.lr", "../../lib/shop"),
        ("app/hall/a.lr", "~/lib/shop"),
    ] {
        for (above, below) in [
            ("", ""),
            ("import { other } from \"~/lib/b\"\n", ""),
            (
                "import dayjs from \"dayjs\"\nimport * as shop from \"~/lib/shop\"\n",
                "",
            ),
            ("", "import { other } from \"~/lib/b\"\n"),
            ("", "import { limit } from \"~/lib/shop\"\n"),
        ] {
            let imports =
                |names: &str| format!("{above}import {{ {names} }} from \"{module}\"\n{below}");
            assert_written(path, &imports("total"), &imports("cart, total"));
        }
    }
}

/// The name is laid out as the one that was the first, and no comment gets beside another name.
#[test]
fn the_names_in_the_braces_keep_their_layout_and_their_comments() {
    for (before, after) in [
        ("{total}", "{cart, total}"),
        ("{ total, limit }", "{ cart, total, limit }"),
        ("{ total, limit, }", "{ cart, total, limit, }"),
        ("{ total as sum }", "{ cart, total as sum }"),
        ("{ cart as mine }", "{ cart, cart as mine }"),
        (
            "{ total <!-- the sum --> }",
            "{ cart, total <!-- the sum --> }",
        ),
        (
            "{ total, <!-- the sum --> }",
            "{ cart, total, <!-- the sum --> }",
        ),
        ("{\n  total\n}", "{\n  cart,\n  total\n}"),
        (
            "{\n  total,\n  limit,\n}",
            "{\n  cart,\n  total,\n  limit,\n}",
        ),
        ("{\n    total,\n}", "{\n    cart,\n    total,\n}"),
        ("{\n\ttotal,\n}", "{\n\tcart,\n\ttotal,\n}"),
        ("{\ntotal,\n}", "{\ncart,\ntotal,\n}"),
        (
            "{\n  total, <!-- the sum -->\n  limit, <!-- how many -->\n}",
            "{\n  cart,\n  total, <!-- the sum -->\n  limit, <!-- how many -->\n}",
        ),
        (
            "{\n  total,\n  <!-- how many -->\n  limit,\n}",
            "{\n  cart,\n  total,\n  <!-- how many -->\n  limit,\n}",
        ),
        ("{ total,\n  limit }", "{ cart, total,\n  limit }"),
        ("{\n\n  total,\n}", "{\n\n  cart,\n  total,\n}"),
    ] {
        let import = |names: &str| format!("import {names} from \"./shop\"\n");
        assert_written("lib/a.lr", &import(before), &import(after));
    }
}

/// A comment in front of the first name may be about that name alone or about the whole list. So the list
/// stays as it is, and the import is one of its own.
#[test]
fn a_list_that_starts_with_a_comment_stays_as_it_is() {
    let above = "import { cart } from \"~/lib/shop\"\n";
    for names in [
        "{ <!-- the sum --> total }",
        "{\n  <!-- the sum -->\n  total,\n}",
        "{ <!-- the sum -->\n  total,\n  limit,\n}",
    ] {
        let import = format!("import {names} from \"./shop\"\n");
        assert_written("lib/a.lr", &import, &format!("{above}{import}"));
        let other = "import { other } from \"./b\"\n";
        let before = format!("{other}{import}");
        assert_written("lib/a.lr", &before, &format!("{above}{before}"));
    }
}

/// The last of `files` once `laros fix` has written one edit after the other, and how many those are.
fn after_all_edits(files: &[(&str, &str)]) -> (String, usize) {
    let (_, marked) = files.last().expect("a file");
    let mut text = unmark(marked).0;
    for edits in 0..20 {
        let next = after_an_edit(&with_last(files, &text));
        match next {
            Some(next) => text = next,
            None => return (text, edits),
        }
    }
    panic!("no end to the edits: {text}");
}

/// Asserts that `laros fix` writes `imports` above the declarations `used`, one edit for each missing name,
/// and that the project has no error then.
#[track_caller]
fn assert_all_written(used: &str, imports: &str, edits: usize) {
    let others = [
        OTHERS[0],
        OTHERS[1],
        (
            "lib/types.lr",
            "record Cart { number n }\nunion Kind = Small | Big\n",
        ),
    ];
    let files = [&others[..], &[("lib/a.lr", used)]].concat();
    let (text, done) = after_all_edits(&files);
    assert_eq!((text.as_str(), done), (&*format!("{imports}{used}"), edits));
    assert_compiles_as(&files, &text);
}

#[test]
fn several_names_of_one_file_come_into_one_import() {
    assert_all_written(
        "function number f() { return cart() + total() + limit }\n",
        "import { limit, total, cart } from \"~/lib/shop\"\n\n",
        3,
    );
}

#[test]
fn names_of_several_files_come_into_one_import_each() {
    assert_all_written(
        concat!(
            "function number f(Cart c) {\n  number a = cart() + other\n  return a + total() + c.n\n}\n",
            "function void g(Kind k) { log.info(k) }\n",
        ),
        concat!(
            "import { other } from \"~/lib/b\"\n",
            "import { total, cart } from \"~/lib/shop\"\n",
            "import { Kind, Cart } from \"~/lib/types\"\n\n",
        ),
        5,
    );
}

/// One import mends every use, so there's one edit.
#[test]
fn a_name_that_is_used_in_many_places_is_imported_once() {
    assert_all_written(
        "number one = cart()\nfunction number f() {\n  number a = cart()\n  return a + cart() + cart()\n}\n",
        "import { cart } from \"~/lib/shop\"\n\n",
        1,
    );
}
