//! Every error that the compiler still gives for correct programs, the ones of the types too, held against
//! the list `errors_left.txt`. It only gets shorter: the test fails at an error that isn't on it, and at a
//! line that says more than there are. `LAROS_UPDATE_RECORDS=1` takes off what's gone.
//!
//! What's `Unknown` has no error, so [`imports_without_types`] lists what the programs import and the
//! compiler knows no types of.
//!
//! The programs are all those of this folder, the correct ones of `laros-test-support` (what the errors of
//! wrong programs tell to write, and what only looks wrong), and the whole files of `docs/design.md`.

mod imports_without_types;
mod list;

use std::collections::BTreeSet;
use std::io::{self, Write};
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use laros_db::{
    DbLocate, ItemId, LarosDb, LarosFile, diagnostics_in_project, file_diagnostics, file_items,
    front_end_diagnostics, infer, parse, project_and_route_diagnostics, suppress_allowed,
};
use laros_diagnostics::{CommandKind, Diagnostic, PlacedDiagnostic, place_all};
use laros_test_support::programs::{Project, mistakes, words};
use laros_test_support::threads_to_start;

use crate::printed::project::{file_path, project_of};
use crate::printed::whole_files::{WholeFile, marked_lines, whole_files};
use crate::{markup_and_top_level, names_and_statements, values_and_calls, whole_apps};

/// A correct program, and what the list calls it.
pub(crate) struct Program<'d> {
    pub(crate) name: String,
    pub(crate) code: Code<'d>,
}

pub(crate) enum Code<'d> {
    /// A project's files, each a path and its text.
    Project(Vec<(String, String)>),
    /// A file that the document prints. The files around it are programs of their own.
    Printed(&'d WholeFile<'d>),
}

#[test]
fn correct_programs_have_no_errors_but_those_on_the_list() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let document = laros_docs::design_doc_examples(&root).unwrap_or_else(|e| panic!("{e}"));
    let (printed, _) = whole_files(&document);

    let programs = all_programs(&printed);
    let found = side_by_side(&programs, |program| found_in(program, &printed));
    let (errors, imports): (Vec<_>, Vec<_>) = found.into_iter().unzip();
    let imports: BTreeSet<String> = imports.into_iter().flatten().collect();
    imports_without_types::assert_on_the_list(&imports);
    let names = programs.iter().map(|program| program.name.clone());
    let left = list::assert_on_the_list(names.zip(errors).collect());
    // Written to the stream itself, since the test harness hides what a passing test prints.
    let programs = programs.len();
    writeln!(
        io::stderr(),
        "{left} errors left in {programs} correct programs, and {} imports without types",
        imports.len()
    )
    .expect("stderr");
}

/// Every correct program. `printed` are the document's files.
pub(crate) fn all_programs<'d>(printed: &'d [WholeFile<'d>]) -> Vec<Program<'d>> {
    let mut programs = programs_of_this_folder();
    programs.extend(programs_beside_wrong_ones());
    programs.extend(printed.iter().map(|file| Program {
        name: format!("design.md/{}/{} {}", file.under(), file.path, file.nth + 1),
        code: Code::Printed(file),
    }));
    programs
}

fn programs_of_this_folder() -> Vec<Program<'static>> {
    let mut programs = Vec::new();
    let mut add = |name: String, files| {
        let code = Code::Project(files);
        programs.push(Program { name, code });
    };
    for (app, files) in whole_apps::apps() {
        add(format!("apps/{app}"), files);
    }
    let modules = [
        ("markup_and_top_level", markup_and_top_level::PROGRAMS),
        ("names_and_statements", names_and_statements::PROGRAMS),
        ("values_and_calls", values_and_calls::PROGRAMS),
    ];
    for (module, of_module) in modules {
        for (name, files) in of_module {
            let files = files.iter();
            let files = files.map(|&(path, text)| (path.to_owned(), text.to_owned()));
            add(format!("{module}/{name}"), files.collect());
        }
    }
    for (code, file) in markup_and_top_level::functions_named_like_operators() {
        let path = markup_and_top_level::IN_A_COMPONENT.to_owned();
        add(format!("markup_and_top_level/{code}"), vec![(path, file)]);
    }
    programs
}

/// The correct programs that stand beside the wrong ones of `laros-test-support`.
fn programs_beside_wrong_ones() -> Vec<Program<'static>> {
    let mut programs = Vec::new();
    let mut add = |name: String, projects: Vec<Project>| {
        programs.extend(projects.into_iter().map(|project| Program {
            name: name.clone(),
            code: Code::Project(project.files),
        }));
    };
    for word in words() {
        let name = word.key();
        add(format!("words/{name}/corrected"), word.corrected);
        add(format!("words/{name}/lookalike"), word.lookalikes);
    }
    for mistake in mistakes() {
        let name = mistake.title;
        add(format!("mistakes/{name}/corrected"), mistake.corrected);
        add(format!("mistakes/{name}/lookalike"), mistake.lookalikes);
    }
    programs
}

/// Every error of `program`, all of a line and not only the first, and its imports without types.
/// `printed` are the document's files.
fn found_in(
    program: &Program<'_>,
    printed: &[WholeFile<'_>],
) -> (Vec<PlacedDiagnostic>, BTreeSet<String>) {
    let mut imports = BTreeSet::new();
    let errors = match &program.code {
        Code::Project(files) => {
            let mut db = LarosDb::new();
            for (path, text) in files {
                db.set_file(file_path(path), text.as_str());
            }
            let mut errors = project_and_route_diagnostics(&db).to_vec();
            for (path, _) in files {
                if let Some(file) = db.laros_file(&file_path(path)) {
                    errors.extend(diagnostics_in_project(&db, file));
                    errors.extend(errors_inside_bodies(&db, file));
                    imports.extend(imports_without_types::of_file(&db, file, &program.name));
                }
            }
            placed(&db, errors)
        }
        Code::Printed(whole) => {
            let db = project_of(whole, printed);
            let file = db.laros_file(&file_path(whole.path));
            let file = file.expect("a `.lr` file is Laros source");
            // The test `doc_examples` holds the front end's errors against the names that examples leave
            // out, and `laros-syntax` checks the syntax.
            let of_front_end = front_end_diagnostics(&db, file);
            let mut errors = file_diagnostics(&db, file).to_vec();
            errors.retain(|error| !of_front_end.contains(error));
            errors.extend(errors_inside_bodies(&db, file));
            imports.extend(imports_without_types::of_file(&db, file, &program.name));

            let marked = marked_lines(&parse(&db, file).syntax(), &whole.example.code);
            let is_marked = |error: &PlacedDiagnostic| {
                let line = error.range.map(|range| range.line);
                marked
                    .iter()
                    .any(|&marked| line == u32::try_from(marked).ok())
            };
            let mut errors = placed(&db, errors);
            errors.retain(|error| !is_marked(error));
            errors
        }
    };
    (errors, imports)
}

/// The errors that `infer` finds. Once the compiler shows them with the others, they'd count twice here,
/// and this goes.
fn errors_inside_bodies(db: &LarosDb, file: LarosFile) -> Vec<Diagnostic> {
    let items = file_items(db, file);
    let items = items.all_items();
    let errors = items.map(|item| infer(db, ItemId::new(db, item.key.clone())));
    errors
        .flat_map(|inferred| inferred.diagnostics.clone())
        .collect()
}

fn placed(db: &LarosDb, mut errors: Vec<Diagnostic>) -> Vec<PlacedDiagnostic> {
    suppress_allowed(db, &mut errors);
    place_all(&errors, &DbLocate::new(db), CommandKind::Check)
}

/// What `work` gives for each of `programs`, in their order, with a few of them at a time.
pub(crate) fn side_by_side<T: Send>(
    programs: &[Program<'_>],
    work: impl Fn(&Program<'_>) -> T + Sync,
) -> Vec<T> {
    let next = AtomicUsize::new(0);
    let done = Mutex::new(Vec::with_capacity(programs.len()));
    let processors = thread::available_parallelism().map_or(2, usize::from);
    thread::scope(|scope| {
        for _ in 0..threads_to_start(processors) {
            scope.spawn(|| {
                loop {
                    let at = next.fetch_add(1, Ordering::Relaxed);
                    let Some(program) = programs.get(at) else {
                        break;
                    };
                    let result = work(program);
                    done.lock().expect("no panic").push((at, result));
                }
            });
        }
    });
    let mut done = done.into_inner().expect("no panic");
    done.sort_by_key(|(at, _)| *at);
    done.into_iter().map(|(_, result)| result).collect()
}
