//! "A message that lists the names there are, like 'It shares Todo and NewTodo', lists ten at most,
//! in its usual order, and then says how many more there are: 'and 14 more'. The nearest name is
//! looked for among all of them" (Compiler → 12. Diagnostics → A nearest name, rule 5).

use laros_diagnostics::{
    Arg, NoteId,
    messages::{F011, F028},
};

use crate::{Expected, assert_errors, error, near_in_file};

/// Twenty-four names, none near another, in an order that isn't the alphabet's: the one they're
/// declared in, which is the usual one.
const NAMES: [&str; 24] = [
    "zulu", "alpha", "yankee", "bravo", "xray", "charlie", "whiskey", "delta", "victor", "echo",
    "uniform", "foxtrot", "tango", "golf", "sierra", "hotel", "romeo", "india", "quebec",
    "juliett", "papa", "kilo", "oscar", "lima",
];

/// What a list of the first `count` names says, by hand but for the backquotes of each name.
const LISTS: [(usize, &str); 5] = [
    (1, "zulu"),
    (2, "zulu and alpha"),
    (
        10,
        "zulu, alpha, yankee, bravo, xray, charlie, whiskey, delta, victor and echo",
    ),
    (
        11,
        "zulu, alpha, yankee, bravo, xray, charlie, whiskey, delta, victor, echo and 1 more",
    ),
    (
        24,
        "zulu, alpha, yankee, bravo, xray, charlie, whiskey, delta, victor, echo and 14 more",
    ),
];

/// `list` with each of its names in backquotes, as a message shows it.
fn quoted(list: &str) -> String {
    let words = list.split(' ').map(|word| {
        let name = word.trim_end_matches(',');
        if NAMES.contains(&name) {
            word.replace(name, &format!("`{name}`"))
        } else {
            String::from(word)
        }
    });
    words.collect::<Vec<_>>().join(" ")
}

/// `F028`, for a name of `file` that's near none of those that `list` says.
fn nothing_near(file: &str, list: &str) -> Expected {
    error(F028::OtherNames {
        file,
        name: "nothingNear",
        names: quoted(list),
    })
}

/// A function of each of the first `count` names, each after `before`.
fn functions(before: &str, count: usize) -> String {
    let declare = |name: &&str| format!("{before}function number {name}() {{ return 1 }}\n");
    NAMES[..count].iter().map(declare).collect()
}

#[test]
fn a_wrong_import_lists_ten_names_at_most_and_says_how_many_more_there_are() {
    for (count, list) in LISTS {
        println!("{count}");
        let wrong = nothing_near("lib/b.lr", list);
        assert_errors(
            &[
                ("lib/a.lr", "import { «nothingNear» } from \"./b\"\n"),
                ("lib/b.lr", &functions("", count)),
            ],
            &[wrong],
        );
    }
}

/// `lima`, the last of all, isn't one of the ten.
#[test]
fn a_wrong_import_is_offered_a_near_name_that_its_list_leaves_out() {
    let wrong = near_in_file("lib/b.lr", "lmia", "lima");
    assert_errors(
        &[
            ("lib/a.lr", "import { «lmia» } from \"./b\"\n"),
            ("lib/b.lr", &functions("", 24)),
        ],
        &[wrong],
    );
}

#[test]
fn a_name_read_through_a_whole_files_import_lists_ten_at_most_too() {
    for (count, list) in LISTS {
        println!("{count}");
        assert_errors(
            &[
                (
                    "lib/a.lr",
                    concat!(
                        "import * as lib from \"./b\"\n",
                        "function void go() { log.info(lib.«nothingNear») }\n",
                    ),
                ),
                ("lib/b.lr", &functions("", count)),
            ],
            &[nothing_near("lib/b.lr", list)],
        );
    }
}

/// The first `count` names sorted, as a list says them where that's the usual order.
const SORTED: [(usize, &str); 3] = [
    (
        10,
        "alpha, bravo, charlie, delta, echo, victor, whiskey, xray, yankee and zulu",
    ),
    (
        11,
        "alpha, bravo, charlie, delta, echo, uniform, victor, whiskey, xray, yankee and 1 more",
    ),
    (
        24,
        "alpha, bravo, charlie, delta, echo, foxtrot, golf, hotel, india, juliett and 14 more",
    ),
];

/// `db` lists a file's functions by their names, so the ten are the first of the alphabet.
#[test]
fn a_wrong_function_of_a_database_file_lists_ten_functions_at_most() {
    let few = [(1, "zulu"), (2, "alpha and zulu")];
    for (count, list) in few.iter().chain(&SORTED) {
        println!("{count}");
        assert_errors(
            &[
                (
                    "lib/a.server.lr",
                    "function void go() { log.info(db.b.«nothingNear»(), db.b.zulu()) }\n",
                ),
                ("db/b.lr", &functions("@reads\n", *count)),
            ],
            &[nothing_near("db/b.lr", list)],
        );
    }
}

/// The names that the alternatives of a pattern bind, on either side of the message.
#[test]
fn alternatives_that_bind_different_names_list_ten_of_each_at_most() {
    for (count, list) in SORTED {
        println!("{count}");
        // Its names, and how many more there are, each an item of the list.
        let list = list.replace(" and ", ", ");
        let items = list.split(", ").map(|item| match item.split_once(' ') {
            Some((more, _)) => NoteId::More.with([more]),
            None => Arg::from(item),
        });
        let list = NoteId::Names.with(items);
        let other = NoteId::Names.with(["other"]);
        let all = NAMES[..count].join(", ");
        for (pattern, second, first) in [
            (format!("Many({all}) | «One(other)»"), &other, &list),
            (format!("One(other) | «Many({all})»"), &list, &other),
        ] {
            let file = format!(
                "function number go(number x) {{\n  return match (x) {{\n    {pattern} => 1\n    _ => 2\n  }}\n}}\n"
            );
            assert_errors(
                &[("lib/a.lr", &file)],
                &[error(F011 {
                    these: second.clone(),
                    those: first.clone(),
                })],
            );
        }
    }
}

/// Where one name is near enough, the message is that name in place of the list.
#[test]
fn a_member_of_a_file_is_offered_a_near_name_that_a_list_would_leave_out() {
    let near = |file| near_in_file(file, "lmia", "lima");
    assert_errors(
        &[
            (
                "lib/a.server.lr",
                concat!(
                    "import * as lib from \"./b\"\n",
                    "function void go() { log.info(lib.«lmia»(), db.b.«lmia»()) }\n",
                ),
            ),
            ("lib/b.lr", &functions("", 24)),
            ("db/b.lr", &functions("@reads\n", 24)),
        ],
        &[near("lib/b.lr"), near("db/b.lr")],
    );
}
