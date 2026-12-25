//! A project may declare a name that another language has, like a `union Error` or a `function print`. Where
//! its import is forgotten, the project's own is what's meant, not the other language's.

use super::Missing::{Name, Type};
use super::{Missing, PAGE, SERVER, SHOP, assert_told, project, shown_in};

/// What the name is missing as, the name, its declaration, and code that uses it.
const ROWS: [(Missing, &str, &str, (&str, &str)); 10] = [
    (
        Type,
        "Error",
        "union Error = Late | Lost\n",
        ("lib/a.lr", "function void f(«Error» e) { log.info(e) }\n"),
    ),
    (
        Type,
        "Error",
        "record Error { string why }\n",
        ("lib/a.lr", "record Answer { «Error»? error }\n"),
    ),
    (
        Name,
        "Error",
        "union Error = Late(number n) | Lost\n",
        (
            "lib/a.lr",
            "function void f() { log.info(«Error».Late(1)) }\n",
        ),
    ),
    (
        Name,
        "print",
        "function void print(string s) { log.info(s) }\n",
        ("lib/a.lr", "function void f() { «print»(\"a\") }\n"),
    ),
    (
        Name,
        "len",
        "function number len(string s) { return s.length }\n",
        ("lib/a.lr", "function number f() { return «len»(\"a\") }\n"),
    ),
    (
        Name,
        "range",
        "function number range(number n) { return n }\n",
        ("lib/a.lr", "function number f() { return «range»(1) }\n"),
    ),
    (
        Type,
        "Date",
        "record Date { number day }\n",
        ("lib/a.lr", "record Trip { «Date» start }\n"),
    ),
    // A call puts a member's value into its union, and makes a newtype's value.
    (
        Name,
        "Date",
        "union Date = string | number\n",
        ("lib/a.lr", "function void f() { log.info(«Date»(1)) }\n"),
    ),
    (
        Name,
        "Date",
        "newtype Date(string)\n",
        (
            "lib/a.lr",
            "function void f() { log.info(«Date»(\"a\")) }\n",
        ),
    ),
    (
        Name,
        "Fragment",
        "component Fragment() { <p>a</p> }\n",
        (PAGE, "page Home() { «<Fragment />» }\n"),
    ),
];

#[test]
fn a_forgotten_import_of_the_projects_own_is_told_in_place_of_the_other_languages_word() {
    for (missing, name, declaration, used) in ROWS {
        let path = if name == "Fragment" {
            "components/a.component.lr"
        } else {
            SHOP
        };
        assert_told(&[(path, declaration), used], missing, name, &[path]);
    }
}

/// Where no file has one to use, the word's own message stays as it is: with none at all, and with one that
/// its file keeps, that only another place takes (nothing calls a record), or that's in another letter case.
#[test]
fn a_word_that_no_file_shares_keeps_its_message() {
    let of_print = ("lib/a.lr", "function void f() { print(\"a\") }\n");
    let of_error = ("lib/a.lr", "function void f(Error e) { log.info(e) }\n");
    let of_a_call = ("lib/a.lr", "function void f() { log.info(Date(\"a\")) }\n");
    let kept = "function void print(string s) { log.info(s) }\n";
    for (other, used) in [
        ((SERVER, kept), of_print),
        ((SHOP, "record Print { string s }\n"), of_print),
        (
            (SHOP, "function void Println(string s) { log.info(s) }\n"),
            of_print,
        ),
        (
            (
                "components/a.component.lr",
                "component Error() { <p>a</p> }\n",
            ),
            of_error,
        ),
        ((SHOP, "function void error() { log.info(1) }\n"), of_error),
        ((SHOP, "record Date { number day }\n"), of_a_call),
    ] {
        let of_the_word = |files: &[(&str, &str)]| {
            let shown = shown_in(&project(files).0, files);
            let shown = shown.into_iter().filter(|(path, ..)| path == used.0);
            shown.collect::<Vec<_>>()
        };
        let alone = of_the_word(&[used]);
        assert_eq!(alone.len(), 1, "{alone:?}");
        assert_eq!(of_the_word(&[other, used]), alone, "{other:?}");
    }
}
