//! Texts that aren't TypeScript, each with the line at which the parser finds no way on.

use laros_oxc::{Broken, TsFile, read_typescript};

/// The line at which `text` is broken, or `None` where it's read.
fn broken_line(text: &str) -> Option<u32> {
    match read_typescript(text) {
        Ok(_) => None,
        Err(Broken { line }) => Some(line),
    }
}

fn check_lines(rows: &[(&str, u32)]) {
    let wrong: Vec<_> = rows
        .iter()
        .map(|&(text, line)| (text, Some(line), broken_line(text)))
        .filter(|(_, expected, line)| expected != line)
        .collect();
    assert!(
        wrong.is_empty(),
        "the text, its line and the one given: {wrong:#?}"
    );
}

#[test]
fn a_text_without_code_exports_nothing() {
    for text in [
        "",
        "\n",
        "\u{feff}",
        "// nothing yet",
        "/* nothing yet */\n",
        "export {};",
    ] {
        assert_eq!(read_typescript(text), Ok(TsFile::default()), "{text:?}");
    }
}

#[test]
fn the_line_of_a_mistake() {
    check_lines(&[
        ("export const = 1;\n", 1),
        (
            "export const a: string = 1;\nexport const b: = 2;\nexport const c = 3;\n",
            2,
        ),
        ("\n\nexport const a = 'it's';\n", 3),
        (
            "export type Row = {\n  id: string,\n  title string\n};\n",
            3,
        ),
        ("export function a() {\n  if (b {\n    c();\n  }\n}\n", 2),
        (
            "export function a() {\n  return;\n}}\nexport const b = 1;\n",
            3,
        ),
        (
            "export function a(\n  id: string\n  title: string,\n) {}\n",
            3,
        ),
        ("import { a } from \"./a\"\nimport { b } \"./b\"\n", 2),
        (
            "export const a = 1;\n<<<<<<< HEAD\nexport const b = 1;\n",
            2,
        ),
        // Laros in a `.ts` file, and markup, which only a `.tsx` file may have.
        (
            "import { a } from \"~/a\"\n\nexport record Row { string id }\n",
            3,
        ),
        ("const a = 1;\nexport const b = <p>a</p>;\n", 2),
    ]);
}

/// The file ends in the middle of something, so there's no way on at its end. The line is the last one, also where
/// it's empty.
#[test]
fn a_file_that_ends_in_the_middle() {
    let starts = [
        "export",
        "export {",
        "export { a",
        "export { a as",
        "export { a } from",
        "export * from",
        "export default",
        "export const",
        "export const a:",
        "export const a =",
        "export const a = (1",
        "export const a = [1,",
        "export const a = { b:",
        "export const a = b(",
        "export const a = b ?",
        "export const a = b +",
        "export const a = `b ${",
        "export const a = `b ${c",
        "export const a = (b: string): string =>",
        "export const a = async (b: string) => {",
        "export type A",
        "export type A =",
        "export type A = string |",
        "export type A = [string,",
        "export type A = Promise<",
        "export type A = Promise<string",
        "export type A = {",
        "export type A = {\n  id: string;",
        "export interface A",
        "export interface A {\n  id: string;",
        "export function",
        "export function a(",
        "export function a(b",
        "export function a(b:",
        "export function a(b: string):",
        "export function a(b: string): string {",
        "export function a(b: string): string {\n  return b;",
        "import",
        "import { a",
        "import { a } from",
        "import type { a",
    ];
    for start in starts {
        let last = start.lines().count() as u32;
        assert_eq!(broken_line(start), Some(last), "{start}");
        let with_more = format!("const before = 1;\n{start}\n");
        assert_eq!(broken_line(&with_more), Some(last + 2), "{with_more}");
    }
}

/// A text or a pattern that's never closed is broken where it starts, however much stands behind it.
#[test]
fn a_text_that_is_never_closed() {
    check_lines(&[
        (
            "const a = 1;\nexport const b = \"open\nexport const c = 1;\n",
            2,
        ),
        (
            "const a = 1;\nexport const b = 'open\nexport const c = 1;\n",
            2,
        ),
        (
            "const a = 1;\nexport const b = `open\nexport const c = 1;\n",
            2,
        ),
        (
            "const a = 1;\nexport const b = /open\nexport const c = 1;\n",
            2,
        ),
        (
            "const a = 1;\nimport { b } from \"./b\nexport const c = 1;\n",
            2,
        ),
        // Read on, each export behind it would be missing without a word.
        (
            "const a = 1;\n/** The open books.\nexport const b = 1;\n",
            2,
        ),
    ]);
}

/// A position counts the bytes of a text. Taken for a number of characters, it would lead to a later line here, and a
/// number of characters taken for one to an earlier line.
#[test]
fn characters_of_several_bytes_and_a_byte_order_mark_before_the_mistake() {
    let after = "\n".repeat(200);
    let before = "// größer 你好 🙂🙂🙂🙂🙂🙂🙂🙂🙂🙂🙂🙂\n\n\n\n\n\n\n\n";
    for line in [
        "export const = \"ä🙂\";",
        "export const a = \"ä🙂🙂🙂🙂🙂🙂🙂🙂\"; export const = 1;",
        "/* 🙂🙂🙂🙂🙂🙂🙂🙂 */ export const = 1;",
    ] {
        let text = format!("{before}{line}{after}");
        assert_eq!(broken_line(&text), Some(9), "{line}");
        let marked = format!("\u{feff}{text}");
        assert_eq!(broken_line(&marked), Some(9), "{line}, behind a mark");
        let returns = text.replace('\n', "\r\n");
        assert_eq!(broken_line(&returns), Some(9), "{line}, with CRLF");
    }
}

/// What the parser reads on after is for TypeScript's own checker, which `laros build` runs over the file.
#[test]
fn a_mistake_that_only_typescript_reports() {
    for text in [
        "let a = 1;\nlet a = 2;\nexport const b: string = \"\";",
        "export const b: string = 5;",
        "export const b: string = missing();",
        "return;\nexport const b: string = \"\";",
    ] {
        let expected = "export b value string\n";
        assert_eq!(super::shown::exports_of(text), expected, "{text}");
    }
}
