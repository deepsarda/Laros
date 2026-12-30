//! The marks in front of a library's functions, like `@body`: what a function writes its arguments as, and whether only
//! a test may call it. The checker asks more of a call with a mark, so a function without the one it needs takes
//! anything.

use laros_hir::{DataForm, LibraryFile, LibraryFunction, LibraryOwner, StdKind, check_attributes};
use laros_syntax::parse_file;

use crate::fp;

use super::{Source, all_sources, declared, names_table, sources, spec};

/// Each function that has a signature, with its file, as `json.stringify` or `Response`.
fn functions() -> Vec<(String, &'static LibraryFile, &'static LibraryFunction)> {
    let mut all = Vec::new();
    for Source { file, .. } in sources() {
        for function in declared::functions(file) {
            let name = declared::function(file, function).name;
            let owner = declared::owner(file);
            let is_the_type = owner.is_empty() || owner == name;
            let full = if is_the_type {
                name
            } else {
                format!("{owner}.{name}")
            };
            all.push((full, file, function));
        }
    }
    all
}

/// The names of the functions with the mark for `form`, each once.
fn marked(form: DataForm) -> Vec<String> {
    let marked = functions().into_iter();
    let marked = marked.filter(|(.., function)| function.marks.data == Some(form));
    let mut names: Vec<String> = marked.map(|(name, ..)| name).collect();
    names.dedup();
    names
}

#[test]
fn what_json_stringify_and_a_form_of_a_raw_route_ask_is_marked_on_them_alone() {
    let (_, reference) = names_table(spec());
    // "`json.stringify` of it is a compile error", and the rows of "Where a value arrives as text".
    assert!(spec().contains("and `json.stringify` of it is a compile error"));
    assert!(reference.contains("| A field of `req.form<T>()` |"));
    assert_eq!(marked(DataForm::Json), ["json.stringify"]);
    assert_eq!(marked(DataForm::Form), ["Request.form"]);
}

#[test]
fn each_function_with_a_body_is_marked_and_no_other() {
    let mut wrong = Vec::new();
    let mut with_a_body = 0;
    for (name, file, function) in functions() {
        let entry = declared::function(file, function);
        let mut params = entry.params.iter().flatten();
        let has_a_body = params.any(|param| param.name == "body");
        with_a_body += usize::from(has_a_body);
        if has_a_body != (function.marks.data == Some(DataForm::Body)) {
            wrong.push(format!("{name}: `{entry}`"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(with_a_body > 0, "`http.post` has one");
}

/// A row's column "Runs" says "tooling". A function of `clock`, `network` or `device` needs no mark, since nothing has
/// that name outside a test, and one on a `Locator` neither, since an app has no way to get one.
#[test]
fn a_function_of_an_apps_own_type_or_module_that_is_for_tests_is_marked() {
    let (_, reference) = names_table(spec());
    let mut wrong = Vec::new();
    let mut for_tests = 0;
    for source in sources().filter(|it| !it.is_without_functions()) {
        let LibraryOwner::Std(id) = source.file.owner() else {
            continue;
        };
        let said = source.said(reference);
        let is_for_an_app = said
            .iter()
            .any(|it| it.params.is_some() && !it.is_for_tests);
        if id.kind() != StdKind::Type && !is_for_an_app {
            continue;
        }
        for function in declared::functions(source.file).filter(|it| !it.on_a_value) {
            let entry = declared::function(source.file, function);
            let mut rows = said.iter().filter(|it| it.fits(&entry));
            let says = rows.any(|it| it.is_for_tests);
            for_tests += usize::from(says);
            if says != function.marks.is_for_tests {
                let (name, are) = (source.name, ["isn't", "is"][usize::from(says)]);
                wrong.push(format!("{name}: `{entry}` {are} for tests"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(for_tests > 0, "`Upload.forTest` is one");
}

/// A misspelled mark would say nothing, and on `@leaves` or `@plain` that loses what protects a value.
#[test]
fn every_mark_in_the_library_is_declared_and_each_one_for_the_library_is_used() {
    let mut written = String::new();
    let mut declared = String::new();
    for Source { file, name, text } in all_sources() {
        let path = fp(&format!(".laros/std/{name}"));
        let parsed = parse_file(&path, text.as_str());
        assert_eq!(check_attributes(&path, &parsed.syntax()), [], "{name}");
        if file.owner() == LibraryOwner::Attributes {
            declared = text;
        } else {
            written += &text;
        }
    }
    let of_the_library = declared
        .lines()
        .filter_map(|line| line.strip_prefix("@on(Library) "));
    for line in of_the_library {
        let (_, name) = line.split_once("void ").expect("a mark is a function");
        let (name, _) = name.split_once('(').expect("with parentheses");
        // `option`, `written` and the like stand on parameters in `attributes.lr` too.
        let is_used = [&written, &declared].iter().any(|text| {
            let mut marks = text.split('@').skip(1);
            marks.any(|it| it.split(|c: char| !c.is_ascii_alphabetic()).next() == Some(name))
        });
        assert!(is_used, "nothing has `@{name}`");
    }
}
