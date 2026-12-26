//! A message offers each name as it's to be called: beside `collection recipe`, whose error says to
//! rename it to `Recipe`, "Did you mean recipe?" would send the reader to a name that's about to go
//! (Language specification → Lexical structure → Names, rule 7; Compiler → 12. Diagnostics → A
//! nearest name: every "Did you mean" line).

use laros_diagnostics::{
    Arg, NoteId,
    messages::{F029, F034, F038, F045, F046, F047, S106, S177},
};

use crate::{Expected, assert_errors, error, near_in_file, not_in_file, unknown, uppercase_in_env};

fn uppercase(kind: impl Into<Arg>, wrong: &str, right: &str) -> Expected {
    error(S177 {
        kind,
        fix: NoteId::RenameTo.with([Arg::from(wrong), Arg::from(right)]),
    })
}

fn lowercase(kind: impl Into<Arg>, wrong: &str, right: &str) -> Expected {
    error(S106 {
        kind,
        fix: NoteId::RenameTo.with([Arg::from(wrong), Arg::from(right)]),
    })
}

fn total() -> Expected {
    lowercase(NoteId::FunctionNames, "Total", "total")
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
            uppercase(NoteId::CollectionNames, "recipe", "Recipe"),
            error(F047::Near {
                name: "Recip",
                near: "Recipe",
            })
            .rewritten_to_do("Recipe"),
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
            error(F046::Near {
                name: "rateUrl",
                near: "ratesUrl",
            })
            .rewritten_to_do("ratesUrl"),
        ],
    );
}

#[test]
fn a_database_files_functions_are_offered_and_listed_by_the_names_they_are_to_have() {
    let (file, name) = ("db/b.lr", "somethingElse");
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
            near_in_file(file, "totl", "total"),
            not_in_file(file, name, &["total"]),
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
            near_in_file(file, "totl", "total"),
            not_in_file(file, name, &["total", "count"]),
        ],
    );
}

/// What `lib/b.lr` declares in the tests of imports.
const ROW_AND_TOTAL: &str = "record «row» { string id }\nfunction number «Total»() { return 1 }\n";

#[test]
fn an_import_lists_what_a_file_shares_by_the_names_they_are_to_have() {
    let names = ["Row", "total"];
    assert_errors(
        &[
            (B, ROW_AND_TOTAL),
            (
                A,
                "import { «totl», «Rwo», «somethingElse» } from \"./b\"\n",
            ),
        ],
        &[
            uppercase(NoteId::RecordNames, "row", "Row"),
            total(),
            near_in_file(B, "totl", "total"),
            near_in_file(B, "Rwo", "Row"),
            not_in_file(B, "somethingElse", &names),
        ],
    );
}

#[test]
fn a_member_of_a_whole_file_is_offered_the_names_the_file_is_to_share() {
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
            uppercase(NoteId::RecordNames, "row", "Row"),
            total(),
            near_in_file(B, "totl", "total"),
            not_in_file(B, "somethingElse", &["Row", "total"]),
        ],
    );
}

/// What to do about a declaration that can't be imported: call it, or import what can be.
#[test]
fn a_private_declaration_is_reached_by_the_name_its_to_have() {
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
            uppercase(NoteId::RecordNames, "row", "Row"),
            total(),
            error(F029::Database {
                name: "Total",
                right: "db.b.total",
            }),
        ],
    );
    let import_it = error(F045::Type { file: "db/b.lr" });
    assert_errors(
        &[
            ("db/b.lr", "record «row» { string id }\n"),
            (SERVER, "function void f() { log.info(db.b.«row») }\n"),
        ],
        &[uppercase(NoteId::RecordNames, "row", "Row"), import_it],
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
            lowercase(NoteId::ConstantNames, "MAX_SIZE", "maxSize"),
            lowercase(NoteId::ParameterNames, "Width", "width"),
            lowercase(NoteId::ConstantNames, "Count", "count"),
            unknown("cuont", Some("count")),
            unknown("widht", Some("width")),
            unknown("maxSzie", Some("maxSize")),
            unknown("totla", Some("total")),
        ],
    );
}

#[test]
fn a_misspelled_type_is_offered_the_name_the_type_is_to_have() {
    let no_type = |name: &str, near: &str| error(F034::Near { name, near });
    assert_errors(
        &[(
            A,
            concat!(
                "record «row» { string id }\n",
                "function void f<«item»>(«Rwo» r, «Itme» i) { }\n",
            ),
        )],
        &[
            uppercase(NoteId::RecordNames, "row", "Row"),
            uppercase(NoteId::TypeParameterNames, "item", "Item"),
            no_type("Rwo", "Row"),
            no_type("Itme", "Item"),
        ],
    );
}

#[test]
fn a_misspelled_name_in_a_where_clause_is_offered_the_name_the_type_parameter_is_to_have() {
    assert_errors(
        &[(
            A,
            concat!(
                "function void f<«item»>(List<item> l) where «Itme» is Comparable { }\n",
                "function void g<«t»>(List<t> l) where «U» is Comparable { }\n",
            ),
        )],
        &[
            uppercase(NoteId::TypeParameterNames, "item", "Item"),
            error(F038::Near {
                name: "Itme",
                near: "Item",
            }),
            uppercase(NoteId::TypeParameterNames, "t", "T"),
            error(F038::Unknown { name: "U" }),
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
        &[
            lowercase(NoteId::ConstantNames, "MAX_SIZE", "maxSize"),
            far(),
        ],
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
        &[
            lowercase(NoteId::ConstantNames, "MAX_SIZE", "maxSize"),
            far(),
        ],
    );
}
