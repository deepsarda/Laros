//! A body has a mark where an error lost something: a value that's `Missing`, or an attribute with no name
//! (Compiler → 10. The front end → Bodies, its table). Type checking says nothing about such a place, so a
//! mark in correct code would hide a real mistake there. So no body of an app has one, and none of any
//! other text without a syntax error, like the examples of `docs/design.md`. A declaration whose error took
//! a word out says so with a mark too (the same chapter, `Item`), and none of these has it.

use laros_base::FilePath;
use laros_db::{ItemId, LarosDb, LarosFile, body, file_items, parse, signature_body, validate};
use laros_hir::{AttrValue, Body, Expr};
use laros_test_support::fuzz::corpus;

use crate::whole_apps::apps;

/// How many marks `body` has.
fn marks_in(body: &Body) -> usize {
    let values = body.exprs.iter().map(|(_, value)| value);
    let attributes = body.elements.iter().flat_map(|(_, element)| &element.attrs);
    let lost = attributes
        .filter(|attribute| attribute.name.is_missing() || attribute.value == AttrValue::Missing);
    values.filter(|&value| *value == Expr::Missing).count() + lost.count()
}

/// How many marks the declarations of `file` and their bodies have.
fn marks_of(db: &LarosDb, file: LarosFile) -> usize {
    let items = file_items(db, file);
    let marks = items.all_items().map(|item| {
        let id = ItemId::new(db, item.key.clone());
        usize::from(item.has_lost_part)
            + marks_in(&body(db, id))
            + marks_in(&signature_body(db, id))
    });
    marks.sum()
}

/// How many marks the file `text` at `path` has, if it's a Laros file with no syntax error.
fn marks_in_file(path: &str, text: &str) -> Option<usize> {
    let mut db = LarosDb::default();
    let path = FilePath::new(path).ok()?;
    db.set_file(path.clone(), text);
    let file = db.laros_file(&path)?;
    let is_right = parse(&db, file).errors().is_empty() && validate(&db, file).is_empty();
    is_right.then(|| marks_of(&db, file))
}

#[test]
fn nothing_in_correct_code_has_a_mark_of_something_lost() {
    let files = apps().into_iter().flat_map(|(_, files)| files);
    let examples = corpus().iter().map(|example| {
        let path = example
            .path
            .clone()
            .unwrap_or(String::from("lib/a.component.lr"));
        (path, example.text.clone())
    });
    let (mut tried, mut wrong) = (0, Vec::new());
    for (path, text) in files.chain(examples) {
        let Some(marks) = marks_in_file(&path, &text) else {
            continue;
        };
        tried += 1;
        if marks > 0 {
            wrong.push(format!("{marks} in {path}:\n{text}"));
        }
    }
    assert!(tried > 1_000, "only {tried} texts");
    assert!(
        wrong.is_empty(),
        "{} of {tried}:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// The check above finds a mark of each kind. A map's entry has two: its key's and its value's. A list that
/// lacks its closing bracket has one more, and one that never has a bracket of its own has none.
#[test]
fn each_mark_of_something_lost_is_counted() {
    let in_a_function = [
        ("a =", 1),
        ("f(1 2)", 1),
        ("f([1 2])", 1),
        ("f(T { ...a })", 1),
        ("f({ ...a, \"b\": 1 })", 2),
        ("f(<p {...a}>b</p>)", 1),
        ("f(1, \"abc, 2)", 1),
        ("f(1, f(\"a\", 2)", 1),
        ("f([1, \"abc, 2])", 2),
        ("a = T { b: \"abc, c: 2 }", 1),
        // The key `"b: 2 }"` has no value.
        ("a = { \"a\": 1, \"b: 2 }", 3),
        ("f(<p a=\"1 b=2>c</p>)", 2),
        ("f(<br>, <input disabled>, (n) => n)", 0),
        ("after(5s) { f() }", 0),
        ("everyFrame(number dt) { f(dt) }", 0),
    ]
    .map(|(line, marks)| (format!("function void g() {{\n  {line}\n}}\n"), marks));
    let declarations = [
        ("record T { []string a }", 1),
        ("record T extends B { string a }", 1),
        ("collection C from \"c/*.md\" { []string a }", 1),
        ("union T = \"small\" | \"large\"", 1),
        ("interface T { foo bar baz }", 1),
        ("impl T { foo bar baz }", 1),
        ("record T { string a,, string b }", 0),
        ("record T { string a string b }", 0),
        ("union T = A || B", 0),
        ("impl T {\n  function void a() { }\n  +\n}", 0),
        // An error in a function's body takes nothing out of what's around it.
        ("impl T { function void a() { f(1 2) } }", 1),
    ]
    .map(|(text, marks)| (format!("{text}\n"), marks));
    for (text, marks) in in_a_function.into_iter().chain(declarations) {
        let mut db = LarosDb::default();
        let path = FilePath::new("lib/a.lr").expect("a valid path");
        db.set_file(path.clone(), text.as_str());
        let file = db.laros_file(&path).expect("a Laros file");
        assert_eq!(marks_of(&db, file), marks, "{text}");
    }
}
