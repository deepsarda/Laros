//! The marks in front of a library's functions, like `@body`: what a function writes its arguments as, or reads
//! its result from. The checker asks more of a call with a mark, so a function without the one it needs takes anything.

use laros_hir::{DataForm, LibraryFile, LibraryFunction};

use super::{Source, declared, names_table, sources, spec};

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
    let marked = marked.filter(|(.., function)| function.data == Some(form));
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
        if has_a_body != (function.data == Some(DataForm::Body)) {
            wrong.push(format!("{name}: `{entry}`"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(with_a_body > 0, "`http.post` has one");
}
