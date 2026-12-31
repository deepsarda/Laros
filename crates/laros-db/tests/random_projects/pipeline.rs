//! Every front-end stage over one project in a database, each stage's output checked as it
//! comes: the trees, the diagnostics' places, and their printing. What it all gives is an
//! [`Observation`], to compare with another database's.

use laros_base::{FilePath, is_invisible_char};
use laros_db::{
    DbLocate, ItemId, LarosDb, LarosFile, diagnostics_in_project, file_items, infer, parse,
    placed_diagnostics, project_and_route_diagnostics, shown_diagnostics, shown_in_project,
    validate,
};
use laros_diagnostics::{
    CommandKind, Diagnostic, PlacedDiagnostic, Source, render_json, render_terminal,
};
use laros_syntax::SyntaxKind;
use laros_test_support::fuzz::Failure;

use crate::answers::{Answers, Comparing, Difference};
use crate::places::{check_anchors, check_placed};
use crate::syntax_errors::{check_in_file_list, check_in_placed_list, check_one_is_shown};

/// Everything a project's front end gives: what it works out, and what a person or a tool sees.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Observation {
    pub(crate) answers: Answers,
    /// Each Laros file's diagnostics, unplaced, in path order: those that aren't shown too, and those in it that are
    /// found over the whole app.
    pub(crate) diagnostics: Vec<(FilePath, Vec<Diagnostic>)>,
    /// All that are found over the whole app, like a link that leads nowhere.
    pub(crate) of_app: Vec<Diagnostic>,
    pub(crate) placed_check: Vec<PlacedDiagnostic>,
    pub(crate) placed_build: Vec<PlacedDiagnostic>,
    pub(crate) terminal: String,
    pub(crate) json: String,
}

impl Observation {
    /// The first part that differs between two observations of the same text.
    pub(crate) fn difference(&self, other: &Self) -> Option<Difference> {
        let answers = self
            .answers
            .difference(&other.answers, Comparing::Everything);
        answers.or_else(|| self.report_difference(other))
    }

    /// Whether the graph refuses what some code does where it stands: the E rows of the code table.
    pub(crate) fn has_an_error_of_the_graph(&self) -> bool {
        let mut found = self.diagnostics.iter().flat_map(|(_, errors)| errors);
        found.any(|error| error.code().as_str().starts_with('E'))
    }

    /// The first part of what's reported that differs.
    pub(crate) fn report_difference(&self, other: &Self) -> Option<Difference> {
        let what = if self.diagnostics != other.diagnostics || self.of_app != other.of_app {
            "the diagnostics (code, anchor or arguments)"
        } else if self.placed_check != other.placed_check || self.placed_build != other.placed_build
        {
            "the placed diagnostics"
        } else if self.terminal != other.terminal {
            "the terminal output"
        } else if self.json != other.json {
            "the --json output"
        } else {
            return None;
        };
        let detail = format!("\none:\n{}\nother:\n{}", self.terminal, other.terminal);
        Some(Difference { what, detail })
    }
}

/// One file of a project: its path, its text as the database reads it, and the bytes it's
/// set from, when they aren't UTF-8.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ProjectFile {
    pub(crate) path: FilePath,
    pub(crate) text: String,
    pub(crate) bytes: Option<Vec<u8>>,
}

/// The project of `files` in a fresh database, set in `order`.
pub(crate) fn database(files: &[ProjectFile], order: Order) -> LarosDb {
    let mut db = LarosDb::new();
    let mut set = |file: &ProjectFile| match &file.bytes {
        Some(bytes) => {
            db.set_file_bytes(file.path.clone(), bytes);
        }
        None => {
            db.set_file(file.path.clone(), file.text.as_str());
        }
    };
    match order {
        Order::Forward => files.iter().for_each(&mut set),
        Order::Backward => files.iter().rev().for_each(&mut set),
    }
    db
}

/// The order a project's files are set in a database.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Order {
    Forward,
    Backward,
}

/// Whether the file at `path` is Laros and has no syntax error, in its text or its structure.
pub(crate) fn is_clean(db: &LarosDb, path: &FilePath) -> bool {
    let file = db.laros_file(path);
    file.is_some_and(|file| validate(db, file).is_empty())
}

/// Runs every stage over the project `db` holds, whose files are `files`, checking each
/// stage's output, and returns what it gives.
pub(crate) fn observe(db: &LarosDb, files: &[ProjectFile]) -> Result<Observation, Failure> {
    let mut laros: Vec<(FilePath, LarosFile)> = files
        .iter()
        .filter_map(|file| Some((file.path.clone(), db.laros_file(&file.path)?)))
        .collect();
    laros.sort_by(|(a, _), (b, _)| a.cmp(b));

    let of_app = project_and_route_diagnostics(db).to_vec();
    check_anchors(db, files, &of_app)?;
    let mut diagnostics = Vec::new();
    let mut of_files: Vec<Diagnostic> = Vec::new();
    for (path, file) in &laros {
        let text = text_of(files, path);
        check_tree(db, *file, text)?;
        let mut list = diagnostics_in_project(db, *file);
        check_in_file_list(path, text, &list)?;
        check_anchors(db, files, &list)?;
        let of_app = of_app.iter();
        let in_here = of_app.filter(|error| error.anchor.file() == Some(path));
        list.extend(in_here.cloned());
        let shown = shown_diagnostics(db, *file);
        check_one_is_shown(path, &list, &shown)?;
        for item in file_items(db, *file).all_items() {
            let res = infer(db, ItemId::new(db, item.key.clone()));
            check_no_leaked_vars(path, &res)?;
        }
        diagnostics.push((path.clone(), list));
        of_files.extend(shown);
    }
    let unplaced = shown_in_project(db);
    check_files_are_in_project(db, &of_files, &unplaced)?;
    let placed_check = placed_diagnostics(db, CommandKind::Check);
    let placed_build = placed_diagnostics(db, CommandKind::Build);
    check_placed(db, files, &unplaced, &placed_check)?;
    check_placed(db, files, &unplaced, &placed_build)?;
    for (path, _) in &laros {
        let text = text_of(files, path);
        check_in_placed_list(path, text, "check", &placed_check)?;
        check_in_placed_list(path, text, "build", &placed_build)?;
    }
    let terminal = render_terminal(&placed_check) + &render_terminal(&placed_build);
    check_nothing_acts_on_the_terminal(&terminal)?;
    let json = render_json(&placed_check);
    Ok(Observation {
        answers: Answers::of(db, &laros),
        diagnostics,
        of_app,
        placed_check,
        placed_build,
        terminal,
        json,
    })
}

/// What's shown of each file is shown of the project too, or an error of the project stands on the same line: a line
/// shows one.
fn check_files_are_in_project(
    db: &LarosDb,
    of_files: &[Diagnostic],
    of_project: &[Diagnostic],
) -> Result<(), Failure> {
    let locate = DbLocate::new(db);
    let line = |error: &Diagnostic| (error.anchor.file().cloned(), locate.line(&error.anchor));
    let taken: Vec<_> = project_and_route_diagnostics(db).iter().map(line).collect();
    let is_there = |error: &&Diagnostic| of_project.contains(error) || taken.contains(&line(error));
    let Some(gone) = of_files.iter().find(|error| !is_there(error)) else {
        return Ok(());
    };
    Err(Failure::new(
        "an error of a file is one of the project",
        "the project doesn't show what its file shows",
        format!("{gone:?}"),
    ))
}

/// No character of a file reaches the terminal that could hide something, or act on what's around
/// it, but the two joiners that spelling needs (`docs/errors.md`, What an error looks like).
fn check_nothing_acts_on_the_terminal(terminal: &str) -> Result<(), Failure> {
    let acts = |ch: &char| is_invisible_char(*ch) && !matches!(ch, '\n' | '\u{200c}' | '\u{200d}');
    let Some(line) = terminal
        .lines()
        .find(|line| line.chars().any(|ch| acts(&ch)))
    else {
        return Ok(());
    };
    Err(Failure::new(
        "nothing in a file acts on the terminal",
        "an invisible character is printed as it is",
        format!("{line:?}"),
    ))
}

fn text_of<'f>(files: &'f [ProjectFile], path: &FilePath) -> &'f str {
    let file = files.iter().find(|file| file.path == *path);
    &file.expect("one of the project's files").text
}

/// No `Ty::Var` may ever escape `infer(item)` on any input (valid or malformed).
fn check_no_leaked_vars(
    path: &FilePath,
    res: &laros_types::InferenceResult,
) -> Result<(), Failure> {
    let check_ty = |where_at: &str, ty: &laros_types::Ty| -> Result<(), Failure> {
        if ty.contains_var() {
            return Err(Failure::new(
                "no leaked inference variable",
                format!("Ty::Var leaked in {where_at} of {path}"),
                format!("{ty:?}"),
            ));
        }
        Ok(())
    };
    for types in [&res.block, &res.signature] {
        for (_, ty) in types.expr_ty.iter() {
            check_ty("expr_ty", ty)?;
        }
        for (_, ty) in types.pat_ty.iter() {
            check_ty("pat_ty", ty)?;
        }
        for (_, ty) in types.local_ty.iter() {
            check_ty("local_ty", ty)?;
        }
        for inst in types.instantiations.values() {
            for ty in &inst.type_args {
                check_ty("instantiations", ty)?;
            }
        }
        for ty in types.tag_type_args.values().flatten() {
            check_ty("tag_type_args", ty)?;
        }
        for site in &types.plain_try_sites {
            check_ty("plain_try_sites", &site.value_ty)?;
        }
        for narrowing in types.narrowings.values() {
            for (_, nar) in narrowing.if_true.iter().chain(&narrowing.if_false) {
                check_ty("narrowings", &nar.ty)?;
            }
        }
        for (_, nar) in types.arm_narrowings.values().flatten() {
            check_ty("arm_narrowings", &nar.ty)?;
        }
    }
    Ok(())
}

/// The file's tree holds its text byte for byte, and no node but the root and an empty
/// element's `CONTENT` is empty.
fn check_tree(db: &LarosDb, file: LarosFile, text: &str) -> Result<(), Failure> {
    let root = parse(db, file).syntax();
    if root.text() != text {
        return Err(Failure::new(
            "lossless",
            "the tree's text isn't the file's",
            format!("tree text {:?}", root.text().to_string()),
        ));
    }
    for node in root.descendants().skip(1) {
        if node.text_range().is_empty() && node.kind() != SyntaxKind::CONTENT {
            return Err(Failure::new(
                "no empty node",
                format!("an empty {:?} node", node.kind()),
                format!("{:?} at {:?}", node.kind(), node.text_range()),
            ));
        }
    }
    Ok(())
}
