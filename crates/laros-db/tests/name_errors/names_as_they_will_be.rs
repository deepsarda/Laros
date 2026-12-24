//! A message offers each name as it's to be called: beside `collection recipe`, whose error says to
//! rename it to `Recipe`, "Did you mean recipe?" would send the reader to a name that's about to go
//! (Language specification → Lexical structure → Names, rule 7; Compiler → 12. Diagnostics → A
//! nearest name: every "Did you mean" line).

use laros_diagnostics::Code;

use crate::{Expected, assert_errors, error, unknown, uppercase_in_env};

fn uppercase(kind: &str, wrong: &str, right: &str) -> Expected {
    error(
        Code::S177,
        &format!("{kind} names start with an uppercase letter"),
        &format!("Rename `{wrong}` to `{right}`."),
    )
}

fn lowercase(kind: &str, wrong: &str, right: &str) -> Expected {
    error(
        Code::S106,
        &format!("{kind} names start with a lowercase letter"),
        &format!("Rename `{wrong}` to `{right}`."),
    )
}

fn total() -> Expected {
    lowercase("function", "Total", "total")
}

fn declares_no(code: Code, file: &str, name: &str, fix: &str) -> Expected {
    error(code, &format!("{file} declares no {name}"), fix)
}

const SERVER: &str = "lib/a.server.lr";
const A: &str = "lib/a.lr";
const B: &str = "lib/b.lr";

#[test]
fn a_misspelled_collection_is_offered_the_name_the_collection_is_to_have() {
    assert_errors(
        &[
            (
                "recipes.content.lr",
                "collection «recipe» from \"recipes/*.md\" { string title }\n",
            ),
            (A, "function void f() { log.info(content.«Recip».all()) }\n"),
        ],
        &[
            uppercase("collection", "recipe", "Recipe"),
            error(
                Code::F047,
                "content has no Recip: no .content.lr file declares a collection of that name",
                "Did you mean Recipe?",
            ),
        ],
    );
}

#[test]
fn a_misspelled_env_entry_is_offered_the_name_the_entry_is_to_have() {
    assert_errors(
        &[
            ("app.config.lr", "config { env { string «RatesUrl» } }\n"),
            (SERVER, "function string f() { return env.«rateUrl» }\n"),
        ],
        &[
            uppercase_in_env("ratesUrl", "RATES_URL"),
            error(Code::F046, "env has no rateUrl", "Did you mean ratesUrl?"),
        ],
    );
}

#[test]
fn a_database_files_functions_are_offered_and_listed_by_the_names_they_are_to_have() {
    let no = |name, fix| declares_no(Code::F044, "db/b.lr", name, fix);
    let use_them = "function void f() { log.info(db.b.«totl»(), db.b.«somethingElse»()) }\n";
    assert_errors(
        &[
            (
                "db/b.lr",
                "@reads\nfunction number «Total»() { return 1 }\n",
            ),
            (SERVER, use_them),
        ],
        &[
            total(),
            no("totl", "Did you mean total?"),
            no("somethingElse", "Its only function is total."),
        ],
    );
    assert_errors(
        &[
            (
                "db/b.lr",
                concat!(
                    "@reads\nfunction number «Total»() { return 1 }\n",
                    "@reads\nfunction number count() { return 1 }\n",
                ),
            ),
            (SERVER, use_them),
        ],
        &[
            total(),
            no("totl", "Did you mean total?"),
            no("somethingElse", "Its functions are total and count."),
        ],
    );
}

/// What `lib/b.lr` declares in the tests of imports.
const ROW_AND_TOTAL: &str = "record «row» { string id }\nfunction number «Total»() { return 1 }\n";

#[test]
fn an_import_lists_what_a_file_shares_by_the_names_they_are_to_have() {
    let no = |name, fix| declares_no(Code::F028, B, name, fix);
    assert_errors(
        &[
            (B, ROW_AND_TOTAL),
            (
                A,
                "import { «totl», «Rwo», «somethingElse» } from \"./b\"\n",
            ),
        ],
        &[
            uppercase("record", "row", "Row"),
            total(),
            no("totl", "It shares Row and total. Did you mean total?"),
            no("Rwo", "It shares Row and total. Did you mean Row?"),
            no("somethingElse", "It shares Row and total."),
        ],
    );
}

#[test]
fn a_member_of_a_whole_file_is_offered_the_names_the_file_is_to_share() {
    let no = |name, fix| declares_no(Code::F044, B, name, fix);
    assert_errors(
        &[
            (B, ROW_AND_TOTAL),
            (
                A,
                concat!(
                    "import * as lib from \"./b\"\n",
                    "function void f() { log.info(lib.«totl»(), lib.«somethingElse»()) }\n",
                ),
            ),
        ],
        &[
            uppercase("record", "row", "Row"),
            total(),
            no("totl", "Did you mean total?"),
            no("somethingElse", "It shares Row and total."),
        ],
    );
}

/// What to do about a declaration that can't be imported: call it, or import what can be.
#[test]
fn a_private_declaration_is_reached_by_the_name_its_to_have() {
    let private = |name: &str, file: &str, fix: &str| {
        let message = format!("{name} is private to {file}, so other files can't import it");
        error(Code::F029, &message, fix)
    };
    assert_errors(
        &[
            (
                "db/b.lr",
                concat!(
                    "record «row» { string id }\n",
                    "@reads\nfunction number «Total»() { return 1 }\n",
                ),
            ),
            (SERVER, "import { «Total» } from \"~/db/b\"\n"),
        ],
        &[
            uppercase("record", "row", "Row"),
            total(),
            private(
                "Total",
                "db/b.lr",
                "Call it from server code as db.b.total, or import what the file shares: Row.",
            ),
        ],
    );
    let import_it = error(
        Code::F045,
        "db.b reaches only the functions of db/b.lr, and row is a record",
        "Import it: import { Row } from \"~/db/b\".",
    );
    assert_errors(
        &[
            ("db/b.lr", "record «row» { string id }\n"),
            (SERVER, "function void f() { log.info(db.b.«row») }\n"),
        ],
        &[uppercase("record", "row", "Row"), import_it],
    );
}

/// A name of the body, of the file and of an import, each a letter away.
#[test]
fn a_misspelled_name_in_code_is_offered_the_name_the_declaration_is_to_have() {
    assert_errors(
        &[
            (B, "function number «Total»() { return 1 }\n"),
            (
                A,
                concat!(
                    "import { Total } from \"./b\"\n",
                    "number «MAX_SIZE» = 3\n",
                    "function number f(number «Width») {\n",
                    "  number «Count» = 1\n",
                    "  return «cuont» + «widht» + «maxSzie» + «totla»()\n",
                    "}\n",
                ),
            ),
        ],
        &[
            total(),
            lowercase("constant", "MAX_SIZE", "maxSize"),
            lowercase("parameter", "Width", "width"),
            lowercase("constant", "Count", "count"),
            unknown("cuont", Some("count")),
            unknown("widht", Some("width")),
            unknown("maxSzie", Some("maxSize")),
            unknown("totla", Some("total")),
        ],
    );
}

#[test]
fn a_misspelled_type_is_offered_the_name_the_type_is_to_have() {
    let no_type = |name: &str, near: &str| {
        error(
            Code::F034,
            &format!("no type named {name} is declared or imported"),
            &format!(
                "Check the spelling, or import it: import {{ {name} }} from \"…\". Did you mean \
                 {near}?"
            ),
        )
    };
    assert_errors(
        &[(
            A,
            concat!(
                "record «row» { string id }\n",
                "function void f<«item»>(«Rwo» r, «Itme» i) { }\n",
            ),
        )],
        &[
            uppercase("record", "row", "Row"),
            uppercase("type parameter", "item", "Item"),
            no_type("Rwo", "Row"),
            no_type("Itme", "Item"),
        ],
    );
}

#[test]
fn a_misspelled_name_in_a_where_clause_is_offered_the_name_the_type_parameter_is_to_have() {
    let isnt_one = |name: &str, near: &str| {
        error(
            Code::F038,
            &format!("`{name}` isn't a type parameter of this function"),
            &format!("Write one of the function's own type parameters before `is`.{near}"),
        )
    };
    assert_errors(
        &[(
            A,
            concat!(
                "function void f<«item»>(List<item> l) where «Itme» is Comparable { }\n",
                "function void g<«t»>(List<t> l) where «U» is Comparable { }\n",
            ),
        )],
        &[
            uppercase("type parameter", "item", "Item"),
            isnt_one("Itme", " Did you mean Item?"),
            uppercase("type parameter", "t", "T"),
            isnt_one("U", ""),
        ],
    );
}

/// `mAX_SIZE` is a letter from `MAX_SIZE`, which will be `maxSize`, and far from that.
#[test]
fn a_name_near_only_the_one_that_goes_is_offered_nothing() {
    let far = || unknown("mAX_SIZE", None);
    assert_errors(
        &[(
            A,
            concat!(
                "number «MAX_SIZE» = 3\n",
                "function number f() { return «mAX_SIZE» }\n",
            ),
        )],
        &[lowercase("constant", "MAX_SIZE", "maxSize"), far()],
    );
    assert_errors(
        &[(
            A,
            concat!(
                "function number f() {\n",
                "  number «MAX_SIZE» = 3\n",
                "  return «mAX_SIZE»\n",
                "}\n",
            ),
        )],
        &[lowercase("constant", "MAX_SIZE", "maxSize"), far()],
    );
}
