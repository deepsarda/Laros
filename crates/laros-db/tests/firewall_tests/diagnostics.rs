//! End-to-end `front_end_diagnostics`, `style_css`, and `docs` query tests asserting
//! exact `Diagnostic` structs: codes, `Anchor::Syntax` byte ranges, `Diagnostic::chain`
//! (`Link`) for `F005`/`F006`/`F009`, safe `Edit` changes, and `S030`/`S027`/`S028`/`S031`.

use laros_base::{TextRange, TextSize};
use laros_db::{ItemId, LarosDb, body, docs, file_items, front_end_diagnostics, style_css};
use laros_diagnostics::{Anchor, Change, Code, Edit, Link, Place};

use crate::{TODO_ITEM_SRC, fp};

fn range_of(src: &str, needle: &str) -> TextRange {
    let start = src
        .find(needle)
        .unwrap_or_else(|| panic!("needle `{needle}` not found in source")) as u32;
    TextRange::new(
        TextSize::from(start),
        TextSize::from(start + needle.len() as u32),
    )
}

#[test]
fn end_to_end_front_end_diagnostics_style_css_and_docs_queries() {
    let mut db = LarosDb::new();
    let comp_path = fp("routes/todos/todo-item.component.lr");
    let bad_page_path = fp("routes/todos/Page.lr");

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
    let page_sf = db.set_file(bad_page_path.clone(), page_src);
    let fl = db.file_list();

    // Verify `style_css` query strips comment and maps `.note` back to exact file bytes.
    let comp_items = file_items(&db, comp_sf);
    let comp_id = ItemId::new(&db, comp_items.items[0].key.clone());
    let sc = style_css(&db, fl, comp_id).expect("style block extracted");
    assert_eq!(sc.css, "\n    \n    .note { color: red; }\n  ");
    let note_off = sc.css.find(".note").expect(".note") as u32;
    let file_range = sc
        .map_range_to_file(TextRange::new(
            TextSize::from(note_off),
            TextSize::from(note_off + 5),
        ))
        .expect("mapped range");
    assert_eq!(file_range, range_of(TODO_ITEM_SRC, ".note"));

    // Verify `docs` and `body` queries on `TodoItem`.
    assert_eq!(
        docs(&db, fl, comp_id).as_deref(),
        Some("Renders one todo row.")
    );
    assert_eq!(body(&db, fl, comp_id).diagnostics, vec![]);

    // Verify `front_end_diagnostics` collects ALL stages in exact order with exact anchors,
    // safe edits, and provenance chain links (`F005`, `F006`, `F009`).
    let diags = front_end_diagnostics(&db, fl, page_sf);
    let codes: Vec<Code> = diags.iter().map(|d| d.code).collect();
    assert_eq!(
        codes,
        vec![
            Code::F001,
            Code::F003,
            Code::S030,
            Code::F005,
            Code::F006,
            Code::F008,
            Code::F009,
        ]
    );

    // 0: F001 (`Page.lr` wrong case, safe Rename edit).
    assert_eq!(diags[0].anchor, Anchor::File(bad_page_path.clone()));
    assert_eq!(
        diags[0].edit,
        Some(Edit {
            changes: vec![Change::Rename {
                file: bad_page_path.clone(),
                to: fp("routes/todos/page.lr"),
            }]
            .into(),
            safe: true,
        })
    );

    // 1: F003 (`"./Todo-Item.component"` wrong case, safe Replace edit on exact string range).
    let bad_import_range = range_of(page_src, "\"./Todo-Item.component\"");
    assert_eq!(
        diags[1].anchor,
        Anchor::Syntax {
            file: bad_page_path.clone(),
            range: bad_import_range,
        }
    );
    assert_eq!(
        diags[1].edit,
        Some(Edit {
            changes: vec![Change::Text {
                at: Anchor::Syntax {
                    file: bad_page_path.clone(),
                    range: bad_import_range,
                },
                place: Place::Replace,
                text: String::from("\"./todo-item.component\""),
            }]
            .into(),
            safe: true,
        })
    );

    // 2: S030 (multi-line string mixed tab/space indentation anchored on the string literal).
    let ml_range = range_of(page_src, "\"\"\"\n  ok\n\tmixed\n  \"\"\"");
    assert_eq!(
        diags[2].anchor,
        Anchor::Syntax {
            file: bad_page_path.clone(),
            range: ml_range,
        }
    );

    // 3: F005 (redeclared `a`) carries `Link` pointing back to param `a` ("first declared here").
    let param_a_pos = page_src.find("string a = b").unwrap() as u32 + "string ".len() as u32;
    let param_a_range =
        TextRange::new(TextSize::from(param_a_pos), TextSize::from(param_a_pos + 1));
    let dup_a_pos = page_src.find("string a = \"dup\"").unwrap() as u32 + "string ".len() as u32;
    let dup_a_range = TextRange::new(TextSize::from(dup_a_pos), TextSize::from(dup_a_pos + 1));
    assert_eq!(
        diags[3].anchor,
        Anchor::Syntax {
            file: bad_page_path.clone(),
            range: dup_a_range,
        }
    );
    assert_eq!(
        diags[3].chain.as_ref(),
        &[Link {
            at: Anchor::Syntax {
                file: bad_page_path.clone(),
                range: param_a_range,
            },
            text: "a".into(),
            note: "first declared here".into(),
        }]
    );

    // 4: F006 (`later` used before declaration) carries `Link` ("declared below here").
    let later_use_pos =
        page_src.find("number y = later").unwrap() as u32 + "number y = ".len() as u32;
    let later_use_range = TextRange::new(
        TextSize::from(later_use_pos),
        TextSize::from(later_use_pos + "later".len() as u32),
    );
    let later_decl_pos = page_src.find("number later = 1").unwrap() as u32 + "number ".len() as u32;
    let later_decl_range = TextRange::new(
        TextSize::from(later_decl_pos),
        TextSize::from(later_decl_pos + "later".len() as u32),
    );
    assert_eq!(
        diags[4].anchor,
        Anchor::Syntax {
            file: bad_page_path.clone(),
            range: later_use_range,
        }
    );
    assert_eq!(
        diags[4].chain.as_ref(),
        &[Link {
            at: Anchor::Syntax {
                file: bad_page_path.clone(),
                range: later_decl_range,
            },
            text: "later".into(),
            note: "declared below here".into(),
        }]
    );

    // 5: F008 (`Math` replaced JS built-in).
    assert_eq!(
        diags[5].anchor,
        Anchor::Syntax {
            file: bad_page_path.clone(),
            range: range_of(page_src, "Math"),
        }
    );

    // 6: F009 (`string a = b` reads later param `b`) carries `Link` ("declared after this default").
    let b_use_pos = page_src.find("string a = b").unwrap() as u32 + "string a = ".len() as u32;
    let b_use_range = TextRange::new(TextSize::from(b_use_pos), TextSize::from(b_use_pos + 1));
    let b_decl_pos = page_src.find("string b = \"\"").unwrap() as u32 + "string ".len() as u32;
    let b_decl_range = TextRange::new(TextSize::from(b_decl_pos), TextSize::from(b_decl_pos + 1));
    assert_eq!(
        diags[6].anchor,
        Anchor::Syntax {
            file: bad_page_path.clone(),
            range: b_use_range,
        }
    );
    assert_eq!(
        diags[6].chain.as_ref(),
        &[Link {
            at: Anchor::Syntax {
                file: bad_page_path,
                range: b_decl_range,
            },
            text: "b".into(),
            note: "declared after this default".into(),
        }]
    );
}

#[test]
fn front_end_diagnostics_surfaces_structural_validation_codes_s027_s028_s031() {
    let mut db = LarosDb::new();
    let path = fp("routes/invalid/page.lr");
    let src = concat!(
        "page Invalid() {\n",
        "  mut number n = 1\n",
        "  head { title: \"Late\" }\n",
        "  style { .a { color: red; } }\n",
        "  <p>@{ n = 2; n }</p>\n",
        "}\n",
    );
    let sf = db.set_file(path.clone(), src);
    let fl = db.file_list();

    let diags = front_end_diagnostics(&db, fl, sf);
    let codes: Vec<Code> = diags.iter().map(|d| d.code).collect();
    assert_eq!(codes, vec![Code::S027, Code::S028, Code::S031]);

    // S027: `head` keyword after another statement in page body.
    assert_eq!(
        diags[0].anchor,
        Anchor::Syntax {
            file: path.clone(),
            range: range_of(src, "head"),
        }
    );

    // S028: `style` keyword not last in page body.
    assert_eq!(
        diags[1].anchor,
        Anchor::Syntax {
            file: path.clone(),
            range: range_of(src, "style"),
        }
    );

    // S031: assignment `n = 2` inside `@{ ... }` insertion.
    assert_eq!(
        diags[2].anchor,
        Anchor::Syntax {
            file: path,
            range: range_of(src, "n = 2"),
        }
    );
}
