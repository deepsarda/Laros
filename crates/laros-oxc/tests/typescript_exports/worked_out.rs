//! Types that only TypeScript can work out, each with the text that a message about it shows, and those that nothing
//! is known of.

use laros_oxc::js::{JsExport, JsType};
use laros_oxc::read_typescript;

use super::check;

/// The right column of the table in Compiler → 11. Type checking → At a package's and a binding file's boundary.
const FORMS: &[&str] = &[
    "typeof rows",
    "typeof rows.$inferSelect",
    "keyof Row",
    "Row[\"id\"]",
    "Row extends string ? number : boolean",
    "{ [Key in keyof Row]: string }",
    "`id_${string}`",
];

/// The types that TypeScript has for making one of another: its handbook, "Utility Types".
const UTILITIES: &[&str] = &[
    "Awaited<Promise<Row>>",
    "Partial<Row>",
    "Required<Row>",
    "Readonly<Row>",
    "Record<string, Row>",
    "Pick<Row, \"id\">",
    "Omit<Row, \"id\">",
    "Exclude<Row, null>",
    "Extract<Row, null>",
    "NonNullable<Row>",
    "Parameters<typeof find>",
    "ConstructorParameters<typeof Store>",
    "ReturnType<typeof find>",
    "InstanceType<typeof Store>",
    "NoInfer<Row>",
    "ThisParameterType<typeof find>",
    "OmitThisParameter<typeof find>",
    "ThisType<Row>",
    "Uppercase<\"id\">",
    "Lowercase<\"id\">",
    "Capitalize<\"id\">",
    "Uncapitalize<\"id\">",
];

/// The type of the export `it` of `text`.
fn type_of_it(text: &str) -> Option<JsType> {
    let mut file = read_typescript(text).expect("correct TypeScript");
    let JsExport { ty, value, .. } = file.exports.remove("it").expect("the export");
    assert_eq!(value, None, "{text}");
    ty
}

#[test]
fn a_type_that_typescript_works_out_keeps_its_text() {
    for form in FORMS.iter().chain(UTILITIES) {
        let answer = type_of_it(&format!(
            "type Row = {{ id: string }};\nexport type it = {form};"
        ));
        assert_eq!(
            answer,
            Some(JsType::WorkedOut((*form).to_owned())),
            "{form}"
        );
    }
}

/// Everything around it is read, as in the message about `Promise<Partial<PostRow>>`, and an alias leads to it. So
/// are the types that a utility type is given.
#[test]
fn a_type_that_typescript_works_out_inside_another() {
    check(&[(
        "type PostRow = { id: string; title: string };
         type Draft = Partial<PostRow>;
         type Titles = { title: PostRow[\"title\"]; count: number };
         export async function draftOf(id: string): Promise<Partial<PostRow>> {}
         export function save(id: string, draft: Draft | null, ...parts: (keyof PostRow)[]): Titles {}",
        "\
export draftOf value draftOf
export save value save
PostRow
  id: string
  title: string
Titles
  title: worked-out(PostRow[\"title\"])
  count: number
draftOf
  (id: string): Promise<worked-out(Partial<PostRow>)>
save
  (id: string, draft: (worked-out(Partial<PostRow>) | null), ...parts: Array<worked-out(keyof PostRow)>): Titles
",
    )]);
}

#[test]
fn the_text_of_a_type_is_one_line_without_comments() {
    check(&[(
        "export type Part = Pick<Row,
           // what a list shows
           \"id\" |
             \"title\">;
         type Row = { id: string; title: string };",
        "\
export Part type worked-out(Pick<Row, \"id\" | \"title\">)
Row
  id: string
  title: string
",
    )]);
}

/// The text is empty where no type is written.
#[test]
fn an_export_without_a_written_type() {
    check(&[(
        "export const users = table(\"users\", { id: text() });
         export const { rows, one: first } = helpers();
         export const [size] = sizes;
         export const limits = [5];
         export function find(id, title: string, pages = [1]) { return id }
         export const open = async (id: string) => id;
         export type Row = { id; title: string };",
        "\
export Row type Row
export find value find
export first value worked-out()
export limits value worked-out()
export open value open
export rows value worked-out()
export size value worked-out()
export users value worked-out()
Row
  id: worked-out()
  title: string
find
  (id: worked-out(), title: string, pages?: worked-out()): worked-out()
open
  (id: string): worked-out()
",
    )]);
}

/// "A plain literal says its own type: `export const limit = 5` is a `number`, `name = \"SlugTaken\"` in a class a `string`,
/// and so is the parameter in `greet(name = \"you\")`" (Language specification → Modules → Binding files, rule 1).
#[test]
fn a_plain_literal_says_its_own_type() {
    check(&[
        (
            "export const limit = 5, least = -0.5, title = \"a\", line = `b`, on = true;
             export let off = false;
             export function greet(name = \"you\", times = 2): void {}
             export const wave = (loud = true): void => {};
             export class SlugTaken {
               name = \"SlugTaken\"; readonly tries = 3; static made = 0;
               constructor(readonly code = -1, by = `me`) {}
             }",
            "\
export SlugTaken type SlugTaken value `typeof SlugTaken`
export greet value greet
export least value number
export limit value number
export line value string
export off value boolean, can change
export on value boolean
export title value string
export wave value wave
SlugTaken
  name: string
  tries: number
  code: number
greet
  (name?: string, times?: number): void
`typeof SlugTaken`
  made: number
  new (code?: number, by?: string): SlugTaken
wave
  (loud?: boolean): void
",
        ),
        // A type that's written counts, and not the value behind it.
        (
            "type Kind = \"pay\" | \"get\";
             export const kind: Kind = \"pay\";
             export function pick(kind: Kind = \"get\", size: number | null = 5): void {}",
            "\
export kind value (\"pay\" | \"get\")
export pick value pick
pick
  (kind?: (\"pay\" | \"get\"), size?: (number | null)): void
",
        ),
    ]);
}

/// "Any longer value without a written type, like `[1, 2]`, `a + b` and `load()`" (Compiler → 11. Type checking → At a
/// package's and a binding file's boundary).
#[test]
fn a_longer_value_says_no_type() {
    check(&[(
        "export const sizes = [1, 2], sum = 1 + 2, all = load(), line = `a ${all}`, by = { id: 1 };
         export const off = !true, none = null, left = -sum;
         export function greet(name = \"a\" + 1): void {}
         export class Draft { tags = []; at = new Date(); text = String(1); }",
        "\
export Draft type Draft value `typeof Draft`
export all value worked-out()
export by value worked-out()
export greet value greet
export left value worked-out()
export line value worked-out()
export none value worked-out()
export off value worked-out()
export sizes value worked-out()
export sum value worked-out()
Draft
  tags: worked-out()
  at: worked-out()
  text: worked-out()
greet
  (name?: worked-out()): void
`typeof Draft`
  new (): Draft
",
    )]);
}

/// A name of TypeScript's own means the file's type where the file declares or imports one.
#[test]
fn a_type_of_the_file_with_the_name_of_a_utility() {
    check(&[(
        "import type { Pick } from \"./picks\";
         type Record = { id: string };
         export function find(pick: Pick): Record {}",
        "\
export find value find
Record
  id: string
find
  (pick: \"./picks\".Pick): Record
",
    )]);
}

/// These are written out, but nothing is read of them yet. What stands around them is.
#[test]
fn a_type_that_is_not_read_yet() {
    check(&[
        (
            "export type Row = {
               make: new () => Date;
               both: { id: string } & { title: string };
               items: { [at: number]: number };
               mixed: [string, number]; rest: [string, ...string[]]; none: [];
               other: import(\"./rows\").Row; never: never;
               after: string;
             };",
            "\
export Row type Row
Row
  make: unread
  both: unread
  items: unread
  mixed: unread
  rest: unread
  none: unread
  other: unread
  never: unread
  after: string
",
        ),
        (
            "export interface Open { [at: number]: string }
             export enum Kind { Book }
             export namespace Names { export const a = 1 }",
            "\
export Kind type unread value unread
export Names type unread value unread
export Open type unread
",
        ),
        // Of two types that aren't read, nobody knows that they're the same, so neither is a list.
        (
            "export type Pair = [name: string, count: number];
             export type State = [() => string, (text: string) => void];",
            "\
export Pair type unread
export State type unread
",
        ),
        // It has no end if it's read through.
        (
            "export type Tree = string | Tree[];",
            "export Tree type (string | Array<unread>)\n",
        ),
    ]);
}
