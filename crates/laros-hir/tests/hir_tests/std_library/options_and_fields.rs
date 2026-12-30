//! Two library files declare what no chapter writes as a function. `Task.lr` has `action` and `formFor` on the function
//! that they're given, and `head.lr` has the fields of `head { … }` as options. Each is compared with its own table:
//! that of the options in 10.1 and 11.1, and that of the fields in 13.2.

use std::collections::BTreeSet;

use laros_hir::{LibraryFile, LibraryOwner, Signature};

use super::entry::Entry;
use super::{chapters, declared, names_table, spec};

/// The rows of the first table in `text` whose first column is `first`, without its header.
fn table(text: &str, first: &str) -> Vec<Vec<String>> {
    let is_header = |line: &&str| chapters::cells(line).is_some_and(|cells| cells[0] == first);
    let lines = text.lines().skip_while(|line| !is_header(line));
    let rows = lines.map_while(chapters::cells).skip(2);
    rows.collect()
}

/// The text of the `chapter` from the heading of `name(` on.
fn under<'a>(chapter: &'a str, name: &str) -> &'a str {
    let headings = chapter.match_indices("\n#");
    let starts = [0].into_iter().chain(headings.map(|(at, _)| at + 1));
    let mut under = starts.map(|at| &chapter[at..]);
    let is_it = |it: &&str| {
        let heading = it.lines().next().unwrap_or_default();
        heading.contains(&format!("`{name}("))
    };
    under.find(is_it).expect("its heading")
}

fn functions_of(owner: LibraryOwner) -> Vec<Entry> {
    let file = LibraryFile::of(owner).expect("a file");
    let functions = declared::functions(file);
    functions.map(|it| declared::function(file, it)).collect()
}

/// What `Task.lr` calls the function that `name` is given, which a call may pass by that name.
fn name_of_the_task(name: &str) -> &str {
    let file = LibraryFile::of(LibraryOwner::Declaration("Task")).expect("a file");
    let mut items = file.items().items.iter();
    let item = items.find(|it| it.name.as_str() == name);
    let Some(Signature::Function(signature)) = item.map(|it| &it.signature) else {
        panic!("`{name}` is a function");
    };
    signature.params[0].name.as_str()
}

/// How `Task.lr` writes the type of an option: what `onDone:` gets is a `D`, since it's the list of the chunks where
/// the runs stream, and a form's `start:` has a type of its own.
fn in_the_file(said: &str) -> &str {
    match said {
        "((T) => void)?" => "((D) => void)?",
        "I or { fields } or (() => I or { fields })" => "Start<I>?",
        said => said,
    }
}

#[test]
fn action_and_form_for_take_the_options_of_their_tables_with_the_same_defaults() {
    let (names, reference) = names_table(spec());
    let functions = functions_of(LibraryOwner::Declaration("Task"));
    let called: Vec<&str> = functions.iter().map(|it| it.name.as_str()).collect();
    assert_eq!(called, ["action", "formFor"]);

    for (chapter, function) in ["10.1", "11.1"].into_iter().zip(&functions) {
        let name = function.name.as_str();
        let text = under(chapters::chapter(reference, chapter), name);
        let signature = text.lines().find(|it| it.starts_with("| **Signature** |"));
        let signature = signature.and_then(|it| chapters::code(it).next());
        let said = signature.and_then(chapters::read).expect("a signature");
        let params = said.params.as_ref().expect("its parameters");
        let (task, options) = params.split_first().expect("its task");
        let table = table(text, "Option");

        assert_eq!(said.returns, function.returns, "{name}");
        assert_eq!(
            function.receiver.as_deref(),
            Some("Task<I, T, E, S, D>"),
            "{name} is given the function that it runs"
        );
        assert_eq!(name_of_the_task(name), task.name, "{name}");
        let declared = function.params.as_ref().expect("its options");
        let of_the_file = declared.iter().map(|it| it.name.as_str());
        let of_the_file: Vec<&str> = of_the_file.collect();
        let of_the_signature: Vec<&str> = options.iter().map(|it| it.name.as_str()).collect();
        let of_the_table = table
            .iter()
            .filter_map(|row| chapters::code(&row[0]).next());
        let of_the_table: Vec<&str> = of_the_table.map(|it| it.trim_end_matches(':')).collect();
        assert_eq!(of_the_file, of_the_signature, "{name}");
        assert_eq!(of_the_file, of_the_table, "{name}");
        let prefix = format!("{name}.");
        let of_the_names = names.iter().filter(|it| it.kind == "option");
        let of_the_names: BTreeSet<&str> = of_the_names
            .filter_map(|it| it.name.strip_prefix(prefix.as_str()))
            .collect();
        assert_eq!(BTreeSet::from_iter(of_the_file), of_the_names, "{name}");

        for ((declared, said), row) in declared.iter().zip(options).zip(&table) {
            let option = format!("{name}'s `{}:`", declared.name);
            let ty = said.ty.as_deref().map(in_the_file);
            assert_eq!(declared.ty.as_deref(), ty, "{option}");
            assert_eq!(declared.default, said.default, "{option}");
            let default = chapters::code(&row[3]).next().map(declared::default_value);
            assert_eq!(declared.default, default, "{option}");
        }
    }
}

/// "A field whose value is `null` writes nothing", so each may be `null`. `structuredData:` takes any value with a JSON
/// form, which is a `T` that `@json` asks this of, and a `T` may be `null`.
#[test]
fn a_head_has_the_fields_of_its_table() {
    let (names, reference) = names_table(spec());
    let chapter = chapters::chapter(reference, "13.2");
    let (mut said, mut fields) = (BTreeSet::new(), BTreeSet::new());
    for row in table(chapter, "Field") {
        let field = chapters::code(&row[0]).next().expect("its name").to_owned();
        // The lines `meta(…)` and `link(…)` are calls, each with a table of its own.
        if field.ends_with("(…)") {
            continue;
        }
        let (everywhere, in_a_layout) = row[1]
            .split_once("in a layout, also")
            .unwrap_or((&row[1], ""));
        said.extend(chapters::code(everywhere).map(|ty| format!("page: {ty}? {field} = null")));
        // `(string page) => string` names what the function gets, and `(string) => string` as code has no place for it.
        let in_a_layout =
            chapters::code(in_a_layout).map(|ty| ty.replace("(string page)", "(string)"));
        said.extend(in_a_layout.map(|ty| format!("layout: {ty} {field}")));
        if row[1] == "Any value with a JSON form, or a list of them" {
            said.insert(format!("page: T {field}"));
        }
        fields.insert(field);
    }

    let null = Some(declared::default_value("null"));
    let mut declared = BTreeSet::new();
    for function in functions_of(LibraryOwner::Head) {
        for param in function.params.iter().flatten() {
            let ty = param.ty.as_deref().expect("its type");
            let default = if param.default == null { " = null" } else { "" };
            assert_eq!(param.default.is_some(), !default.is_empty(), "{function}");
            declared.insert(format!("{}: {ty} {}{default}", function.name, param.name));
        }
    }
    assert_eq!(declared, said);

    let of_the_names = names.iter().filter(|it| it.kind == "field");
    let of_the_names = of_the_names.filter_map(|it| it.name.strip_prefix("head."));
    fields.extend(["link", "meta"].map(str::to_owned));
    assert_eq!(Vec::from_iter(&fields), of_the_names.collect::<Vec<_>>());
}
