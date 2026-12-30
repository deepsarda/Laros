//! Several files may share a name: each has a line of its own, the nearest folder's first, and no more than
//! three.

use laros_diagnostics::{Arg, NoteId};

use super::Missing::{Name, Type};
use super::{Missing, assert_compiles_with, assert_shown, assert_told, import_line, import_of};

const USER: &str = "app/shop/a.lr";

/// Files that share a name, the nearest to [`USER`]'s folder first, and those that are as far away by path.
const FROM_NEAR_TO_FAR: [&str; 7] = [
    "app/shop/z.lr",
    "app/y.lr",
    "lib/a.lr",
    "lib/b.lr",
    "lib/c.lr",
    "util/a.lr",
    "util/b.lr",
];

/// `USER`, which misses `cart`, and the first `count` of the files, each with `declaration`.
fn project_of(
    count: usize,
    declaration: &'static str,
    user: &'static str,
) -> Vec<(&'static str, &'static str)> {
    // They're added in another order than they're told in.
    let sharing = FROM_NEAR_TO_FAR[..count].iter().rev();
    let mut files: Vec<_> = sharing.map(|path| (*path, declaration)).collect();
    files.push((USER, user));
    files
}

#[test]
fn up_to_three_files_have_a_line_each_and_the_nearest_comes_first() {
    let kinds: [(Missing, &str, &str, &str); 2] = [
        (
            Name,
            "cart",
            "function number cart() { return 1 }\n",
            "function number f() { return «cart»() }\n",
        ),
        (
            Type,
            "Cart",
            "record Cart { string id }\n",
            "function void f(«Cart» c) { log.info(c.id) }\n",
        ),
    ];
    for (missing, name, declaration, user) in kinds {
        for count in 1..=3 {
            let files = project_of(count, declaration, user);
            assert_told(&files, missing, name, &FROM_NEAR_TO_FAR[..count]);
        }
    }
}

#[test]
fn of_more_than_three_files_the_others_are_counted() {
    for (count, rest) in [
        (4, Arg::from(NoteId::OneMoreFileHasOne)),
        (5, NoteId::MoreFilesHaveOne.with([2])),
        (7, NoteId::MoreFilesHaveOne.with([4])),
    ] {
        let files = project_of(
            count,
            "function number cart() { return 1 }\n",
            "function number f() { return «cart»() }\n",
        );
        let mut lines: Vec<Arg> = FROM_NEAR_TO_FAR[..3]
            .iter()
            .map(|path| import_line("cart", path))
            .collect();
        lines.push(rest);
        assert_shown(&files, &[Name.saying("cart", lines)]);
        for path in &FROM_NEAR_TO_FAR[..3] {
            assert_compiles_with(&files, &import_of("cart", path));
        }
    }
}

/// One that can't stand there, or that its file keeps, is neither told nor counted.
#[test]
fn only_the_files_whose_name_can_be_used_there_are_told() {
    let files = [
        (
            "app/shop/carts.server.lr",
            "function number cart() { return 1 }\n",
        ),
        ("app/shop/kept.client.lr", "number cart = 1\n"),
        (
            "db/carts.lr",
            "@reads()\nfunction number cart() { return 1 }\n",
        ),
        ("lib/shop.lr", "function number cart() { return 1 }\n"),
        (USER, "function number f() { return «cart»() }\n"),
    ];
    assert_told(&files, Name, "cart", &["lib/shop.lr"]);
    let files = [
        (
            "app/shop/cart.component.lr",
            "component Cart() { <p>a</p> }\n",
        ),
        ("lib/shop.lr", "record Cart { string id }\n"),
        (USER, "function void f(«Cart» c) { log.info(c.id) }\n"),
    ];
    assert_told(&files, Type, "Cart", &["lib/shop.lr"]);
    let files = [
        (
            "app/shop/cart.component.lr",
            "component Cart() { <p>a</p> }\n",
        ),
        ("lib/shop.lr", "record Cart { string id }\n"),
        (
            "components/a.component.lr",
            "component A() { <«Cart» /> }\n",
        ),
    ];
    assert_told(&files, Name, "Cart", &["app/shop/cart.component.lr"]);
}

/// The slip is still possible, so the near name is told too, behind what can be used as it's written, and
/// `laros fix` leaves the import to the editor.
#[test]
fn a_near_name_of_this_file_stands_below_the_import() {
    for (missing, name, near, shared, used) in [
        (
            Name,
            "cart",
            "carts",
            "function number cart() { return 1 }\n",
            "function number carts() { return 2 }\nfunction number f() { return «cart»() }\n",
        ),
        (
            Type,
            "Cart",
            "Carts",
            "record Cart { string id }\n",
            "record Carts { string id }\nfunction void f(«Cart» c) { log.info(c.id) }\n",
        ),
    ] {
        let files = [("lib/shop.lr", shared), ("lib/a.lr", used)];
        let import = import_line(name, "lib/shop.lr");
        let near = NoteId::DidYouMeanTheName.with([near]);
        let written = import_of(name, "lib/shop.lr");
        let told = missing.saying(name, vec![import, near]);
        assert_shown(&files, &[told.importing(&written).that_some_mean()]);
        assert_compiles_with(&files, &written);
    }
}
