//! Binding files as people write them: three of whole apps, and one with the forms that these don't have.

use super::shown::exports_of;

macro_rules! file_of_an_app {
    ($path:literal) => {
        include_str!(concat!(
            "../../../laros-db/tests/correct_programs/apps/",
            $path
        ))
    };
}

#[test]
fn queries_of_a_shop_with_a_type_for_each_row() {
    let text = file_of_an_app!("shop/bindings/db.ts");
    insta::assert_snapshot!("shop", exports_of(text));
}

#[test]
fn queries_written_as_arrow_functions() {
    let text = file_of_an_app!("habits/bindings/store.ts");
    insta::assert_snapshot!("habits", exports_of(text));
}

#[test]
fn a_search_index_with_a_class_of_a_package() {
    let text = file_of_an_app!("notes/bindings/index.ts");
    insta::assert_snapshot!("notes", exports_of(text));
}

/// Every form at once: tables without a type, marked functions, overloads, generics, an interface, an import that's
/// exported again, other names and a default export.
const LIBRARY: &str = r#"
import postgres, { type Sql } from "postgres";
import type { Branch } from "./branches";
import * as schema from "./schema";
import { cache } from "./cache";

// The tables, which only the database's own tool reads.
export const books = schema.table("books", { id: schema.text() }); // no type
export const { loans, members } = schema.tables();

export type Database = Sql;
export type Page<T, Next = string | null> = { items: T[]; next: Next };
type Found<T> = Promise<T | null>;

/** A book, as its row has it. */
export interface BookRow {
  id: string;
  title: string; // as it's printed
  /** When it's due back. */
  due?: Date | null;
  readonly tags: string[];
  cover: Uint8Array;
}

export interface Shelf<T = BookRow> {
  readonly size: number;
  first(): T | undefined;
  sorted<Key extends string>(by: Key, down?: boolean): Shelf<T>;
}

export function connect(url: string): Database {
  return postgres(url);
}

/**
 * The number that's printed on a book.
 * @nothrow
 */
export function isbn(text: string): string {
  return text.replaceAll("-", ""); // it has no spaces
}

export async function find(db: Database, id: string): Found<BookRow> {
  const [row] = await db`select * from books where id = ${id}`; // one or none
  return (row as BookRow | undefined) ?? null;
}

export function count(db: Database): Promise<number>;
export function count(db: Database, title: string, limit?: number): Promise<{ title: string; count: number }[]>;
export async function count(db: Database, title?: string, limit = 10): Promise<unknown> {
  return title ? db`select title, count(*) from books limit ${limit}` : db`select count(*) from books`;
}

/** @nothrow */
export const pageOf = <T extends { id: string }>(items: T[], size = 20): Page<T> => ({
  items: items.slice(0, size),
  next: items[size]?.id ?? null,
});

export const byBranch: (db: Database, branch: Branch) => Promise<BookRow[]> = cache(async (db, branch) => []);
export const lend = async function (db: Database, ...ids: string[]): Promise<void> {};
export const limit: number = 5;
export const open = async (id: string) => ({ id });

function close(db: Database): Promise<void> {
  return db.end();
}

export type { Branch };
export { close as shut, find as default };
export * from "./members";
"#;

#[test]
fn every_form_of_an_export_in_one_file() {
    insta::assert_snapshot!("library", exports_of(LIBRARY));
}
