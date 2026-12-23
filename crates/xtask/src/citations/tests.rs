//! Which citations are found, and how a whole workspace's are reported.

mod line_forms;
mod titles;

use super::*;

/// The document's name and a colon, then `rest`. Built at run time so this file holds no
/// citation of its own for the check to find.
fn cite(rest: &str) -> String {
    ["design.md", rest].join(":")
}

/// A document whose one path of headings is `Compiler → 10. The front end`.
const DOC: &str = "# Compiler\n## 10. The front end\n";

/// The line citations of `text`, a file at `rel_path` that cites no section.
fn citations(rel_path: &str, text: &str) -> Vec<String> {
    let sections = Sections::read(DOC).expect("a document");
    let found = scan_file(rel_path, text, &sections);
    assert_eq!(found.stale, Vec::<String>::new());
    found.lines
}

/// A workspace of its own under the system's temporary folder, removed when dropped.
struct TempWorkspace(PathBuf);

impl TempWorkspace {
    fn new(name: &str, files: &[(&str, String)]) -> Self {
        let root = std::env::temp_dir().join(format!(
            "laros-xtask-citations-{}-{name}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        for (rel_path, text) in files {
            let path = root.join(rel_path);
            fs::create_dir_all(path.parent().expect("a file has a folder")).expect("mkdir");
            fs::write(&path, text).expect("write");
        }
        fs::create_dir_all(root.join(SCANNED_DIR)).expect("mkdir crates");
        for name in SCANNED_FILES {
            let path = root.join(name);
            if !path.exists() {
                fs::write(&path, "# Rules\n").expect("write");
            }
        }
        Self(root)
    }
}

impl Drop for TempWorkspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A line number formatted in at run time.
fn formatted_line() -> String {
    format!("format!(\"at docs/{}\", line)\n", cite("{}"))
}

#[test]
fn the_workspace_cites_the_design_doc_by_sections_it_holds_and_never_by_line() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("workspace root");
    if let Err(report) = run(root, &[String::from("--check")]) {
        panic!("{report}");
    }
}

#[test]
fn a_line_number_after_the_colon_is_a_citation_reported_with_its_line() {
    let text = format!(
        "fn f() {{}}\n// see {}\n  /// rule 3 (docs/{}) \n",
        cite("120"),
        cite("9")
    );
    assert_eq!(
        citations("crates/a/src/lib.rs", &text),
        [
            format!("crates/a/src/lib.rs:2: // see {}", cite("120")),
            format!("crates/a/src/lib.rs:3: /// rule 3 (docs/{})", cite("9")),
        ]
    );
}

#[test]
fn a_line_formatted_in_at_run_time_is_a_citation() {
    let text = formatted_line();
    assert_eq!(
        citations("crates/a/tests/t.rs", &text),
        [format!("crates/a/tests/t.rs:1: {}", text.trim())]
    );
}

#[test]
fn the_name_without_a_number_or_a_format_after_its_colon_is_no_citation() {
    let text = format!(
        "// {} the front end\n// {}\n// docs/design.md, Compiler -> 10. The front end\n// {}x1\n",
        cite(""),
        cite(""),
        cite("")
    );
    assert_eq!(
        citations("crates/a/src/lib.rs", &text),
        Vec::<String>::new()
    );
}

#[test]
fn two_citations_on_one_line_are_one_report_and_crlf_lines_keep_their_numbers() {
    let text = format!("a\r\nb {} and {}\r\nc\r\n", cite("1"), cite("{}"));
    assert_eq!(
        citations("crates/a/src/lib.rs", &text),
        [format!(
            "crates/a/src/lib.rs:2: b {} and {}",
            cite("1"),
            cite("{}")
        )]
    );
}

#[test]
fn a_file_that_isnt_utf8_is_scanned_too() {
    let ws = TempWorkspace::new("not-utf8", &[]);
    let mut bytes = b"\xff\xfe // ".to_vec();
    bytes.extend_from_slice(cite("7").as_bytes());
    bytes.push(b'\n');
    fs::write(ws.0.join("crates/x.bin"), bytes).expect("write");
    assert_eq!(
        check(&ws.0, DOC),
        Err(format!(
            "1 citation(s) of `docs/design.md` by line number; cite the section by its heading path instead:\n\
             crates/x.bin:1: \u{fffd}\u{fffd} // {}",
            cite("7")
        ))
    );
}

#[test]
fn the_command_takes_check_or_help_and_nothing_else() {
    let args = |list: &[&str]| list.iter().map(|a| String::from(*a)).collect::<Vec<_>>();
    assert_eq!(parse_args(&args(&[])), Ok(CitationsAction::Check));
    assert_eq!(parse_args(&args(&["--check"])), Ok(CitationsAction::Check));
    assert_eq!(parse_args(&args(&["--help"])), Ok(CitationsAction::Help));
    assert_eq!(parse_args(&args(&["-h"])), Ok(CitationsAction::Help));
    assert_eq!(
        parse_args(&args(&["--fix"])),
        Err(String::from(
            "invalid arguments `--fix` for `citations` (expected `--check`)"
        ))
    );
    assert_eq!(
        parse_args(&args(&["--check", "--help"])),
        Err(String::from(
            "invalid arguments `--check --help` for `citations` (expected `--check`)"
        ))
    );
}

#[test]
fn a_workspace_that_cites_no_line_and_only_sections_that_exist_passes() {
    let ws = TempWorkspace::new(
        "clean",
        &[(
            "crates/a/src/lib.rs",
            String::from("// Compiler -> 10. The front end\n"),
        )],
    );
    assert_eq!(
        check(&ws.0, DOC),
        Ok(String::from(
            "citations --check passed: no citation of `docs/design.md` by line number, and each \
             of 1 titles in a heading path leads to a section (3 files: `crates/`, `AGENTS.md`, \
             `README.md`)."
        ))
    );
}

#[test]
fn every_citation_is_reported_in_file_order_with_its_path_and_line() {
    let ws = TempWorkspace::new(
        "cited",
        &[
            ("README.md", format!("See {}.\n", cite("8"))),
            ("crates/b/src/lib.rs", format!("x\n// {}\n", cite("5"))),
            ("crates/a/src/lib.rs", format!("// {}\n", cite("{}"))),
        ],
    );
    assert_eq!(
        check(&ws.0, DOC),
        Err(format!(
            "3 citation(s) of `docs/design.md` by line number; cite the section by its heading path instead:\n\
             crates/a/src/lib.rs:1: // {}\n\
             crates/b/src/lib.rs:2: // {}\n\
             README.md:1: See {}.",
            cite("{}"),
            cite("5"),
            cite("8")
        ))
    );
}

/// Each kind of finding is its own section, with its own count and advice: the line numbers
/// first, then a blank line, then the titles that lead nowhere.
#[test]
fn line_numbers_and_stale_titles_are_reported_in_two_sections_line_numbers_first() {
    let ws = TempWorkspace::new(
        "both",
        &[
            (
                "crates/a/src/lib.rs",
                String::from("/// (Compiler → 10. The front end →\n/// Seven modes, rule 2).\n"),
            ),
            ("crates/b/src/lib.rs", format!("// {}\n", cite("12"))),
        ],
    );
    assert_eq!(
        check(&ws.0, DOC),
        Err(format!(
            "1 citation(s) of `docs/design.md` by line number; cite the section by its heading path instead:\n\
             crates/b/src/lib.rs:1: // {}\n\
             \n\
             1 citation(s) of a section `docs/design.md` doesn't hold; write the title it has now:\n\
             crates/a/src/lib.rs:2: no section \"Seven modes\" under \"10. The front end\"",
            cite("12")
        ))
    );
}
