//! A browser builds the markup of every correct program as it's written (Language specification → Markup → Tags,
//! rule 9).

use std::path::Path;

use laros_db::{ItemId, LarosDb, file_items};
use laros_parse_back::misfits;

use crate::errors_left::{Code, Program, all_programs, side_by_side};
use crate::printed::project::{file_path, project_of};
use crate::printed::whole_files::{WholeFile, whole_files};

#[path = "../markup_as_written/shapes.rs"]
mod shapes;

/// What the document prints as an example of a mistake in the markup.
const MISTAKES: &[&str] =
    &["design.md/20. The parse-back check/components/count-table.component.lr 1"];

#[test]
fn no_correct_program_has_markup_that_a_browser_builds_another_way() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let document = laros_docs::design_doc_examples(&root).unwrap_or_else(|e| panic!("{e}"));
    let (printed, _) = whole_files(&document);
    let programs = all_programs(&printed);

    let found = side_by_side(&programs, |program| read(program, &printed));
    let pieces: usize = found.iter().map(|(pieces, _)| pieces).sum();
    let with_misfits = programs.iter().zip(&found);
    let with_misfits = with_misfits.filter(|(_, (_, misfits))| !misfits.is_empty());
    let with_misfits: Vec<_> = with_misfits
        .map(|(program, (_, misfits))| (program.name.as_str(), misfits))
        .collect();
    let names: Vec<&str> = with_misfits.iter().map(|(name, _)| *name).collect();
    assert_eq!(names, MISTAKES, "{with_misfits:#?}");
    // All of them together are no small sample.
    assert!(pieces > 3_000, "only {pieces} pieces of markup");
}

/// How many pieces of markup a program has, and the misfits among them.
fn read(program: &Program<'_>, printed: &[WholeFile<'_>]) -> (usize, Vec<String>) {
    let (db, paths) = match &program.code {
        Code::Project(files) => {
            let mut db = LarosDb::new();
            for (path, text) in files {
                db.set_file(file_path(path), text.as_str());
            }
            let paths = files.iter().map(|(path, _)| path.as_str());
            (db, paths.collect())
        }
        Code::Printed(whole) => (project_of(whole, printed), vec![whole.path]),
    };
    let (mut pieces, mut found) = (0, Vec::new());
    for file in paths
        .iter()
        .filter_map(|path| db.laros_file(&file_path(path)))
    {
        for item in file_items(&db, file).all_items() {
            for (shape, _) in shapes::shapes_of(&db, ItemId::new(&db, item.key.clone())) {
                pieces += shape.nodes.len();
                let misfits = misfits(&shape);
                found.extend(misfits.iter().map(|misfit| {
                    let nodes = misfit.nodes.iter().chain([&misfit.blamed]);
                    let nodes: Vec<_> = nodes.map(|&node| &shape.nodes[node].kind).collect();
                    format!("{:?}: {nodes:?}", misfit.kind)
                }));
            }
        }
    }
    (pieces, found)
}
