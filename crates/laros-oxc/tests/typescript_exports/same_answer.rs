//! What an edit may change without changing the answer, so that nothing behind it is checked again (Compiler → 9.
//! Incremental builds and the 50 ms target → The whole query graph, the row of `binding_exports`), and what it may not.

use laros_oxc::{TsFile, read_typescript};

use super::shown::shown;

const NOTES: &str =
    include_str!("../../../laros-db/tests/correct_programs/apps/notes/bindings/index.ts");
const SHOP: &str =
    include_str!("../../../laros-db/tests/correct_programs/apps/shop/bindings/db.ts");
const HABITS: &str =
    include_str!("../../../laros-db/tests/correct_programs/apps/habits/bindings/store.ts");

const POSTS: &str = "\
import type { Database } from \"./db\";
/** @nothrow */
export function slug(title: string): string {
  return title.toLowerCase();
}
export async function byAuthor(
  db: Database,
  author: string,
): Promise<{
  id: string;
  title: string;
}[]> {
  return db.all(author);
}
export type Draft = Partial<{
  title: string;
}>;
";

fn answer(text: &str) -> TsFile {
    let file = read_typescript(text).expect("correct TypeScript");
    assert!(!file.exports.is_empty());
    file
}

/// Compares the whole answers for the two texts.
fn assert_same(before: &str, after: &str) {
    assert_ne!(before, after, "the edit changes the text");
    let (before, now) = (answer(before), answer(after));
    assert_eq!(shown(&before), shown(&now), "after the edit to\n{after}");
    assert_eq!(before, now);
}

#[test]
fn a_comment_or_an_empty_line_anywhere() {
    for text in [NOTES, SHOP, HABITS, POSTS] {
        assert_same(text, &text.replace('\n', "\n\n"));
        assert_same(text, &text.replace('\n', " // größer 🙂\n"));
        assert_same(text, &text.replace('\n', "\n/* one\n   and two */\n"));
        assert_same(text, &format!("// The queries.\n\n{text}// The end."));
    }
}

#[test]
fn how_the_lines_end_and_a_byte_order_mark() {
    for text in [NOTES, SHOP, HABITS, POSTS] {
        assert!(!text.contains('\r'));
        assert_same(text, &text.replace('\n', "\r\n"));
        assert_same(text, &format!("\u{feff}{text}"));
        assert_same(text, &format!("{text}\n  \n"));
    }
}

#[test]
fn the_code_inside_a_function() {
    let edits = [
        ("return title.toLowerCase();", "return title.trim();"),
        ("return title.toLowerCase();", ""),
        (
            "return db.all(author);",
            "type Row = { id: number };\n  const rows: Row[] = await db.all(author);\n  return rows as never;",
        ),
    ];
    for (from, to) in edits {
        assert_same(POSTS, &POSTS.replace(from, to));
    }
}

#[test]
fn what_no_export_mentions() {
    let edits = [
        format!("import {{ and }} from \"drizzle-orm\";\n{POSTS}"),
        format!("{POSTS}type Row = {{ id: number }};\nlet made: Row | null = null;\n"),
        format!("{POSTS}/** @nothrow */\nfunction ready(): Promise<void> {{ return made }}\n"),
    ];
    for after in edits {
        assert_same(POSTS, &after);
    }
}

#[test]
fn the_order_of_the_declarations() {
    let types = "type Row = { id: Id };\ntype Id = string;\n";
    let functions = "export function a(): Row {}\nexport function b(row: Row): Id {}\n";
    let list = "export { c };\n";
    let last = "const c: Row[] = [];\n";
    let before = [types, functions, list, last].concat();
    assert_same(&before, &[last, list, functions, types].concat());
}

/// The answer has all that a caller goes by, so each of these changes it.
#[test]
fn an_edit_of_what_a_caller_goes_by_changes_the_answer() {
    let edits = [
        ("/** @nothrow */", "/** nothrow */"),
        ("slug(", "slugOf("),
        ("(title: string)", "(text: string)"),
        ("(title: string)", "(title?: string)"),
        ("(title: string)", "(title: string | null)"),
        ("title: string;\n}[]", "title?: string;\n}[]"),
        ("title: string;\n}[]", "title: number;\n}[]"),
        ("}[]>", "}>"),
        ("export type Draft", "type Draft"),
        ("Partial<", "Required<"),
        ("\"./db\"", "\"./database\""),
    ];
    let before = answer(POSTS);
    for (from, to) in edits {
        let after = POSTS.replace(from, to);
        assert_ne!(after, POSTS, "{from} stands in the text");
        assert_ne!(answer(&after), before, "{from} became {to}");
    }
}
