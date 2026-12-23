//! "A message that lists the names there are, like 'It shares Todo and NewTodo', lists ten at most,
//! in its usual order, and then says how many more there are: 'and 14 more'. The nearest name is
//! looked for among all of them" (Compiler → 12. Diagnostics → A nearest name, rule 5).

use laros_diagnostics::Code;

use crate::{Expected, assert_errors, error};

/// Twenty-four names, none near another, in an order that isn't the alphabet's: the one they're
/// declared in, which is the usual one.
const NAMES: [&str; 24] = [
    "zulu", "alpha", "yankee", "bravo", "xray", "charlie", "whiskey", "delta", "victor", "echo",
    "uniform", "foxtrot", "tango", "golf", "sierra", "hotel", "romeo", "india", "quebec",
    "juliett", "papa", "kilo", "oscar", "lima",
];
const FIRST_TEN: &str = "zulu, alpha, yankee, bravo, xray, charlie, whiskey, delta, victor, echo";

/// What a list of the first `count` names says, by hand.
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

/// A function of each of the first `count` names, each after `before`.
fn functions(before: &str, count: usize) -> String {
    let declare = |name: &&str| format!("{before}function number {name}() {{ return 1 }}\n");
    NAMES[..count].iter().map(declare).collect()
}

fn declares_no(file: &str, name: &str, fix: &str) -> Expected {
    error(Code::F044, &format!("{file} declares no {name}"), fix)
}

#[test]
fn a_wrong_import_lists_ten_names_at_most_and_says_how_many_more_there_are() {
    for (count, list) in LISTS {
        println!("{count}");
        let wrong = error(
            Code::F028,
            "lib/b.lr declares no nothingNear",
            &format!("It shares {list}."),
        );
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
    let wrong = error(
        Code::F028,
        "lib/b.lr declares no lmia",
        &format!("It shares {FIRST_TEN} and 14 more. Did you mean lima?"),
    );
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
            &[declares_no(
                "lib/b.lr",
                "nothingNear",
                &format!("It shares {list}."),
            )],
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
    let few = [
        (1, "Its only function is zulu."),
        (2, "Its functions are alpha and zulu."),
    ];
    let few = few.map(|(count, fix)| (count, String::from(fix)));
    let many = SORTED.map(|(count, list)| (count, format!("Its functions are {list}.")));
    for (count, fix) in few.iter().chain(&many) {
        println!("{count}");
        assert_errors(
            &[
                (
                    "lib/a.server.lr",
                    "function void go() { log.info(db.b.«nothingNear»(), db.b.zulu()) }\n",
                ),
                ("db/b.lr", &functions("@reads\n", *count)),
            ],
            &[declares_no("db/b.lr", "nothingNear", fix)],
        );
    }
}

/// The names that the alternatives of a pattern bind, on either side of the message.
#[test]
fn alternatives_that_bind_different_names_list_ten_of_each_at_most() {
    for (count, list) in SORTED {
        println!("{count}");
        let list = NAMES.iter().fold(String::from(list), |list, name| {
            list.replace(name, &format!("`{name}`"))
        });
        let all = NAMES[..count].join(", ");
        for (pattern, second, first) in [
            (format!("Many({all}) | «One(other)»"), "`other`", &list[..]),
            (format!("One(other) | «Many({all})»"), &list[..], "`other`"),
        ] {
            let file = format!(
                "function number go(number x) {{\n  return match (x) {{\n    {pattern} => 1\n    _ => 2\n  }}\n}}\n"
            );
            assert_errors(
                &[("lib/a.lr", &file)],
                &[error(
                    Code::F011,
                    &format!(
                        "this alternative binds {second}, but the first one binds {first}: the alternatives of an or-pattern must bind the same names, so its arm can use them whichever one matched"
                    ),
                    "Bind the same names in every alternative, or give this alternative an arm of its own.",
                )],
            );
        }
    }
}

/// Where one name is near enough, the message is that name in place of the list.
#[test]
fn a_member_of_a_file_is_offered_a_near_name_that_a_list_would_leave_out() {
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
        &[
            declares_no("lib/b.lr", "lmia", "Did you mean lima?"),
            declares_no("db/b.lr", "lmia", "Did you mean lima?"),
        ],
    );
}

/// The names after a colon are a list as well, one with no "and" before its last name.
#[test]
fn a_private_name_lists_ten_of_those_the_file_shares_at_most() {
    for (count, list) in [
        (10, String::from(FIRST_TEN)),
        (11, format!("{FIRST_TEN} and 1 more")),
        (24, format!("{FIRST_TEN} and 14 more")),
    ] {
        println!("{count}");
        let shared = functions("export ", count);
        assert_errors(
            &[
                (
                    "lib/a.server.lr",
                    "import { «hidden» } from \"./b.server\"\n",
                ),
                (
                    "lib/b.server.lr",
                    &format!("function number hidden() {{ return 1 }}\n{shared}"),
                ),
            ],
            &[error(
                Code::F029,
                "hidden is private to lib/b.server.lr, so other files can't import it",
                &format!(
                    "Mark it export to share it with other server files, or import what the file shares: {list}."
                ),
            )],
        );
    }
}
