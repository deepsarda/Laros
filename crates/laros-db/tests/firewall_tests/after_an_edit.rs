//! What one edit of a small project checks again: each query of type checking, or of the check of the markup, that runs,
//! which `infer` or `markup_shape` comes out equal, and what's said then.
//!
//! The rows leave out the queries of the front end, whose own tests are beside these. Any other counts, so a query that
//! starts to run for nothing fails the row, one that's new too. Those of the markup have rows of their own.

use std::collections::BTreeMap;
use std::sync::Arc;

use laros_db::{
    ItemId, LarosDb, decl_checks, file_items, fit_checks, front_end_diagnostics, infer,
    markup_shape, match_report, parse_back,
};
use laros_diagnostics::{Diagnostic, Message};
use laros_parse_back::MarkupShape;
use laros_types::InferenceResult;

use crate::{
    CONFIG, Keys, Shown, executed_queries, forget_executed_queries, fp, name_of, nth_range,
    queries, shown,
};

/// The files of a project, each with its path: Laros files, and the saved types of its packages.
pub(crate) type Files = [(&'static str, &'static str)];

/// Some queries, each beside what they run for: a declaration, `type:` and a type, or nothing for a query of the whole
/// project.
pub(crate) type Runs = Vec<(&'static str, &'static [&'static str])>;

/// An error: its file, some text there with the place that it's about marked, as in `return «who.name»`, and what it
/// says.
pub(crate) type Said = (&'static str, &'static str, Message);

/// The queries that read a file, its names and its bodies, and find what each name stands for.
const FRONT_END: &[&str] = &[
    "body",
    "body_kinds",
    "body_resolution",
    "content_files",
    "destination_names",
    "env_names",
    "file_at",
    "file_exports",
    "file_item_source_map",
    "file_items",
    "file_items_with_map",
    "file_kind",
    "file_scope",
    "file_scope_errors",
    "file_scope_with_errors",
    "files_in",
    "item",
    "lowered_body_pair",
    "lowered_signature_body_pair",
    "names_to_offer",
    "parse",
    "project_modules",
    "signature_body",
    "signature_resolution",
    "validate",
];

/// The queries that ask whether a browser builds the markup as it's written.
const OF_MARKUP: &[&str] = &[
    "fit_checks",
    "markup_shape",
    "misfits",
    "parse_back",
    "unfit_in",
    "written_markup",
];

/// What the rows of a test count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Counted {
    Types,
    Markup,
}

impl Counted {
    fn holds(self, query: &str) -> bool {
        let of_markup = OF_MARKUP.contains(&query);
        match self {
            Self::Types => !of_markup && !FRONT_END.contains(&query),
            Self::Markup => of_markup,
        }
    }
}

/// What runs for the body of a declaration that's checked again.
pub(crate) const CHECKED: &[&str] = &["infer", "match_report"];

/// What runs for a declaration that's new.
pub(crate) const NEW: &[&str] = &[
    "signature",
    "type_decl",
    "decl_checks",
    "infer",
    "match_report",
];

/// What runs for a type whose members changed. Its `signature` comes out equal.
pub(crate) const MEMBERS: &[&str] = &["signature", "type_decl", "decl_checks"];

/// What runs for a declaration whose markup is another one for a browser's parser. While nothing in it is wrong,
/// `parse_back` has nothing to say again.
pub(crate) const OTHER_MARKUP: &[&str] =
    &["written_markup", "markup_shape", "misfits", "fit_checks"];

/// What runs for one that's new.
pub(crate) const NEW_MARKUP: &[&str] = &[
    "written_markup",
    "markup_shape",
    "misfits",
    "parse_back",
    "fit_checks",
];

/// One text of one file, written in another way. A path that the project doesn't have is a new file, and `from` is
/// empty then.
pub(crate) struct Edit {
    pub path: &'static str,
    pub from: &'static str,
    pub to: &'static str,
    pub runs: Runs,
    /// Each declaration whose `infer` runs again and gives the same, or `markup_shape` in a row about markup.
    pub equal: &'static [&'static str],
    pub says: Vec<Said>,
}

/// What the checks find in every declaration of a project. The errors are given as they're found: to show one asks
/// for its place, which runs more queries.
#[derive(Default)]
struct Checked {
    errors: Vec<Diagnostic>,
    bodies: BTreeMap<String, Arc<InferenceResult>>,
    /// The markup of each declaration's block, and of its signature.
    shapes: BTreeMap<String, [Arc<MarkupShape>; 2]>,
}

fn check(db: &LarosDb, paths: &[&str]) -> Checked {
    let mut checked = Checked::default();
    for path in paths {
        let Some(file) = db.laros_file(&fp(path)) else {
            continue;
        };
        for item in file_items(db, file).all_items() {
            let id = ItemId::new(db, item.key.clone());
            let of_body = infer(db, id);
            let errors = &mut checked.errors;
            errors.extend(decl_checks(db, id).iter().cloned());
            errors.extend(of_body.diagnostics.iter().cloned());
            errors.extend(match_report(db, id).diagnostics.iter().cloned());
            errors.extend(parse_back(db, id).iter().cloned());
            errors.extend(fit_checks(db, id).iter().cloned());
            checked.bodies.insert(name_of(&item.key), of_body);
            let shape = markup_shape(db, id);
            let shapes = [shape.block, shape.signature];
            checked.shapes.insert(name_of(&item.key), shapes);
        }
    }
    checked
}

/// `said` as a reader of the project sees it.
fn as_shown(db: &LarosDb, said: &[Said]) -> Vec<Shown> {
    let shown = |(path, marked, message): &Said| {
        let (before, rest) = marked.split_once('«').expect("a marked place");
        let (text, behind) = rest.split_once('»').expect("the end of the marked place");
        let file = db.source_file(&fp(path)).expect("a file");
        let whole = nth_range(&file.text(db), &format!("{before}{text}{behind}"), 0);
        let place = whole.start + before.len() as u32..whole.end - behind.len() as u32;
        Shown {
            at: (String::from(*path), Some(place)),
            text: Some(String::from(text)),
            ..Shown::saying(message.clone())
        }
    };
    said.iter().map(shown).collect()
}

/// A project after an edit, with what the checks found before it and after, and all that ran for that.
struct Edited {
    db: LarosDb,
    was: Checked,
    is: Checked,
    ran: Vec<(String, String)>,
}

/// Writes `to` for `from` in the file `path` of the project `files`, where `before` is said already.
fn edited(files: &Files, before: &[Said], path: &str, from: &str, to: &str) -> Edited {
    let mut db = LarosDb::with_event_logging();
    for (path, source) in files {
        db.set_file(fp(path), *source);
    }
    let mut paths: Vec<&str> = files.iter().map(|(path, _)| *path).collect();
    let was = check(&db, &paths);
    let laros = paths.iter().filter_map(|path| db.laros_file(&fp(path)));
    let of_front_end: Vec<Diagnostic> = laros
        .flat_map(|file| front_end_diagnostics(&db, file).to_vec())
        .collect();
    let mut found = shown(&db, &of_front_end);
    for error in &mut found {
        // Its quick fix is no part of a row.
        error.edit = None;
    }
    found.extend(shown(&db, &was.errors));
    assert_eq!(found, as_shown(&db, before));
    forget_executed_queries(&db);

    let edited = if let Some((_, source)) = files.iter().find(|file| file.0 == path) {
        assert_eq!(source.matches(from).count(), 1, "`{from}`");
        source.replace(from, to)
    } else {
        paths.push(path);
        String::from(to)
    };
    db.set_file(fp(path), edited);
    let is = check(&db, &paths);

    // Named after the edit, which may have brought a declaration. The check ran all that this asks for.
    let keys = Keys::files(&db, &paths).path(&db, CONFIG).folder(&db, "db");
    let laros = paths
        .iter()
        .filter(|path| db.laros_file(&fp(path)).is_some());
    let keys = laros.fold(keys, |keys, path| keys.items(&db, path));
    let ran = executed_queries(&db, &keys);
    Edited { db, was, is, ran }
}

/// Each declaration that's looked up in its file's list again once `to` stands for `from` in the file `path`.
pub(crate) fn looked_up_again(files: &Files, path: &str, from: &str, to: &str) -> Vec<String> {
    let ran = edited(files, &[], path, from, to).ran;
    let of_one = ran.into_iter().filter(|(query, _)| query == "item");
    of_one.map(|(_, name)| name).collect()
}

/// The declarations of `now` for which `query` ran and gave the same as in `was`.
fn equal_again<'n, T: PartialEq>(
    query: &str,
    ran: &[(String, String)],
    was: &BTreeMap<String, T>,
    now: &'n BTreeMap<String, T>,
) -> Vec<&'n str> {
    let ran_for = |name: &str| ran.iter().any(|(ran, key)| ran == query && key == name);
    let equal = now.iter().filter(|(name, of)| was.get(*name) == Some(of));
    let names = equal.map(|(name, _)| name.as_str());
    names.filter(|name| ran_for(name)).collect()
}

/// What's different from what `edit` should run and say, in the project `files`, where `before` is said already.
fn difference(files: &Files, before: &[Said], edit: &Edit, counted: Counted) -> Option<String> {
    let Edited {
        db,
        was,
        is,
        mut ran,
    } = edited(files, before, edit.path, edit.from, edit.to);
    ran.retain(|(query, _)| counted.holds(query));
    for (query, key) in &mut ran {
        // Its key is a declaration together with an element, and a test can't ask for the id of the two.
        if query == "unfit_in" {
            key.clear();
        }
    }
    ran.sort();
    let equal = match counted {
        Counted::Types => equal_again("infer", &ran, &was.bodies, &is.bodies),
        Counted::Markup => equal_again("markup_shape", &ran, &was.shapes, &is.shapes),
    };

    let expected = queries(&edit.runs);
    let (found, says) = (shown(&db, &is.errors), as_shown(&db, &edit.says));
    (ran != expected || equal != edit.equal || found != says).then(|| {
        let only = |some: &[(String, String)], others: &[(String, String)]| -> String {
            let mut others = others.to_vec();
            let is_new = |it: &&(String, String)| {
                let at = others.iter().position(|other| other == *it);
                at.map(|at| others.swap_remove(at)).is_none()
            };
            let some = some.iter().filter(is_new);
            some.map(|(query, key)| format!("    {key}: {query}\n"))
                .collect()
        };
        format!(
            "`{}` to `{}`\n  runs, and shouldn't:\n{}  doesn't run, and should:\n{}  equal are {equal:?}, not {:?}\n  says {found:#?}\n  and not {says:#?}",
            edit.from,
            edit.to,
            only(&ran, &expected),
            only(&expected, &ran),
            edit.equal,
        )
    })
}

/// Makes each of `edits` on its own, in the project `files`, which has no error before it, and counts the queries of
/// type checking.
#[track_caller]
pub(crate) fn assert_edits(files: &Files, edits: &[Edit]) {
    assert_edits_after(files, &[], edits);
}

/// The same for a project with the errors `before`.
#[track_caller]
pub(crate) fn assert_edits_after(files: &Files, before: &[Said], edits: &[Edit]) {
    assert_all(files, before, edits, Counted::Types);
}

/// The same, counting the queries that check the markup. What `unfit_in` runs for stands nowhere, only how often.
#[track_caller]
pub(crate) fn assert_edits_of_markup(files: &Files, before: &[Said], edits: &[Edit]) {
    assert_all(files, before, edits, Counted::Markup);
}

#[track_caller]
fn assert_all(files: &Files, before: &[Said], edits: &[Edit], counted: Counted) {
    let wrong: Vec<String> = edits
        .iter()
        .filter_map(|edit| difference(files, before, edit, counted))
        .collect();
    let (count, wrong_ones) = (edits.len(), wrong.len());
    assert!(
        wrong.is_empty(),
        "{wrong_ones} of {count} edits are wrong:\n\n{}",
        wrong.join("\n\n")
    );
}
