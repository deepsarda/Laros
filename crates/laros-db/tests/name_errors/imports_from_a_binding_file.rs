//! "Every export a Laros file imports has its type written", so "a type TypeScript has to work out … is an error at the
//! import, which says to write the type out" (Language specification → Modules → Binding files, rule 1). "An export no
//! Laros file imports needs no written type" (rule 4). Which forms count as written out is in Compiler → 11. Type
//! checking → At a package's and a binding file's boundary.

use laros_diagnostics::messages::{F028, F063};

use crate::common_errors::near_in_file;
use crate::{Expected, assert_errors, assert_no_errors, error};

const POSTS: &str = "bindings/posts.ts";

/// `name` is made of the type `found` of `file`.
fn worked_out(file: &str, name: &str, found: &str) -> Expected {
    error(F063::WorkedOut { file, name, found })
}

fn no_type(name: &str) -> Expected {
    error(F063::NoType { file: POSTS, name })
}

fn not_exported(name: &str) -> Expected {
    error(F028::NotExported { file: POSTS, name })
}

/// Checks a file that imports `names` from the binding file `posts`, and uses none of them.
#[track_caller]
fn assert_import(names: &str, posts: &str, expected: &[Expected]) {
    println!("{names}\n{posts}");
    let using = format!("import {names} from \"~/bindings/posts.ts\"\n");
    assert_errors(&[("lib/a.lr", &using), (POSTS, posts)], expected);
}

#[track_caller]
fn assert_imported(names: &str, posts: &str) {
    assert_import(names, posts, &[]);
}

/// The table's column "Worked out by TypeScript: the error at the Laros import", and beside each the same type written
/// out.
#[test]
fn a_type_that_typescript_works_out_is_named_at_the_import() {
    let row = "type PostRow = { id: string; title: string };\nconst posts = { id: \"\" };\n";
    for (found, written_out) in [
        ("Partial<PostRow>", "{ id?: string; title?: string }"),
        ("Pick<PostRow, \"id\">", "{ id: string }"),
        ("Omit<PostRow, \"id\">", "{ title: string }"),
        ("Record<string, number>", "{ [name: string]: number }"),
        ("Awaited<Promise<PostRow>>", "PostRow"),
        ("typeof posts", "{ id: string }"),
        ("typeof posts.id", "string"),
        ("keyof PostRow", "\"id\" | \"title\""),
        ("PostRow[\"id\"]", "string"),
        ("PostRow extends { id: string } ? string : number", "string"),
        (
            "{ [Key in keyof PostRow]: string }",
            "{ id: string; title: string }",
        ),
        ("`post_${string}`", "string"),
    ] {
        let draft = |ty: &str| {
            format!(
                "{row}export async function draftOf(id: string): Promise<{ty}> {{\n  throw id;\n}}\n"
            )
        };
        let says = worked_out(POSTS, "draftOf", found);
        assert_import("{ «draftOf» }", &draft(found), &[says]);
        assert_imported("{ draftOf }", &draft(written_out));
    }
}

/// "Each type it's made of": a parameter's, a field's, a value's, and what stands inside of another type.
#[test]
fn a_type_that_typescript_works_out_counts_wherever_the_export_has_it() {
    let found = "Partial<Row>";
    for (posts, name) in [
        ("export function save(draft: §): void {}\n", "save"),
        ("export const save = (draft: §): void => {};\n", "save"),
        ("export const first: § = {};\n", "first"),
        (
            "export function all(): Promise<§[]> { return Promise.resolve([]); }\n",
            "all",
        ),
        ("export function one(): § | null { return null; }\n", "one"),
        ("export type Draft = §;\n", "Draft"),
        ("export type Page = { items: §[] };\n", "Page"),
        ("export type Page = [§, number];\n", "Page"),
        ("export type Page = § & { size: number };\n", "Page"),
        ("export class Page { first!: §; }\n", "Page"),
        ("export interface Page { first: § }\n", "Page"),
        (
            "type Page = { first: § };\nexport function page(): Page { return { first: {} }; }\n",
            "page",
        ),
        ("export interface Page { get first(): § }\n", "Page"),
        (
            "export interface Page { size: number; [at: number]: § }\n",
            "Page",
        ),
        (
            "export function each(call: (draft: §) => void): void {}\n",
            "each",
        ),
        (
            "type Choose = () => §;\nexport const choose: Choose = () => ({});\n",
            "choose",
        ),
        (
            "export default function save(draft: §): void {}\n",
            "default",
        ),
    ] {
        let of = |ty: &str| format!("type Row = {{ id: string }};\n{}", posts.replace('§', ty));
        let (wrong, right) = if name == "default" {
            ("«it»".to_owned(), "it".to_owned())
        } else {
            (format!("{{ «{name}» }}"), format!("{{ {name} }}"))
        };
        assert_import(&wrong, &of(found), &[worked_out(POSTS, name, found)]);
        assert_imported(&right, &of("{ id?: string }"));
    }
}

/// What a parent has is a part of the type too.
#[test]
fn a_parent_that_typescript_works_out_is_named_at_the_import() {
    let of = |parent: &str| {
        format!(
            "interface Row {{ id: string }}\ninterface Title {{ title: string }}\nexport interface Page extends {parent} {{ size: number }}\n"
        )
    };
    for found in ["Partial<Row>", "Omit<Row, \"id\">"] {
        let says = worked_out(POSTS, "Page", found);
        assert_import("{ «Page» }", &of(&format!("Title, {found}")), &[says]);
    }
    assert_imported("{ Page }", &of("Title, Row"));
}

/// The file that's named is the one to change. The two files import from each other.
#[test]
fn a_type_that_typescript_works_out_may_stand_in_another_binding_file() {
    let using = "import { «draftOf», titleOf } from \"~/bindings/posts.ts\"\n";
    let posts = "\
import type { Draft, Title } from \"./rows.js\";
export type Post = { drafts: Draft[] };
export function draftOf(id: string): Draft | null { return null; }
export function titleOf(id: string): Title { return id; }
";
    let rows = |draft: &str| {
        format!(
            "\
import type {{ Post }} from \"./posts\";
type Row = {{ id: string }};
export type Title = string;
export type Draft = {{ post: Post; of: {draft} }};
"
        )
    };
    let (worked, written) = (rows("Partial<Row>"), rows("{ id?: string }"));
    assert_errors(
        &[
            ("lib/a.lr", using),
            (POSTS, posts),
            ("bindings/rows.ts", &worked),
        ],
        &[worked_out("bindings/rows.ts", "draftOf", "Partial<Row>")],
    );
    assert_no_errors(&[
        ("lib/a.lr", &using.replace(['«', '»'], "")),
        (POSTS, posts),
        ("bindings/rows.ts", &written),
    ]);
}

/// "Each has its type written out": the public fields, methods and getters of a class, and what its constructor takes.
/// "What's `private`, `protected` or a `#name` … needs none."
#[test]
fn a_class_has_the_type_of_everything_that_others_can_use() {
    for (wrong, right) in [
        ("tags = [];", "tags: string[] = [];"),
        ("static all = new Map();", "static all: string[] = [];"),
        ("say(text) {}", "say(text: string): void {}"),
        ("say(text: string) {}", "say(text: string): void {}"),
        (
            "say = (text: string) => text;",
            "say = (text: string): string => text;",
        ),
        (
            "get size() { return 1; }",
            "get size(): number { return 1; }",
        ),
        ("constructor(size) {}", "constructor(size: number) {}"),
        (
            "constructor(readonly size) {}",
            "constructor(readonly size: number) {}",
        ),
        ("tags = [];", "private tags = [];"),
        ("tags = [];", "#tags = [];"),
        ("tags = [];", "protected tags = [];"),
        ("say(text) {}", "private say(text) {}"),
        // Only the forms without the code are for others.
        ("say(text) {}", "say(text: string): void; say(text) {}"),
        // The code of a method has no types that anybody reads.
        (
            "say() { const tags = []; }",
            "say(): void { const tags = []; }",
        ),
    ] {
        let class = |member: &str| format!("export class Draft {{ {member} }}\n");
        assert_import("{ «Draft» }", &class(wrong), &[no_type("Draft")]);
        assert_imported("{ Draft }", &class(right));

        // The same where a function gives one, and the class isn't exported.
        let given = |member: &str| {
            format!("class Draft {{ {member} }}\nexport function draft(): Draft {{ throw 1; }}\n")
        };
        // What's on the class itself isn't part of its objects, and nor is what makes them.
        if !wrong.contains("static all") && !wrong.contains("constructor(size)") {
            assert_import("{ «draft» }", &given(wrong), &[no_type("draft")]);
        }
        assert_imported("{ draft }", &given(right));
    }
}

/// What a class has from the one that it extends is a part of it, and the file that's named is the one to change.
#[test]
fn a_class_has_the_type_of_everything_that_it_has_from_another() {
    let using = "import { «OutOfStock» } from \"~/bindings/posts.ts\"\n";
    let posts = "\
import { ShopError } from \"./base\";
export class OutOfStock extends ShopError { left: number = 0; }
";
    let base = |field: &str| {
        format!("export class ShopError extends Error {{ {field}; private log() {{}} }}\n")
    };
    let of_base = "bindings/base.ts";
    for (wrong, says) in [
        (
            "tags = []",
            error(F063::NoType {
                file: of_base,
                name: "OutOfStock",
            }),
        ),
        (
            "row: Partial<Error>",
            worked_out(of_base, "OutOfStock", "Partial<Error>"),
        ),
    ] {
        assert_errors(
            &[("lib/a.lr", using), (POSTS, posts), (of_base, &base(wrong))],
            &[says],
        );
    }
    assert_no_errors(&[
        ("lib/a.lr", &using.replace(['«', '»'], "")),
        (POSTS, posts),
        (of_base, &base("tags: string[] = []")),
    ]);

    // What the other class is given stands in this file.
    let shelf = |of: &str| {
        format!(
            "class Pages<T> {{ items: T[] = []; }}\nexport class Shelf extends Pages<{of}> {{}}\n"
        )
    };
    let found = "Omit<Error, \"stack\">";
    assert_import(
        "{ «Shelf» }",
        &shelf(found),
        &[worked_out(POSTS, "Shelf", found)],
    );
    assert_imported("{ Shelf }", &shelf("{ message: string }"));
}

#[test]
fn an_export_without_its_types_says_where_they_go() {
    for (wrong, right) in [
        (
            "export function slug(title) { return title; }\n",
            "export function slug(title: string): string { return title; }\n",
        ),
        (
            "export function slug(title: string) { return title; }\n",
            "export function slug(title: string): string { return title; }\n",
        ),
        (
            "export function slug(title): string { return title; }\n",
            "export function slug(title: string): string { return title; }\n",
        ),
        (
            "export const slug = (title: string) => title;\n",
            "export const slug = (title: string): string => title;\n",
        ),
        (
            "export const slug = [5];\n",
            "export const slug: number[] = [5];\n",
        ),
        (
            "export type slug = { title };\n",
            "export type slug = { title: string };\n",
        ),
    ] {
        assert_import("{ «slug» }", wrong, &[no_type("slug")]);
        assert_imported("{ slug }", right);
    }
    // An import under another name has its error at both, as one from a Laros file has.
    assert_import(
        "{ «slug as pathOf» }",
        "export const slug = [5];\n",
        &[no_type("slug")],
    );
}

/// "A plain literal says its own type", as a value, in a class, and as the default of a parameter. "Any longer value
/// without a written type" says none.
#[test]
fn a_plain_literal_needs_no_type() {
    for export in [
        "export const slug = §;\n",
        "export let slug = §;\n",
        "export function slug(kind = §): void {}\n",
        "export const slug = (kind = §): void => {};\n",
        "export class slug { kind = §; }\n",
        "export class slug { static kind = §; }\n",
        "export class slug { constructor(readonly kind = §) {} }\n",
        "export class slug { say(kind = §): void {} }\n",
    ] {
        for (longer, literal) in [
            ("[1, 2]", "1"),
            ("2 - 0.5", "-0.5"),
            ("load()", "\"load\""),
            ("`a ${load()}`", "`a`"),
            ("!true", "false"),
        ] {
            let of = |value: &str| export.replace('§', value);
            assert_import("{ «slug» }", &of(longer), &[no_type("slug")]);
            assert_imported("{ slug }", &of(literal));
        }
    }
}

#[test]
fn a_name_that_the_file_does_not_export() {
    let posts = "\
export type PostRow = { id: string };
export function postById(id: string): PostRow | null { return null; }
function draftOf(id: string): PostRow { return { id }; }
";
    // A slip in the name of one that's there.
    assert_import(
        "{ «postByld», PostRow }",
        posts,
        &[near_in_file(POSTS, "postByld", "postById")],
    );
    // One that's in the file, and isn't exported, and one that isn't in it.
    assert_import(
        "{ «draftOf», «remove» }",
        posts,
        &[not_exported("draftOf"), not_exported("remove")],
    );
    assert_import("{ «postById» }", "", &[not_exported("postById")]);
    assert_import("«posts»", posts, &[error(F028::NoDefault { file: POSTS })]);

    assert_imported("{ postById, PostRow }", posts);
    assert_imported(
        "{ draftOf }",
        &posts.replace("function draftOf", "export function draftOf"),
    );
    assert_imported(
        "{ draftOf as remove }",
        &format!("{posts}export {{ draftOf }};\n"),
    );
    assert_imported("posts", &format!("{posts}export default postById;\n"));
    // What another file exports may have any name.
    assert_imported("{ remove }", &format!("{posts}export * from \"./more\";\n"));
}

/// "An export of something from elsewhere … is what that binding file … exports", so the file that declares it is the one
/// to change. All the names of a file that only has such exports are known.
#[test]
fn an_export_from_another_file_has_its_error_in_the_file_that_declares_it() {
    let goods = "bindings/goods.ts";
    let declares = |rest: &str| {
        format!(
            "type Row = {{ id: string }};\nexport function find(id: string){rest} {{ throw id; }}\n"
        )
    };
    for posts in [
        "export { find } from \"./goods\";\n",
        "import { find } from \"./goods\";\nexport { find };\n",
    ] {
        println!("{posts}");
        let using = "import { «find» } from \"~/bindings/posts.ts\"\n";
        for (rest, says) in [
            (
                "",
                error(F063::NoType {
                    file: goods,
                    name: "find",
                }),
            ),
            (": Partial<Row>", worked_out(goods, "find", "Partial<Row>")),
        ] {
            assert_errors(
                &[
                    ("lib/a.lr", using),
                    (POSTS, posts),
                    (goods, &declares(rest)),
                ],
                &[says],
            );
        }
        let right = declares(": Row");
        assert_no_errors(&[
            ("lib/a.lr", &using.replace(['«', '»'], "")),
            (POSTS, posts),
            (goods, &right),
        ]);
        assert_errors(
            &[
                (
                    "lib/a.lr",
                    "import { «remove» } from \"~/bindings/posts.ts\"\n",
                ),
                (POSTS, posts),
                (goods, &right),
            ],
            &[not_exported("remove")],
        );
    }
}

/// The one error says where the file stops being TypeScript, and nothing is said of its names.
#[test]
fn a_file_that_is_not_typescript_has_an_error_with_its_line_at_each_import() {
    let broken = "\
export type PostRow = { id: string };

export function postById(id: string: PostRow | null {
  return null;
}
";
    let says = || {
        error(F063::Broken {
            file: POSTS,
            line: 3,
        })
    };
    let using = "\
import { postById, nope } from «\"~/bindings/posts.ts\"»
import posts from «\"~/bindings/posts.ts\"»
import * as all from «\"../bindings/posts.ts\"»
function string f() { return postById(\"a\").title + posts(1) + all.nope }
";
    assert_errors(
        &[("lib/a.lr", using), (POSTS, broken)],
        &[says(), says(), says()],
    );
    // As JavaScript is written today, with what TypeScript adds.
    let right = "\
export enum Color { Red, Green }
export type PostRow = { id: string };
const known = { a: 1 } satisfies { a: number };
export function postById(id: string): PostRow | null {
  using file = open(id);
  return known.a > 1 ? <PostRow>file : null;
}
";
    assert_imported("{ postById }", right);
}

/// "An export no Laros file imports needs no written type, like the starter's Drizzle tables", and neither does what
/// isn't exported. What a file exports from TypeScript's own types is written out where it's written directly.
#[test]
fn what_no_laros_file_imports_may_be_anything() {
    let posts = "\
import { sqliteTable, text } from \"drizzle-orm/sqlite-core\";
import type { LibSQLDatabase } from \"drizzle-orm/libsql\";
export const posts = sqliteTable(\"posts\", { id: text().primaryKey() });
export type Stored = typeof posts.$inferSelect;
export const draftOf = (id) => ({ id });
type Changes = Partial<Stored>;
export type Database = LibSQLDatabase;
export type PostRow = { id: string; at: Date | null; tags: Array<string>; cover?: Uint8Array };
export type Page<Item> = { items: Item[]; next?: string };
export async function postsOf(db: Database, author: string, ...ids: string[]): Promise<Page<PostRow>> {
  const changes: Changes = {};
  return { items: [] };
}
export async function remove(db: Database, id: string): Promise<void> {}
";
    assert_imported("{ postsOf, remove, Database, PostRow, Page }", posts);
    assert_import(
        "{ postsOf, «posts», «Stored», «draftOf» }",
        posts,
        &[
            no_type("posts"),
            worked_out(POSTS, "Stored", "typeof posts.$inferSelect"),
            no_type("draftOf"),
        ],
    );
}
