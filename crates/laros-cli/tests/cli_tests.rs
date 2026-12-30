//! End-to-end integration tests for the `laros` CLI (`check`, `explain`, argument parsing, and
//! directory walking), invoking both the real compiled binary (`CARGO_BIN_EXE_laros`) and
//! `laros_cli::load_project` / `laros_cli::run_with_io`.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Output};
use std::sync::atomic::{AtomicU64, Ordering};

use laros_base::FilePath;
use laros_diagnostics::Code;
use laros_hir::explain_setting;

static NEXT_DIR_ID: AtomicU64 = AtomicU64::new(0);

const EXPECTED_USAGE: &str = "\
Usage:
  laros check [path] [--json]
  laros explain <target> [--json]
  laros help
";

/// Minimal RAII temporary directory so `laros-cli` needs no extra dev-dependencies.
struct TempProject {
    root: PathBuf,
}

impl TempProject {
    fn new(label: &str) -> Self {
        let id = NEXT_DIR_ID.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!(
            "laros-cli-test-{label}-{}-{id}",
            std::process::id()
        ));
        if root.exists() {
            let _ = fs::remove_dir_all(&root);
        }
        fs::create_dir_all(&root).expect("create temp project dir");
        Self { root }
    }

    fn path(&self) -> &Path {
        &self.root
    }

    fn write(&self, rel: &str, content: &str) {
        self.write_bytes(rel, content.as_bytes());
    }

    fn write_bytes(&self, rel: &str, bytes: &[u8]) {
        let full = self.root.join(rel);
        if let Some(parent) = full.parent() {
            fs::create_dir_all(parent).expect("create parent dirs");
        }
        fs::write(full, bytes).expect("write temp file");
    }
}

impl Drop for TempProject {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn run_laros(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_laros"))
        .args(args)
        .output()
        .expect("run laros binary")
}

fn run_laros_in(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_laros"))
        .current_dir(dir)
        .args(args)
        .output()
        .expect("run laros binary in dir")
}

fn stdout_str(out: &Output) -> String {
    String::from_utf8(out.stdout.clone()).expect("UTF-8 stdout")
}

fn stderr_str(out: &Output) -> String {
    String::from_utf8(out.stderr.clone()).expect("UTF-8 stderr")
}

#[test]
fn check_clean_project_exits_zero_with_exact_terminal_json_and_default_cwd_output() {
    let project = TempProject::new("clean");
    project.write(
        "lib/math.lr",
        "function number double(number n) { return n * 2 }\n",
    );
    project.write(
        "routes/page.lr",
        "import { double } from \"~/lib/math\"\npage Home() { <p>@{double(21)}</p> }\n",
    );

    let root = project.path().to_str().unwrap();

    let term = run_laros(&["check", root]);
    assert_eq!(term.status.code(), Some(0));
    assert_eq!(stdout_str(&term), "");
    assert_eq!(stderr_str(&term), "");

    let json = run_laros(&["check", root, "--json"]);
    assert_eq!(json.status.code(), Some(0));
    assert_eq!(stderr_str(&json), "");
    let parsed: serde_json::Value =
        serde_json::from_str(&stdout_str(&json)).expect("valid JSON object");
    assert_eq!(parsed, serde_json::json!({ "diagnostics": [] }));

    // Default `.` path when no path argument is supplied.
    let cwd = run_laros_in(project.path(), &["check"]);
    assert_eq!(cwd.status.code(), Some(0));
    assert_eq!(stdout_str(&cwd), "");
    assert_eq!(stderr_str(&cwd), "");
}

#[test]
fn check_errored_project_exits_one_with_exact_terminal_and_json_output() {
    let project = TempProject::new("errored");
    project.write("lib/bad.lr", "function number broken() { return nope() }\n");

    let root = project.path().to_str().unwrap();

    let term = run_laros(&["check", root]);
    assert_eq!(term.status.code(), Some(1));
    assert_eq!(stderr_str(&term), "");
    assert_eq!(
        stdout_str(&term),
        concat!(
            "error[F007]: There's no function called `nope` here (lib/bad.lr:1).\n",
            "           1 | function number broken() { return nope() }\n",
            "             |                                   ^^^^\n",
            "             - To make it, write it in this file, for example: `function void nope() { … }`.\n",
            "             - To use one from another file or a package, import it at the top, for example:\n",
            "               `import { nope } from \"~/lib/words\"`.\n",
            "1 error\n",
            "Read more: laros explain F007\n",
        )
    );

    let json = run_laros(&["check", root, "--json"]);
    assert_eq!(json.status.code(), Some(1));
    assert_eq!(stderr_str(&json), "");
    let parsed: serde_json::Value =
        serde_json::from_str(&stdout_str(&json)).expect("valid JSON object");
    assert_eq!(
        parsed,
        serde_json::json!({
            "diagnostics": [
                {
                    "severity": "error",
                    "code": "F007",
                    "lint": null,
                    "message": "There's no function called `nope` here",
                    "fix": "To make it, write it in this file, for example: `function void nope() { … }`.\nTo use one from another file or a package, import it at the top, for example: `import { nope } from \"~/lib/words\"`.",
                    "file": "lib/bad.lr",
                    "line": 1,
                    "column": 35,
                    "endLine": 1,
                    "endColumn": 39,
                    "chain": [],
                    "more": 0
                }
            ]
        })
    );
}

#[test]
fn check_missing_and_non_directory_paths_exit_one_with_exact_stderr() {
    let project = TempProject::new("invalid-path");
    let missing = project.path().join("does-not-exist");
    let out = run_laros(&["check", missing.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(stdout_str(&out), "");
    assert_eq!(
        stderr_str(&out),
        format!("error: path does not exist: {}\n", missing.display())
    );

    project.write("single.lr", "number a = 1\n");
    let file_path = project.path().join("single.lr");
    let out = run_laros(&["check", file_path.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(stdout_str(&out), "");
    assert_eq!(
        stderr_str(&out),
        format!("error: path is not a directory: {}\n", file_path.display())
    );
}

#[test]
fn load_project_and_check_exclude_ignored_directories_and_keep_root_laros_npm_json_only() {
    let project = TempProject::new("exclusions");
    project.write("lib/ok.lr", "number a = 1\n");
    project.write("node_modules/pkg/broken.lr", "function (\n");
    project.write(".git/hooks/broken.lr", "function (\n");
    project.write(".output/server/broken.lr", "function (\n");
    project.write(".vercel/output/broken.lr", "function (\n");
    project.write(".laros/cache/broken.lr", "function (\n");
    project.write(".laros/npm/broken.lr", "function (\n");
    project.write("sub/.laros/npm/ignored.json", "{\"ignored\":true}\n");
    project.write(".laros/npm/pkg.json", "{\"name\":\"pkg\"}\n");

    let db = laros_cli::load_project(project.path()).expect("load_project succeeds");
    assert!(
        db.source_file(&FilePath::new("lib/ok.lr").unwrap())
            .is_some()
    );
    assert!(
        db.source_file(&FilePath::new(".laros/npm/pkg.json").unwrap())
            .is_some()
    );
    for excluded in [
        "node_modules/pkg/broken.lr",
        ".git/hooks/broken.lr",
        ".output/server/broken.lr",
        ".vercel/output/broken.lr",
        ".laros/cache/broken.lr",
        ".laros/npm/broken.lr",
        "sub/.laros/npm/ignored.json",
    ] {
        assert!(
            db.source_file(&FilePath::new(excluded).unwrap()).is_none(),
            "excluded path `{excluded}` must not be loaded into LarosDb"
        );
    }

    let root = project.path().to_str().unwrap();
    let out = run_laros(&["check", root, "--json"]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(stderr_str(&out), "");
    let parsed: serde_json::Value = serde_json::from_str(&stdout_str(&out)).expect("valid JSON");
    assert_eq!(parsed, serde_json::json!({ "diagnostics": [] }));
}

/// The `/` in such a name makes a folder: `.laros/npm/@charts/kit.json` for `@charts/kit`.
#[test]
fn load_project_reads_the_saved_files_of_packages_with_a_scope() {
    let project = TempProject::new("scopes");
    project.write(".laros/npm/@charts/kit.json", "{}");
    project.write(".laros/npm/@charts/kit.lr", "function (\n");
    project.write(".laros/npm/charts/kit.json", "{}");
    let db = laros_cli::load_project(project.path()).expect("load_project succeeds");
    let is_there = |path: &str| db.source_file(&FilePath::new(path).unwrap()).is_some();
    assert!(is_there(".laros/npm/@charts/kit.json"));
    assert!(!is_there(".laros/npm/@charts/kit.lr"));
    assert!(!is_there(".laros/npm/charts/kit.json"));
}

#[test]
fn check_non_utf8_laros_file_emits_exact_s001_json_without_panicking() {
    let project = TempProject::new("bad-utf8");
    project.write_bytes("lib/raw.lr", b"number a = 1\n<!-- \xff\xfe -->\n");

    let root = project.path().to_str().unwrap();
    let json = run_laros(&["check", root, "--json"]);
    assert_eq!(json.status.code(), Some(1));
    assert_eq!(stderr_str(&json), "");
    let parsed: serde_json::Value = serde_json::from_str(&stdout_str(&json)).expect("valid JSON");
    assert_eq!(
        parsed,
        serde_json::json!({
            "diagnostics": [
                {
                    "severity": "error",
                    "code": "S001",
                    "lint": null,
                    "message": "Laros can't read a character on line 2, because the file isn't saved as UTF-8",
                    "fix": "Save it again as UTF-8. Most editors ask for the encoding when you save, or show it at the bottom of the window.",
                    "file": "lib/raw.lr",
                    "line": null,
                    "column": null,
                    "endLine": null,
                    "endColumn": null,
                    "chain": [],
                    "more": 0
                }
            ]
        })
    );
}

#[test]
fn cli_argument_parsing_covers_help_and_all_usage_errors() {
    for help_args in [
        &["help"][..],
        &["-h"][..],
        &["--help"][..],
        &["check", "--help"][..],
        &["explain", "-h"][..],
    ] {
        let out = run_laros(help_args);
        assert_eq!(out.status.code(), Some(0), "{help_args:?}");
        assert_eq!(stdout_str(&out), EXPECTED_USAGE, "{help_args:?}");
        assert_eq!(stderr_str(&out), "", "{help_args:?}");
    }

    let cases: &[(&[&str], String)] = &[
        (&[], format!("error: missing command\n{EXPECTED_USAGE}\n")),
        (
            &["bogus"],
            format!("error: unknown command `bogus`\n{EXPECTED_USAGE}\n"),
        ),
        (
            &["check", "--bogus"],
            String::from("error: unknown flag `--bogus` for `laros check`\n"),
        ),
        (
            &["check", "a", "b"],
            String::from("error: unexpected argument `b` for `laros check`\n"),
        ),
        (
            &["explain"],
            String::from("error: missing target for `laros explain <target>`\n"),
        ),
        (
            &["explain", "S021", "--bogus"],
            String::from("error: unknown flag `--bogus` for `laros explain`\n"),
        ),
        (
            &["explain", "S021", "extra"],
            String::from("error: unexpected argument `extra` for `laros explain`\n"),
        ),
    ];
    for (args, expected_stderr) in cases {
        let out = run_laros(args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert_eq!(stdout_str(&out), "", "{args:?}");
        assert_eq!(stderr_str(&out), *expected_stderr, "{args:?}");
    }
}

#[test]
fn explain_handles_code_lint_foreign_word_all_setting_forms_json_and_unknown_target() {
    // 1. Valid diagnostic code (`S021`) — exact output matches `words::explain`.
    let code_out = run_laros(&["explain", "S021"]);
    assert_eq!(code_out.status.code(), Some(0));
    assert_eq!(stderr_str(&code_out), "");
    let expected_s021 =
        laros_diagnostics::words::explain("S021", explain_setting).expect("S021 explained");
    assert_eq!(stdout_str(&code_out), format!("{expected_s021}\n"));

    // 2. Lint name (`useAltText`) — exact output matches `H002`.
    let lint_out = run_laros(&["explain", "useAltText"]);
    assert_eq!(lint_out.status.code(), Some(0));
    assert_eq!(stderr_str(&lint_out), "");
    let expected_lint =
        laros_diagnostics::words::explain("useAltText", explain_setting).expect("lint explained");
    assert_eq!(stdout_str(&lint_out), format!("{expected_lint}\n"));

    // 3. Foreign word (`const`) — exact output matches `words::explain`.
    let foreign_out = run_laros(&["explain", "const"]);
    assert_eq!(foreign_out.status.code(), Some(0));
    assert_eq!(stderr_str(&foreign_out), "");
    let expected_const =
        laros_diagnostics::words::explain("const", explain_setting).expect("const explained");
    assert_eq!(stdout_str(&foreign_out), format!("{expected_const}\n"));

    // 4. Config settings covering:
    //    - `block == "config"` + `env` + `elsewhere`: `publicUrl`
    //    - `is_later()` (`(not built yet)`): `versioning`
    //    - nested block unqualified & qualified: `keptPages` / `navigation.keptPages`
    //    - multi-match unqualified setting: `fonts`
    for target in [
        "publicUrl",
        "versioning",
        "keptPages",
        "navigation.keptPages",
        "fonts",
    ] {
        let out = run_laros(&["explain", target]);
        assert_eq!(out.status.code(), Some(0), "{target}");
        assert_eq!(stderr_str(&out), "", "{target}");
        let expected = explain_setting(target).expect("setting explained");
        assert_eq!(stdout_str(&out), format!("{expected}\n"), "{target}");
    }

    let public_url = explain_setting("publicUrl").unwrap();
    assert!(public_url.starts_with("publicUrl: "));
    assert!(public_url.contains("Env: `public string`."));
    assert!(public_url.contains("Also called: "));

    let versioning = explain_setting("versioning").unwrap();
    assert!(versioning.starts_with("versioning (not built yet): "));

    let fonts = explain_setting("fonts").unwrap();
    assert!(
        fonts.contains("\n\n"),
        "expected multi-match sections for `fonts`, got:\n{fonts}"
    );

    // 5. `--json`
    let json_out = run_laros(&["explain", "S021", "--json"]);
    assert_eq!(json_out.status.code(), Some(0));
    assert_eq!(stderr_str(&json_out), "");
    let parsed: serde_json::Value =
        serde_json::from_str(&stdout_str(&json_out)).expect("valid JSON object");
    assert_eq!(
        parsed,
        serde_json::json!({
            "target": "S021",
            "text": expected_s021,
        })
    );

    // 6. Unknown target — exact stderr.
    let unknown = run_laros(&["explain", "definitelyNotARealLarosTarget"]);
    assert_eq!(unknown.status.code(), Some(1));
    assert_eq!(stdout_str(&unknown), "");
    assert_eq!(
        stderr_str(&unknown),
        "error: nothing explains `definitelyNotARealLarosTarget` (expected a diagnostic code, lint name, foreign word, or config setting)\n"
    );
}

#[test]
fn explain_succeeds_with_non_empty_output_for_every_diagnostic_code() {
    for &code in Code::ALL {
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        let exit = laros_cli::run_with_io(
            [OsString::from("explain"), OsString::from(code.as_str())],
            &mut stdout,
            &mut stderr,
        );
        assert_eq!(
            exit,
            ExitCode::SUCCESS,
            "explain failed for {}: {}",
            code.as_str(),
            String::from_utf8_lossy(&stderr)
        );
        assert!(
            stderr.is_empty(),
            "unexpected stderr for {}: {}",
            code.as_str(),
            String::from_utf8_lossy(&stderr)
        );
        let text = String::from_utf8(stdout).expect("UTF-8 stdout");
        assert!(
            !text.trim().is_empty(),
            "empty explain output for {}",
            code.as_str()
        );
    }
}
