//! Names that another file has and that this one can't use as it stands: the error says what to change there,
//! or where the code goes instead (Language specification → Declarations → Scope). One such change mends every
//! use in the file, so people see it at the first.

use laros_diagnostics::{Arg, NoteId};

use super::Missing::{Name, Type};
use super::{PAGE, PART, SERVER, SHOP, assert_mended_by, assert_shown, import_of, module_of};
use crate::{assert_no_errors, unmark};

const TOTAL: &str = "function number total() { return 1 }\n";
/// The same one in `db/`, where each says whether it reads or writes.
const TOTAL_IN_DB: &str = "@reads()\nfunction number total() { return 1 }\n";
const EXPORTED: &str = "export function number total() { return 1 }\n";
const CLIENT: &str = "lib/shop.client.lr";
const DB: &str = "db/shop.lr";
const LIMIT: &str = "number limit = 5\n";
/// What a clause names that lets in only some people, and where it comes from.
const VIEWER: &str = "record Viewer { string id }\n@provides\nfunction Result<Viewer, Denial> viewer() { return Ok(Viewer { id: \"a\" }) }\n";
/// Where the errors say to move what's no component.
const OWN: &str = "lib/words.lr";

/// Two uses of `total`, the first of them marked.
const USES: &str =
    "function number f() { return «total»() }\nfunction number g() { return total() }\n";
/// The same where a function of the server may start, which it may not in the markup itself.
const USES_IN_A_COMPONENT: &str = concat!(
    "component Basket() {\n",
    "  derived Async<number> a = «total»()\n",
    "  derived Async<number> b = total()\n",
    "  <p>@{if (a is Done && b is Done) \"1\" else \"0\"}</p>\n",
    "}\n",
);
const USES_IN_A_PAGE: &str = concat!(
    "page Home() {\n",
    "  derived Async<number> a = «total»()\n",
    "  derived Async<number> b = total()\n",
    "  <p>@{if (a is Done && b is Done) \"1\" else \"0\"}</p>\n",
    "}\n",
);
const USES_IN_A_TEST: &str = "test \"a\" {\n  assert «total»() == 1\n  assert total() == 1\n}\n";

/// Files whose code runs in the browser, or may.
const IN_THE_BROWSER: [(&str, &str); 5] = [
    (PART, USES_IN_A_COMPONENT),
    (PAGE, USES_IN_A_PAGE),
    ("lib/a.client.lr", USES),
    (
        "lib/a.store.lr",
        "store S {\n  derived Async<number> n = «total»()\n  derived Async<number> m = total()\n}\n",
    ),
    ("lib/a.lr", USES),
];

/// `used` without its marks, below the import of `name` from the file at `path`.
fn with_import(name: &str, path: &str, used: &str) -> String {
    format!("{}\n{}", import_of(name, path), unmark(used).0)
}

/// `used`, where each function passes on how its call to the server can fail. An `Async` holds that itself.
fn passing_on(used: &str) -> String {
    used.replace("return total()", "return total()?")
}

/// "A function that's private to its file, and could be used here if it weren't: write `export` in front of it
/// there."
#[test]
fn a_private_function_that_this_file_could_call_is_told_to_be_exported() {
    let on_a_click = concat!(
        "component Basket() {\n",
        "  <b on:click=@{() => log.info(«total»())}>a</b>\n",
        "  <b on:click=@{() => log.info(total())}>a</b>\n",
        "}\n",
    );
    for (path, declared, name, (user, used)) in [
        (SERVER, TOTAL, "total", ("lib/a.server.lr", USES)),
        (
            SERVER,
            TOTAL,
            "total",
            ("routes/shop/route.server.lr", USES),
        ),
        (CLIENT, TOTAL, "total", (PART, on_a_click)),
        ("lib/shop.worker.lr", TOTAL, "total", (PART, on_a_click)),
    ] {
        assert_mended_by(
            &[(path, declared), (user, used)],
            &[Name.saying(name, vec![NoteId::ExportItThere.with([path])])],
            &[&[
                (path, &format!("export {declared}")),
                (user, &with_import(name, path, used)),
            ]],
        );
    }
}

fn exposed(path: &str) -> Vec<Arg> {
    vec![
        NoteId::ExposeToEveryone.with([path]),
        NoteId::ExposeToSome.with(["total"]),
        NoteId::OrMoveOffTheServer.with([OWN]),
    ]
}

/// "Write `@public expose` in front of it there, or `expose` with a `requires`. If it doesn't need the server,
/// move it to a file of its own."
#[test]
fn a_private_function_of_the_server_is_told_three_ways_into_the_browser() {
    for (user, used) in IN_THE_BROWSER {
        let imported = passing_on(&with_import("total", SERVER, used));
        let for_some = "expose function number total() requires Viewer { return 1 }\n";
        let moved = format!("{}\nnumber twice = total() * 2\n", import_of("total", OWN));
        assert_mended_by(
            &[(SERVER, TOTAL), (user, used)],
            &[Name.saying("total", exposed(SERVER))],
            &[
                &[
                    (SERVER, &format!("@public expose {TOTAL}")),
                    (user, &imported),
                ],
                &[(SERVER, &format!("{VIEWER}{for_some}")), (user, &imported)],
                &[
                    (SERVER, &moved),
                    (OWN, TOTAL),
                    (user, &with_import("total", OWN, used)),
                ],
            ],
        );
    }
}

/// "Call it in a function of your own in a server file, and import that one."
#[test]
fn a_function_that_only_the_server_calls_is_told_to_the_browser_with_one_of_your_own() {
    let own = "lib/basket.server.lr";
    for (path, declared, call) in [
        (SERVER, EXPORTED, "total()"),
        (DB, TOTAL_IN_DB, "db.shop.total()?"),
    ] {
        for (user, used) in IN_THE_BROWSER {
            // An ordinary file calls the database's as it is.
            if (path, user) == (DB, "lib/a.lr") {
                continue;
            }
            let import = if path == DB {
                String::new()
            } else {
                import_of("total", path) + "\n"
            };
            let of_all =
                format!("{import}@public expose function number ours() {{ return {call} }}\n");
            let of_some = format!(
                "{import}{VIEWER}expose function number ours() requires Viewer {{ return {call} }}\n"
            );
            let used_so = passing_on(&unmark(used).0).replace("total()", "ours()");
            let used_so = format!("{}\n{used_so}", import_of("ours", own));
            assert_mended_by(
                &[(path, declared), (user, used)],
                &[Name.saying("total", vec![NoteId::CallItOnTheServer.with([path, call])])],
                &[
                    &[(own, &of_all), (user, &used_so)],
                    &[(own, &of_some), (user, &used_so)],
                ],
            );
        }
    }
}

/// "Anything else that's private to its file, or that can't run here: move it to a file of its own."
#[test]
fn what_no_other_file_can_use_where_it_is_is_told_to_get_a_file_of_its_own() {
    let page = "page Home() { <p>a</p> }\n";
    let price = "component Price() { <b>1</b> }\n";
    for (missing, name, own, (path, rest, declared), (user, used)) in [
        (
            Type,
            "Item",
            OWN,
            (PAGE, page, "record Item { string id }\n"),
            (
                PART,
                "component Basket(«Item» a, Item b) { <p>@{a.id}@{b.id}</p> }\n",
            ),
        ),
        (
            Name,
            "total",
            OWN,
            (PAGE, page, TOTAL),
            (PART, USES_IN_A_COMPONENT),
        ),
        (
            Name,
            "Price",
            "price.component.lr",
            (PAGE, page, price),
            (
                PART,
                "component Basket() {\n  <«Price» />\n  <Price />\n}\n",
            ),
        ),
        // Server code can't call what runs in the browser, shared or not.
        (
            Name,
            "total",
            OWN,
            (CLIENT, "", TOTAL),
            ("lib/a.server.lr", USES),
        ),
        (
            Name,
            "total",
            OWN,
            (CLIENT, "", EXPORTED),
            ("lib/a.server.lr", USES),
        ),
        // Only its types, tags and functions can be shared.
        (
            Name,
            "limit",
            OWN,
            (SERVER, "", LIMIT),
            ("lib/a.server.lr", "number a = «limit»\nnumber b = limit\n"),
        ),
        (
            Name,
            "limit",
            OWN,
            (CLIENT, "", LIMIT),
            (
                PART,
                "component Basket() {\n  <p>@{«limit»}</p>\n  <p>@{limit}</p>\n}\n",
            ),
        ),
    ] {
        let both_import = format!("{}\n{rest}", import_of(name, own));
        let declared_there = declared.replace("export ", "");
        assert_mended_by(
            &[(path, &format!("{rest}{declared}")), (user, used)],
            &[missing.saying(name, vec![NoteId::MoveToOwnFile.with([path, own])])],
            &[&[
                (path, &both_import),
                (own, &declared_there),
                (user, &with_import(name, own, used)),
            ]],
        );
    }
}

/// "In a test's file: put the `test` in the file that has it."
#[test]
fn a_test_is_told_to_go_to_the_file_of_what_it_cannot_use() {
    let page = "page Home() { <p>a</p> }\n";
    for (missing, name, (path, declared), used) in [
        (Name, "total", (SERVER, String::from(TOTAL)), USES_IN_A_TEST),
        (
            Name,
            "total",
            (SERVER, String::from(EXPORTED)),
            USES_IN_A_TEST,
        ),
        (Name, "total", (CLIENT, String::from(TOTAL)), USES_IN_A_TEST),
        (
            Name,
            "total",
            (PAGE, format!("{page}{TOTAL}")),
            USES_IN_A_TEST,
        ),
        (
            Name,
            "limit",
            (SERVER, String::from(LIMIT)),
            "test \"a\" {\n  assert «limit» == 5\n  assert limit > 4\n}\n",
        ),
        (
            Type,
            "Item",
            (PAGE, format!("{page}record Item {{ string id }}\n")),
            "test \"a\" {\n  «Item» a = { id: \"a\" }\n  Item b = a\n  assert a == b\n}\n",
        ),
    ] {
        let together = format!("{declared}{}", unmark(used).0);
        assert_mended_by(
            &[(path, &declared), ("lib/a.test.lr", used)],
            &[missing.saying(name, vec![NoteId::TestItThere.with([path])])],
            &[&[
                (path, &together),
                ("lib/a.test.lr", "test \"b\" { assert 1 == 1 }\n"),
            ]],
        );
    }
}

/// How the file `path`, which declares what stands beside it, is told to the one that misses `total`, for each
/// way that needs a change there.
type Way = (
    &'static str,
    &'static str,
    (&'static str, &'static str),
    fn(&str) -> Vec<Arg>,
);

/// Each with the end of the names of the files that have it.
const WAYS: [Way; 5] = [
    (".server.lr", TOTAL, ("lib/a.server.lr", USES), |path| {
        vec![NoteId::ExportItThere.with([path])]
    }),
    (".server.lr", TOTAL, (PART, USES_IN_A_COMPONENT), exposed),
    (
        ".server.lr",
        EXPORTED,
        (PART, USES_IN_A_COMPONENT),
        |path| vec![NoteId::CallItOnTheServer.with([path, "total()"])],
    ),
    (".client.lr", TOTAL, ("lib/a.server.lr", USES), |path| {
        vec![NoteId::MoveToOwnFile.with([path, OWN])]
    }),
    (
        ".server.lr",
        TOTAL,
        ("lib/a.test.lr", USES_IN_A_TEST),
        |path| vec![NoteId::TestItThere.with([path])],
    ),
];

fn with_near_name(mut ways: Vec<Arg>, at: usize) -> Vec<Arg> {
    ways.insert(at, NoteId::DidYouMeanTheName.with(["totals"]));
    ways
}

/// "From the fourth on, the other file has to change first, or the name isn't the same, so a near name of this
/// file stands above."
#[test]
fn a_near_name_of_this_file_stands_above_what_needs_a_change_and_below_what_does_not() {
    let near = "function number totals() { return 2 }\n";
    let assert_told = |(path, declared): (&str, &str), (user, used): (&str, &str), ways| {
        let used = format!("{near}{used}");
        assert_shown(
            &[(path, declared), (user, &used)],
            &[Name.saying("total", ways)],
        );
    };
    for (ending, declared, user, ways) in WAYS {
        let path = format!("lib/b{ending}");
        assert_told((&path, declared), user, with_near_name(ways(&path), 0));
    }
    let user = ("lib/a.lr", "number n = «total»()\n");
    let spelled = NoteId::SpelledOtherwise.with([SHOP, "toTal", &module_of(SHOP)]);
    let to_tal = "function number toTal() { return 1 }\n";
    assert_told((SHOP, to_tal), user, with_near_name(vec![spelled], 0));
    let behind_db = NoteId::WriteThroughDb.with([DB, "db.shop.total()?"]);
    assert_told((DB, TOTAL_IN_DB), user, with_near_name(vec![behind_db], 1));
}

/// "Where the other file has to change, only the nearest one is named."
#[test]
fn of_several_files_to_change_the_nearest_is_told_and_the_others_are_counted() {
    for (ending, declared, (user, used), ways) in WAYS {
        let paths = ["lib/b", "shop/b", "util/b"].map(|path| format!("{path}{ending}"));
        for (count, rest) in [
            (2, Arg::from(NoteId::OneMoreFileHasOne)),
            (3, NoteId::MoreFilesHaveOne.with([2])),
        ] {
            let mut files: Vec<(&str, &str)> = Vec::new();
            files.extend(paths[..count].iter().rev().map(|path| (&**path, declared)));
            files.push((user, used));
            let mut ways = ways(&paths[0]);
            ways.push(rest);
            assert_shown(&files, &[Name.saying("total", ways)]);
        }
    }
}

/// "The error keeps to the first of these that some file has."
#[test]
fn the_way_that_takes_the_least_is_told_and_no_other() {
    let page = format!("page Home() {{ <p>a</p> }}\n{TOTAL}");
    let to_tal = "function number toTal() { return 1 }\n";
    let say = |way: NoteId, words: &[&str]| {
        let words = words
            .iter()
            .map(|&word| Arg::from(word))
            .collect::<Vec<_>>();
        Name.saying("total", vec![way.with(words)])
    };
    let import = (SHOP, TOTAL, Name.shared_by("total", &[SHOP]));
    let words = ["lib/b.lr", "toTal", "~/lib/b"];
    let spelled = ("lib/b.lr", to_tal, say(NoteId::SpelledOtherwise, &words));
    let on_the_server = [
        import.clone(),
        (
            DB,
            TOTAL_IN_DB,
            say(NoteId::WriteThroughDb, &[DB, "db.shop.total()?"]),
        ),
        (SERVER, TOTAL, say(NoteId::ExportItThere, &[SERVER])),
        (CLIENT, TOTAL, say(NoteId::MoveToOwnFile, &[CLIENT, OWN])),
        spelled.clone(),
    ];
    let other = "lib/c.server.lr";
    let in_the_browser = [
        import,
        (CLIENT, TOTAL, say(NoteId::ExportItThere, &[CLIENT])),
        (SERVER, TOTAL, Name.saying("total", exposed(SERVER))),
        (
            other,
            EXPORTED,
            say(NoteId::CallItOnTheServer, &[other, "total()"]),
        ),
        (PAGE, &page, say(NoteId::MoveToOwnFile, &[PAGE, OWN])),
        spelled,
    ];
    let of_the_server = ("lib/a.server.lr", "number n = «total»()\n");
    let of_the_browser = (PART, "component Basket() { <p>@{«total»()}</p> }\n");
    for (user, files) in [
        (of_the_server, &on_the_server[..]),
        (of_the_browser, &in_the_browser),
    ] {
        // Without the files before it, the next way is the first that's left.
        for first in 0..files.len() {
            let left = files[first..].iter().map(|&(path, text, _)| (path, text));
            let project: Vec<_> = left.chain([user]).collect();
            assert_shown(&project, std::slice::from_ref(&files[first].2));
        }
    }
}

/// The same names where they can be used as they are, so nothing is told of the files that keep one.
#[test]
fn a_name_that_is_shared_for_this_file_has_no_error() {
    let exposed = format!("@public expose {TOTAL}");
    let in_the_file = format!("{TOTAL}test \"a\" {{ assert total() == 1 }}\n");
    let page = format!("page Home() {{ <p>@{{total()}}</p> }}\n{TOTAL}");
    for (path, declared, used_in) in [
        (SERVER, EXPORTED, Some(("lib/a.server.lr", USES))),
        (SERVER, &*exposed, Some((PART, USES_IN_A_COMPONENT))),
        (SERVER, &exposed, Some(("lib/a.test.lr", USES_IN_A_TEST))),
        (OWN, TOTAL, Some(("lib/a.client.lr", USES))),
        (SERVER, &in_the_file, None),
        (PAGE, &page, None),
    ] {
        let kept = ("lib/kept.server.lr", TOTAL);
        match used_in {
            Some((user, used)) => {
                let used = with_import("total", path, used);
                assert_no_errors(&[kept, (path, declared), (user, &used)]);
            }
            None => assert_no_errors(&[kept, (path, declared)]),
        }
    }
}
