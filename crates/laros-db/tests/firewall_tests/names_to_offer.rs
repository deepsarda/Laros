//! What a file's names offer one that's found nowhere, "Did you mean …?", is made once for all its
//! bodies, and only for a body with such a name. So an edit to a body that changes none of the
//! file's names never makes it again, and a file with no unknown name never makes it at all
//! (Compiler → 10. The front end → Queries, and what an edit rebuilds; 12. Diagnostics → A nearest
//! name).

use laros_db::{LarosDb, front_end_diagnostics};
use laros_diagnostics::Code;

use crate::{
    Keys, Shown, executed_queries, forget_executed_queries, fp, nth_range, queries, shown,
};

const PATH: &str = "lib/a.lr";

/// The file's text: a function called `total`, and three whose bodies are `f`, `g` and `h`.
fn file(total: &str, [f, g, h]: [&str; 3]) -> String {
    format!(
        "function number {total}() {{ return 1 }}\nfunction void f() {{ {f} }}\nfunction void g() {{ {g} }}\nfunction void h() {{ {h} }}\n"
    )
}

/// The errors at each `totl` of `src`, which are offered `near`, in order.
fn unknown(src: &str, near: &[Option<&str>]) -> Vec<Shown> {
    let error = |(nth, near): (usize, &Option<&str>)| Shown {
        code: Code::F007,
        at: (String::from(PATH), Some(nth_range(src, "totl", nth))),
        text: Some(String::from("totl")),
        message: String::from("`totl` isn't declared"),
        fix: format!(
            "Check the spelling, or declare or import it.{}",
            near.map_or_else(String::new, |near| format!(" Did you mean `{near}`?"))
        ),
        edit: None,
    };
    near.iter().enumerate().map(error).collect()
}

/// What runs for the file, and for each item in it, when nothing has run yet.
const FIRST_OF_FILE: &[&str] = &[
    "file_at",
    "parse",
    "validate",
    "file_items_with_map",
    "file_items",
    "file_item_source_map",
    "file_kind",
    "file_scope_with_errors",
    "file_scope",
    "file_scope_errors",
    "front_end_diagnostics",
];
const FIRST_OF_ITEM: &[&str] = &[
    "lowered_body_pair",
    "body",
    "body_resolution",
    "lowered_signature_body_pair",
    "signature_body",
    "signature_resolution",
];

/// What runs when the file's text is another one of the same length, with the same items: it's read
/// again, and each item is lowered from it.
const READ_AGAIN: &[&str] = &["parse", "validate", "file_items_with_map"];
const LOWERED_AGAIN: &[&str] = &["lowered_body_pair", "lowered_signature_body_pair"];
/// And for an item whose body came out another one.
const RESOLVED_AGAIN: &[&str] = &["body", "body_resolution"];

const COLLECTED_AGAIN: &[&str] = &["front_end_diagnostics"];
const OFFERED: &[&str] = &["names_to_offer"];
/// A name that's found nowhere may be one that its own declaration's clauses give the body.
const ASKED: &[&str] = &["provided_names"];

type Ran<'a> = &'a [(&'a str, &'a [&'a str])];

/// The edits of one file, whose errors are read after each.
struct Edited(LarosDb);

impl Edited {
    fn new() -> Self {
        Self(LarosDb::with_event_logging())
    }

    /// Sets the file to `src`. Its errors are `errors`, and exactly `ran` runs for them.
    #[track_caller]
    fn assert_ran(&mut self, src: &str, errors: &[Shown], ran: &[Ran<'_>]) {
        let db = &mut self.0;
        forget_executed_queries(db);
        db.set_file(fp(PATH), src);
        let file = db.laros_file(&fp(PATH)).expect("a Laros file");
        let found = front_end_diagnostics(db, file);
        let keys = Keys::files(db, &[PATH]).items(db, PATH);
        assert_eq!(executed_queries(db, &keys), queries(&ran.concat()), "{src}");
        assert_eq!(shown(db, &found), errors, "{src}");
    }
}

/// Everything the file's errors need, before anything ran.
const ALL_NEW: Ran<'_> = &[
    (PATH, FIRST_OF_FILE),
    ("total", FIRST_OF_ITEM),
    ("f", FIRST_OF_ITEM),
    ("g", FIRST_OF_ITEM),
    ("h", FIRST_OF_ITEM),
];

/// Every item of the file lowered again.
const ALL_LOWERED: Ran<'_> = &[
    ("total", LOWERED_AGAIN),
    ("f", LOWERED_AGAIN),
    ("g", LOWERED_AGAIN),
    ("h", LOWERED_AGAIN),
];

const TOTAL: Option<&str> = Some("total");

#[test]
fn bodies_with_an_unknown_name_share_what_the_file_offers_and_no_body_edit_makes_it_again() {
    let mut edited = Edited::new();
    let src = file("total", ["log.info(totl)", "log.info(1)", "log.info(totl)"]);
    edited.assert_ran(
        &src,
        &unknown(&src, &[TOTAL, TOTAL]),
        &[ALL_NEW, &[(PATH, OFFERED), ("f", ASKED), ("h", ASKED)]],
    );

    // A body with no unknown name.
    let src = file("total", ["log.info(totl)", "log.info(2)", "log.info(totl)"]);
    let errors = unknown(&src, &[TOTAL, TOTAL]);
    let read: Ran<'_> = &[(PATH, READ_AGAIN), (PATH, COLLECTED_AGAIN)];
    edited.assert_ran(
        &src,
        &errors,
        &[read, ALL_LOWERED, &[("g", RESOLVED_AGAIN)]],
    );

    // A body with one, which is looked for again among the names that are there already.
    let src = file("total", ["log.warn(totl)", "log.info(2)", "log.info(totl)"]);
    let errors = unknown(&src, &[TOTAL, TOTAL]);
    edited.assert_ran(
        &src,
        &errors,
        &[read, ALL_LOWERED, &[("f", RESOLVED_AGAIN)]],
    );

    // A name that a body declares is offered in it, and isn't one of the file's. The last item is
    // longer now, so where the items stand has changed as well.
    let src = file(
        "total",
        [
            "log.warn(totl)",
            "log.info(2)",
            "number tota = 1; log.info(totl)",
        ],
    );
    let errors = unknown(&src, &[TOTAL, Some("tota")]);
    let moved: Ran<'_> = &[(PATH, &["file_items", "file_item_source_map"])];
    edited.assert_ran(
        &src,
        &errors,
        &[read, moved, ALL_LOWERED, &[("h", RESOLVED_AGAIN)]],
    );
}

/// `tonal` is two edits from `totl`, which takes names within one.
#[test]
fn what_a_file_offers_is_made_again_once_when_one_of_its_names_changes() {
    let mut edited = Edited::new();
    let bodies = ["log.info(totl)", "log.info(1)", "log.info(totl)"];
    let src = file("total", bodies);
    edited.assert_ran(
        &src,
        &unknown(&src, &[TOTAL, TOTAL]),
        &[ALL_NEW, &[(PATH, OFFERED), ("f", ASKED), ("h", ASKED)]],
    );
    let src = file("tonal", bodies);
    edited.assert_ran(
        &src,
        &unknown(&src, &[None, None]),
        &[RENAMED, &[(PATH, OFFERED)]],
    );
}

/// What runs when `total` becomes `tonal`: the new item's own queries, and whatever is looked up in
/// the file's scope.
const RENAMED: Ran<'_> = &[
    (PATH, READ_AGAIN),
    (
        PATH,
        &[
            "file_items",
            "file_item_source_map",
            "file_scope_with_errors",
            "file_scope",
            "file_scope_errors",
        ],
    ),
    (PATH, COLLECTED_AGAIN),
    ("tonal", FIRST_OF_ITEM),
    ("f", LOWERED_AGAIN),
    ("f", &["body_resolution", "signature_resolution"]),
    ("g", LOWERED_AGAIN),
    ("g", &["body_resolution", "signature_resolution"]),
    ("h", LOWERED_AGAIN),
    ("h", &["body_resolution", "signature_resolution"]),
];

/// Neither at first, nor after an edit that changes the file's names. `Done` may be a case, which
/// type checking looks for, and `s.nope` is a member: neither is a name that's found nowhere.
#[test]
fn a_file_with_no_unknown_name_never_makes_what_it_offers() {
    let mut edited = Edited::new();
    let bodies = [
        "log.info(Done)",
        "string s = \"\"; log.info(s.nope)",
        "g(a: 1)",
    ];
    edited.assert_ran(&file("total", bodies), &[], &[ALL_NEW]);
    edited.assert_ran(&file("tonal", bodies), &[], &[RENAMED]);
}

/// Once the last unknown name is gone, nobody asks any more, whatever becomes of the file's names.
#[test]
fn a_file_whose_unknown_names_are_corrected_makes_what_it_offers_no_more() {
    let mut edited = Edited::new();
    let unknown_name = file("total", ["log.info(totl)", "log.info(1)", "log.info(1)"]);
    edited.assert_ran(
        &unknown_name,
        &unknown(&unknown_name, &[TOTAL]),
        &[ALL_NEW, &[(PATH, OFFERED), ("f", ASKED)]],
    );
    let bodies = ["log.info(1234)", "log.info(1)", "log.info(1)"];
    edited.assert_ran(
        &file("total", bodies),
        &[],
        &[
            &[(PATH, READ_AGAIN), (PATH, COLLECTED_AGAIN)],
            ALL_LOWERED,
            &[("f", RESOLVED_AGAIN)],
        ],
    );
    edited.assert_ran(&file("tonal", bodies), &[], &[RENAMED]);
}
