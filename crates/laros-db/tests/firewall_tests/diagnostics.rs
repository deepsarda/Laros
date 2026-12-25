//! End-to-end `front_end_diagnostics`, `style_css` and `docs`: every diagnostic of a file, in
//! the order the stages report them, read as a reader sees it, through [`DbLocate`]: its code,
//! the bytes its anchor names and the text there, its message and fix with their places, and
//! its edit (`crate::Shown`).

use laros_base::{TextRange, TextSize};
use laros_db::{ItemId, LarosDb, body, docs, file_items, front_end_diagnostics, style_css};
use laros_diagnostics::Code;
use laros_diagnostics::words::Place;

use crate::{Shown, TODO_ITEM_SRC, fp, nth_range, row_says, shown};

fn range_of(src: &str, needle: &str) -> TextRange {
    let start = src
        .find(needle)
        .unwrap_or_else(|| panic!("needle `{needle}` not found in source")) as u32;
    TextRange::new(
        TextSize::from(start),
        TextSize::from(start + needle.len() as u32),
    )
}

/// One expected diagnostic, at the `nth` `needle` of `src` in `file`.
#[allow(clippy::too_many_arguments)]
fn at(
    code: Code,
    file: &str,
    src: &str,
    needle: &str,
    nth: usize,
    message: &str,
    fix: &str,
    edit: Option<(Vec<String>, bool)>,
) -> Shown {
    Shown {
        code,
        at: (file.to_owned(), Some(nth_range(src, needle, nth))),
        text: Some(needle.to_owned()),
        message: message.to_owned(),
        fix: fix.to_owned(),
        edit,
    }
}

#[test]
fn end_to_end_front_end_diagnostics_style_css_and_docs_queries() {
    let mut db = LarosDb::new();
    let comp_path = fp("routes/todos/todo-item.component.lr");
    let page = "routes/todos/Page.lr";

    let page_src = concat!(
        "import { TodoItem } from \"./Todo-Item.component\"\n",
        "page Todos(string a = b, string b = \"\") {\n",
        "  string a = \"dup\"\n",
        "  number y = later\n",
        "  number later = 1\n",
        "  number x = Math.max(1, 2)\n",
        "  string badMl = \"\"\"\n",
        "  ok\n",
        "\tmixed\n",
        "  \"\"\"\n",
        "  <h1>@{a} @{y} @{x} @{badMl}</h1>\n",
        "}\n",
    );

    let comp_sf = db.set_file(comp_path, TODO_ITEM_SRC);
    let page_sf = db.set_file(fp(page), page_src);

    // `style_css` strips the comment and maps `.note` back to its bytes in the file.
    let comp_items = file_items(&db, comp_sf.laros(&db).expect("a Laros file"));
    let comp_id = ItemId::new(&db, comp_items.items[0].key.clone());
    let sc = style_css(&db, comp_id).expect("style block extracted");
    assert_eq!(sc.css, "\n    \n    .note { color: red; }\n  ");
    let note_off = sc.css.find(".note").expect(".note") as u32;
    let file_range = sc
        .map
        .map_range(TextRange::new(
            TextSize::from(note_off),
            TextSize::from(note_off + 5),
        ))
        .expect("mapped range");
    assert_eq!(file_range, range_of(TODO_ITEM_SRC, ".note"));

    // `docs` and `body` of `TodoItem`.
    assert_eq!(docs(&db, comp_id).as_deref(), Some("Renders one todo row."));
    assert_eq!(body(&db, comp_id).diagnostics, vec![]);

    // Every stage's errors, in stage order: the file's name, its imports, then the page's
    // block body (lowering, then resolution), then its signature.
    let ml = "\"\"\"\n  ok\n\tmixed\n  \"\"\"";
    let [math, use_math] = row_says("Math", Place::Name);
    assert_eq!(
        shown(
            &db,
            &front_end_diagnostics(&db, page_sf.laros(&db).expect("a Laros file"))
        ),
        vec![
            // Imports, "Letter case counts": "routes/about/Page.lr is named like page.lr in
            // another letter case, so it isn't the page of /about."
            Shown {
                code: Code::F020,
                at: (page.to_owned(), None),
                text: None,
                message: String::from(
                    "routes/todos/Page.lr is named like page.lr in another letter case, so it isn't the page of /todos"
                ),
                fix: String::from("Rename it to page.lr. laros fix renames it."),
                edit: Some((
                    vec![String::from(
                        "rename routes/todos/Page.lr to routes/todos/page.lr"
                    )],
                    true
                )),
            },
            at(
                Code::F003,
                page,
                page_src,
                "\"./Todo-Item.component\"",
                0,
                "./Todo-Item.component names the file routes/todos/todo-item.component.lr in another letter case",
                "Write \"./todo-item.component\". laros fix writes it.",
                Some((
                    vec![format!(
                        "replace {:?} with \"./todo-item.component\"",
                        nth_range(page_src, "\"./Todo-Item.component\"", 0)
                    )],
                    true
                )),
            ),
            // At the whole string.
            at(
                Code::S064,
                page,
                page_src,
                ml,
                0,
                "line 3 of this string is indented with a tab, and line 2 with spaces, so they share no indentation",
                "Indent every line of the string the same way: all tabs, or all spaces.",
                None,
            ),
            // Scope: "`title` is already declared: it's a parameter of `add`."
            at(
                Code::F005,
                page,
                page_src,
                "a",
                // The `a` of `page`, of `string a = b`, then of `string a = "dup"`.
                2,
                "`a` is already declared: it's a parameter of `Todos`",
                "Give this one another name.",
                None,
            ),
            // Scope: "`toggle` isn't declared yet: it's declared below, at basket.component.lr:5."
            at(
                Code::F006,
                page,
                page_src,
                "later",
                0,
                "`later` isn't declared yet: it's declared below, at routes/todos/Page.lr:5",
                "Move its declaration above this line.",
                None,
            ),
            // Scopes inside a body: `Math.max(a, b)`'s one error names `math`.
            at(
                Code::F008,
                page,
                page_src,
                "Math",
                0,
                &math,
                &use_math,
                Some((
                    vec![format!(
                        "replace {:?} with math",
                        nth_range(page_src, "Math", 0)
                    )],
                    true,
                )),
            ),
            // Scope: "the default of `first` reads `last`, a parameter written after it."
            at(
                Code::F009,
                page,
                page_src,
                "b",
                0,
                "the default of `a` reads `b`, a parameter written after it",
                "Move `b` before `a`, or work the value out in the body.",
                None,
            ),
        ]
    );
}

#[test]
fn front_end_diagnostics_surfaces_late_head_non_trailing_style_and_insertion_assignment() {
    let mut db = LarosDb::new();
    let page = "routes/invalid/page.lr";
    let src = concat!(
        "page Invalid() {\n",
        "  mut number n = 1\n",
        "  head { title: \"Late\" }\n",
        "  style { .a { color: red; } }\n",
        "  <p>@{ n = 2; n }</p>\n",
        "}\n",
    );
    let sf = db.set_file(fp(page), src);
    let at = |code, needle: &str, message: &str, fix: &str| {
        at(code, page, src, needle, 0, message, fix, None)
    };
    assert_eq!(
        shown(
            &db,
            &front_end_diagnostics(&db, sf.laros(&db).expect("a Laros file"))
        ),
        vec![
            // Declarations → Components, pages and layouts → The body, rule 2's errors.
            at(
                Code::S027,
                "head",
                "head must come first in a page's or a layout's body, and here something stands above it",
                "Move head { … } to the top of the body.",
            ),
            at(
                Code::S028,
                "style",
                "style must come last in a body, and here something stands below it",
                "Move style { … } to the end of the body, and keep one style block per body.",
            ),
            // Markup → Inserting values: "a @{ } block holds constants and then its value, so
            // `count += 1` can't stand here. Code inside markup can't change variables."
            at(
                Code::S031,
                "n = 2",
                "a @{ } block holds constants and then its value, so `n = 2` can't stand here. Code inside markup can't change variables",
                "Compute what you need above the markup, or change it in a handler, like on:click=@{() => count += 1}.",
            ),
        ]
    );
}

/// A missing name is an error at the import's name, and a second declaration of a name at the
/// second one's name: in the order the file writes them, the import first.
#[test]
fn front_end_diagnostics_anchors_missing_export_on_import_spec_and_duplicate_item() {
    let mut db = LarosDb::new();
    let page = "routes/shop/page.lr";
    db.set_file(
        fp("routes/shop/todo-item.component.lr"),
        "component TodoItem() { <li /> }\n",
    );
    let page_src = concat!(
        "import { MissingExport } from \"./todo-item.component\"\n",
        "function number helper() { return 1 }\n",
        "function number helper() { return 2 }\n",
        "page Shop() { <h1>Shop</h1> }\n",
    );
    let page_sf = db.set_file(fp(page), page_src);
    assert_eq!(
        shown(
            &db,
            &front_end_diagnostics(&db, page_sf.laros(&db).expect("a Laros file"))
        ),
        vec![
            // What a module shares: "db/todos.lr declares no Tod." / "It shares Todo and
            // NewTodo. Did you mean Todo?", with no line where no name is close.
            at(
                Code::F028,
                page,
                page_src,
                "MissingExport",
                0,
                "routes/shop/todo-item.component.lr declares no MissingExport",
                "It shares TodoItem.",
                None,
            ),
            at(
                Code::F005,
                page,
                page_src,
                "helper",
                1,
                "`helper` is already declared: it's a function declared at routes/shop/page.lr:2",
                "Give this one another name.",
                None,
            ),
        ]
    );
}

/// A parameter's unknown type is one error, from the signature, not one more from the block
/// that reads the parameter.
#[test]
fn front_end_diagnostics_does_not_duplicate_unknown_parameter_type_errors() {
    let mut db = LarosDb::new();
    let path = "lib/param-types.component.lr";
    let src = concat!(
        "function void greet(Bogus x) {}\n",
        "component Card(Date d) { <p>hi</p> }\n",
    );
    let sf = db.set_file(fp(path), src);
    let [date, use_a_date_type] = row_says("Date", Place::Type);
    assert_eq!(
        shown(
            &db,
            &front_end_diagnostics(&db, sf.laros(&db).expect("a Laros file"))
        ),
        vec![
            // Scope: "no type named Ordr is declared or imported."
            at(
                Code::F034,
                path,
                src,
                "Bogus",
                0,
                "no type named Bogus is declared or imported",
                "Check the spelling, or import it: import { Bogus } from \"…\".",
                None,
            ),
            // API reference → 3.10: "`Date`, `Date.now()` | `time.now()` and the date types".
            at(
                Code::F034,
                path,
                src,
                "Date",
                0,
                &date,
                &use_a_date_type,
                None,
            ),
        ]
    );
}

/// A record's unknown field type and its second field of one name are each one error, with
/// no chain: the message says what the first `dup` is.
#[test]
fn front_end_diagnostics_reports_record_unknown_field_type_and_duplicate_field() {
    let mut db = LarosDb::new();
    let path = "lib/bad-record.lr";
    let src = concat!(
        "record Bad {\n",
        "  Bogus a\n",
        "  number dup\n",
        "  number dup\n",
        "}\n",
    );
    let sf = db.set_file(fp(path), src);
    assert_eq!(
        shown(
            &db,
            &front_end_diagnostics(&db, sf.laros(&db).expect("a Laros file"))
        ),
        vec![
            at(
                Code::F034,
                path,
                src,
                "Bogus",
                0,
                "no type named Bogus is declared or imported",
                "Check the spelling, or import it: import { Bogus } from \"…\".",
                None,
            ),
            at(
                Code::F005,
                path,
                src,
                "dup",
                1,
                "`dup` is already declared: it's a field of Bad",
                "Give this one another name.",
                None,
            ),
        ]
    );
}

/// A keyword where an import's name goes is the one error of the import and of what uses it,
/// through every stage: the local name after `as` is still declared, as a failed import's is. A
/// keyword imported by itself, or as the alias, is looked up nowhere, and an unknown name below may
/// be the one it lost: "while a declaration the name could mean has lost its own name to an error
/// … an unknown name in its scope gets no error of its own" (Compiler → 10. The front end → Scopes
/// inside a body, item 4).
#[test]
fn a_keyword_in_an_import_is_its_one_error_through_every_stage() {
    let keyword_if = |src: &str, nth: usize| {
        at(
            Code::S095,
            "routes/page.lr",
            src,
            "if",
            nth,
            "`if` is a keyword of the language, so it can't be a name",
            "Choose another name.",
            None,
        )
    };
    for (import, nth) in [
        ("import { if as x } from \"./helpers\"", 0),
        ("import { if } from \"./helpers\"", 0),
        ("import { helper as if } from \"./helpers\"", 0),
    ] {
        let mut db = LarosDb::new();
        db.set_file(
            fp("routes/helpers.lr"),
            "function string helper() { return \"\" }\n",
        );
        let src = format!("{import}\npage P() {{\n  <p>@{{x}}</p>\n}}\n");
        let sf = db.set_file(fp("routes/page.lr"), src.as_str());
        let file = sf.laros(&db).expect("a Laros file");
        let diagnostics = front_end_diagnostics(&db, file);
        assert_eq!(
            shown(&db, &diagnostics),
            [keyword_if(&src, nth)],
            "{import}"
        );
        let page = ItemId::new(&db, file_items(&db, file).items[0].key.clone());
        let page_body = body(&db, page);
        let exprs: Vec<_> = page_body.exprs.iter().map(|(id, _)| id).collect();
        let [x] = exprs[..] else {
            panic!("the use of x alone: {exprs:?}");
        };
        assert_eq!(
            laros_db::body_resolution(&db, page).expr_resolutions.get(x),
            Some(&laros_hir::Resolution::Unknown),
            "{import}"
        );
    }
}
