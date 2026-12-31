//! The answers that the design prints. Each file of `answers/` holds some, as the graph has to print them. They're
//! written from the design's text, never from what the compiler prints.
//!
//! ```text
//! What the file holds, and where the design prints it.
//!
//! === todos: Todos
//! A line for the reader.
//! --- routes/(app)/todos/page.lr
//! page Todos() { … }
//! --- errors
//! N001 routes/(app)/todos/page.lr:11
//! --- answer
//! no error of the graph
//! ```
//!
//! - **`===`** starts a block: the app of `apps/`, then what's asked about.
//! - **`--- <a path>`** is a file that stands in place of the app's own.
//! - **`--- errors`** has the errors that the compiler finds in that program. If it isn't there, there are none.
//! - **`--- answer`** is what the graph prints. How many spaces stand between two words doesn't matter.

use std::fs;
use std::path::{Path, PathBuf};

use laros_base::ItemKind;
use laros_db::graph::body::printed_graph;
use laros_db::{Db, ItemId, LarosDb, file_items};
use laros_test_support::files_below;

use crate::apps::{app, errors_of};

/// Prints what a block asks about, of the project.
type Print = fn(&LarosDb, &str) -> String;

/// An answer of `docs/graph-plan.md`: its name there, its file, the one block of it that it's in (or all of them), and
/// what prints it, once the compiler can.
type Answer = (
    &'static str,
    &'static str,
    Option<&'static str>,
    Option<Print>,
);

const SUMMARIES: &str = "summaries_of_the_product_page";

const ANSWERS: [Answer; 18] = [
    ("P1", SUMMARIES, Some("getMyCart"), None),
    ("P2", "body_graph_of_the_cart_badge", None, Some(body_graph)),
    ("P3", SUMMARIES, Some("getProduct"), None),
    ("P4", "a_read_through_a_database_function", None, None),
    ("P5", "a_callback_that_filter_calls", None, None),
    ("P6", "functions_that_call_each_other", None, None),
    ("P7", SUMMARIES, None, None),
    ("P8", "keys_of_the_product_page", None, None),
    ("P9", "what_the_bodies_of_the_product_page_do", None, None),
    (
        "P10",
        "an_effect_that_changes_state_through_a_function",
        None,
        None,
    ),
    ("P11", "key_of_the_cart_badge_on_its_route", None, None),
    ("P12", "what_is_left_with_nobody_signed_in", None, None),
    ("P13", "product_page_with_nobody_signed_in", None, None),
    ("P14", "reads_of_the_product_page", None, None),
    ("P15", "keys_of_the_parts_of_the_product_page", None, None),
    ("P16", "route_graph_of_the_product_page", None, None),
    ("P17", "a_record_built_from_two_reads", None, None),
    ("P18", "an_await_that_waits_for_the_browser", None, None),
];

fn body_graph(db: &LarosDb, name: &str) -> String {
    let files = db.file_list().files(db);
    let mut files = files.iter().filter_map(|file| file.laros(db));
    let key = files.find_map(|file| {
        let items = file_items(db, file);
        // A tag may have the name of a page, and has no body.
        let mut named = items
            .all_items()
            .filter(|item| item.name.as_str() == name && item.key.kind != ItemKind::Tag);
        named.next().map(|item| item.key.clone())
    });
    let key = key.unwrap_or_else(|| panic!("there's no {name}"));
    printed_graph(db, ItemId::new(db, key))
}

/// One block of a file of `answers/`.
#[derive(Debug, Default, PartialEq)]
struct Block {
    app: String,
    asked: String,
    instead: Vec<(String, String)>,
    errors: Vec<String>,
    answer: String,
}

fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/graph/answers")
}

fn blocks_of(file: &str) -> Vec<Block> {
    let path = folder().join(file).with_extension("txt");
    let text = fs::read_to_string(&path).unwrap_or_else(|error| panic!("{file}: {error}"));
    read(&text)
}

/// The blocks of a file with this text.
fn read(text: &str) -> Vec<Block> {
    let blocks = text.split("\n=== ").skip(1);
    let blocks = blocks.map(|block| {
        let mut parts = block.split("\n--- ");
        let head = parts.next().and_then(|head| head.lines().next());
        let (app, asked) = head.and_then(|head| head.split_once(": ")).expect(block);
        let mut read = Block {
            app: app.to_owned(),
            asked: asked.to_owned(),
            ..Block::default()
        };
        for part in parts {
            let (name, text) = part.split_once('\n').expect(part);
            match name {
                "errors" => read.errors = text.lines().map(str::to_owned).collect(),
                "answer" => text.trim_end().clone_into(&mut read.answer),
                path => read.instead.push((path.to_owned(), format!("{text}\n"))),
            }
        }
        assert!(!read.answer.is_empty(), "no answer: {block}");
        read
    });
    blocks.collect()
}

/// Whether the compiler prints the answer `name`. If it doesn't, what's wrong. `None` for one that isn't written yet.
pub(crate) fn outcome(name: &str) -> Option<Result<(), String>> {
    let &(_, file, only, print) = ANSWERS.iter().find(|answer| answer.0 == name)?;
    let Some(print) = print else {
        return Some(Err(String::from("the compiler doesn't print it yet")));
    };
    let mut blocks = blocks_of(file);
    blocks.retain(|block| only.is_none_or(|only| only == block.asked));
    assert!(!blocks.is_empty(), "{file}: there's no {only:?}");
    let wrong = blocks.iter().find_map(|block| {
        let printed = print(&app(&block.app, &block.instead), &block.asked);
        let is_right = with_single_spaces(&printed) == with_single_spaces(&block.answer);
        let Block { asked, answer, .. } = block;
        (!is_right).then(|| format!("{asked}, wanted:\n{answer}\nprinted:\n{printed}"))
    });
    Some(wrong.map_or(Ok(()), Err))
}

/// The columns of a print are as wide as their longest entry.
fn with_single_spaces(text: &str) -> Vec<Vec<&str>> {
    text.lines()
        .map(|line| line.split_whitespace().collect())
        .collect()
}

#[test]
fn each_file_of_answers_belongs_to_an_answer_of_the_plan() {
    let files = files_below(&folder()).into_iter();
    let files: Vec<String> = files.map(|(path, _)| path.replace(".txt", "")).collect();
    let mut named: Vec<&str> = ANSWERS.iter().map(|answer| answer.1).collect();
    named.sort_unstable();
    named.dedup();
    assert_eq!(files, named);
}

#[test]
fn the_programs_of_the_answers_have_just_the_errors_that_stand_there() {
    let files: Vec<&str> = ANSWERS.iter().map(|answer| answer.1).collect();
    for file in files {
        for block in blocks_of(file)
            .iter()
            .filter(|block| !block.instead.is_empty())
        {
            let errors = errors_of(&app(&block.app, &block.instead));
            assert_eq!(errors, block.errors, "{file}: {}", block.asked);
        }
    }
}

#[test]
fn a_block_has_the_files_the_errors_and_the_answer_below_its_title() {
    let text = "What it holds.\n\n=== todos: Todos\nA note.\n--- lib/a.lr\nnumber A = 1\n\nnumber B = 2\n\
                --- errors\nT001 lib/a.lr:1\n--- answer\nkey  none\n\n=== lists: walk\n--- answer\nkey  Clock\n";
    let first = Block {
        app: "todos".to_owned(),
        asked: "Todos".to_owned(),
        instead: vec![(
            "lib/a.lr".to_owned(),
            "number A = 1\n\nnumber B = 2\n".to_owned(),
        )],
        errors: vec!["T001 lib/a.lr:1".to_owned()],
        answer: "key  none".to_owned(),
    };
    let second = Block {
        app: "lists".to_owned(),
        asked: "walk".to_owned(),
        answer: "key  Clock".to_owned(),
        ..Block::default()
    };
    assert_eq!(read(text), [first, second]);
}
