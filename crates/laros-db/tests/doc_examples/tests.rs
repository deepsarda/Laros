//! Tests of the check itself, on documents of their own: what it finds in one, so that a pass of
//! the document's examples means what it says.

use laros_diagnostics::Code;
use laros_docs::{ExtractionResult, extract_from_markdown};
use laros_test_support::programs::blocks_of;

use crate::check::{LeftOut, check_all};
use crate::left_out::LEFT_OUT;
use crate::marks::check_marks;
use crate::project::NOT_PRINTED;
use crate::whole_files::{Counts, path_of, whole_files};

fn extracted(markdown: &str) -> ExtractionResult {
    extract_from_markdown(markdown, &[]).expect("valid markdown")
}

/// What the check says of `markdown`: its summary, or its report, printed.
fn checked(markdown: &str, list: &[LeftOut]) -> Result<String, String> {
    check_all(&extracted(markdown), list).map(|summary| summary.to_string())
}

/// The document whose lines a failure names.
const DOC: &str = "docs/design.md";

#[test]
fn a_path_is_the_first_word_of_the_first_lines_comment() {
    for (code, path) in [
        (
            "<!-- routes/page.lr -->\npage P() { }",
            Some("routes/page.lr"),
        ),
        ("\n  <!-- a.lr: Cart is the app's -->\n", Some("a.lr")),
        (
            "<!-- app.config.lr, in its block -->",
            Some("app.config.lr"),
        ),
        ("<!--a.server.lr-->", None),
        ("<!-- the file a.lr -->", None),
        ("<!-- bindings/db.ts -->", None),
        ("record A { }\n<!-- a.lr -->", None),
        ("", None),
    ] {
        assert_eq!(path_of(code), path, "{code}");
    }
}

/// A copy of a part, a feature that ships later, a fragment and a file with no path: each is
/// counted, and none is looked up.
#[test]
fn every_example_is_counted_once_and_only_a_file_with_a_path_is_looked_up() {
    let extracted = extracted(concat!(
        "# A\n",
        "```\n<!-- a.lr -->\nrecord A { ... }\n```\n",
        "```\n<!-- a.lr, an excerpt: A -->\nrecord A { ... }\n```\n",
        "```\nrecord A { ... }\n```\n",
        "```\n<!-- a.lr: in its body -->\nnumber n = 1\n```\n",
        "```\n<!-- a.lr -->\nrecord B { ... }\n```\n",
        "# B *(later)*\n",
        "```\n<!-- a.lr -->\nrecord A { ... }\n```\n",
    ));
    let (files, counts) = whole_files(&extracted);
    assert_eq!(
        files
            .iter()
            .map(|f| (f.path, f.under(), f.nth, f.example.start_line.0))
            .collect::<Vec<_>>(),
        [("a.lr", "A", 0, 2), ("a.lr", "A", 1, 17)]
    );
    assert_eq!(
        counts,
        Counts {
            whole_files: 2,
            excerpts: 1,
            later: 1,
            fragments: 2,
        }
    );
}

/// Three whole files, each under its own headings: an `a.lr` that declares `Short`, a longer one
/// that declares `Long`, and a `b.lr` that imports `Long` and names a type of nobody's on a line
/// marked as a mistake.
fn two_files_of_one_path([short, long, importing]: [&str; 3]) -> String {
    format!(
        concat!(
            "{}\n```\n<!-- a.lr -->\nrecord Short {{ }}\n```\n",
            "{}\n```\n<!-- a.lr -->\nrecord Long {{ string name }}\n",
            "function void f() {{ ... }}\n```\n",
            "{}\n```\n<!-- b.lr -->\nimport {{ Long }} from \"./a\"\n",
            "function void g(Long l, Nope n) {{ ... }} <!-- error: no Nope -->\n```\n",
        ),
        short, long, importing
    )
}

/// Of the files printed for one path, an import means the one under the most of its own
/// headings, and of equals the longest. A line marked as a mistake may have its error, and a
/// `...` is none.
#[test]
fn a_file_is_looked_up_among_the_files_printed_nearest_to_it() {
    for headings in [
        ["# A", "# B", "# C"],
        ["# A", "# B", "# B\n## C"],
        ["# A", "## B", "## C"],
    ] {
        assert_eq!(
            checked(&two_files_of_one_path(headings), &[]),
            Ok(String::from(
                "names looked up in 3 whole files of docs/design.md: 2 with no error; 0 errors \
                 at names the examples leave out, 1 on lines marked as mistakes\n  \
                 NOT looked up: 0 fragments and files with no path, 0 excerpts, 0 examples of \
                 later features"
            )),
            "{headings:?}"
        );
    }
    assert_eq!(
        checked(
            &two_files_of_one_path(["# A\n## B", "# C", "# A\n## B"]),
            &[]
        ),
        Err(format!(
            "the errors that name lookup gives the whole files of {DOC} differ in 1 \
             places from the ones they're meant to have:\n\n\
             {DOC}:17: b.lr (under \"B\")\n  F028 at `Long`: There's nothing called `Long` in `a.lr`"
        ))
    );
}

/// One more error than the list says, and one fewer.
#[test]
fn an_error_the_list_leaves_out_and_a_name_with_no_error_are_both_reported() {
    let markdown = concat!(
        "# A\n",
        "```\n<!-- a.component.lr -->\nfunction void f(Cart c) { g(c) }\n```\n",
        "```\n<!-- a.component.lr -->\nfunction void f(Cart c) { g(c) }\ncomponent C() { <Card /> }\n```\n",
    );
    let list = [
        LeftOut::of(
            "a.component.lr",
            "A",
            &[(Code::F034, "Cart Order")],
            "the app's",
        ),
        LeftOut::second(
            "a.component.lr",
            "A",
            &[(Code::F034, "Cart"), (Code::F007, "g Card")],
            "why",
        ),
    ];
    assert_eq!(
        checked(markdown, &list),
        Err(format!(
            "the errors that name lookup gives the whole files of {DOC} differ in 2 \
             places from the ones they're meant to have:\n\n\
             {DOC}:4: a.component.lr (under \"A\")\n  F007 at `g`: There's no function called `g` here\n\n\
             a.component.lr (under \"A\")\n  no F034 at `Order`, which the list says it leaves out: the \
             app's"
        ))
    );
}

/// It stands at no text of the file, so the list names its path, and a report the line of it.
#[test]
fn an_error_at_a_file_as_a_whole_is_listed_by_its_path() {
    let markdown = concat!(
        "# A\n",
        "```\n<!-- routes/page.lr -->\ncomponent C() { <Card /> }\n```\n",
    );
    let both = [LeftOut::of(
        "routes/page.lr",
        "A",
        &[(Code::F059, "routes/page.lr"), (Code::F007, "Card")],
        "why",
    )];
    let one = [LeftOut::of(
        "routes/page.lr",
        "A",
        &[(Code::F007, "Card")],
        "why",
    )];
    assert_eq!(
        checked(markdown, &both),
        Ok(format!(
            "names looked up in 1 whole files of {DOC}: 0 with no error; 2 errors at names the \
             examples leave out, 0 on lines marked as mistakes\n  NOT looked up: 0 fragments and \
             files with no path, 0 excerpts, 0 examples of later features"
        ))
    );
    assert_eq!(
        checked(markdown, &one),
        Err(format!(
            "the errors that name lookup gives the whole files of {DOC} differ in 1 \
             places from the ones they're meant to have:\n\n\
             {DOC}:3: routes/page.lr (under \"A\")\n  F059 at `routes/page.lr`: There's no page in this \
             file, and that's what it's for"
        ))
    );
}

/// The list and the unprinted files name each thing once, so that a second entry can't stand
/// unused behind the first.
#[test]
fn nothing_is_listed_twice_and_no_file_is_listed_that_the_document_prints() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let extracted = laros_docs::design_doc_examples(&root).expect("the document");
    let (files, _) = whole_files(&extracted);
    let mut keys: Vec<_> = LEFT_OUT.iter().map(LeftOut::key).collect();
    keys.sort_unstable();
    let listed = keys.len();
    keys.dedup();
    assert_eq!(keys.len(), listed, "an example has two entries");
    for (path, _) in NOT_PRINTED {
        assert!(
            files.iter().all(|file| file.path != *path),
            "the document prints {path} now, so take it out of `NOT_PRINTED`"
        );
    }
}

/// What the check of the marked lines says of `markdown`: its count, or its report.
fn marks_checked(markdown: &str, list: &str) -> Result<String, String> {
    check_marks(&extracted(markdown), &blocks_of("the list", list)).map(|marked| marked.to_string())
}

/// A document with one marked example, whose first line is marked.
fn marked_example(first: &str, second: &str) -> String {
    format!("# A\n```\n{first} <!-- error: no Tea -->\n{second}\n```\n")
}

/// A list with that example in a function, and `lines` that say what its errors are.
fn listed(lines: &str) -> String {
    format!("=== A\n{lines}--- lib/a.lr\nfunction void f() {{\n«example»\n}}\n")
}

#[test]
fn a_marked_line_has_to_have_the_error_of_the_list() {
    let wrong = marked_example("Tea a = 1", "number b = 2");
    let right = marked_example("number a = 1", "number b = 2");
    let with_error = listed("!! F034.unknown  name: Tea\n");
    let without = listed("?? none\n   types: a type that isn't there\n");
    let report = |today: &str, listed: &str| {
        Err(format!(
            "{DOC}:3 (`=== A`)\n  today: [\n    \"{today}\",\n]\n  in the list: [\n    \"{listed}\",\n]"
        ))
    };
    assert_eq!(
        marks_checked(&wrong, &with_error),
        Ok(String::from("1 marked lines have their error"))
    );
    assert_eq!(
        marks_checked(&right, &without),
        Ok(String::from(
            "0 marked lines have their error, 1 entries wait (types)"
        ))
    );
    // Its error is gone, and one that wasn't there yet has come.
    let tea = "F034.unknown  name: Tea";
    assert_eq!(marks_checked(&right, &with_error), report("none", tea));
    assert_eq!(marks_checked(&wrong, &without), report(tea, "none"));
}

#[test]
fn a_line_without_a_mark_has_no_error_unless_the_list_has_it() {
    let both = marked_example("Tea a = 1", "Cup b = 2");
    let one = "!! F034.unknown  name: Tea\n";
    let two = format!("{one}?+ F034.unknown  name: Cup\n   design: no Cup\n");
    let tea = "    \"F034.unknown  name: Tea\",\n";
    let cup = "    \"elsewhere: F034.unknown  name: Cup\",\n";
    assert_eq!(
        marks_checked(&both, &listed(one)),
        Err(format!(
            "{DOC}:3 (`=== A`)\n  today: [\n{tea}{cup}]\n  in the list: [\n{tea}]"
        ))
    );
    assert!(marks_checked(&both, &listed(&two)).is_ok());
    // A `...` stands for code that's left out.
    let left_out = marked_example("Tea a = 1", "...");
    assert!(marks_checked(&left_out, &listed(one)).is_ok());
}

#[test]
fn each_marked_example_has_a_block_and_each_block_an_example() {
    let wrong = marked_example("Tea a = 1", "number b = 2");
    let block = listed("!! F034.unknown  name: Tea\n");
    let two = format!("{block}{}", block.replace("=== A", "=== A 2"));
    assert_eq!(
        [marks_checked(&wrong, ""), marks_checked(&wrong, &two)],
        [
            Err(format!("{DOC}:3: no block `=== A`")),
            Err(String::from("no marked example for the block `=== A 2`")),
        ]
    );
}

/// Its entry would stand at `none` for ever.
#[test]
#[should_panic(
    expected = "the list:1: line 1 of the example is marked, and no file of this block has it"
)]
fn a_block_whose_files_leave_out_the_example_fails() {
    let block =
        "=== A\n?? none\n   types: a type that isn't there\n--- lib/a.lr\nfunction void f() {}\n";
    let checked = marks_checked(&marked_example("Tea a = 1", "number b = 2"), block);
    unreachable!("{checked:?}");
}

#[test]
#[should_panic(
    expected = "the list:1: line 1 of the example is marked, and no file of this block has it"
)]
fn a_block_that_has_other_lines_of_the_example_than_the_marked_one_fails() {
    let block =
        listed("?? none\n   types: a type that isn't there\n").replace("«example»", "«example 2»");
    let checked = marks_checked(&marked_example("Tea a = 1", "number b = 2"), &block);
    unreachable!("{checked:?}");
}
