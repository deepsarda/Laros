//! The types that a file writes out, each as the plain data that's read of it.

use super::check;

#[test]
fn the_types_of_the_language_and_of_javascript() {
    check(&[
        (
            "export type Row = {
               text: string; count: number; done: boolean; none: null; missing: undefined;
               any: any; unknown: unknown; object: object; empty: {}; big: bigint; symbol: symbol;
               yes: true; five: 5; below: -1;
               when: Date; bytes: Uint8Array; buffer: Buffer; file: Blob;
             };",
            "\
export Row type Row
Row
  text: string
  count: number
  done: boolean
  none: null
  missing: undefined
  any: unknown
  unknown: unknown
  object: unknown
  empty: unknown
  big: unknown
  symbol: unknown
  yes: boolean
  five: number
  below: number
  when: Date
  bytes: Uint8Array
  buffer: Buffer
  file: Blob
",
        ),
        (
            "export type Lists = {
               short: string[]; long: Array<string>; fixed: readonly string[]; two: number[][];
               pair: [number, number]; some: (string | null)[];
             };",
            "\
export Lists type Lists
Lists
  short: Array<string>
  long: Array<string>
  fixed: Array<string>
  two: Array<Array<number>>
  pair: Array<number>
  some: Array<(string | null)>
",
        ),
    ]);
}

#[test]
fn an_object_type_with_each_kind_of_member() {
    check(&[(
        "export interface Client {
           readonly url: string;
           name?: string | undefined;
           \"content-type\": string;
           open(url: string): Promise<void>;
           open(url: string, wait: number): Promise<void>;
           with(name: string): this;
           (text: string): number;
           new (url: string, ...more: string[]): Client;
         }",
        "\
export Client type Client
Client
  url: string
  name?: (string | undefined)
  content-type: string
  open(url: string): Promise<void>
  open(url: string, wait: number): Promise<void>
  with(name: string): this
  (text: string): number
  new (url: string, ...more: Array<string>): Client
",
    )]);
}

/// An alias of an object type has a name of its own, and any other is read through to what it names.
#[test]
fn an_alias_is_read_through_to_what_it_names() {
    check(&[(
        "import type { LibSQLDatabase } from \"drizzle-orm/libsql\";
         type Id = string;
         type Ids = Id[];
         type Maybe = Ids | null;
         export type Database = LibSQLDatabase;
         export type Row = { id: Id };
         export type Same = Row;
         export function find(db: Database, ids: Maybe, more: boolean | Maybe | undefined): Same {}",
        "\
export Database type \"drizzle-orm/libsql\".LibSQLDatabase
export Row type Row
export Same type Row
export find value find
Row
  id: string
find
  (db: \"drizzle-orm/libsql\".LibSQLDatabase, ids: (Array<string> | null), more: (boolean | Array<string> | null | undefined)): Row
",
    )]);
}

#[test]
fn a_type_of_another_file_or_a_package() {
    check(&[(
        "import postgres, { type Sql as Query } from \"postgres\";
         import type { Row } from \"./rows\";
         import * as pg from \"pg\";
         export type Database = postgres.Sql;
         export type Client = postgres;
         export type Pool = pg.Pool;
         export function run(query: Query<string>, rows: Row[]): Promise<pg.Result<Row>> {}",
        "\
export Client type \"postgres\".default
export Database type \"postgres\".default.Sql
export Pool type \"pg\".Pool
export run value run
run
  (query: \"postgres\".Sql<string>, rows: Array<\"./rows\".Row>): Promise<\"pg\".Result<\"./rows\".Row>>
",
    )]);
}

/// It goes by its text, and one text stands for one type.
#[test]
fn an_object_type_without_a_name() {
    check(&[(
        "export function one(): Promise<{ id: string; tags: { name: string }[] } | null> {}
         export function all(from: { id: string; tags: { name: string }[] }): void {}",
        "\
export all value all
export one value one
all
  (from: `{ id: string; tags: { name: string }[] }`): void
one
  (): Promise<(`{ id: string; tags: { name: string }[] }` | null)>
`{ id: string; tags: { name: string }[] }`
  id: string
  tags: Array<`{ name: string }`>
`{ name: string }`
  name: string
",
    )]);
}

#[test]
fn a_type_that_has_itself_in_it_is_read_once() {
    check(&[(
        "export type Folder = { name: string; parent: Folder | null; files: File[] };
         interface File { folder: Folder }",
        "\
export Folder type Folder
File
  folder: Folder
Folder
  name: string
  parent: (Folder | null)
  files: Array<File>
",
    )]);
}

#[test]
fn type_parameters_with_their_limits_and_defaults() {
    check(&[(
        "export function pick<T extends { id: string }, Key extends string = string>(from: T[], ...keys: Key[]): T {}
         export interface Shelf<T, Next = T | null> {
           next: Next;
           map<To>(of: Shelf<T>): Shelf<To, string>;
         }
         export function shelf(): Shelf<number> {}",
        "\
export Shelf type Shelf<unknown, (unknown | null)>
export pick value pick
export shelf value shelf
Shelf<T, Next = ('T | null)>
  next: 'Next
  map<To>(of: Shelf<'T, ('T | null)>): Shelf<'To, string>
pick
  <T extends `{ id: string }`, Key extends string = string>(from: Array<'T>, ...keys: Array<'Key>): 'T
shelf
  (): Shelf<number, (number | null)>
`{ id: string }`
  id: string
",
    )]);
}

/// Each type parameter of an alias means what stands in its place, also where a function around it has one of the
/// same name.
#[test]
fn a_generic_alias_with_what_it_is_given() {
    check(&[
        (
            "type Found<T> = Promise<T | null>;
             export function one(): Found<string> {}
             export function any<T>(like: T): Found<T[]> {}",
            "\
export any value any
export one value one
any
  <T>(like: 'T): Promise<(Array<'T> | null)>
one
  (): Promise<(string | null)>
",
        ),
        (
            "type Turned<A, B> = Map<B, A>;
             export function turn<A, B>(from: Map<A, B>): Turned<A, B> {}
             export function twice<A, B>(from: Map<A, B>): Turned<B, Turned<A, B>> {}",
            "\
export turn value turn
export twice value twice
turn
  <A, B>(from: Map<'A, 'B>): Map<'B, 'A>
twice
  <A, B>(from: Map<'A, 'B>): Map<Map<'B, 'A>, 'B>
",
        ),
        // The object type has the parameters that it mentions, in the order of their names.
        (
            "type Pair<B, A, Other> = Promise<{ first: A; second: B }>;
             export function pair<A>(from: A): Pair<A, string, boolean> {}
             export function both(): Pair<number, Date, string> {}",
            "\
export both value both
export pair value pair
both
  (): Promise<`{ first: A; second: B }`<Date, number>>
pair
  <A>(from: 'A): Promise<`{ first: A; second: B }`<string, 'A>>
`{ first: A; second: B }`<A, B>
  first: 'A
  second: 'B
",
        ),
    ]);
}
